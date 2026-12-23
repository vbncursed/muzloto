use super::*;
use tonic::Code;

fn request<T>(body: T, browser: u64, session: u64) -> Request<T> {
    let mut req = Request::new(body);
    req.metadata_mut()
        .insert("x-browser-id", format!("{browser:032x}").parse().unwrap());
    req.metadata_mut().insert(
        "authorization",
        format!("Bearer {session:064x}").parse().unwrap(),
    );
    req
}

async fn create(game: &Game) -> Room {
    game.create_room(request(
        CreateRoomRequest {
            name: "Эдуард".into(),
            request_id: "create".into(),
        },
        1,
        1,
    ))
    .await
    .unwrap()
    .into_inner()
}

async fn get(game: &Game, room: &Room, session: u64) -> Result<Room, Status> {
    game.get_room(request(
        GetRoomRequest {
            code: room.code.clone(),
        },
        1,
        session,
    ))
    .await
    .map(Response::into_inner)
}

#[tokio::test]
async fn host_resume() {
    let game = Game::default();
    let created = create(&game).await;
    assert_eq!(create(&game).await, created);
    let resumed = get(&game, &created, 1).await.unwrap();
    assert_eq!(resumed, created);
    assert_eq!(resumed.host_id, created.self_id);
    assert_eq!(created.members[0].id, created.host_id);
    assert!(!format!("{resumed:?}").contains(&format!("{:032x}", 1)));
}

#[tokio::test]
async fn wrong_session() {
    let game = Game::default();
    let room = create(&game).await;
    assert_eq!(
        get(&game, &room, 2).await.unwrap_err().code(),
        Code::Unauthenticated
    );
    assert_eq!(
        game.get_room(Request::new(GetRoomRequest { code: room.code }))
            .await
            .unwrap_err()
            .code(),
        Code::Unauthenticated
    );
}
