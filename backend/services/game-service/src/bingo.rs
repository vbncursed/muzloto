use crate::lines;
use game_api::v1::{MatchRecord, MatchState, PlayRequest, RoundResult, Seat, Track};
use std::collections::HashSet;
use std::time::{SystemTime, UNIX_EPOCH};
use tonic::Status;

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

fn invalid_phase() -> Status {
    Status::failed_precondition("INVALID_PHASE")
}

// Only accept whole groups of equal size before taking the remainder.
pub(super) fn uniform_index(sample: u32, size: u32) -> Option<usize> {
    let limit = u32::MAX - u32::MAX % size;
    (sample < limit).then_some((sample % size) as usize)
}

fn shuffled_tracks(mut tracks: Vec<Track>) -> Result<Vec<Track>, Status> {
    tracks.sort_unstable_by_key(|t| t.number);
    if tracks.iter().map(|t| t.number).ne(1..=90) {
        return Err(Status::failed_precondition("MUSIC_MISSING"));
    }
    for size in (2..=90_u32).rev() {
        let index = loop {
            let random =
                getrandom::u32().map_err(|_| Status::internal("Random source unavailable"))?;
            if let Some(index) = uniform_index(random, size) {
                break index;
            }
        };
        tracks.swap((size - 1) as usize, index);
    }
    Ok(tracks)
}

pub fn choose(state: &mut MatchState, id: &str, card: u32) -> Result<(), Status> {
    if state.phase != "LOBBY" {
        return Err(invalid_phase());
    }
    if !(1..=40).contains(&card) {
        return Err(Status::invalid_argument("INVALID_CARD"));
    }
    if state
        .seats
        .iter()
        .any(|s| s.card == card && s.player_id != id)
    {
        return Err(Status::already_exists("CARD_TAKEN"));
    }
    let seat = state
        .seats
        .iter_mut()
        .find(|s| s.player_id == id)
        .ok_or_else(|| Status::permission_denied("PLAYER_ONLY"))?;
    seat.card = card;
    seat.ready = true;
    Ok(())
}

pub fn control(
    state: &mut MatchState,
    command: &PlayRequest,
    tracks: Vec<Track>,
) -> Result<(), Status> {
    match (state.phase.as_str(), command.action.as_str()) {
        ("LOBBY", "START") => start(state, tracks, command.manual)?,
        ("FINISHED", "RESET") => reset(state),
        ("PLAYING" | "PAUSED" | "ROUND_OVER", "FINISH") => finish(state, true),
        ("ROUND_OVER", "ADVANCE") => advance(state)?,
        _ => playback(state, command)?,
    }
    Ok(())
}

fn playback(state: &mut MatchState, command: &PlayRequest) -> Result<(), Status> {
    match (state.phase.as_str(), command.action.as_str()) {
        ("PLAYING", "DRAW") => draw(state, command.track_number)?,
        ("PLAYING", "PAUSE") => state.phase = "PAUSED".into(),
        ("PAUSED", "RESUME") => state.phase = "PLAYING".into(),
        _ => return Err(invalid_phase()),
    }
    Ok(())
}

fn advance(state: &mut MatchState) -> Result<(), Status> {
    if !(1..=2).contains(&state.round) {
        return Err(invalid_phase());
    }
    state.round += 1;
    state.phase = "PLAYING".into();
    evaluate(state)
}

fn ready(seats: &[Seat]) -> bool {
    let mut cards = HashSet::new();
    let mut players = HashSet::new();
    (2..=40).contains(&seats.len())
        && seats.iter().all(|s| {
            s.ready
                && (1..=40).contains(&s.card)
                && cards.insert(s.card)
                && players.insert(&s.player_id)
        })
}

fn start(state: &mut MatchState, tracks: Vec<Track>, manual: Option<bool>) -> Result<(), Status> {
    if !ready(&state.seats) {
        return Err(Status::failed_precondition("NOT_READY"));
    }
    state.remaining = shuffled_tracks(tracks)?;
    state.manual = manual;
    state.round = 1;
    state.started_ms = now_ms();
    state.phase = "PLAYING".into();
    Ok(())
}

fn draw(state: &mut MatchState, number: Option<u32>) -> Result<(), Status> {
    let track = match (state.manual.unwrap_or_default(), number) {
        (false, None) => state.remaining.pop().ok_or_else(invalid_phase)?,
        (true, Some(n @ 1..=90)) => {
            let index = state
                .remaining
                .iter()
                .position(|t| t.number == n)
                .ok_or_else(|| Status::already_exists("ALREADY_DRAWN"))?;
            state.remaining.swap_remove(index)
        }
        _ => return Err(Status::invalid_argument("INVALID_DRAW")),
    };
    state.played.push(track);
    evaluate(state)
}

fn drawn(state: &MatchState) -> Vec<u32> {
    state.played.iter().map(|t| t.number).collect()
}

fn evaluate(state: &mut MatchState) -> Result<(), Status> {
    if !ready(&state.seats) || !(1..=3).contains(&state.round) {
        return Err(invalid_phase());
    }
    let winners = lines::winners(&state.seats, &drawn(state), state.round);
    if winners.is_empty() {
        return Ok(());
    }
    state.results.push(RoundResult {
        round: state.round,
        winners,
    });
    if state.round == 3 {
        finish(state, false);
    } else {
        state.phase = "ROUND_OVER".into();
    }
    Ok(())
}

fn finish(state: &mut MatchState, aborted: bool) {
    let elapsed = now_ms().saturating_sub(state.started_ms) / 1000;
    state.history.push(MatchRecord {
        match_number: state.history.len() as u32 + 1,
        duration_seconds: u32::try_from(elapsed).unwrap_or(u32::MAX),
        players: state.seats.clone(),
        results: state.results.clone(),
        drawn: drawn(state),
        tracks: state.played.clone(),
        aborted,
    });
    state.started_ms = 0;
    state.remaining.clear();
    state.phase = "FINISHED".into();
}

fn reset(state: &mut MatchState) {
    for seat in &mut state.seats {
        seat.ready = false;
    }
    state.manual = None;
    state.phase = "LOBBY".into();
    state.round = 0;
    state.played.clear();
    state.results.clear();
}
