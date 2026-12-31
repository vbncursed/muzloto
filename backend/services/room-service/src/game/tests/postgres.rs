use super::*;
use game_api::v1::Access;

async fn play(game: &Game, room: &Room, token: u64, action: &str, card: u32) -> Room {
    let input = PlayRequest {
        code: room.code.clone(),
        request_id: random_id().unwrap(),
        action: action.to_string(),
        card,
        revision: room.game.as_ref().unwrap().revision,
        ..Default::default()
    };
    game.play(request(input, token, token))
        .await
        .unwrap()
        .into_inner()
}

#[tokio::test]
#[ignore = "requires an isolated PostgreSQL database in TEST_DATABASE_URL"]
async fn postgres_restart_rollback_and_concurrent_writes() {
    let url = std::env::var("TEST_DATABASE_URL").unwrap();
    let busy = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let error = crate::run(Ok(busy.local_addr().unwrap().to_string()), url.clone())
        .await
        .unwrap_err();
    assert!(error.is::<tonic::transport::Error>());
    let first = crate::start(url.clone(), std::time::Duration::from_secs(5))
        .await
        .unwrap();
    assert!(
        first
            .get_health(Request::new(HealthRequest {}))
            .await
            .unwrap()
            .into_inner()
            .ready
    );
    let second = Game::connect(url.clone()).await.unwrap();
    let host = getrandom::u64().unwrap();
    let create = || {
        request(
            CreateRoomRequest {
                name: "Лена".into(),
                request_id: "create".into(),
            },
            host,
            host,
        )
    };
    let (a, b) = tokio::join!(first.create_room(create()), second.create_room(create()));
    let lobby = a.unwrap().into_inner();
    assert_eq!(lobby, b.unwrap().into_inner());
    check_duplicate_code(&first, &lobby).await;
    check_rate_limit(&first, &second, &lobby).await;
    assert_eq!(
        lobby,
        second.create_room(create()).await.unwrap().into_inner()
    );

    // A mutation followed by an error must not leak into another connection.
    let result: Result<(), Status> = first
        .db
        .change(&lobby.code, |store| {
            store
                .room(&lobby.code)?
                .set_access(&format!("{host:064x}"), Access::Closed, "hold")?;
            Err(Status::unavailable("interrupted"))
        })
        .await;
    assert!(result.is_err());
    assert_eq!(
        get(&second, &lobby, host).await.unwrap().access(),
        Access::Open
    );

    let a = getrandom::u64().unwrap();
    let b = getrandom::u64().unwrap();
    let (one, two) = tokio::join!(
        join(&first, &lobby, a, a, "Аня"),
        join(&second, &lobby, b, b, "Наташа")
    );
    one.unwrap();
    two.unwrap();
    let joined = get(&first, &lobby, host).await.unwrap();
    assert_eq!(joined.members.len(), 3);
    let picked = play(&first, &joined, a, "CARD", 1).await;
    let ready = play(&second, &picked, b, "CARD", 40).await;
    let started = play(&first, &ready, host, "START", 0).await;
    let clip = |token, number| {
        request(
            ClipRequest {
                code: lobby.code.clone(),
                number,
            },
            token,
            token,
        )
    };
    let number = started
        .game
        .as_ref()
        .unwrap()
        .next_track
        .as_ref()
        .unwrap()
        .number;
    assert!(first.get_clip(clip(a, number)).await.is_err());
    assert!(first.get_clip(clip(host, 0)).await.is_err());
    assert!(first.get_clip(clip(host, number)).await.is_ok());
    let drawn = play(&second, &started, host, "DRAW", 0).await;
    drop(first);
    drop(second);

    let restored = Game::connect(url.clone()).await.unwrap();
    assert_eq!(get(&restored, &lobby, host).await.unwrap(), drawn);
    let finished = play(&restored, &drawn, host, "FINISH", 0).await;
    drop(restored);
    let reopened = Game::connect(url).await.unwrap();
    assert_eq!(get(&reopened, &lobby, host).await.unwrap(), finished);
    assert_eq!(finished.game.unwrap().history.len(), 1);
    end::end(&reopened, &lobby, host).await.unwrap();
    let mut stale = create();
    stale
        .metadata_mut()
        .insert("authorization", format!("Bearer {a:064x}").parse().unwrap());
    assert_eq!(
        reopened.create_room(stale).await.unwrap_err().message(),
        "ROOM_ENDED"
    );
    check_duplicate_code(&reopened, &lobby).await;
    assert_eq!(
        reopened.create_room(create()).await.unwrap_err().message(),
        "ROOM_ENDED"
    );
}

async fn check_duplicate_code(game: &Game, room: &Room) {
    let count = std::sync::atomic::AtomicU32::new(0);
    let status = game
        .db
        .enter(&random_id().unwrap(), None, |_| {
            count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            Ok(room.clone())
        })
        .await
        .unwrap_err();
    assert_eq!(status.code(), Code::ResourceExhausted);
    assert_eq!(count.into_inner(), 32);
}

async fn check_rate_limit(first: &Game, second: &Game, room: &Room) {
    let browser = getrandom::u64().unwrap();
    let attempt = || {
        request(
            RequestReturnRequest {
                code: room.code.clone(),
                request_id: random_id().unwrap(),
                name: "Тест".into(),
                recovery_code: "wrong".into(),
            },
            browser,
            browser,
        )
    };
    for _ in 0..6 {
        assert_eq!(
            first.request_return(attempt()).await.unwrap_err().message(),
            "RETURN_DENIED"
        );
    }
    assert_eq!(
        second
            .request_return(attempt())
            .await
            .unwrap_err()
            .message(),
        "TOO_MANY_ATTEMPTS"
    );
}
