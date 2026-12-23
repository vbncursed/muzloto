mod recovery;
use game_api::v1::{DecideReturnRequest, RequestReturnRequest, ReturnStatus, ReturnStatusRequest};
mod room;
use game_api::v1::{CommandResult, LeaveDraft, LeaveRoomRequest, PrepareLeaveRequest};
use room::{Member, RoomState};
use std::collections::{HashMap, hash_map::Entry};
use std::sync::{Mutex, MutexGuard};

use game_api::v1::{
    CreateRoomRequest, GetRoomRequest, HealthRequest, HealthResponse, JoinRoomRequest,
    ModeratePlayerRequest, Room, game_service_server::GameService,
};
use game_api::v1::{RoomAccess, SetRoomAccessRequest};
use tonic::{Request, Response, Status};

#[derive(Default)]
pub struct Game {
    store: Mutex<Store>,
}

#[derive(Default)]
struct Store {
    rooms: HashMap<String, RoomState>,
    attempts: HashMap<String, Attempt>,
}

struct Attempt {
    browser: String,
    request_id: String,
    name: String,
    target: Option<String>,
    return_id: String,
    code: String,
}

impl Store {
    fn enter<T>(
        &mut self,
        request: &Request<T>,
        name: &str,
        request_id: &str,
        join: Option<&JoinRoomRequest>,
    ) -> Result<Response<Room>, Status> {
        let target = join.map(|input| input.code.as_str());
        let return_id = join.map_or("", |input| input.return_id.as_str());
        let token = session(request)?;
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
                .view(token)
                .map(Response::new);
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
        Ok(Response::new(result))
    }

    fn room(&mut self, code: &str) -> Result<&mut RoomState, Status> {
        if code.len() != 6 || !code.bytes().all(|digit| digit.is_ascii_digit()) {
            return Err(Status::invalid_argument("Invalid room code"));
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
            if let Entry::Vacant(slot) = self.rooms.entry(code.clone()) {
                return slot.insert(RoomState::new(code, host)).view(token);
            }
        }
        Err(Status::resource_exhausted("Room codes unavailable"))
    }
}

fn header<'a, T>(request: &'a Request<T>, key: &'static str) -> Result<&'a str, Status> {
    request
        .metadata()
        .get(key)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| Status::unauthenticated("Missing credentials"))
}

fn validate_hex(value: &str, length: usize) -> Result<(), Status> {
    if value.len() != length
        || !value
            .bytes()
            .all(|v| v.is_ascii_hexdigit() && !v.is_ascii_uppercase())
    {
        return Err(Status::unauthenticated("Invalid credentials"));
    }
    Ok(())
}

fn session<T>(request: &Request<T>) -> Result<&str, Status> {
    let token = header(request, "authorization")?
        .strip_prefix("Bearer ")
        .ok_or_else(|| Status::unauthenticated("Missing session"))?;
    validate_hex(token, 64)?;
    Ok(token)
}

impl Game {
    fn store(&self) -> Result<MutexGuard<'_, Store>, Status> {
        self.store
            .lock()
            .map_err(|_| Status::internal("Room storage unavailable"))
    }
}

fn random_id() -> Result<String, Status> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(|_| Status::internal("Random source unavailable"))?;
    Ok(format!("{:032x}", u128::from_be_bytes(bytes)))
}

fn validate_id(id: &str) -> Result<(), Status> {
    if id.is_empty() || id.len() > 64 {
        return Err(Status::invalid_argument("Invalid request ID"));
    }
    Ok(())
}

fn player_name(input: &str) -> Result<String, Status> {
    let name = input.trim();
    if !(1..=24).contains(&name.chars().count()) || name.chars().any(char::is_control) {
        return Err(Status::invalid_argument("Invalid player name"));
    }
    Ok(name.to_owned())
}

