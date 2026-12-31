use super::*;

fn manual() -> MatchState {
    let mut start = request(lobby(), "START");
    start.command.as_mut().unwrap().manual = Some(true);
    resolve(start).unwrap()
}

fn pick(state: &MatchState, number: u32) -> ResolveRequest {
    let mut input = request(state.clone(), "DRAW");
    input.command.as_mut().unwrap().track_number = Some(number);
    input
}

#[test]
fn a_draw_must_match_the_mode_and_be_unique() {
    let state = manual();
    for invalid in [0, 91] {
        assert_eq!(
            resolve(pick(&state, invalid)).unwrap_err().message(),
            "INVALID_DRAW"
        );
    }
    assert_eq!(play(&state, "DRAW").unwrap_err().message(), "INVALID_DRAW");
    let random = play(&lobby(), "START").unwrap();
    assert_eq!(
        resolve(pick(&random, 1)).unwrap_err().message(),
        "INVALID_DRAW"
    );
    let mut guest = pick(&state, 1);
    guest.host = false;
    assert_eq!(resolve(guest).unwrap_err().message(), "HOST_ONLY");
    let paused = play(&state, "PAUSE").unwrap();
    assert!(resolve(pick(&paused, 1)).is_err());

    let mut retry = pick(&state, 90);
    let first = resolve(retry.clone()).unwrap();
    retry.state = Some(first.clone());
    assert_eq!(resolve(retry).unwrap(), first);
    assert_eq!(
        resolve(pick(&first, 90)).unwrap_err().message(),
        "ALREADY_DRAWN"
    );
    let second = resolve(pick(&first, 1)).unwrap();
    assert_eq!(
        second.played.iter().map(|t| t.number).collect::<Vec<_>>(),
        [90, 1]
    );
    assert_eq!(second.remaining.len(), 88);
    let reset = play(&play(&second, "FINISH").unwrap(), "RESET").unwrap();
    assert_eq!(reset.manual, None);
    assert_eq!(reset.history[0].drawn, [90, 1]);
}

#[test]
fn manual_numbers_score_all_three_rounds_in_order() {
    let mut state = manual();
    let card = game_api::card(1);
    for indices in [
        vec![0, 1, 2, 3, 4, 5],
        vec![6, 12, 18, 24, 30],
        vec![7, 14, 21, 28, 35],
    ] {
        if state.phase == "ROUND_OVER" {
            state = play(&state, "ADVANCE").unwrap();
        }
        for i in indices {
            state = resolve(pick(&state, card[i])).unwrap();
        }
        assert!(
            state
                .results
                .last()
                .unwrap()
                .winners
                .iter()
                .any(|w| w.card == 1)
        );
    }
    assert_eq!(state.phase, "FINISHED");
    assert_eq!(state.history[0].results.len(), 3);
}
