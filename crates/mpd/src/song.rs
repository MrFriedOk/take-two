use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::{json, to_string};

pub struct Song {
    track: Track,
    real_uri: Box<Path>,
}

impl Song {
    pub fn from_pairs(pairs: &Vec<(String, String)>) -> Self {
        println!("{pairs:?}");
        let path_buf = PathBuf::from("s");
        let first = pairs.first().expect("should be lines here");
        Self {
            track: Track::first_to_track(first),
            real_uri: path_buf.into_boxed_path(),
        }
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
