use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::{json, to_string};

#[derive(Serialize)]
pub struct Song {
    track: Track,
    real_uri: Box<Path>,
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