#[tonic::async_trait]
impl GameService for Game {
    async fn create_room(
        &self,
        request: Request<CreateRoomRequest>,
    ) -> Result<Response<Room>, Status> {
        let input = request.get_ref();
        self.store()?
            .enter(&request, &input.name, &input.request_id, None)
    }

    async fn join_room(&self, request: Request<JoinRoomRequest>) -> Result<Response<Room>, Status> {
        let input = request.get_ref();
        self.store()?
            .enter(&request, &input.name, &input.request_id, Some(input))
    }

    async fn get_room(&self, request: Request<GetRoomRequest>) -> Result<Response<Room>, Status> {
        let token = session(&request)?;
        self.store()?
            .room(&request.get_ref().code)?
            .view(token)
            .map(Response::new)
    }

    async fn moderate_player(
        &self,
        request: Request<ModeratePlayerRequest>,
    ) -> Result<Response<Room>, Status> {
        let input = request.get_ref();
        let token = session(&request)?;
        self.store()?
            .room(&input.code)?
            .moderate(token, &input.player_id, input.action())
            .map(Response::new)
    }

    async fn get_room_access(
        &self,
        request: Request<GetRoomRequest>,
    ) -> Result<Response<RoomAccess>, Status> {
        let access = self.store()?.room(&request.get_ref().code)?.access;
        Ok(Response::new(RoomAccess {
            access: access as i32,
        }))
    }
    async fn set_room_access(
        &self,
        request: Request<SetRoomAccessRequest>,
    ) -> Result<Response<Room>, Status> {
        let input = request.get_ref();
        self.store()?
            .room(&input.code)?
            .set_access(session(&request)?, input.access(), &input.request_id)
            .map(Response::new)
    }
    async fn prepare_leave(
        &self,
        request: Request<PrepareLeaveRequest>,
    ) -> Result<Response<LeaveDraft>, Status> {
        let input = request.get_ref();
        validate_id(&input.request_id)?;
        self.store()?
            .room(&input.code)?
            .prepare(session(&request)?, &input.request_id)
            .map(Response::new)
    }
    async fn leave_room(
        &self,
        request: Request<LeaveRoomRequest>,
    ) -> Result<Response<CommandResult>, Status> {
        let input = request.get_ref();
        validate_id(&input.request_id)?;
        self.store()?
            .room(&input.code)?
            .leave(session(&request)?, &input.leave_id)?;
        Ok(Response::new(CommandResult {
            status: "LEFT".into(),
        }))
    }
    async fn request_return(
        &self,
        request: Request<RequestReturnRequest>,
    ) -> Result<Response<ReturnStatus>, Status> {
        let input = request.get_ref();
        validate_id(&input.request_id)?;
        let browser = header(&request, "x-browser-id")?;
        validate_hex(browser, 32)?;
        self.store()?
            .room(&input.code)?
            .request_return(input, browser, session(&request)?)
            .map(Response::new)
    }
    async fn get_return_status(
        &self,
        request: Request<ReturnStatusRequest>,
    ) -> Result<Response<ReturnStatus>, Status> {
        let input = request.get_ref();
        self.store()?
            .room(&input.code)?
            .return_status(
                &input.id,
                header(&request, "x-browser-id")?,
                session(&request)?,
            )
            .map(Response::new)
    }
    async fn decide_return(
        &self,
        request: Request<DecideReturnRequest>,
    ) -> Result<Response<Room>, Status> {
        let input = request.get_ref();
        validate_id(&input.request_id)?;
        let token = session(&request)?;
        let mut store = self.store()?;
        let room = store.room(&input.code)?;
        room.host(token)?;
        room.recovery.decide(&input.id, input.decision())?;
        room.view(token).map(Response::new)
    }
    async fn get_health(
        &self,
        _request: Request<HealthRequest>,
    ) -> Result<Response<HealthResponse>, Status> {
        Ok(Response::new(HealthResponse { ready: true }))
    }
}

#[cfg(test)]
mod tests;
