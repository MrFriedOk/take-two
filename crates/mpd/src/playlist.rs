use serde::Serialize;
use serde_json::{json, to_string};

use crate::song::{Song, SongError};

#[derive(Serialize)]
pub struct Playlist {
    songs: Vec<Song>,
}

#[derive(Serialize)]
pub struct StoredPlaylist {
    name: Box<str>,
}

#[derive(Debug)]
pub enum PlaylistError {
    NoPlaying,
    Song(SongError),
}

impl Into<std::io::Error> for PlaylistError {
    fn into(self) -> std::io::Error {
        std::io::Error::other("playlist error")
    }
}

impl Playlist {
    pub fn from_list(list: &Vec<Vec<(String, String)>>) -> Result<Self, PlaylistError> {
        let mut songs = Vec::new();
        let results = list
            .iter()
            .map(|pairs| Song::from_pairs(pairs))
            .collect::<Vec<Result<Song, SongError>>>();

        for result in results {
            match result {
                Err(song_error) => match song_error {
                    _ => continue,
                },
                Ok(song) => songs.push(song),
            }
        }

        Ok(Self { songs })
    }
    pub fn json(&self) -> serde_json::Result<String> {
        let pretty = json!(&self);
        to_string(&pretty)
    }
}

impl StoredPlaylist {
    pub fn from_pairs(pairs: &Vec<(String, String)>) -> Option<Self> {
        let get = |key: &str| -> Option<String> {
            let line = pairs.iter().find(|pair| pair.0 == key);

            line.map(|pair| pair.1.clone())
        };

        let Some(name) = get("playlist") else {
            return None;
        };

        Some(Self {
            name: name.into_boxed_str(),
        })
    }

    pub fn json(&self) -> serde_json::Result<String> {
        let pretty = json!(self);
        to_string(&pretty)
    }
}
