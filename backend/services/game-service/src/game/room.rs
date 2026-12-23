use game_api::v1::{Player, Room};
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
}

impl RoomState {
    pub fn new(code: String, host: Member) -> Self {
        Self {
            code,
            host_id: host.player.id.clone(),
            members: vec![host],
        }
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
