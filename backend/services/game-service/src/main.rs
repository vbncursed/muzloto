mod game;

use std::{env, error::Error, net::SocketAddr};

use game::Game;
use game_api::v1::game_service_server::GameServiceServer;
use tonic::transport::Server;

const DEFAULT_ADDRESS: &str = "127.0.0.1:50051";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let address: SocketAddr = match env::var("GAME_SERVICE_ADDR") {
        Ok(value) => value.parse()?,
        Err(env::VarError::NotPresent) => DEFAULT_ADDRESS.parse()?,
        Err(error) => return Err(error.into()),
    };

    println!("starting game-service on {address}");
    Server::builder()
        .add_service(GameServiceServer::new(Game::default()))
        .serve_with_shutdown(address, shutdown_signal())
        .await?;

    Ok(())
}

async fn shutdown_signal() {
    if let Err(error) = wait_for_shutdown().await {
        eprintln!("could not listen for a shutdown signal: {error}");
    }
}

async fn wait_for_shutdown() -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};

        let mut terminate = signal(SignalKind::terminate())?;
        tokio::select! {
            result = tokio::signal::ctrl_c() => result,
            _ = terminate.recv() => Ok(()),
        }
    }

    #[cfg(not(unix))]
    tokio::signal::ctrl_c().await
}
