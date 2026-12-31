use super::bingo::Bingo;
use game_api::v1::{Access, Action, Player, Room};
use game_api::v1::{MatchState, PlayRequest, ResolveRequest};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use tonic::Status;

use super::recovery::Recovery;
use game_api::v1::{LeaveDraft, RequestReturnRequest, ReturnStatus};
#[derive(Clone, Serialize, Deserialize)]
enum Revoked {
    Blocked,
    Removed,
    Left(String),
}

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Member {
    pub player: Player,
    pub browser: String,
    pub token: String,
}

impl Member {
    pub fn new(name: String, browser: String, token: String) -> Result<Self, Status> {
        let id = super::random_id()?;
        Ok(Self {
            player: Player { id, name },
            browser,
            token,
        })
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct RoomState {
    code: String,
    pub access: Access,
    access_commands: HashMap<String, Access>,
    host_id: String,
    members: Vec<Member>,
    blocked: HashSet<String>,
    revoked: HashMap<String, Revoked>,
    pub recovery: Recovery,
    bingo: Bingo,
}

impl RoomState {
    pub fn new(code: String, host: Member) -> Self {
        Self {
            code,
            access: Access::Open,
            access_commands: HashMap::new(),
            host_id: host.player.id.clone(),
            members: vec![host],
            blocked: HashSet::new(),
            revoked: HashMap::new(),
            recovery: Recovery::default(),
            bingo: Bingo::default(),
        }
    }

    pub fn host(&self, token: &str) -> Result<(), Status> {
        if self.authenticate(token)?.player.id != self.host_id {
            return Err(Status::permission_denied("Host only"));
        }
        Ok(())
    }

    fn require_idle(&self) -> Result<(), Status> {
        if self.bingo.active() {
            return Err(Status::failed_precondition("GAME_ACTIVE"));
        }
        Ok(())
    }

    pub fn can_end(&self, token: &str) -> Result<(), Status> {
        self.host(token)?;
        self.require_idle()
    }

    pub fn resolve_request(
        &self,
        token: &str,
        input: &PlayRequest,
    ) -> Result<ResolveRequest, Status> {
        let actor = self.authenticate(token)?;
        Ok(ResolveRequest {
            state: Some(self.bingo.0.clone()),
            command: Some(input.clone()),
            player_id: actor.player.id.clone(),
            host: actor.player.id == self.host_id,
            tracks: vec![],
        })
    }

    // No DB lock is held during the engine RPC. Recheck the roster and caller under the write lock.
    pub fn apply_result(
        &mut self,
        token: &str,
        before: &ResolveRequest,
        after: MatchState,
    ) -> Result<Room, Status> {
        let actor = self.authenticate(token)?;
        let same_identity =
            actor.player.id == before.player_id && (actor.player.id == self.host_id) == before.host;
        if !same_identity || Some(&self.bingo.0) != before.state.as_ref() {
            return Err(Status::aborted("STALE_GAME"));
        }
        if after.revision != self.bingo.0.revision {
            match after.last_command.as_ref().map(|c| c.action.as_str()) {
                Some("START") => self.change_admission(Access::Closed),
                Some("RESET") => self.change_admission(Access::Open),
                _ => (),
            }
            self.bingo.0 = after;
            self.bingo.sync_lobby(&self.members[1..]);
        }
        self.view(token)
    }

    pub fn authorize_clip(&self, token: &str, number: u32) -> Result<(), Status> {
        self.host(token)?;
        let state = &self.bingo.0;
        if state.phase == "PLAYING" && state.manual == Some(true) && (1..=90).contains(&number) {
            return Ok(());
        }
        let current = state.played.last();
        let next = state.remaining.last().filter(|_| state.phase == "PLAYING");
        if [current, next]
            .into_iter()
            .flatten()
            .any(|t| t.number == number)
        {
            return Ok(());
        }
        Err(Status::permission_denied("Clip unavailable"))
    }

    fn change_admission(&mut self, access: Access) {
        self.access = access;
        self.recovery.reset_requests();
    }

    // The host is always the first remaining member in join order.
    pub fn host_home(&mut self, token: &str, id: &str) -> Result<Option<LeaveDraft>, Status> {
        self.can_end(token)?;
        let Some(next) = self.members.get(1) else {
            return Ok(None);
        };
        self.recovery
            .prepare(&self.members[0].browser, id, Some(next.player.clone()))
            .map(Some)
    }

    pub fn set_access(&mut self, token: &str, access: Access, id: &str) -> Result<Room, Status> {
        self.host(token)?;
        self.require_idle()?;
        super::validate_id(id)?;
        if access == Access::Unspecified {
            return Err(Status::invalid_argument("Invalid access"));
        }
        if let Some(previous) = self.access_commands.get(id) {
            if *previous != access {
                return Err(Status::invalid_argument("Request ID reused"));
            }
        } else {
            self.access_commands.insert(id.into(), access);
            if self.access != access {
                self.change_admission(access);
            }
        }
        self.view(token)
    }

    pub fn allow(&self, browser: &str) -> Result<(), Status> {
        if self.blocked.contains(browser) {
            return Err(Status::permission_denied("BLOCKED"));
        }
        Ok(())
    }

    pub fn moderate(&mut self, token: &str, target: &str, action: Action) -> Result<Room, Status> {
        if self.authenticate(token)?.player.id != self.host_id || target == self.host_id {
            return Err(Status::permission_denied("Host only"));
        }
        self.require_idle()?;
        if action == Action::Unspecified {
            return Err(Status::invalid_argument("Invalid action"));
        }
        let index = self
            .members
            .iter()
            .position(|m| m.player.id == target)
            .ok_or_else(|| Status::not_found("Player not found"))?;
        let removed = self.members.remove(index);
        self.bingo.sync_lobby(&self.members[1..]);
        if action == Action::Block {
            self.blocked.insert(removed.browser.clone());
        }
        self.recovery.discard(&removed.browser);
        self.revoked.insert(
            removed.token,
            if action == Action::Block {
                Revoked::Blocked
            } else {
                Revoked::Removed
            },
        );
        self.view(token)
    }

    pub fn prepare(&mut self, token: &str, id: &str) -> Result<LeaveDraft, Status> {
        let member = self.authenticate(token)?;
        if member.player.id == self.host_id {
            return Err(Status::permission_denied("Player only"));
        }
        let browser = member.browser.clone();
        self.recovery.prepare(&browser, id, None)
    }
    pub fn leave(&mut self, token: &str, id: &str) -> Result<(), Status> {
        if matches!(self.revoked.get(token),Some(Revoked::Left(previous)) if previous==id) {
            return Ok(());
        }
        self.authenticate(token)?;
        let index = self
            .members
            .iter()
            .position(|m| m.token == token)
            .ok_or_else(|| Status::unauthenticated("Invalid session"))?;
        let next = if index == 0 {
            self.require_idle()?;
            Some(
                self.members
                    .get(1)
                    .ok_or_else(|| Status::failed_precondition("STALE_LEAVE"))?
                    .player
                    .clone(),
            )
        } else {
            None
        };
        self.recovery
            .confirm(&self.members[index], id, next.as_ref())?;
        if let Some(player) = next {
            self.host_id = player.id;
        }
        let member = self.members.remove(index);
        self.revoked.insert(member.token, Revoked::Left(id.into()));
        self.bingo.sync_lobby(&self.members[1..]);
        Ok(())
    }

    fn name_taken(&self, name: &str) -> bool {
        let normalized = name.to_lowercase();
        self.members
            .iter()
            .any(|m| m.player.name.to_lowercase() == normalized)
    }
    pub fn request_return(
        &mut self,
        input: &RequestReturnRequest,
        browser: &str,
        secret: &str,
    ) -> Result<ReturnStatus, Status> {
        self.allow(browser)?;
        if self.members.iter().any(|m| m.browser == browser) {
            return Err(Status::already_exists("ALREADY_JOINED"));
        }
        let name = super::player_name(&input.name)?;
        let taken = self.name_taken(&name);
        self.recovery
            .request(input, browser, secret, self.access, taken, |id| {
                self.bingo.admitted(id)
            })
    }
    pub fn return_status(
        &self,
        id: &str,
        browser: &str,
        secret: &str,
    ) -> Result<ReturnStatus, Status> {
        self.allow(browser)?;
        let application = self.recovery.lookup(id, browser, secret)?;
        Ok(application.status(self.name_taken(&application.public.name)))
    }
    pub fn join(&mut self, mut member: Member, id: &str, secret: &str) -> Result<(), Status> {
        if !id.is_empty() {
            member.player.id = self.recovery.authorize(id, &member, secret)?;
            if !self.bingo.admitted(&member.player.id) {
                return Err(Status::permission_denied("RETURN_DENIED"));
            }
        } else if self.access == Access::Closed {
            return Err(Status::permission_denied("JOIN_CLOSED"));
        }
        if self.members.iter().any(|m| m.browser == member.browser) {
            return Err(Status::already_exists("ALREADY_JOINED"));
        }
        if self.members.len() >= 41 {
            return Err(Status::resource_exhausted("ROOM_FULL"));
        }
        if self.name_taken(&member.player.name) {
            return Err(Status::already_exists("NAME_TAKEN"));
        }
        self.recovery.discard(&member.browser);
        self.members.push(member);
        self.bingo.sync_lobby(&self.members[1..]);
        Ok(())
    }

    fn authenticate(&self, token: &str) -> Result<&Member, Status> {
        match self.revoked.get(token) {
            Some(Revoked::Left(_)) => return Err(Status::unauthenticated("LEFT")),
            Some(Revoked::Blocked) => return Err(Status::permission_denied("BLOCKED")),
            Some(_) => return Err(Status::unauthenticated("REMOVED")),
            None => {}
        }
        self.members
            .iter()
            .find(|m| m.token == token)
            .ok_or_else(|| Status::unauthenticated("Invalid session"))
    }

    pub fn view(&self, token: &str) -> Result<Room, Status> {
        let viewer = self.authenticate(token)?;
        Ok(Room {
            code: self.code.clone(),
            access: self.access as i32,
            players: self.members.iter().map(|m| m.player.name.clone()).collect(),
            members: self.members.iter().map(|m| m.player.clone()).collect(),
            host_id: self.host_id.clone(),
            self_id: viewer.player.id.clone(),
            game: Some(
                self.bingo
                    .view(&viewer.player.id, viewer.player.id == self.host_id),
            ),
            pending_returns: if viewer.player.id == self.host_id {
                self.recovery.pending()
            } else {
                vec![]
            },
        })
    }
}
