use super::room::Member;
use game_api::v1::{GameView, MatchState, Seat};
use serde::{Deserialize, Serialize};

// Persist the engine's complete state, but project only the viewer's card and allowed clips.
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Bingo(pub MatchState);

impl Default for Bingo {
    fn default() -> Self {
        Self(MatchState {
            phase: "LOBBY".into(),
            ..Default::default()
        })
    }
}
impl Bingo {
    pub fn active(&self) -> bool {
        matches!(self.0.phase.as_str(), "PLAYING" | "PAUSED" | "ROUND_OVER")
    }

    pub fn admitted(&self, player_id: &str) -> bool {
        !self.active() || self.0.seats.iter().any(|s| s.player_id == player_id)
    }

    pub fn sync_lobby(&mut self, players: &[Member]) {
        if self.active() {
            return;
        }
        self.0.seats = players
            .iter()
            .map(|member| {
                let player = &member.player;
                self.0
                    .seats
                    .iter()
                    .find(|s| s.player_id == player.id)
                    .cloned()
                    .unwrap_or_else(|| Seat {
                        player_id: player.id.clone(),
                        name: player.name.clone(),
                        ..Default::default()
                    })
            })
            .collect()
    }

    pub fn view(&self, player_id: &str, host: bool) -> GameView {
        let state = &self.0;
        let numbers = state
            .seats
            .iter()
            .find(|s| s.player_id == player_id)
            .map(|s| game_api::card(s.card))
            .unwrap_or_default();
        GameView {
            phase: state.phase.clone(),
            manual: state.manual.unwrap_or_default(),
            revision: state.revision,
            round: state.round,
            seats: state.seats.clone(),
            numbers,
            drawn: state.played.iter().map(|t| t.number).collect(),
            results: state.results.clone(),
            history: state.history.clone(),
            music_ready: super::peers::ready(),
            current_track: state.played.last().cloned(),
            next_track: if host && state.phase == "PLAYING" && state.manual != Some(true) {
                state.remaining.last().cloned()
            } else {
                None
            },
            match_number: state.history.len() as u32 + u32::from(state.phase != "FINISHED"),
        }
    }
}
