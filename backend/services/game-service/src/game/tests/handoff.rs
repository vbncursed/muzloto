use super::leave::{leave, prepare};
use super::*;
async fn home(g: &Game, h: &Room, t: u64, id: &str) -> Result<LeaveDraft, Status> {
    g.host_home(request(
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

#[tokio::test]
async fn solo_home_immediately_retires_room() {
    let g = Game::default();
    let h = create(&g).await;
    for _ in 0..2 {
        let d = home(&g, &h, 1, "solo").await.unwrap();
        assert!(d.ended && d.recovery_code.is_empty());
    }
    assert_eq!(get(&g, &h, 1).await.unwrap_err().message(), "ROOM_ENDED");
}

#[tokio::test]
async fn confirmed_handoff_follows_join_order_and_preserves_return_rights() {
    let g = Game::default();
    let h = create(&g).await;
    let a = join(&g, &h, 2, 2, "А").await.unwrap();
    let b = join(&g, &h, 3, 3, "Б").await.unwrap();
    assert_eq!(
        home(&g, &h, 2, "invalid").await.unwrap_err().code(),
        Code::PermissionDenied
    );
    let draft = home(&g, &h, 1, "first").await.unwrap();
    assert_eq!(draft.successor.as_ref().unwrap().id, a.self_id);
    assert_eq!(get(&g, &h, 1).await.unwrap().host_id, h.self_id);
    assert_eq!(home(&g, &h, 1, "first").await.unwrap(), draft);
    let stale = prepare(&g, &h, 2, "player").await.unwrap();
    leave(&g, &h, 1, &draft).await.unwrap();
    leave(&g, &h, 1, &draft).await.unwrap();
    assert_eq!(get(&g, &h, 2).await.unwrap().host_id, a.self_id);
    assert!(end::end(&g, &h, 1).await.is_err());
    assert!(leave(&g, &h, 2, &stale).await.is_err());
    access::set(&g, &h, 2, game_api::v1::Access::Closed, "closed")
        .await
        .unwrap();
    let ret = g
        .request_return(request(
            RequestReturnRequest {
                code: h.code.clone(),
                name: "Эдуард".into(),
                request_id: "return".into(),
                recovery_code: draft.recovery_code,
            },
            9,
            9,
        ))
        .await
        .unwrap()
        .into_inner();
    assert_eq!(ret.state(), game_api::v1::ReturnState::Pending);
    let next = home(&g, &h, 2, "second").await.unwrap();
    leave(&g, &h, 2, &next).await.unwrap();
    let current = get(&g, &h, 3).await.unwrap();
    assert_eq!(current.host_id, b.self_id);
    assert_eq!(current.pending_returns[0].id, ret.id);
    assert_eq!(current.members.len(), 1);
}

#[tokio::test]
async fn changed_successor_requires_new_confirmation() {
    let g = Game::default();
    let h = create(&g).await;
    join(&g, &h, 2, 2, "А").await.unwrap();
    let b = join(&g, &h, 3, 3, "Б").await.unwrap();
    let draft = home(&g, &h, 1, "first").await.unwrap();
    let departing = prepare(&g, &h, 2, "player").await.unwrap();
    leave(&g, &h, 2, &departing).await.unwrap();
    assert!(leave(&g, &h, 1, &draft).await.is_err());
    let updated = home(&g, &h, 1, "next").await.unwrap();
    assert_eq!(updated.successor.as_ref().unwrap().id, b.self_id);
    leave(&g, &h, 1, &updated).await.unwrap();
    assert_eq!(get(&g, &h, 3).await.unwrap().host_id, b.self_id);
}
