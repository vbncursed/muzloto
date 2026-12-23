use game_api::v1::{Access, Action, Player, Room};
use std::collections::{HashMap, HashSet};
use tonic::Status;

use super::recovery::Recovery;
use game_api::v1::{LeaveDraft, RequestReturnRequest, ReturnStatus};
enum Revoked {
    Blocked,
    Removed,
    Left(String),
}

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

pub(super) struct RoomState {
    code: String,
    pub access: Access,
    access_commands: HashMap<String, Access>,
    host_id: String,
    members: Vec<Member>,
    blocked: HashSet<String>,
    revoked: HashMap<String, Revoked>,
    pub recovery: Recovery,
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
        }
    }

    pub fn host(&self, token: &str) -> Result<(), Status> {
        if self.authenticate(token)?.player.id != self.host_id {
            return Err(Status::permission_denied("Host only"));
        }
        Ok(())
    }

    // The host is always the first remaining member in join order.
    pub fn host_home(&mut self, token: &str, id: &str) -> Result<Option<LeaveDraft>, Status> {
        self.host(token)?;
        let Some(next) = self.members.get(1) else {
            return Ok(None);
        };
        self.recovery
            .prepare(&self.members[0].browser, id, Some(next.player.clone()))
            .map(Some)
    }

    pub fn set_access(&mut self, token: &str, access: Access, id: &str) -> Result<Room, Status> {
        self.host(token)?;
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
                self.recovery.reset_requests();
            }
            self.access = access;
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
        if action == Action::Unspecified {
            return Err(Status::invalid_argument("Invalid action"));
        }
        let index = self
            .members
            .iter()
            .position(|m| m.player.id == target)
            .ok_or_else(|| Status::not_found("Player not found"))?;
        let removed = self.members.remove(index);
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
            .request(input, browser, secret, self.access, taken)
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
    pub fn join(&mut self, member: Member, id: &str, secret: &str) -> Result<(), Status> {
        if !id.is_empty() {
            self.recovery.authorize(id, &member, secret)?;
        } else if self.access == Access::Closed {
            return Err(Status::permission_denied("JOIN_CLOSED"));
        }
        if self.members.iter().any(|m| m.browser == member.browser) {
            return Err(Status::already_exists("ALREADY_JOINED"));
        }
        if self.name_taken(&member.player.name) {
            return Err(Status::already_exists("NAME_TAKEN"));
        }
        self.recovery.discard(&member.browser);
        self.members.push(member);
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
            pending_returns: if viewer.player.id == self.host_id {
                self.recovery.pending()
            } else {
                vec![]
            },
        })
    }
}
