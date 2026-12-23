use super::*;
use game_api::v1::EndRoomRequest;
pub(super) async fn end(g: &Game, h: &Room, t: u64) -> Result<(), Status> {
    g.end_room(request(
        EndRoomRequest {
            code: h.code.clone(),
            request_id: "finish".into(),
        },
        t,
        t,
    ))
    .await
    .map(|_| ())
}
#[tokio::test]
async fn end_host_only() {
    let g = Game::default();
    let h = create(&g).await;
    join(&g, &h, 2, 2, "A").await.unwrap();
    assert_eq!(
        end(&g, &h, 2).await.unwrap_err().code(),
        Code::PermissionDenied
    );
    assert!(get(&g, &h, 2).await.is_ok());
}
#[tokio::test]
async fn end_invalidates_room() {
    let g = Game::default();
    let h = create(&g).await;
    join(&g, &h, 2, 2, "A").await.unwrap();
    end(&g, &h, 1).await.unwrap();
    end(&g, &h, 1).await.unwrap();
    assert_eq!(get(&g, &h, 2).await.unwrap_err().message(), "ROOM_ENDED");
    assert_eq!(
        join(&g, &h, 2, 2, "A").await.unwrap_err().message(),
        "ROOM_ENDED"
    );
    let retry = g
        .create_room(request(
            CreateRoomRequest {
                name: "Эдуард".into(),
                request_id: "create".into(),
            },
            1,
            1,
        ))
        .await
        .unwrap_err();
    assert_eq!(retry.message(), "ROOM_ENDED");
    assert_eq!(
        g.get_room_access(Request::new(GetRoomRequest { code: h.code }))
            .await
            .unwrap_err()
            .code(),
        Code::NotFound
    );
}
