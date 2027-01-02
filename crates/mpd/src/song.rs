use std::{num::ParseIntError, path::{Path, PathBuf}, sync::mpsc::{Receiver, Sender}};

use directories::BaseDirs;
use serde::Serialize;
use serde_json::{json, to_string, to_string_pretty};

use crate::{io::{Command, Event}, mpd::Mpd, picture::Picture};

#[derive(Serialize,Debug)]
#[serde(rename_all = "PascalCase")]
pub struct Song {
    #[serde(rename = "snake_case")]
    #[serde(flatten)]
    file: Track,
    real_uri: Option<Box<Path>>,
    last_modified: Option<Box<str>>,
    added: Option<Box<str>>,
    format: Option<Box<str>>,
    pub artist: Option<Box<str>>,
    album_artist: Option<Box<str>>,
    pub title: Option<Box<str>>,
    pub album: Option<Box<str>>,
    track: Option<u32>,
    date: Option<Box<str>>,
    genre: Option<Box<str>>,
    disc: Option<u32>,
    time: Option<u32>,
    duration: Option<f32>,
    pos: Option<f32>,
    id: Option<u32>
}

#[derive(Debug)]
pub enum SongError {
    Parse(ParseIntError),
    Io(std::io::Error),
    Empty,
}

impl From<std::io::Error> for SongError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl Song {
    pub fn build_real_uri(&mut self) -> std::io::Result<()> {
        //let base = BaseDirs::new().expect("you don't have a normal filesystem or something idk");
        
        let split = self.file.file.split("/").collect::<Vec<&str>>();

        println!("{split:?}");

        Ok(())
    }
    pub fn from_pairs(pairs: &Vec<(String, String)>) -> Result<Self,SongError> {
        let get = |key_ref: &str| -> Option<String> {pairs.iter().find(|(key, _)| key == key_ref).map(|ok| ok.1.clone())};

        let first = pairs.first().expect("should be lines here"); //redundant
        //*looking*, but it's FIIIIIIIIIIIINEEE
        let path_buf = get("RealUri").map(|string |PathBuf::from(string));
        let real_uri= path_buf.map(|path_buf| path_buf.into_boxed_path());
        let last_modified = get("Last-Modified").map(|string| string.into_boxed_str());
        let added = get("Added").map(|string|string.into_boxed_str());
        let format = get("Format").map(|string| string.into_boxed_str());
        let artist = get("Artist").map(|string| string.into_boxed_str());
        let album_artist = get("AlbumArtist").map(|string| string.into_boxed_str());
        let title = get("Title").map(|string| string.into_boxed_str());
        let album = get("Album").map(|string| string.into_boxed_str());
        let track = get("Track").map(|string| string.parse().unwrap());
        let date = get("Date").map(|string| string.into_boxed_str());
        let genre = get("Genre").map(|string| string.into_boxed_str());
        let disc = get("Disc").map(|string| string.parse().unwrap());
        let time = get("Time").map(|string| string.parse().unwrap());
        let duration = get("Duration").map(|string| string.parse().unwrap());
        let pos = get("Pos").map(|string| string.parse().unwrap());
        let id = get("Id").map(|string| string.parse().unwrap()); 

        Ok(
        Self {
            file: Track::first_to_track(first),
            real_uri,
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
