use serde::Serialize;

use crate::song::{Song, SongError};

#[derive(Serialize)]
pub struct Playlist {
    name: Box<str>,
    songs: Option<Vec<Song>>,
}

#[derive(Debug)]
enum PlaylistError {
    NoPlaying,
    Song(SongError),
}

impl Into<std::io::Error> for PlaylistError {
    fn into(self) -> std::io::Error {
        std::io::Error::other("playlist error")
    }
}

impl Playlist {
    fn from_list(list: &Vec<Vec<(String, String)>>) -> Result<Self, PlaylistError> {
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
