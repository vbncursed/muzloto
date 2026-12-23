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
    run(env::var("ROOM_SERVICE_ADDR"), env::var("DATABASE_URL")?).await
}

async fn run(bind: Result<String, env::VarError>, url: String) -> Result<(), Box<dyn Error>> {
    let address: SocketAddr = match bind {
        Ok(value) => value.parse()?,
        Err(env::VarError::NotPresent) => DEFAULT_ADDRESS.parse()?,
        Err(error) => return Err(error.into()),
    };

    let game = start(url, Duration::from_secs(25)).await?;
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
                Err(error) if retryable(error.code()) => {
                    eprintln!("PostgreSQL unavailable, retrying in {delay:?}");
                    sleep(delay).await;
                    delay = next_delay(delay);
                }
                result => return result,
            }
        }
    })
    .await??;
    Ok(game)
}

fn retryable(code: Option<&SqlState>) -> bool {
    code.is_none() || code == Some(&SqlState::CANNOT_CONNECT_NOW)
}

fn next_delay(delay: Duration) -> Duration {
    (delay * 2).min(Duration::from_secs(2))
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

    #[test]
    fn only_retry_transient_failures_with_bounded_backoff() {
        assert!(retryable(None));
        assert!(retryable(Some(&SqlState::CANNOT_CONNECT_NOW)));
        assert!(!retryable(Some(&SqlState::INVALID_PASSWORD)));
        assert_eq!(
            next_delay(Duration::from_millis(100)),
            Duration::from_millis(200)
        );
        assert_eq!(next_delay(Duration::from_secs(2)), Duration::from_secs(2));
    }

    #[tokio::test]
    async fn rejects_invalid_bind_address() {
        let err = run(Ok("invalid".into()), String::new()).await.unwrap_err();
        assert!(err.is::<std::net::AddrParseError>());
    }

    #[tokio::test]
    async fn database_startup_retries_but_has_a_deadline() {
        let delay = Duration::from_millis(150);
        let result = start("postgresql://test@127.0.0.1:1/db".into(), delay).await;
        assert!(matches!(result,Err(error) if error.is::<tokio::time::error::Elapsed>()));
    }
}
