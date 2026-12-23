mod bingo;
mod lines;
#[cfg(test)]
mod tests;

use game_api::v1::{MatchState, PlayRequest, ResolveRequest};
use tonic::Status;

fn replay(state: &MatchState, actor: &str, command: &PlayRequest) -> Result<bool, Status> {
    if let Some(last) = &state.last_command
        && state.last_actor == actor
        && last.request_id == command.request_id
    {
        if last != command {
            return Err(Status::invalid_argument("Request ID reused"));
        }
        return Ok(true);
    }
    if state.revision != command.revision {
        return Err(Status::aborted("STALE_GAME"));
    }
    Ok(false)
}

/// Resolve a single command. The room service authenticates the actor and
/// commits the returned state in the same transaction as admission changes.
pub fn resolve(input: ResolveRequest) -> Result<MatchState, Status> {
    let mut state = input
        .state
        .ok_or_else(|| Status::invalid_argument("Missing state"))?;
    let command = input
        .command
        .ok_or_else(|| Status::invalid_argument("Missing command"))?;
    if input.player_id.is_empty() || !(1..=64).contains(&command.request_id.len()) {
        return Err(Status::invalid_argument("Invalid actor or request ID"));
    }
    if replay(&state, &input.player_id, &command)? {
        return Ok(state);
    }
    if state.phase.is_empty() {
        state.phase = "LOBBY".into();
    }
    match command.action.as_str() {
        "CARD" if input.host => return Err(Status::permission_denied("PLAYER_ONLY")),
        "CARD" => bingo::choose(&mut state, &input.player_id, command.card)?,
        _ if !input.host => return Err(Status::permission_denied("HOST_ONLY")),
        action => bingo::control(&mut state, action, input.tracks)?,
    }
    state.revision = state
        .revision
        .checked_add(1)
        .ok_or_else(|| Status::resource_exhausted("Revision exhausted"))?;
    state.last_actor = input.player_id;
    state.last_command = Some(command);
    Ok(state)
}
