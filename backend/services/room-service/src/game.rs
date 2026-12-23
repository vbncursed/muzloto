mod bingo;
mod database;
mod peers;
mod recovery;
mod room;
mod store;
mod validation;

use database::Repository;
use game_api::v1::{
    AudioClip, ClipRequest, CommandResult, CreateRoomRequest, DecideReturnRequest, EndRoomRequest,
    GetRoomRequest, HealthRequest, HealthResponse, JoinRoomRequest, LeaveDraft, LeaveRoomRequest,
    ModeratePlayerRequest, PlayRequest, PrepareLeaveRequest, RequestReturnRequest, ReturnStatus,
    ReturnStatusRequest, Room, RoomAccess, SetRoomAccessRequest, room_service_server::RoomService,
};
use tonic::{Request, Response, Status};
use validation::{header, player_name, random_id, session, validate_hex, validate_id};

pub struct Game {
    db: Repository,
    peers: peers::Peers,
}

#[cfg(test)]
impl Default for Game {
    fn default() -> Self {
        Self {
            db: Repository::Memory(Default::default()),
            peers: peers::Peers::default(),
        }
    }
}

impl Game {
    pub async fn connect(url: String) -> Result<Self, tokio_postgres::Error> {
        Ok(Self {
            db: Repository::open(url).await?,
            peers: peers::Peers::default(),
        })
    }
}

#[tonic::async_trait]
impl RoomService for Game {
    async fn create_room(
        &self,
        request: Request<CreateRoomRequest>,
    ) -> Result<Response<Room>, Status> {
        let input = request.get_ref();
        self.db
            .enter(session(&request)?, None, |store| {
                store.enter(&request, &input.name, &input.request_id, None)
            })
            .await
            .map(Response::new)
    }

    async fn join_room(&self, request: Request<JoinRoomRequest>) -> Result<Response<Room>, Status> {
        let input = request.get_ref();
        self.db
            .enter(session(&request)?, Some(&input.code), |store| {
                store.enter(&request, &input.name, &input.request_id, Some(input))
            })
            .await
            .map(Response::new)
    }

    async fn get_room(&self, request: Request<GetRoomRequest>) -> Result<Response<Room>, Status> {
        let token = session(&request)?;
        self.db
            .read(&request.get_ref().code, |room| room.view(token))
            .await
            .map(Response::new)
    }

    async fn moderate_player(
        &self,
        request: Request<ModeratePlayerRequest>,
    ) -> Result<Response<Room>, Status> {
        let input = request.get_ref();
        let token = session(&request)?;
        self.db
            .change(&input.code, |store| {
                store
                    .room(&input.code)?
                    .moderate(token, &input.player_id, input.action())
            })
            .await
            .map(Response::new)
    }

    async fn get_room_access(
        &self,
        request: Request<GetRoomRequest>,
    ) -> Result<Response<RoomAccess>, Status> {
        let access = self
            .db
            .read(&request.get_ref().code, |room| Ok(room.access))
            .await?;
        Ok(Response::new(RoomAccess {
            access: access as i32,
        }))
    }

    async fn set_room_access(
        &self,
        request: Request<SetRoomAccessRequest>,
    ) -> Result<Response<Room>, Status> {
        let input = request.get_ref();
        let token = session(&request)?;
        self.db
            .change(&input.code, |store| {
                store
                    .room(&input.code)?
                    .set_access(token, input.access(), &input.request_id)
            })
            .await
            .map(Response::new)
    }

    async fn prepare_leave(
        &self,
        request: Request<PrepareLeaveRequest>,
    ) -> Result<Response<LeaveDraft>, Status> {
        let input = request.get_ref();
        validate_id(&input.request_id)?;
        let token = session(&request)?;
        self.db
            .change(&input.code, |store| {
                store.room(&input.code)?.prepare(token, &input.request_id)
            })
            .await
            .map(Response::new)
    }

    async fn leave_room(
        &self,
        request: Request<LeaveRoomRequest>,
    ) -> Result<Response<CommandResult>, Status> {
        let input = request.get_ref();
        validate_id(&input.request_id)?;
        let token = session(&request)?;
        self.db
            .change(&input.code, |store| {
                store.room(&input.code)?.leave(token, &input.leave_id)
            })
            .await?;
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
        let token = session(&request)?;
        self.db
            .change(&input.code, |store| {
                store
                    .room(&input.code)?
                    .request_return(input, browser, token)
            })
            .await
            .map(Response::new)
    }

    async fn get_return_status(
        &self,
        request: Request<ReturnStatusRequest>,
    ) -> Result<Response<ReturnStatus>, Status> {
        let input = request.get_ref();
        let token = session(&request)?;
        let browser = header(&request, "x-browser-id")?;
        self.db
            .read(&input.code, |room| {
                room.return_status(&input.id, browser, token)
            })
            .await
            .map(Response::new)
    }

    async fn decide_return(
        &self,
        request: Request<DecideReturnRequest>,
    ) -> Result<Response<Room>, Status> {
        let input = request.get_ref();
        validate_id(&input.request_id)?;
        let token = session(&request)?;
        self.db
            .change(&input.code, |store| {
                let room = store.room(&input.code)?;
                room.host(token)?;
                room.recovery.decide(&input.id, input.decision())?;
                room.view(token)
            })
            .await
            .map(Response::new)
    }

    async fn host_home(
        &self,
        request: Request<PrepareLeaveRequest>,
    ) -> Result<Response<LeaveDraft>, Status> {
        let input = request.get_ref();
        validate_id(&input.request_id)?;
        let token = session(&request)?;
        self.db
            .change(&input.code, |store| {
                if !store.is_ended(&input.code)
                    && let Some(draft) = store
                        .room(&input.code)?
                        .host_home(token, &input.request_id)?
                {
                    return Ok(draft);
                }
                store.end(&input.code, token, &input.request_id)?;
                Ok(LeaveDraft {
                    ended: true,
                    ..Default::default()
                })
            })
            .await
            .map(Response::new)
    }

    async fn end_room(
        &self,
        request: Request<EndRoomRequest>,
    ) -> Result<Response<CommandResult>, Status> {
        let input = request.get_ref();
        validate_id(&input.request_id)?;
        let token = session(&request)?;
        self.db
            .change(&input.code, |store| {
                store.end(&input.code, token, &input.request_id)
            })
            .await?;
        Ok(Response::new(CommandResult {
            status: "ENDED".into(),
        }))
    }

    async fn play(&self, request: Request<PlayRequest>) -> Result<Response<Room>, Status> {
        let input = request.get_ref();
        validate_id(&input.request_id)?;
        let token = session(&request)?;
        let before = self
            .db
            .read(&input.code, |room| room.resolve_request(token, input))
            .await?;
        let after = self.peers.resolve(before.clone()).await?;
        self.db
            .change(&input.code, |store| {
                store.room(&input.code)?.apply_result(token, &before, after)
            })
            .await
            .map(Response::new)
    }

    async fn get_clip(&self, request: Request<ClipRequest>) -> Result<Response<AudioClip>, Status> {
        let input = request.get_ref();
        let token = session(&request)?;
        self.db
            .read(&input.code, |room| room.authorize_clip(token, input.number))
            .await?;
        self.peers.clip(input.clone()).await.map(Response::new)
    }

    async fn get_health(
        &self,
        _request: Request<HealthRequest>,
    ) -> Result<Response<HealthResponse>, Status> {
        self.db.ping().await?;
        self.peers.check().await?;
        Ok(Response::new(HealthResponse { ready: true }))
    }
}

#[cfg(test)]
mod tests;
