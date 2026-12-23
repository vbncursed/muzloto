use super::*;
use super::{
    access::set,
    leave::{leave, prepare},
};
use game_api::v1::{
    Access, DecideReturnRequest, Decision, RequestReturnRequest, ReturnState, ReturnStatus,
};

async fn setup() -> (Game, Room, String) {
    let g = Game::default();
    let h = create(&g).await;
    join(&g, &h, 2, 2, "Саша").await.unwrap();
    let draft = prepare(&g, &h, 2, "p").await.unwrap();
    leave(&g, &h, 2, &draft).await.unwrap();
    set(&g, &h, 1, Access::Closed, "c").await.unwrap();
    (g, h, draft.recovery_code)
}

pub(super) async fn ask(g: &Game, h: &Room, b: u64, code: &str) -> Result<ReturnStatus, Status> {
    g.request_return(request(
        RequestReturnRequest {
            code: h.code.clone(),
            request_id: format!("r{b}"),
            name: "сАША".into(),
            recovery_code: code.into(),
        },
        b,
        100 + b,
    ))
    .await
    .map(Response::into_inner)
}
pub(super) async fn decide(g: &Game, h: &Room, t: u64, id: &str) -> Result<Room, Status> {
    g.decide_return(request(
        DecideReturnRequest {
            code: h.code.clone(),
            id: id.into(),
            request_id: "yes".into(),
            decision: Decision::Approve as i32,
        },
        t,
        t,
    ))
    .await
    .map(Response::into_inner)
}
pub(super) async fn restore(
    g: &Game,
    h: &Room,
    b: u64,
    t: u64,
    name: &str,
    id: &str,
) -> Result<Room, Status> {
    g.join_room(request(
        JoinRoomRequest {
            code: h.code.clone(),
            request_id: t.to_string(),
            name: name.into(),
            return_id: id.into(),
            return_secret: format!("{:064x}", 100 + b),
        },
        b,
        t,
    ))
    .await
    .map(Response::into_inner)
}

#[tokio::test]
async fn returns_identity() {
    let (g, h, code) = setup().await;
    assert!(ask(&g, &h, 3, "").await.is_err());
    assert!(ask(&g, &h, 3, "WRONG").await.is_err());
    let status = ask(&g, &h, 3, &code).await.unwrap();
    assert_eq!(status.state(), ReturnState::Pending);
    assert_eq!(ask(&g, &h, 3, &code).await.unwrap(), status);
    assert!(ask(&g, &h, 2, "").await.is_err());
    assert_eq!(get(&g, &h, 1).await.unwrap().pending_returns.len(), 1);
}
#[tokio::test]
async fn returns_host_only() {
    let (g, h, _) = setup().await;
    let a = ask(&g, &h, 2, "").await.unwrap();
    assert!(decide(&g, &h, 2, &a.id).await.is_err());
    assert!(restore(&g, &h, 2, 7, "Саша", &a.id).await.is_err());
    decide(&g, &h, 1, &a.id).await.unwrap();
    assert!(restore(&g, &h, 3, 7, "Саша", &a.id).await.is_err());
}
#[tokio::test]
async fn returns_taken_name() {
    let (g, h, _) = setup().await;
    set(&g, &h, 1, Access::Open, "o").await.unwrap();
    join(&g, &h, 4, 4, "Саша").await.unwrap();
    set(&g, &h, 1, Access::Closed, "c2").await.unwrap();
    let a = ask(&g, &h, 2, "").await.unwrap();
    assert!(a.name_taken);
    assert!(get(&g, &h, 4).await.unwrap().pending_returns.is_empty());
    decide(&g, &h, 1, &a.id).await.unwrap();
    assert_eq!(
        restore(&g, &h, 2, 5, "Саша", &a.id)
            .await
            .unwrap_err()
            .code(),
        Code::AlreadyExists
    );
    assert_eq!(
        restore(&g, &h, 2, 6, "Саша К", &a.id)
            .await
            .unwrap()
            .members
            .len(),
        3
    );
}
#[tokio::test]
async fn returns_single_use() {
    let (g, h, code) = setup().await;
    let a = ask(&g, &h, 3, &code).await.unwrap();
    decide(&g, &h, 1, &a.id).await.unwrap();
    let r = restore(&g, &h, 3, 4, "Саша", &a.id).await.unwrap();
    assert_eq!(restore(&g, &h, 3, 4, "Саша", &a.id).await.unwrap(), r);
    assert!(restore(&g, &h, 3, 5, "Саша", &a.id).await.is_err());
    assert!(ask(&g, &h, 2, "").await.is_err());
    assert!(ask(&g, &h, 5, &code).await.is_err());
}
#[tokio::test]
async fn returns_blocked() {
    let (g, h, code) = setup().await;
    set(&g, &h, 1, Access::Open, "o").await.unwrap();
    let guest = join(&g, &h, 3, 3, "Друг").await.unwrap();
    moderate(&g, &guest, 1, Action::Block).await.unwrap();
    assert_eq!(
        ask(&g, &h, 3, &code).await.unwrap_err().message(),
        "BLOCKED"
    );
}

