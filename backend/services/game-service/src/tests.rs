use super::resolve;
use game_api::v1::{MatchState, PlayRequest, ResolveRequest, Seat, Track};
use tonic::Status;

fn request(state: MatchState, action: &str) -> ResolveRequest {
    let tracks = if action == "START" {
        (1..=90)
            .map(|number| Track {
                number,
                ..Default::default()
            })
            .collect()
    } else {
        vec![]
    };
    ResolveRequest {
        command: Some(PlayRequest {
            code: "123456".into(),
            request_id: format!("cmd-{}", state.revision),
            action: action.into(),
            revision: state.revision,
            ..Default::default()
        }),
        state: Some(state),
        host: true,
        player_id: "host".into(),
        tracks,
    }
}

fn lobby() -> MatchState {
    let seats = (1..=2)
        .map(|card| Seat {
            player_id: card.to_string(),
            name: format!("Player {card}"),
            card,
            ready: true,
        })
        .collect();
    MatchState {
        phase: "LOBBY".into(),
        seats,
        ..Default::default()
    }
}

fn play(state: &MatchState, action: &str) -> Result<MatchState, Status> {
    resolve(request(state.clone(), action))
}

fn choose(state: &MatchState, card: u32) -> Result<MatchState, Status> {
    let mut input = request(state.clone(), "CARD");
    input.host = false;
    input.player_id = "1".into();
    input.command.as_mut().unwrap().card = card;
    resolve(input)
}

#[test]
fn choose_a_card_only_before_play() {
    let state = lobby();
    for invalid in [0, 41] {
        assert_eq!(
            choose(&state, invalid).unwrap_err().message(),
            "INVALID_CARD"
        );
    }
    assert_eq!(choose(&state, 2).unwrap_err().message(), "CARD_TAKEN");
    assert_eq!(play(&state, "CARD").unwrap_err().message(), "PLAYER_ONLY");
    let chosen = choose(&state, 40).unwrap();
    assert_eq!(chosen.seats[0].card, 40);
    assert!(chosen.seats[0].ready);
    assert_eq!(
        choose(&play(&chosen, "START").unwrap(), 1)
            .unwrap_err()
            .message(),
        "INVALID_PHASE"
    );
}

#[test]
fn incomplete_music_and_unready_players_prevent_start() {
    let mut input = request(lobby(), "START");
    input.tracks[0].number = 2;
    assert_eq!(
        resolve(input.clone()).unwrap_err().message(),
        "MUSIC_MISSING"
    );
    input.tracks.pop();
    assert_eq!(resolve(input).unwrap_err().message(), "MUSIC_MISSING");
    let mut state = lobby();
    state.seats[0].ready = false;
    assert_eq!(play(&state, "START").unwrap_err().message(), "NOT_READY");
    state.seats.remove(0);
    assert_eq!(play(&state, "START").unwrap_err().message(), "NOT_READY");
}

#[test]
fn retry_stale_revision_and_unauthorized_play() {
    let current = play(&lobby(), "START").unwrap();
    let mut draw = request(current.clone(), "DRAW");
    let drawn = resolve(draw.clone()).unwrap();
    assert_eq!(drawn.played.last(), current.remaining.last());
    draw.state = Some(drawn.clone());
    assert_eq!(resolve(draw.clone()).unwrap(), drawn);
    draw.command.as_mut().unwrap().action = "PAUSE".into();
    assert!(resolve(draw.clone()).is_err());
    draw.player_id = "2".into();
    assert_eq!(resolve(draw).unwrap_err().message(), "STALE_GAME");
    let mut guest = request(drawn, "DRAW");
    guest.host = false;
    assert_eq!(resolve(guest).unwrap_err().message(), "HOST_ONLY");
}

#[test]
fn every_matching_player_wins_at_each_transition_without_an_extra_draw() {
    let mut state = play(&lobby(), "START").unwrap();
    state.played.append(&mut state.remaining);
    state.remaining.push(state.played.pop().unwrap());
    for (round, action) in [(1, "DRAW"), (2, "ADVANCE"), (3, "ADVANCE")] {
        state = play(&state, action).unwrap();
        assert_eq!(state.round, round);
        assert_eq!(state.results.last().unwrap().winners, state.seats);
        assert_eq!(state.played.len(), 90);
        assert!(play(&state, "DRAW").is_err());
    }
    assert_eq!(state.phase, "FINISHED");
    assert_eq!(state.history[0].players, state.seats);
    assert_eq!(state.history[0].tracks, state.played);
    assert_eq!(state.history[0].results.len(), 3);
    assert!(!state.history[0].aborted);
    let mut numbers = state.history[0].drawn.clone();
    numbers.sort();
    assert_eq!(numbers, (1..=90).collect::<Vec<_>>());
    let reset = play(&state, "RESET").unwrap();
    assert_eq!(reset.round, 0);
    assert!(reset.results.is_empty() && reset.played.is_empty());
    assert_eq!(reset.history, state.history);
    assert!(reset.seats.iter().all(|s| !s.ready && s.card != 0));
    assert!(choose(&reset, 2).is_err());
    assert!(choose(&reset, 1).unwrap().seats[0].ready);
}

