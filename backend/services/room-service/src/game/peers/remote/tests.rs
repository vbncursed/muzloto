use super::*;
use game_api::v1::{
    Catalogue, HealthResponse, PlayRequest,
    game_engine_server::{GameEngine, GameEngineServer},
    music_service_server::{MusicService, MusicServiceServer},
};
use tonic::{
    Request, Response,
    transport::{Server, server::TcpIncoming},
};

struct Engine(bool);
struct Music;

#[tonic::async_trait]
impl GameEngine for Engine {
    async fn get_health(
        &self,
        _: Request<HealthRequest>,
    ) -> Result<Response<HealthResponse>, Status> {
        Ok(Response::new(HealthResponse { ready: self.0 }))
    }
    async fn resolve(&self, r: Request<ResolveRequest>) -> Result<Response<MatchState>, Status> {
        Ok(Response::new(MatchState {
            remaining: r.into_inner().tracks,
            ..Default::default()
        }))
    }
}

#[tonic::async_trait]
impl MusicService for Music {
    async fn list_tracks(&self, _: Request<HealthRequest>) -> Result<Response<Catalogue>, Status> {
        Ok(Response::new(Catalogue {
            tracks: vec![Track::default(); 90],
        }))
    }
    async fn read_clip(&self, input: Request<ClipRequest>) -> Result<Response<AudioClip>, Status> {
        Ok(Response::new(AudioClip {
            data: vec![input.into_inner().number as u8],
            track: None,
        }))
    }
}

fn peers(healthy: bool) -> Peers {
    let incoming = TcpIncoming::bind("127.0.0.1:0".parse().unwrap()).unwrap();
    let address = incoming.local_addr().unwrap();
    tokio::spawn(
        Server::builder()
            .add_service(GameEngineServer::new(Engine(healthy)))
            .add_service(MusicServiceServer::new(Music))
            .serve_with_incoming(incoming),
    );
    let channel = Endpoint::from_shared(format!("http://{address}"))
        .unwrap()
        .connect_lazy();
    Peers {
        engine: GameEngineClient::new(channel.clone()),
        music: MusicServiceClient::new(channel),
    }
}

#[tokio::test]
async fn checks_engine_and_only_fetches_music_for_host_start() {
    assert_eq!(
        peers(false).check().await.unwrap_err().code(),
        tonic::Code::Unavailable
    );
    let services = peers(true);
    services.check().await.unwrap();
    assert!(ready());
    for (host, action, expected) in [(true, "START", 90), (false, "START", 0), (true, "DRAW", 0)] {
        let request = ResolveRequest {
            host,
            command: Some(PlayRequest {
                action: action.to_owned(),
                ..Default::default()
            }),
            ..Default::default()
        };
        assert_eq!(
            services.resolve(request).await.unwrap().remaining.len(),
            expected
        );
    }
    let input = ClipRequest {
        number: 12,
        ..Default::default()
    };
    assert_eq!(services.clip(input).await.unwrap().data, [12]);
}
