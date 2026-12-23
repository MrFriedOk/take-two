use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::{json, to_string};

pub struct Song {
    track: Track,
    real_uri: Box<Path>,
}

impl Song {
    pub fn from_pairs(pairs: &Vec<(String, String)>) -> Self {}

    fn first_to_track(pair: &(String, String)) -> Track {}
}

#[derive(Serialize)]
pub struct Track {
    file: Box<str>,
}

impl Track {
    pub fn from_pair(pair: &(String, String)) -> Self {
        let file: Box<str> = "".into();
        Self { file }
    }

    pub fn json(&self) -> Result<String, serde_json::Error> {
        let pretty = json!(&self);
        to_string(&pretty)
    }
}
