use std::{path::{Path, PathBuf}, sync::mpsc::{Receiver, Sender}};

use serde::Serialize;
use serde_json::{json, to_string, to_string_pretty};

use crate::{mpd::{Command, Event, Mpd}, picture::Picture};

#[derive(Serialize,Debug)]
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

#[derive(Debug)]
pub enum SongError {
    NoPlaying,
    Io(std::io::Error),
    Empty,
}

impl From<std::io::Error> for SongError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl Song {
    pub fn from_pairs(pairs: &Vec<(String, String)>) -> Result<Self, SongError> {
        if pairs.is_empty() {
            return Err(SongError::Empty)
        };
    
        let get = |key_ref: &str| -> Result<String, SongError> {pairs.iter().find(|(key, _)| key == key_ref).ok_or(SongError::NoPlaying).map(|ok| ok.1.clone())};

        let first = pairs.first().expect("should be lines here"); //redundant
        //*looking*, but it's FIIIIIIIIIIIINEEE
        let path_buf = PathBuf::from(get("RealUri")?);
        let last_modified = get("Last-Modified")?.into_boxed_str();
        let added = get("Added")?.into_boxed_str();
        let format = get("Format")?.into_boxed_str();
        let artist = get("Artist")?.into_boxed_str();
        let album_artist = get("AlbumArtist")?.into_boxed_str();
        let title = get("Title")?.into_boxed_str();
        let album = get("Album")?.into_boxed_str();
        let track = get("Track")?.parse().expect("should have been an id");
        let date = get("Date")?.into_boxed_str();
        let genre = get("Genre")?.into_boxed_str();
        let disc = get("Disc")?.parse().expect("should have been an id");
        let time = get("Disc")?.parse().expect("should have been a valid time");
        let duration = get("Disc")?.parse().expect("should have been a valid time");
        let pos = get("Pos")?.parse().expect("should have been a valid time");
        let id = get("Id")?.parse().expect("should have been an id");
        Ok(
        Self {
            file: Track::first_to_track(first),
            real_uri: path_buf.into_boxed_path(),
            last_modified,
            added,
            format,
            artist,
            album_artist,
            title,
            album,
            track,
            date,
            genre,
            disc,
            time,
            duration,
            pos,
            id
        })
    }

    pub fn json(&self) -> serde_json::Result<String> {
        let pretty = json!(&self);

        to_string(&pretty)
    }
}

#[derive(Serialize, Debug)]
pub struct Track {
    pub file: Box<str>,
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

    pub fn to_song(&self) {
        
    }

    fn real_uri(&self) -> Box<str> {
        let file = self.file.clone();

        String::from(format!("{file}")).into_boxed_str()
    }

    pub fn image(&self, tx: &Sender<Command>, rx: &Receiver<Event>) -> Option<Picture> {
        let path = self.real_uri();
        println!("{path}");
       match tx.send(Command::Image(path)) {
            Ok(()) => println!("OK"),
            Err(error) => eprintln!("{error}"),
        }

        match rx.recv() {
            Ok(event) => match event {
                Event::Image(picture) => return Some(picture),
                _ => eprintln!("somehow didn't get image back"),
            }
            Err(error) => eprintln!("{error}")
        };

        None
    }
}
