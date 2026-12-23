use std::collections::{HashMap, hash_map::Entry};
use std::sync::{Mutex, MutexGuard};

use game_api::v1::{
    CreateRoomRequest, GetRoomRequest, HealthRequest, HealthResponse, JoinRoomRequest, Room,
    game_service_server::GameService,
};
use tonic::{Request, Response, Status};

#[derive(Default)]
pub struct Game {
    store: Mutex<Store>,
}

#[derive(Default)]
struct Store {
    rooms: HashMap<String, Room>,
    attempts: HashMap<(String, String, String), String>,
}

impl Store {
    fn apply(
        &mut self,
        request_id: String,
        code: &str,
        name: &str,
        change: impl FnOnce(&mut HashMap<String, Room>) -> Result<Room, Status>,
    ) -> Result<Response<Room>, Status> {
        if request_id.len() > 64 {
            return Err(Status::invalid_argument("Invalid request ID"));
        }
        let remember = !request_id.is_empty();
        let key = (request_id, code.to_owned(), name.to_owned());
        if let Some(code) = self.attempts.get(&key) {
            return Ok(Response::new(self.rooms[code].clone()));
        }
        let room = change(&mut self.rooms)?;
        if remember {
            self.attempts.insert(key, room.code.clone());
        }
        Ok(Response::new(room))
    }
}

impl Game {
    fn store(&self) -> Result<MutexGuard<'_, Store>, Status> {
        self.store
            .lock()
            .map_err(|_| Status::internal("Room storage unavailable"))
    }
}

fn player_name(input: &str) -> Result<String, Status> {
    let name = input.trim();
    if !(1..=24).contains(&name.chars().count()) || name.chars().any(char::is_control) {
        return Err(Status::invalid_argument("Invalid player name"));
    }
    Ok(name.to_owned())
}

fn find_room<'a>(rooms: &'a mut HashMap<String, Room>, code: &str) -> Result<&'a mut Room, Status> {
    if code.len() != 6 || !code.bytes().all(|digit| digit.is_ascii_digit()) {
        return Err(Status::invalid_argument("Invalid room code"));
    }
    rooms
        .get_mut(code)
        .ok_or_else(|| Status::not_found("Room not found"))
}

#[tonic::async_trait]
impl GameService for Game {
    async fn create_room(
        &self,
        request: Request<CreateRoomRequest>,
    ) -> Result<Response<Room>, Status> {
        let input = request.into_inner();
        let host = player_name(&input.name)?;
        self.store()?.apply(input.request_id, "", &host, |rooms| {
            for _ in 0..32 {
                let random =
                    getrandom::u32().map_err(|_| Status::internal("Code generation failed"))?;
                let code = (100_000 + random % 900_000).to_string();
                if let Entry::Vacant(slot) = rooms.entry(code.clone()) {
                    let room = slot.insert(Room {
                        code,
                        players: vec![host.clone()],
                    });
                    return Ok(room.clone());
                }
            }
            Err(Status::resource_exhausted("Room codes unavailable"))
        })
    }

    async fn join_room(&self, request: Request<JoinRoomRequest>) -> Result<Response<Room>, Status> {
        let input = request.into_inner();
        let name = player_name(&input.name)?;
        self.store()?
            .apply(input.request_id, &input.code, &name, |rooms| {
                let room = find_room(rooms, &input.code)?;
                let normalized = name.to_lowercase();
                if room
                    .players
                    .iter()
                    .any(|player| player.to_lowercase() == normalized)
                {
                    return Err(Status::already_exists("Name taken"));
                }
                room.players.push(name.clone());
                Ok(room.clone())
            })
    }

    async fn get_room(&self, request: Request<GetRoomRequest>) -> Result<Response<Room>, Status> {
        let mut store = self.store()?;
        let room = find_room(&mut store.rooms, &request.get_ref().code)?;
        Ok(Response::new(room.clone()))
    }

    async fn get_health(
        &self,
        _request: Request<HealthRequest>,
    ) -> Result<Response<HealthResponse>, Status> {
        Ok(Response::new(HealthResponse { ready: true }))
    }
}
