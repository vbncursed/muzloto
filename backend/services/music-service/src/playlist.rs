use game_api::v1::Track;
use std::{
    fs,
    io::{self, ErrorKind},
    path::Path,
};

pub const COUNT: usize = 90;
pub const MAX_BYTES: u64 = 3_000_000;

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub number: u32,
    pub artist: String,
    pub title: String,
    pub file: String,
    pub start_seconds: u32,
    pub duration_seconds: u32,
}

pub fn load(dir: &Path) -> io::Result<Vec<Track>> {
    let data = fs::read(dir.join("playlist.json"))?;
    validate(serde_json::from_slice(&data)?)
}

pub fn validate(mut entries: Vec<Entry>) -> io::Result<Vec<Track>> {
    if entries.len() != COUNT {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "expected exactly 90 tracks",
        ));
    }
    entries.sort_by_key(|e| e.number);
    entries
        .into_iter()
        .zip(1..)
        .map(|(entry, number)| entry.track(number))
        .collect()
}

impl Entry {
    fn track(self, number: u32) -> io::Result<Track> {
        if self.number != number
            || self.file != format!("{number:02}.mp3")
            || self.title.trim().is_empty()
            || self.artist.trim().is_empty()
            || self.duration_seconds == 0
            || self
                .start_seconds
                .checked_add(self.duration_seconds)
                .is_none()
        {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("invalid track {number}"),
            ));
        }
        Ok(Track {
            number,
            artist: self.artist,
            title: self.title,
            file: self.file,
            start_seconds: self.start_seconds,
            duration_seconds: self.duration_seconds,
        })
    }
}

pub fn available(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|info| valid_file(&info))
}

pub fn valid_file(info: &fs::Metadata) -> bool {
    info.is_file() && (1..=MAX_BYTES).contains(&info.len())
}
