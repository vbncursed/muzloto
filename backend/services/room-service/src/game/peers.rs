use game_api::v1::{AudioClip, ClipRequest, MatchState, ResolveRequest};
use tonic::Status;

#[cfg(not(test))]
pub use remote::{Peers, ready};

mod remote {
    #[cfg(test)]
    mod tests;
    use super::*;
    use game_api::v1::{
        HealthRequest, Track, game_engine_client::GameEngineClient,
        music_service_client::MusicServiceClient,
    };
    use std::{
        env,
        sync::atomic::{AtomicBool, Ordering},
        time::Duration,
    };
    use tonic::transport::{Channel, Endpoint};

    static READY: AtomicBool = AtomicBool::new(false);
    pub fn ready() -> bool {
        READY.load(Ordering::Relaxed)
    }

    pub struct Peers {
        engine: GameEngineClient<Channel>,
        music: MusicServiceClient<Channel>,
    }

    fn channel(name: &str, fallback: &str) -> Channel {
        Endpoint::from_shared(env::var(name).unwrap_or_else(|_| fallback.to_owned()))
            .unwrap_or_else(|_| panic!("Invalid {name}"))
            .connect_timeout(Duration::from_secs(2))
            .timeout(Duration::from_secs(4))
            .connect_lazy()
    }

    impl Default for Peers {
        fn default() -> Self {
            let peers = Self {
                engine: GameEngineClient::new(channel(
                    "GAME_SERVICE_URL",
                    "http://127.0.0.1:50052",
                )),
                music: MusicServiceClient::new(channel(
                    "MUSIC_SERVICE_URL",
                    "http://127.0.0.1:50053",
                )),
            };
            let client = peers.music.clone();
            tokio::spawn(async move {
                loop {
                    let _ = tracks(client.clone()).await;
                    tokio::time::sleep(Duration::from_secs(15)).await;
                }
            });
            peers
        }
    }

    async fn tracks(mut client: MusicServiceClient<Channel>) -> Result<Vec<Track>, Status> {
        let result = client
            .list_tracks(HealthRequest {})
            .await
            .map(|r| r.into_inner().tracks);
        READY.store(
            result.as_ref().is_ok_and(|t| t.len() == 90),
            Ordering::Relaxed,
        );
        result
    }

    impl Peers {
        pub async fn check(&self) -> Result<(), Status> {
            let health = self
                .engine
                .clone()
                .get_health(HealthRequest {})
                .await?
                .into_inner();
            if !health.ready {
                return Err(Status::unavailable("Game engine unavailable"));
            }
            tracks(self.music.clone()).await?;
            Ok(())
        }

        pub async fn resolve(&self, mut input: ResolveRequest) -> Result<MatchState, Status> {
            if input.host && input.command.as_ref().is_some_and(|c| c.action == "START") {
                input.tracks = tracks(self.music.clone()).await?;
            }
            Ok(self.engine.clone().resolve(input).await?.into_inner())
        }

        pub async fn clip(&self, input: ClipRequest) -> Result<AudioClip, Status> {
            Ok(self.music.clone().read_clip(input).await?.into_inner())
        }
    }
}

#[cfg(test)]
pub fn ready() -> bool {
    true
}

#[cfg(test)]
#[derive(Default)]
pub struct Peers {}

#[cfg(test)]
impl Peers {
    pub async fn check(&self) -> Result<(), Status> {
        Ok(())
    }
    pub async fn resolve(&self, mut input: ResolveRequest) -> Result<MatchState, Status> {
        if input.command.as_ref().is_some_and(|c| c.action == "START") {
            input.tracks = (1..=90)
                .map(|number| game_api::v1::Track {
                    number,
                    artist: "Band".into(),
                    title: format!("Track {number}"),
                    file: format!("{number:02}.mp3"),
                    start_seconds: 0,
                    duration_seconds: 30,
                })
                .collect();
        }
        game_service::resolve(input)
    }
    pub async fn clip(&self, _: ClipRequest) -> Result<AudioClip, Status> {
        Ok(AudioClip {
            data: vec![0],
            track: None,
        })
    }
}
