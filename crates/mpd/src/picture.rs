use std::{borrow::Cow, num::ParseIntError, path::Path};

use serde::Serialize;
use serde_json::{json, to_string};

#[derive(Serialize, Debug)]
pub struct Picture {
    pub size: u64,
    mime_type: Option<MimeType>,
    binary: u64, //ngl i dont really know what this is
    bytes: Box<[u8]>,
    path: Box<Path>,
}

#[derive(Serialize, Debug)]
pub enum MimeType {
    Image(Image),
    Text(Text),
    Application(Application),
}

#[derive(Serialize, Debug)]
pub enum Text {
    Plain(Box<str>),
}

#[derive(Serialize, Debug)]
pub enum Application {
    Json,
}

#[derive(Serialize, Debug)]
pub enum Image {
    Png,
    Jpeg,
}

#[derive(Debug)]
pub enum PictureError {
    NoPicture,
    Serialize,
    Io(std::io::Error),
    Parse(ParseIntError),
}

impl From<std::io::Error> for PictureError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<ParseIntError> for PictureError {
    fn from(error: ParseIntError) -> Self {
        Self::Parse(error)
    }
}

impl Picture {
    pub fn new() -> Self {
        let size = 0;
        let mime_type = None;
        let binary = 0;
        let bytes: Box<[u8]> = Vec::from([1]).into_boxed_slice();
        let path: Box<Path> = Path::new("").into();
        Self {
            size,
            mime_type,
            binary,
            bytes,
            path,
        }
    }

    pub fn uri(&self) -> Cow<'_, str> {
        println!("to image source");
        self.path.to_string_lossy()
    }

    pub fn from_pairs(pairs: &Vec<(String, String)>) -> Self {
        println!("{pairs:?}");
        Self::new()
    }

    pub fn json(&self) -> Result<String, serde_json::Error> {
        let pretty = json!(&self);

        to_string(&pretty)
    }
}
