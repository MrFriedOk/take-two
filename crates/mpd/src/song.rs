use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::{json, to_string};

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct Song {
    #[serde(rename = "snake_case")]
    #[serde(flatten)]
    file: Track,
    real_uri: Box<Path>,
    last_modified: Box<str>,
    added: Box<str>,
    format: Box<str>,
    artist: Box<str>,
    album_artist: Box<str>,
    title: Box<str>,
    album: Box<str>,
    track: u32,
    date: Box<str>,
    genre: Box<str>,
    disc: u32,
    time: u32,
    duration: f32,
    pos: f32,
    id: u32
}

impl Song {
    pub fn from_pairs(pairs: &Vec<(String, String)>) -> Self {
        let get = |key_ref: &str| pairs.iter().find(|(key, _)| key == key_ref).expect("should be a line here").1.clone();

        let first = pairs.first().expect("should be lines here"); //redundant
        //*looking*, but it's FIIIIIIIIIIIINEEE
        let path_buf = PathBuf::from(get("RealUri"));
        Self {
            track: Track::first_to_track(first),
            real_uri: path_buf.into_boxed_path(),
        }
    }

    pub fn json(&self) -> serde_json::Result<String> {
        let pretty = json!(&self);

        to_string(&pretty)
    }
}

#[derive(Serialize)]
pub struct Track {
    file: Box<str>,
}

impl Track {
    pub fn from_pair(pair: &(String, String)) -> Self {
        let file = pair.1.clone().into_boxed_str();
        Self { file }
    }

    pub fn json(&self) -> Result<String, serde_json::Error> {
        let pretty = json!(&self);
        to_string(&pretty)
    }

    fn first_to_track(pair: &(String, String)) -> Self {
        let file = pair.1.clone().into_boxed_str();
        Self { file }
    }
}
