mod game;

use std::{env, error::Error, net::SocketAddr, time::Duration};
use tokio::time::{sleep, timeout};
use tokio_postgres::error::SqlState;

use game::Game;
use game_api::v1::room_service_server::RoomServiceServer;
use tonic::transport::Server;

const DEFAULT_ADDRESS: &str = "127.0.0.1:50051";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let address: SocketAddr = match env::var("ROOM_SERVICE_ADDR") {
        Ok(value) => value.parse()?,
        Err(env::VarError::NotPresent) => DEFAULT_ADDRESS.parse()?,
        Err(error) => return Err(error.into()),
    };

    let game = start(env::var("DATABASE_URL")?, Duration::from_secs(25)).await?;
    println!("starting room-service on {address}");
    Server::builder()
        .add_service(RoomServiceServer::new(game))
        .serve_with_shutdown(address, shutdown_signal())
        .await?;

    Ok(())
}

// Compose can restart both services before PostgreSQL or its DNS entry is ready.
async fn start(url: String, deadline: Duration) -> Result<Game, Box<dyn Error>> {
    url.parse::<tokio_postgres::Config>()?;
    let game = timeout(deadline, async {
        let mut delay = Duration::from_millis(100);
        loop {
            match Game::connect(url.clone()).await {
                Err(error)
                    if error.code().is_none()
                        || error.code() == Some(&SqlState::CANNOT_CONNECT_NOW) =>
                {
                    eprintln!("PostgreSQL unavailable, retrying in {delay:?}");
                    sleep(delay).await;
                    delay = (delay * 2).min(Duration::from_secs(2));
                }
                result => return result,
            }
        }
    })
    .await??;
    Ok(game)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn database_startup_retries_but_has_a_deadline() {
        let delay = Duration::from_millis(150);
        let result = start("postgresql://test@127.0.0.1:1/db".into(), delay).await;
        assert!(matches!(result,Err(error) if error.is::<tokio::time::error::Elapsed>()));
    }
}
