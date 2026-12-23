use super::{
    header, player_name,
    room::{Member, RoomState},
    session, validate_hex, validate_id,
};
use game_api::v1::{JoinRoomRequest, Room};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet, hash_map::Entry};
use tonic::{Request, Status};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Store {
    ended: HashMap<String, ([u8; 32], String)>,
    retired: HashSet<[u8; 32]>,
    rooms: HashMap<String, RoomState>,
    attempts: HashMap<String, Attempt>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Attempt {
    browser: String,
    request_id: String,
    name: String,
    target: Option<String>,
    return_id: String,
    code: String,
}

// Json<T> requires Debug, but diagnostics must never expose tokens or recovery data.
impl std::fmt::Debug for Store {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Store").finish_non_exhaustive()
    }
}

impl Store {
    pub fn is_ended(&self, code: &str) -> bool {
        self.ended.contains_key(code)
    }

    pub fn end(&mut self, code: &str, token: &str, id: &str) -> Result<(), Status> {
        let key: [u8; 32] = Sha256::digest(token).into();
        if let Some((old, command)) = self.ended.get(code)
            && *old == key
            && id == command
        {
            return Ok(());
        }
        self.room(code)?.can_end(token)?;
        self.rooms.remove(code);
        self.ended.insert(code.into(), (key, id.into()));
        self.attempts.retain(|secret, a| {
            if a.code != code {
                return true;
            }
            if a.target.is_none() {
                self.retired.insert(Sha256::digest(secret).into());
            }
            false
        });
        Ok(())
    }

    pub fn enter<T>(
        &mut self,
        request: &Request<T>,
        name: &str,
        request_id: &str,
        join: Option<&JoinRoomRequest>,
    ) -> Result<Room, Status> {
        let token = session(request)?;
        let mut attempt = Attempt::validate(request, name, request_id, join)?;
        self.authorize(token, &attempt)?;
        if let Some(previous) = self.attempts.get(token) {
            previous.verify(&attempt)?;
            return self
                .rooms
                .get(&previous.code)
                .ok_or_else(|| Status::not_found("Room not found"))?
                .view(token);
        }
        let result = self.admit(token, &attempt, join)?;
        attempt.code = result.code.clone();
        self.attempts.insert(token.into(), attempt);
        Ok(result)
    }

    fn authorize(&mut self, token: &str, attempt: &Attempt) -> Result<(), Status> {
        let key: [u8; 32] = Sha256::digest(token).into();
        if self.retired.contains(&key) {
            return Err(Status::not_found("ROOM_ENDED"));
        }
        if let Some(code) = &attempt.target {
            self.room(code)?.allow(&attempt.browser)?;
        }
        Ok(())
    }

    fn admit(
        &mut self,
        token: &str,
        attempt: &Attempt,
        join: Option<&JoinRoomRequest>,
    ) -> Result<Room, Status> {
        let member = Member::new(attempt.name.clone(), attempt.browser.clone(), token.into())?;
        match join {
            Some(input) => {
                let room = self.room(&input.code)?;
                room.join(member, &input.return_id, &input.return_secret)?;
                room.view(token)
            }
            None => self.create(member, token),
        }
    }

    pub fn room(&mut self, code: &str) -> Result<&mut RoomState, Status> {
        if code.len() != 6 || !code.bytes().all(|digit| digit.is_ascii_digit()) {
            return Err(Status::invalid_argument("Invalid room code"));
        }
        if self.ended.contains_key(code) {
            return Err(Status::not_found("ROOM_ENDED"));
        }
        self.rooms
            .get_mut(code)
            .ok_or_else(|| Status::not_found("Room not found"))
    }

    fn create(&mut self, host: Member, token: &str) -> Result<Room, Status> {
        for _ in 0..32 {
            let random =
                getrandom::u32().map_err(|_| Status::internal("Code generation failed"))?;
            let code = (100_000 + random % 900_000).to_string();
            if self.ended.contains_key(&code) {
                continue;
            }
            if let Entry::Vacant(slot) = self.rooms.entry(code.clone()) {
                return slot.insert(RoomState::new(code, host)).view(token);
            }
        }
        Err(Status::resource_exhausted("Room codes unavailable"))
    }
}

impl Attempt {
    fn validate<T>(
        request: &Request<T>,
        name: &str,
        request_id: &str,
        join: Option<&JoinRoomRequest>,
    ) -> Result<Self, Status> {
        let browser = header(request, "x-browser-id")?;
        validate_hex(browser, 32)?;
        let name = player_name(name)?;
        validate_id(request_id)?;
        Ok(Self {
            browser: browser.into(),
            request_id: request_id.into(),
            name,
            target: join.map(|input| input.code.clone()),
            return_id: join
                .map(|input| input.return_id.clone())
                .unwrap_or_default(),
            code: String::new(),
        })
    }

    fn verify(&self, next: &Self) -> Result<(), Status> {
        if self.browser != next.browser
            || self.request_id != next.request_id
            || self.name != next.name
            || self.return_id != next.return_id
            || self.target != next.target
        {
            return Err(Status::unauthenticated("Session already used"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod snapshot_tests {
    use super::*;
    #[test]
    fn snapshot_preserves_session_and_end_without_reopening_room() {
        let mut store = Store::default();
        let token = "1".repeat(64);
        let host = Member::new("Ира".into(), "2".repeat(32), token.clone()).unwrap();
        let room = store.create(host, &token).unwrap();
        let mut restored: Store =
            serde_json::from_slice(&serde_json::to_vec(&store).unwrap()).unwrap();
        assert_eq!(
            restored.room(&room.code).unwrap().view(&token).unwrap(),
            room
        );
        restored.end(&room.code, &token, "finish").unwrap();
        let mut ended: Store =
            serde_json::from_slice(&serde_json::to_vec(&restored).unwrap()).unwrap();
        assert!(ended.room(&room.code).is_err());
        assert!(ended.end(&room.code, &token, "finish").is_ok());
    }
}