#[tokio::test]
async fn returns_competing_requests_and_reopen() {
    let (g, h, _) = setup().await;
    let a = ask(&g, &h, 2, "").await.unwrap();
    decide(&g, &h, 1, &a.id).await.unwrap();
    let result = g
        .decide_return(request(
            DecideReturnRequest {
                code: h.code.clone(),
                id: a.id.clone(),
                request_id: "no".into(),
                decision: Decision::Decline as i32,
            },
            1,
            1,
        ))
        .await;
    assert_eq!(result.unwrap_err().message(), "RETURN_DECIDED");
    set(&g, &h, 1, Access::Open, "o").await.unwrap();
    assert!(restore(&g, &h, 2, 8, "Саша", &a.id).await.is_err());
    join(&g, &h, 2, 8, "Саша").await.unwrap();
}

#[tokio::test]
async fn returns_rate_limit() {
    let (g, h, _) = setup().await;
    for _ in 0..6 {
        assert_eq!(
            ask(&g, &h, 3, "wrong").await.unwrap_err().message(),
            "RETURN_DENIED"
        );
    }
    assert_eq!(
        ask(&g, &h, 3, "wrong").await.unwrap_err().code(),
        Code::ResourceExhausted
    );
}

#[tokio::test]
async fn request_and_status_retries_are_bound_to_identity_and_device() {
    let (g, h, code) = setup().await;
    let pending = ask(&g, &h, 3, &code).await.unwrap();
    assert_eq!(ask(&g, &h, 3, &code).await.unwrap(), pending);
    assert!(ask(&g, &h, 3, "wrong").await.is_err());
    let status = |browser, secret, id: String| {
        g.get_return_status(request(
            ReturnStatusRequest {
                code: h.code.clone(),
                id,
            },
            browser,
            secret,
        ))
    };
    for (browser, secret, id) in [
        (4, 103, pending.id.clone()),
        (3, 104, pending.id.clone()),
        (3, 103, "other".into()),
    ] {
        assert_eq!(
            status(browser, secret, id).await.unwrap_err().message(),
            "RETURN_EXPIRED"
        );
    }
    assert_eq!(
        status(3, 103, pending.id.clone())
            .await
            .unwrap()
            .into_inner(),
        pending
    );
    decide(&g, &h, 1, &pending.id).await.unwrap();
    assert_eq!(
        status(3, 103, pending.id)
            .await
            .unwrap()
            .into_inner()
            .state(),
        ReturnState::Approved
    );
}

#[tokio::test]
async fn choosing_a_fresh_membership_retires_the_old_recovery_code() {
    let (g, h, code) = setup().await;
    set(&g, &h, 1, Access::Open, "o").await.unwrap();
    join(&g, &h, 2, 7, "Саша").await.unwrap();
    assert_eq!(
        ask(&g, &h, 3, &code).await.unwrap_err().message(),
        "RETURN_DENIED"
    );
}

#[tokio::test]
async fn retries_require_same_browser_request_and_identity() {
    let (game, room, code) = setup().await;
    ask(&game, &room, 3, &code).await.unwrap();
    for (browser, id, name) in [(4, "r3", "Саша"), (3, "r4", "Саша"), (3, "r3", "Лиза")]
    {
        let input = RequestReturnRequest {
            code: room.code.clone(),
            request_id: id.into(),
            name: name.into(),
            recovery_code: code.clone(),
        };
        let error = game
            .request_return(request(input, browser, 103))
            .await
            .unwrap_err();
        assert_eq!(error.message(), "RETURN_DENIED");
    }
}
