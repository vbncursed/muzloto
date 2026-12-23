use game_api::v1::{HealthRequest, HealthResponse, game_service_server::GameService};
use tonic::{Request, Response, Status};

pub struct Game;

#[tonic::async_trait]
impl GameService for Game {
    async fn get_health(
        &self,
        _request: Request<HealthRequest>,
    ) -> Result<Response<HealthResponse>, Status> {
        Ok(Response::new(HealthResponse { ready: true }))
    }
}
