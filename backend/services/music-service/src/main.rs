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
        let mut data = Vec::with_capacity(info.len() as usize);
        file.take(playlist::MAX_BYTES + 1)
            .read_to_end(&mut data)
            .await
            .map_err(|_| missing())?;
        if data.len() as u64 != info.len() {
            return Err(missing());
        }
        Ok(Response::new(AudioClip { data }))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let address = env::var("MUSIC_SERVICE_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:50053".into())
        .parse()?;
    let dir = PathBuf::from(env::var("MEDIA_DIR").unwrap_or_else(|_| "../media".into()));
    let entries = playlist::load(&dir).unwrap_or_else(|error| {
        eprintln!("Cannot load playlist in {}: {error}", dir.display());
        Vec::new()
    });
    let tracks = database::import(&env::var("DATABASE_URL")?, entries).await?;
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
