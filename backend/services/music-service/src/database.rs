use game_api::v1::Track;
use std::{error::Error, time::Duration};
use tokio::time::{sleep, timeout};
use tokio_postgres::{Client, NoTls, Transaction, error::SqlState, types::Json};

fn retryable(code: Option<&SqlState>) -> bool {
    code.is_none() || code == Some(&SqlState::CANNOT_CONNECT_NOW)
}

async fn connect(url: &str) -> Result<Client, Box<dyn Error>> {
    let config = url.parse::<tokio_postgres::Config>()?;
    let (client, connection) = timeout(Duration::from_secs(25), async {
        let mut backoff = Duration::from_millis(100);
        loop {
            match config.connect(NoTls).await {
                Err(e) if retryable(e.code()) => {
                    eprintln!("Waiting for PostgreSQL, retrying in {backoff:?}");
                    sleep(backoff).await;
                    backoff = backoff.saturating_mul(2).min(Duration::from_secs(2));
                }
                ready => return ready,
            }
        }
    })
    .await??;
    tokio::spawn(async move {
        if let Err(error) = connection.await {
            eprintln!("Music catalogue connection failed: {error}");
        }
    });
    Ok(client)
}

pub async fn import(url: &str, tracks: Vec<Track>) -> Result<Vec<Track>, Box<dyn Error>> {
    let mut client = connect(url).await?;
    let tx = client.transaction().await?;
    tx.batch_execute("SELECT pg_advisory_xact_lock(5068902)")
        .await?;
    tx.batch_execute(include_str!("../migrations/001_music.sql"))
        .await?;
    // Keep the last good catalogue in PostgreSQL, but never offer a stale mapping
    // when the local playlist is unavailable.
    let catalogue = if tracks.is_empty() {
        Vec::new()
    } else {
        replace(&tx, tracks).await?
    };
    tx.commit().await?;
    Ok(catalogue)
}

async fn replace(
    tx: &Transaction<'_>,
    tracks: Vec<Track>,
) -> Result<Vec<Track>, tokio_postgres::Error> {
    tx.execute(
        "INSERT INTO music_tracks (number, metadata)
         SELECT (entry->>'number')::integer, entry FROM jsonb_array_elements($1) entry
         ON CONFLICT (number) DO UPDATE SET metadata = EXCLUDED.metadata
         WHERE music_tracks.metadata IS DISTINCT FROM EXCLUDED.metadata",
        &[&Json(tracks)],
    )
    .await?;
    let rows = tx
        .query("SELECT metadata FROM music_tracks ORDER BY number", &[])
        .await?;
    let mut catalogue = Vec::with_capacity(rows.len());
    for row in rows {
        catalogue.push(row.try_get::<_, Json<Track>>(0)?.0);
    }
    Ok(catalogue)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_retry_connection_and_startup_failures() {
        assert!(retryable(None));
        assert!(retryable(Some(&SqlState::CANNOT_CONNECT_NOW)));
        assert!(!retryable(Some(&SqlState::INVALID_PASSWORD)));
        assert!(!retryable(Some(&SqlState::INVALID_CATALOG_NAME)));
    }
}
