use game_api::v1::{
    HealthRequest, HealthResponse, MatchState, ResolveRequest,
    game_engine_server::{GameEngine, GameEngineServer},
};
use tonic::{Request, Response, Status, transport::Server};

struct Engine;

#[tonic::async_trait]
impl GameEngine for Engine {
    async fn resolve(
        &self,
        request: Request<ResolveRequest>,
    ) -> Result<Response<MatchState>, Status> {
        game_service::resolve(request.into_inner()).map(Response::new)
    }

    async fn get_health(
        &self,
        _request: Request<HealthRequest>,
    ) -> Result<Response<HealthResponse>, Status> {
        Ok(Response::new(HealthResponse { ready: true }))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let address = std::env::var("GAME_SERVICE_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:50052".into())
        .parse()?;
    println!("starting game-service on {address}");
    Server::builder()
        .add_service(GameEngineServer::new(Engine))
        .serve_with_shutdown(address, shutdown())
        .await
        .map_err(Into::into)
}

async fn shutdown() {
    #[cfg(unix)]
    if let Ok(mut term) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
    {
        tokio::select! {
            _=term.recv()=>return,
            _=tokio::signal::ctrl_c()=>return,
        }
    }
    let _ = tokio::signal::ctrl_c().await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn engine_reports_ready() {
        let response = Engine
            .get_health(Request::new(HealthRequest {}))
            .await
            .unwrap();
        assert!(response.into_inner().ready);
    }
}
