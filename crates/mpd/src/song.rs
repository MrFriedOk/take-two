use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::{json, to_string};

pub struct Song {}

impl Song {}

#[derive(Serialize)]
pub struct Track {
    file: Box<Path>,
}

impl Track {
    pub fn from_pair(pair: &(String, String)) -> Self {
        let (_, value) = &pair;
        let file = PathBuf::from(value).into_boxed_path();
        Self { file }
    }

    pub fn json(&self) -> Result<String, serde_json::Error> {
        let pretty = json!(&self);
        to_string(&pretty)
    }
}
