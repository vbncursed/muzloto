use super::*;
use game_api::v1::{Access, GameView, PlayRequest};

fn command(room: &Room, action: &str, card: u32) -> PlayRequest {
    let revision = room.game.as_ref().unwrap().revision;
    PlayRequest {
        code: room.code.clone(),
        action: action.into(),
        request_id: format!("{revision}-{action}-{card}"),
        revision,
        card,
        ..Default::default()
    }
}

async fn play(g: &Game, room: &Room, token: u64, action: &str, card: u32) -> Result<Room, Status> {
    g.play(request(command(room, action, card), token, token))
        .await
        .map(Response::into_inner)
}

async fn lobby(g: &Game) -> Room {
    let h = create(g).await;
    join(g, &h, 2, 2, "Саша").await.unwrap();
    join(g, &h, 3, 3, "Лена").await.unwrap()
}

async fn ready(g: &Game) -> Room {
    let h = lobby(g).await;
    let selected = play(g, &h, 2, "CARD", 1).await.unwrap();
    play(g, &selected, 3, "CARD", 40).await.unwrap()
}

fn view(r: &Room) -> &GameView {
    r.game.as_ref().unwrap()
}

#[tokio::test]
async fn card_ownership_and_readiness() {
    let g = Game::default();
    let h = lobby(&g).await;
    assert_eq!(view(&h).seats.len(), 2);
    assert_eq!(
        play(&g, &h, 1, "CARD", 1).await.unwrap_err().message(),
        "PLAYER_ONLY"
    );
    for invalid in [0, 41] {
        assert_eq!(
            play(&g, &h, 2, "CARD", invalid)
                .await
                .unwrap_err()
                .message(),
            "INVALID_CARD"
        );
    }
    let chosen = play(&g, &h, 2, "CARD", 1).await.unwrap();
    assert_eq!(view(&chosen).numbers, game_api::card(1));
    assert_eq!(
        play(&g, &chosen, 3, "CARD", 1).await.unwrap_err().message(),
        "CARD_TAKEN"
    );
    assert_eq!(
        play(&g, &chosen, 1, "START", 0)
            .await
            .unwrap_err()
            .message(),
        "NOT_READY"
    );
    let switched = play(&g, &chosen, 2, "CARD", 2).await.unwrap();
    assert_eq!(view(&switched).numbers, game_api::card(2));
    play(&g, &switched, 3, "CARD", 1).await.unwrap();
    assert!(view(&get(&g, &h, 1).await.unwrap()).numbers.is_empty());
}

#[tokio::test]
async fn host_lock_and_idempotent_draw() {
    let g = Game::default();
    let lobby = ready(&g).await;
    let draft = g
        .host_home(request(
            PrepareLeaveRequest {
                code: lobby.code.clone(),
                request_id: "old".into(),
            },
            1,
            1,
        ))
        .await
        .unwrap()
        .into_inner();
    let h = play(&g, &lobby, 1, "START", 0).await.unwrap();
    assert_eq!(h.access(), Access::Closed);
    assert!(join(&g, &h, 4, 4, "Вера").await.is_err());
    assert!(access::set(&g, &h, 1, Access::Open, "open").await.is_err());
    assert!(leave::leave(&g, &h, 1, &draft).await.is_err());
    assert!(end::end(&g, &h, 1).await.is_err());
    let guest = get(&g, &h, 2).await.unwrap();
    assert!(view(&guest).next_track.is_none());
    assert!(moderate(&g, &guest, 1, Action::Remove).await.is_err());
    assert_eq!(
        play(&g, &h, 2, "DRAW", 0).await.unwrap_err().message(),
        "HOST_ONLY"
    );
    assert_eq!(
        play(&g, &h, 2, "CARD", 2).await.unwrap_err().message(),
        "INVALID_PHASE"
    );
    let draw = play(&g, &h, 1, "DRAW", 0).await.unwrap();
    assert_eq!(view(&draw).current_track, view(&h).next_track);
    assert_eq!(
        view(&draw).drawn,
        vec![view(&h).next_track.as_ref().unwrap().number]
    );
    assert_eq!(play(&g, &h, 1, "DRAW", 0).await.unwrap(), draw);
    assert_eq!(
        play(&g, &h, 1, "PAUSE", 0).await.unwrap_err().message(),
        "STALE_GAME"
    );
    let paused = play(&g, &draw, 1, "PAUSE", 0).await.unwrap();
    assert!(play(&g, &paused, 1, "DRAW", 0).await.is_err());
    let resumed = play(&g, &paused, 1, "RESUME", 0).await.unwrap();
    assert_eq!(view(&draw).drawn, view(&resumed).drawn);
    let stopped = play(&g, &resumed, 1, "FINISH", 0).await.unwrap();
    assert!(view(&stopped).history[0].aborted);
    end::end(&g, &stopped, 1).await.unwrap();
}

