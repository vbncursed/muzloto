mod database;
mod playlist;
#[cfg(test)]
mod tests;

use game_api::v1::{
    AudioClip, Catalogue, ClipRequest, HealthRequest, Track,
    music_service_server::{MusicService, MusicServiceServer},
};
use std::{env, error::Error, path::PathBuf, sync::Arc};
use tokio::io::AsyncReadExt;
use tonic::{Request, Response, Status, transport::Server};

struct Music {
    directory: PathBuf,
    tracks: Arc<[Track]>,
}

impl Music {
    fn new(dir: PathBuf, tracks: Vec<Track>) -> Self {
        Self {
            directory: dir.join("tracks"),
            tracks: tracks.into(),
        }
    }
}

#[tonic::async_trait]
impl MusicService for Music {
    async fn list_tracks(&self, _: Request<HealthRequest>) -> Result<Response<Catalogue>, Status> {
        let dir = self.directory.clone();
        let tracks = self.tracks.clone();
        // One blocking task per listing keeps 90 filesystem lookups off the async executor.
        let complete = tokio::task::spawn_blocking(move || {
            tracks.len() == playlist::COUNT
                && tracks
                    .iter()
                    .all(|track| playlist::available(&dir.join(&track.file)))
        })
        .await
        .map_err(|_| Status::unavailable("MUSIC_MISSING"))?;
        let tracks = if complete {
            self.tracks.to_vec()
        } else {
            Vec::new()
        };
        Ok(Response::new(Catalogue { tracks }))
    }

    async fn read_clip(
        &self,
        request: Request<ClipRequest>,
    ) -> Result<Response<AudioClip>, Status> {
        let number = request.into_inner().number;
        let missing = || Status::not_found("MUSIC_MISSING");
        let track = self
            .tracks
            .iter()
            .find(|t| t.number == number)
            .ok_or_else(missing)?;
        let path = self.directory.join(&track.file);
        let info = tokio::fs::symlink_metadata(&path)
            .await
            .map_err(|_| missing())?;
        if !playlist::valid_file(&info) {
            return Err(missing());
        }
        let file = tokio::fs::File::open(path).await.map_err(|_| missing())?;
        let data = read_exact_clip(file, info.len()).await?;
        Ok(Response::new(AudioClip {
            data,
            track: Some(track.clone()),
        }))
    }
}

async fn read_exact_clip(
    source: impl tokio::io::AsyncRead + Unpin,
    expected: u64,
) -> Result<Vec<u8>, Status> {
    let mut data = Vec::with_capacity(expected as usize);
    // One extra byte detects growth between the metadata check and the read.
    source
        .take(expected + 1)
        .read_to_end(&mut data)
        .await
        .map_err(|_| Status::not_found("MUSIC_MISSING"))?;
    if data.len() as u64 != expected {
        return Err(Status::not_found("MUSIC_MISSING"));
    }
    Ok(data)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    run(
        env::var("MUSIC_SERVICE_ADDR"),
        env::var("DATABASE_URL")?,
        PathBuf::from(env::var("MEDIA_DIR").unwrap_or_else(|_| "../media".into())),
    )
    .await
}

async fn run(
    bind: Result<String, env::VarError>,
    url: String,
    dir: PathBuf,
) -> Result<(), Box<dyn Error>> {
    let address = bind.unwrap_or_else(|_| "127.0.0.1:50053".into()).parse()?;
    let entries = playlist::load(&dir).unwrap_or_else(|error| {
        eprintln!("Cannot load playlist in {}: {error}", dir.display());
        Vec::new()
    });
    let tracks = database::import(&url, entries).await?;
    println!(
        "music-service listening on {address}, {} tracks in catalogue",
        tracks.len()
    );
    Server::builder()
        .add_service(MusicServiceServer::new(Music::new(dir, tracks)))
        .serve(address)
        .await?;
    Ok(())
}
