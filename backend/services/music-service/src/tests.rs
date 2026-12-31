use super::*;
use std::fs;

fn entries() -> Vec<playlist::Entry> {
    (1..=90)
        .rev()
        .map(|n| playlist::Entry {
            number: n,
            artist: "Band".into(),
            title: "Song".into(),
            start_seconds: 0,
            duration_seconds: 10,
            file: format!("{n:02}.mp3"),
        })
        .collect()
}

#[test]
fn playlist_has_fixed_mapping_and_rejects_bad_tracks() {
    let tracks = playlist::validate(entries()).unwrap();
    assert_eq!(tracks[0].file, "01.mp3");
    assert_eq!(tracks[89].number, 90);
    let mut broken = entries();
    broken[1].number = 90;
    assert!(playlist::validate(broken).is_err());
    let mut blank_title = entries();
    blank_title[0].title = "  ".into();
    assert!(playlist::validate(blank_title).is_err());
    let mut blank_artist = entries();
    blank_artist[0].artist.clear();
    assert!(playlist::validate(blank_artist).is_err());
    assert!(playlist::validate(vec![]).is_err());
    assert!(playlist::load(std::path::Path::new("not-a-playlist")).is_err());
}

#[test]
fn rejects_path_substitution_and_invalid_offsets() {
    let mut tracks = entries();
    tracks[0].file = "../90.mp3".into();
    assert!(playlist::validate(tracks).is_err());
    for (start, duration) in [(0, 0), (u32::MAX, 1)] {
        let mut tracks = entries();
        tracks[0].start_seconds = start;
        tracks[0].duration_seconds = duration;
        assert!(playlist::validate(tracks).is_err());
    }
}

#[tokio::test]
async fn verifies_each_list_and_restricts_audio_reads() {
    let dir = std::env::temp_dir().join(format!("music-fixture-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::create_dir(dir.join("tracks")).unwrap();
    for number in 1..=90 {
        fs::write(dir.join(format!("tracks/{number:02}.mp3")), b"test").unwrap();
    }
    let service = Music::new(dir.clone(), playlist::validate(entries()).unwrap());
    let list = || service.list_tracks(Request::new(HealthRequest {}));
    let clip = |number| {
        service.read_clip(Request::new(ClipRequest {
            code: "123456".into(),
            number,
        }))
    };
    assert_eq!(list().await.unwrap().into_inner().tracks.len(), 90);
    assert_eq!(clip(1).await.unwrap().into_inner().data, b"test");
    assert_eq!(
        clip(90).await.unwrap().into_inner().track.unwrap().number,
        90
    );
    assert!(clip(0).await.is_err());
    assert!(clip(91).await.is_err());
    let path = dir.join("tracks/90.mp3");
    fs::remove_file(&path).unwrap();
    assert!(list().await.unwrap().into_inner().tracks.is_empty());
    assert!(clip(90).await.is_err());
    fs::write(&path, []).unwrap();
    assert!(list().await.unwrap().into_inner().tracks.is_empty());
    assert!(clip(90).await.is_err());
    fs::File::create(&path).unwrap().set_len(3_000_000).unwrap();
    assert_eq!(clip(90).await.unwrap().into_inner().data.len(), 3_000_000);
    fs::File::create(&path).unwrap().set_len(3_000_001).unwrap();
    assert!(list().await.unwrap().into_inner().tracks.is_empty());
    assert!(clip(90).await.is_err());
    fs::write(&path, b"ok").unwrap();
    assert_eq!(list().await.unwrap().into_inner().tracks.len(), 90);
    fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
#[ignore = "requires an isolated PostgreSQL database in TEST_DATABASE_URL"]
async fn postgres_catalogue_import_and_replacement() {
    let url = std::env::var("TEST_DATABASE_URL").unwrap();
    let busy = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let error = run(
        Ok(busy.local_addr().unwrap().to_string()),
        url.clone(),
        "not-a-playlist".into(),
    )
    .await
    .unwrap_err();
    assert!(error.is::<tonic::transport::Error>());
    let mut tracks = playlist::validate(entries()).unwrap();
    assert_eq!(
        database::import(&url, tracks.clone()).await.unwrap(),
        tracks
    );
    assert!(database::import(&url, vec![]).await.unwrap().is_empty());
    tracks[0].artist = "Другая группа".into();
    assert_eq!(
        database::import(&url, tracks.clone()).await.unwrap(),
        tracks
    );
}

#[tokio::test]
async fn rejects_clip_that_changed_length_after_metadata_check() {
    let source = b"abc".as_slice();
    assert!(read_exact_clip(source, 2).await.is_err());
    assert!(read_exact_clip(source, 4).await.is_err());
    assert_eq!(read_exact_clip(source, 3).await.unwrap(), source);
}