#[tokio::test]
async fn whole_game_then_independent_rematch() {
    let g = Game::default();
    let lobby = ready(&g).await;
    let mut h = play(&g, &lobby, 1, "START", 0).await.unwrap();
    for _ in 0..92 {
        let action = match view(&h).phase.as_str() {
            "PLAYING" => "DRAW",
            "ROUND_OVER" => "ADVANCE",
            "FINISHED" => break,
            _ => panic!(),
        };
        h = play(&g, &h, 1, action, 0).await.unwrap();
    }
    let game = view(&h);
    assert_eq!(game.phase, "FINISHED");
    assert_eq!(game.results.len(), 3);
    let record = &game.history[0];
    assert!(!record.aborted);
    assert_eq!(record.players.len(), 2);
    assert_eq!(
        record.tracks.iter().map(|t| t.number).collect::<Vec<_>>(),
        game.drawn
    );
    assert_eq!(
        record
            .drawn
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len(),
        game.drawn.len()
    );
    let new = play(&g, &h, 1, "RESET", 0).await.unwrap();
    assert_eq!(new.access(), Access::Open);
    assert_eq!(view(&new).history, game.history);
    assert_eq!(view(&new).match_number, 2);
    assert_eq!(view(&new).round, 0);
    assert!(view(&new).drawn.is_empty());
    assert!(view(&new).seats.iter().all(|s| !s.ready && s.card > 0));
    assert!(play(&g, &new, 2, "CARD", 40).await.is_err());
    let kept = play(&g, &new, 2, "CARD", 1).await.unwrap();
    let changed = play(&g, &kept, 3, "CARD", 4).await.unwrap();
    let started = play(&g, &changed, 1, "START", 0).await.unwrap();
    assert_eq!(view(&started).history, game.history);
}

#[tokio::test]
async fn registered_player_restores_card_and_identity_after_a_draw() {
    let g = Game::default();
    let lobby = ready(&g).await;
    let original = get(&g, &lobby, 2).await.unwrap();
    let h = play(&g, &lobby, 1, "START", 0).await.unwrap();
    let draft = leave::prepare(&g, &h, 2, "draft").await.unwrap();
    leave::leave(&g, &h, 2, &draft).await.unwrap();
    let after = play(&g, &h, 1, "DRAW", 0).await.unwrap();
    let ticket = returns::ask(&g, &h, 6, &draft.recovery_code).await.unwrap();
    assert!(
        returns::restore(&g, &h, 6, 6, "Саша", &ticket.id)
            .await
            .is_err()
    );
    returns::decide(&g, &h, 1, &ticket.id).await.unwrap();
    let restored = returns::restore(&g, &h, 6, 7, "Саша", &ticket.id)
        .await
        .unwrap();
    assert_eq!(restored.self_id, original.self_id);
    assert_eq!(view(&restored).numbers, view(&original).numbers);
    assert_eq!(view(&restored).drawn, view(&after).drawn);
    assert!(get(&g, &h, 2).await.is_err());
}

#[tokio::test]
async fn pregame_departure_is_not_a_registration() {
    let g = Game::default();
    let h = ready(&g).await;
    let draft = leave::prepare(&g, &h, 2, "draft").await.unwrap();
    leave::leave(&g, &h, 2, &draft).await.unwrap();
    assert!(play(&g, &h, 1, "START", 0).await.is_err());
    let replacement = join(&g, &h, 4, 4, "Варя").await.unwrap();
    let registered = play(&g, &replacement, 4, "CARD", 1).await.unwrap();
    play(&g, &registered, 1, "START", 0).await.unwrap();
    assert_eq!(
        returns::ask(&g, &h, 2, "").await.unwrap_err().message(),
        "RETURN_DENIED"
    );
}

#[tokio::test]
async fn forty_players_and_one_host() {
    let g = Game::default();
    let h = create(&g).await;
    for id in 2..=41 {
        let room = join(&g, &h, id, id, &format!("Player {id}")).await.unwrap();
        play(&g, &room, id, "CARD", id as u32 - 1).await.unwrap();
    }
    assert_eq!(
        join(&g, &h, 42, 42, "Last").await.unwrap_err().message(),
        "ROOM_FULL"
    );
    let full = get(&g, &h, 1).await.unwrap();
    assert_eq!(view(&full).seats.len(), 40);
    play(&g, &full, 1, "START", 0).await.unwrap();
}

#[tokio::test]
async fn repeated_start_must_not_erase_a_pending_return() {
    let g = Game::default();
    let lobby = ready(&g).await;
    let h = play(&g, &lobby, 1, "START", 0).await.unwrap();
    let draft = leave::prepare(&g, &h, 2, "leave").await.unwrap();
    leave::leave(&g, &h, 2, &draft).await.unwrap();
    let pending = returns::ask(&g, &h, 2, "").await.unwrap();
    let retry = play(&g, &lobby, 1, "START", 0).await.unwrap();
    assert_eq!(retry.pending_returns[0].id, pending.id);
    assert_eq!(view(&retry).next_track, view(&h).next_track);
}

#[tokio::test]
async fn only_the_host_can_preview_any_barrel_without_drawing_it() {
    let g = Game::default();
    let lobby = ready(&g).await;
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
    assert!(g.get_clip(clip(1, 1)).await.is_err());
    let mut start = command(&lobby, "START", 0);
    start.manual = Some(true);
    let started = g.play(request(start, 1, 1)).await.unwrap().into_inner();
    assert!(view(&started).manual);
    assert!(view(&started).next_track.is_none());
    for number in [1, 90] {
        assert!(g.get_clip(clip(2, number)).await.is_err());
        assert!(g.get_clip(clip(1, number)).await.is_ok());
    }
    for number in [0, 91] {
        assert!(g.get_clip(clip(1, number)).await.is_err());
    }
    assert_eq!(view(&get(&g, &started, 1).await.unwrap()), view(&started));
}
