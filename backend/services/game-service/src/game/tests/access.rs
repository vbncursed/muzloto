use super::*;
use game_api::v1::{Access, SetRoomAccessRequest};

pub(super) async fn set(
    g: &Game,
    h: &Room,
    token: u64,
    mode: Access,
    id: &str,
) -> Result<Room, Status> {
    g.set_room_access(request(
        SetRoomAccessRequest {
            code: h.code.clone(),
            access: mode as i32,
            request_id: id.into(),
        },
        1,
        token,
    ))
    .await
    .map(Response::into_inner)
}

#[tokio::test]
async fn access_host_only() {
    let g = Game::default();
    let h = create(&g).await;
    let guest = join(&g, &h, 2, 2, "A").await.unwrap();
    assert_eq!(
        set(&g, &h, 2, Access::Closed, "a")
            .await
            .unwrap_err()
            .code(),
        Code::PermissionDenied
    );
    moderate(&g, &guest, 1, Action::Block).await.unwrap();
    for mode in [Access::Closed, Access::Open] {
        set(&g, &h, 1, mode, mode.as_str_name()).await.unwrap();
        let public = g
            .get_room_access(Request::new(GetRoomRequest {
                code: h.code.clone(),
            }))
            .await
            .unwrap()
            .into_inner();
        assert_eq!(public.access(), mode);
        assert_eq!(
            join(&g, &h, 2, 4, "B").await.unwrap_err().message(),
            "BLOCKED"
        );
    }
}

#[tokio::test]
async fn access_retry() {
    let g = Game::default();
    let h = create(&g).await;
    let guest = join(&g, &h, 2, 2, "A").await.unwrap();
    for _ in 0..2 {
        set(&g, &h, 1, Access::Closed, "a").await.unwrap();
    }
    assert_eq!(
        join(&g, &h, 2, 2, "A").await.unwrap().self_id,
        guest.self_id
    );
    assert_eq!(get(&g, &h, 2).await.unwrap().access(), Access::Closed);
    assert_eq!(
        join(&g, &h, 3, 3, "B").await.unwrap_err().message(),
        "JOIN_CLOSED"
    );
    set(&g, &h, 1, Access::Open, "b").await.unwrap();
    assert_eq!(
        set(&g, &h, 1, Access::Closed, "a").await.unwrap().access(),
        Access::Open
    );
    join(&g, &h, 3, 3, "B").await.unwrap();
}
