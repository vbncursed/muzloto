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

use game_api::v1::{Action, ModeratePlayerRequest};

async fn join(
    game: &Game,
    room: &Room,
    browser: u64,
    session: u64,
    name: &str,
) -> Result<Room, Status> {
    game.join_room(request(
        JoinRoomRequest {
            code: room.code.clone(),
            name: name.into(),
            request_id: session.to_string(),
            ..Default::default()
        },
        browser,
        session,
    ))
    .await
    .map(Response::into_inner)
}

async fn moderate(
    game: &Game,
    target: &Room,
    session: u64,
    action: Action,
) -> Result<Room, Status> {
    game.moderate_player(request(
        ModeratePlayerRequest {
            code: target.code.clone(),
            player_id: target.self_id.clone(),
            action: action as i32,
        },
        session,
        session,
    ))
    .await
    .map(Response::into_inner)
}

#[tokio::test]
async fn moderation_permissions() {
    let game = Game::default();
    let host = create(&game).await;
    let guest = join(&game, &host, 2, 2, "Саша").await.unwrap();
    for action in [Action::Remove, Action::Block] {
        assert_eq!(
            moderate(&game, &guest, 2, action).await.unwrap_err().code(),
            Code::PermissionDenied
        );
        assert_eq!(
            moderate(&game, &host, 1, action).await.unwrap_err().code(),
            Code::PermissionDenied
        );
    }
    assert_eq!(
        moderate(&game, &guest, 1, Action::Unspecified)
            .await
            .unwrap_err()
            .code(),
        Code::InvalidArgument
    );
    assert_eq!(get(&game, &host, 1).await.unwrap().members.len(), 2);
}

#[tokio::test]
async fn moderation_retry() {
    let game = Game::default();
    let host = create(&game).await;
    let guest = join(&game, &host, 2, 2, "Саша").await.unwrap();
    assert_eq!(join(&game, &host, 2, 2, "Саша").await.unwrap(), guest);
    assert_eq!(
        moderate(&game, &guest, 1, Action::Remove).await.unwrap(),
        host
    );
    assert_eq!(get(&game, &host, 2).await.unwrap_err().message(), "REMOVED");
    assert_eq!(
        join(&game, &host, 2, 2, "Саша").await.unwrap_err().code(),
        Code::Unauthenticated
    );
    let next = join(&game, &host, 2, 3, "Саша").await.unwrap();
    assert_ne!(guest.self_id, next.self_id);
    assert_eq!(
        moderate(&game, &guest, 1, Action::Block)
            .await
            .unwrap_err()
            .code(),
        Code::NotFound
    );
    assert_eq!(get(&game, &host, 3).await.unwrap(), next);
}

#[tokio::test]
async fn moderation_rejoin() {
    let game = Game::default();
    let host = create(&game).await;
    let guest = join(&game, &host, 2, 2, "Саша").await.unwrap();
    moderate(&game, &guest, 1, Action::Block).await.unwrap();
    assert_eq!(get(&game, &host, 2).await.unwrap_err().message(), "BLOCKED");
    for (session, name) in [(2, "Саша"), (3, "Ира")] {
        assert_eq!(
            join(&game, &host, 2, session, name)
                .await
                .unwrap_err()
                .code(),
            Code::PermissionDenied
        );
    }
    join(&game, &host, 3, 4, "Саша").await.unwrap();
    let other = game
        .create_room(request(
            CreateRoomRequest {
                name: "Друг".into(),
                request_id: "new".into(),
            },
            1,
            5,
        ))
        .await
        .unwrap()
        .into_inner();
    join(&game, &other, 2, 6, "Саша").await.unwrap();
}
mod access;
mod end;
mod gameplay;
mod handoff;
mod leave;
mod postgres;
mod returns;

#[tokio::test]
async fn session_replay_requires_unchanged_join_details() {
    let game = Game::default();
    let room = create(&game).await;
    join(&game, &room, 2, 2, "Юля").await.unwrap();
    let other = game
        .create_room(request(
            CreateRoomRequest {
                name: "Маша".into(),
                request_id: "new".into(),
            },
            3,
            3,
        ))
        .await
        .unwrap()
        .into_inner();
    for (browser, id, name, return_id, code) in [
        (4, "2", "Юля", "", &room.code),
        (2, "3", "Юля", "", &room.code),
        (2, "2", "Катя", "", &room.code),
        (2, "2", "Юля", "changed", &room.code),
        (2, "2", "Юля", "", &other.code),
    ] {
        let join = JoinRoomRequest {
            code: code.clone(),
            name: name.into(),
            request_id: id.into(),
            return_id: return_id.into(),
            ..Default::default()
        };
        let err = game.join_room(request(join, browser, 2)).await.unwrap_err();
        assert_eq!(err.message(), "Session already used");
    }
}
