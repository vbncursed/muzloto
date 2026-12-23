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
        let target = join.map(|input| input.code.as_str());
        let return_id = join.map_or("", |input| input.return_id.as_str());
        let token = session(request)?;
        let key: [u8; 32] = Sha256::digest(token).into();
        if self.retired.contains(&key) {
            return Err(Status::not_found("ROOM_ENDED"));
        }
        let browser = header(request, "x-browser-id")?;
        validate_hex(browser, 32)?;
        let name = player_name(name)?;
        validate_id(request_id)?;
        if let Some(code) = target {
            self.room(code)?.allow(browser)?;
        }
        if let Some(previous) = self.attempts.get(token) {
            if previous.browser != browser
                || previous.request_id != request_id
                || previous.name != name
                || previous.return_id != return_id
                || previous.target.as_deref() != target
            {
                return Err(Status::unauthenticated("Session already used"));
            }
            return self
                .rooms
                .get(&previous.code)
                .ok_or_else(|| Status::not_found("Room not found"))?
                .view(token);
        }
        let member = Member::new(name.clone(), browser.into(), token.into())?;
        let result = match join {
            Some(input) => {
                let room = self.room(&input.code)?;
                room.join(member, &input.return_id, &input.return_secret)?;
                room.view(token)?
            }
            None => self.create(member, token)?,
        };

        self.attempts.insert(
            token.into(),
            Attempt {
                browser: browser.into(),
                request_id: request_id.into(),
                name,
                target: target.map(str::to_owned),
                return_id: return_id.into(),
                code: result.code.clone(),
            },
        );
        Ok(result)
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
