use game_api::v1::{Action, Player, Room};
use std::collections::{HashMap, HashSet};
use tonic::Status;

pub(super) struct Member {
    pub player: Player,
    pub browser: String,
    pub token: String,
}

impl Member {
    pub fn new(name: String, browser: String, token: String) -> Result<Self, Status> {
        let mut bytes = [0; 16];
        getrandom::fill(&mut bytes).map_err(|_| Status::internal("Player ID unavailable"))?;
        let id = format!("{:032x}", u128::from_be_bytes(bytes));
        Ok(Self {
            player: Player { id, name },
            browser,
            token,
        })
    }
}

pub(super) struct RoomState {
    code: String,
    host_id: String,
    members: Vec<Member>,
    blocked: HashSet<String>,
    revoked: HashMap<String, Action>,
}

impl RoomState {
    pub fn new(code: String, host: Member) -> Self {
        Self {
            code,
            host_id: host.player.id.clone(),
            members: vec![host],
            blocked: HashSet::new(),
            revoked: HashMap::new(),
        }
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
            self.blocked.insert(removed.browser);
        }
        self.revoked.insert(removed.token, action);
        self.view(token)
    }

    pub fn join(&mut self, member: Member) -> Result<(), Status> {
        let normalized = member.player.name.to_lowercase();
        if self.members.iter().any(|m| m.browser == member.browser) {
            return Err(Status::already_exists("ALREADY_JOINED"));
        }
        if self
            .members
            .iter()
            .any(|m| m.player.name.to_lowercase() == normalized)
        {
            return Err(Status::already_exists("Name taken"));
        }
        self.members.push(member);
        Ok(())
    }

    fn authenticate(&self, token: &str) -> Result<&Member, Status> {
        match self.revoked.get(token) {
            Some(Action::Block) => return Err(Status::permission_denied("BLOCKED")),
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
            players: self.members.iter().map(|m| m.player.name.clone()).collect(),
            members: self.members.iter().map(|m| m.player.clone()).collect(),
            host_id: self.host_id.clone(),
            self_id: viewer.player.id.clone(),
        })
    }
}
