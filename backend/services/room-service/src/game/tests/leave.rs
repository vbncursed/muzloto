use super::*;
use game_api::v1::{LeaveDraft, LeaveRoomRequest, PrepareLeaveRequest};

pub(super) async fn prepare(g: &Game, h: &Room, t: u64, id: &str) -> Result<LeaveDraft, Status> {
    g.prepare_leave(request(
        PrepareLeaveRequest {
            code: h.code.clone(),
            request_id: id.into(),
        },
        t,
        t,
    ))
    .await
    .map(Response::into_inner)
}
pub(super) async fn leave(g: &Game, h: &Room, t: u64, d: &LeaveDraft) -> Result<(), Status> {
    g.leave_room(request(
        LeaveRoomRequest {
            code: h.code.clone(),
            request_id: "confirm".into(),
            leave_id: d.leave_id.clone(),
        },
        t,
        t,
    ))
    .await
    .map(|_| ())
}

#[tokio::test]
async fn leave_cancel() {
    let g = Game::default();
    let h = create(&g).await;
    assert_eq!(
        prepare(&g, &h, 1, "p").await.unwrap_err().code(),
        Code::PermissionDenied
    );
    join(&g, &h, 2, 2, "A").await.unwrap();
    let first = prepare(&g, &h, 2, "p").await.unwrap();
    assert_eq!(first, prepare(&g, &h, 2, "p").await.unwrap());
    let second = prepare(&g, &h, 2, "q").await.unwrap();
    assert_ne!(first.leave_id, second.leave_id);
    assert!(leave(&g, &h, 2, &first).await.is_err());
    assert_eq!(get(&g, &h, 2).await.unwrap().members.len(), 2);
    assert!(!format!("{:?}", get(&g, &h, 1).await.unwrap()).contains(&second.recovery_code));
}

#[tokio::test]
async fn leave_retry() {
    let g = Game::default();
    let h = create(&g).await;
    join(&g, &h, 2, 2, "A").await.unwrap();
    let d = prepare(&g, &h, 2, "p").await.unwrap();
    leave(&g, &h, 2, &d).await.unwrap();
    assert_eq!(join(&g, &h, 2, 2, "A").await.unwrap_err().message(), "LEFT");
    join(&g, &h, 2, 3, "A").await.unwrap();
    leave(&g, &h, 2, &d).await.unwrap();
    assert_eq!(get(&g, &h, 3).await.unwrap().members.len(), 2);
}

#[tokio::test]
async fn leave_frees_name() {
    let g = Game::default();
    let h = create(&g).await;
    join(&g, &h, 2, 2, "A").await.unwrap();
    let d = prepare(&g, &h, 2, "p").await.unwrap();
    leave(&g, &h, 2, &d).await.unwrap();
    join(&g, &h, 3, 3, "a").await.unwrap();
}