#[test]
fn pause_replay_and_early_finish() {
    let started = play(&lobby(), "START").unwrap();
    let paused = play(&started, "PAUSE").unwrap();
    assert!(play(&paused, "DRAW").is_err());
    let resumed = play(&paused, "RESUME").unwrap();
    assert_eq!(resumed.remaining, started.remaining);
    let end = play(&resumed, "FINISH").unwrap();
    assert!(end.history[0].aborted);
    assert!(play(&end, "FINISH").is_err());
}

#[test]
fn unavailable_or_invalid_seats_cannot_start_a_match() {
    let mut invalid = lobby();
    invalid.seats[0].card = 2;
    assert!(play(&invalid, "START").is_err());
    invalid.seats[0].card = 0;
    assert!(play(&invalid, "START").is_err());
    invalid.seats[0].card = 41;
    assert!(play(&invalid, "START").is_err());
    invalid.seats[0].card = 1;
    invalid.seats[0].player_id = "2".into();
    assert!(play(&invalid, "START").is_err());
    let mut unknown = request(lobby(), "CARD");
    unknown.host = false;
    unknown.command.as_mut().unwrap().card = 4;
    assert_eq!(resolve(unknown).unwrap_err().message(), "PLAYER_ONLY");
}

#[test]
fn missing_actor_or_command_is_invalid() {
    assert!(resolve(ResolveRequest::default()).is_err());
    let mut invalid = request(lobby(), "START");
    invalid.player_id.clear();
    assert!(resolve(invalid).is_err());
    let mut invalid = request(lobby(), "START");
    invalid.command.as_mut().unwrap().request_id.clear();
    assert!(resolve(invalid).is_err());
    let mut invalid = request(lobby(), "START");
    invalid.command = None;
    assert!(resolve(invalid).is_err());
}

#[test]
fn round_stays_open_until_a_full_line_and_rematch_continues_history() {
    let mut state = play(&lobby(), "START").unwrap();
    assert_eq!(state.round, 1);
    assert_eq!(state.revision, 1);
    assert!(!state.remaining.is_empty());
    assert!(state.started_ms > 0);
    for _ in 0..5 {
        state = play(&state, "DRAW").unwrap();
        assert_eq!(state.phase, "PLAYING");
        assert!(state.results.is_empty());
    }
    state.started_ms -= 2500;
    let since = std::time::UNIX_EPOCH + std::time::Duration::from_millis(state.started_ms);
    state = play(&state, "FINISH").unwrap();
    assert_eq!(state.started_ms, 0);
    let duration = u64::from(state.history[0].duration_seconds);
    assert!((2..=since.elapsed().unwrap().as_secs()).contains(&duration));
    assert_eq!(state.history[0].match_number, 1);
    state = play(&state, "RESET").unwrap();
    state = choose(&state, 3).unwrap();
    let mut card = request(state, "CARD");
    card.host = false;
    card.player_id = "2".into();
    card.command.as_mut().unwrap().card = 2;
    let second = play(&resolve(card).unwrap(), "START").unwrap();
    let final_state = play(&second, "FINISH").unwrap();
    assert_eq!(final_state.history[1].match_number, 2);
    assert_eq!(final_state.history[0].players[0].card, 1);
    assert_eq!(final_state.history[1].players[0].card, 3);
}

#[test]
fn restored_state_must_have_a_valid_round_and_cards() {
    let mut invalid = play(&lobby(), "START").unwrap();
    invalid.round = 0;
    assert!(play(&invalid, "DRAW").is_err());
    invalid.phase = "ROUND_OVER".into();
    assert!(play(&invalid, "ADVANCE").is_err());
    invalid.round = 1;
    invalid.seats[1].card = 0;
    assert!(play(&invalid, "ADVANCE").is_err());
}

#[test]
fn shuffle_rejects_the_partial_range_to_keep_indices_equiprobable() {
    // For 90 tracks, u32 contains 47,721,858 complete groups and 76 extra values.
    let boundary = 4_294_967_220_u32;
    assert_eq!(super::bingo::uniform_index(boundary - 1, 90), Some(89));
    assert_eq!(super::bingo::uniform_index(boundary, 90), None);
    assert_eq!(super::bingo::uniform_index(u32::MAX, 90), None);
    assert_eq!(super::bingo::uniform_index(91, 90), Some(1));
}

#[test]
fn role_and_phase_checks_apply_to_every_playback_command() {
    let waiting = lobby();
    for action in [
        "DRAW", "PAUSE", "RESUME", "ADVANCE", "FINISH", "RESET", "UNKNOWN",
    ] {
        assert_eq!(
            play(&waiting, action).unwrap_err().message(),
            "INVALID_PHASE"
        );
    }
    let playing = play(&waiting, "START").unwrap();
    assert!(play(&playing, "RESUME").is_err());
    let paused = play(&playing, "PAUSE").unwrap();
    assert!(play(&paused, "PAUSE").is_err());
    assert!(play(&paused, "ADVANCE").is_err());
    assert!(play(&paused, "FINISH").unwrap().history[0].aborted);
}
mod manual;
