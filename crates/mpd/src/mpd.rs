use core::error;
use std::borrow::Cow;
use std::fmt::{Display, Formatter};
use std::num::ParseIntError;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::{json, to_string, to_string_pretty};

use crate::song::{self, Song, SongError, Track};
use crate::status::{State, Status};
use crate::stream::Stream;

pub const ACK: &str = "ACK";
pub const OK: &str = "OK";

impl Display for Event {
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        let mut write = |option: Option<String>| -> std::fmt::Result {
            let arg = &*option.unwrap_or_default();
            writeln!(formatter, "Event: {arg}")
        };

        match self {
            Event::Status(status) => write(status.json().ok()),
            Event::Idle(idle_event) => match idle_event {
                IdleEvent::Mixer => write(None),
                IdleEvent::Output => write(None),
                IdleEvent::Playlist => write(None),
            },
            Event::Image(picture) => write(Some(picture.size.to_string())),
            Event::Add(id) => write(Some(id.to_string())),
        }
    }
}

pub enum Command {
    Status,
    Play(Option<usize>),
    Image(Box<str>),
    Add(Box<str>, Option<u64>),
}

pub enum Event {
    Status(Status),
    Idle(IdleEvent),
    Image(Picture),
    Add(u64),
}

pub enum IdleEvent {
    Mixer,
    Output,
    Playlist,
}

pub enum StatusError {
    None,
}

pub enum VolError {
    NoPlaying,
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

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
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

pub enum Error {
    NoPlaying,
    Io(std::io::Error),
}

pub struct Mpd<'a> {
    stream: Stream,
    //status: Status,
    addr: &'a str,
}

#[derive(Serialize, Debug)]
pub struct Picture {
    size: u64,
    mime_type: Option<MimeType>,
    binary: u64, //ngl i dont really know what this is
    bytes: Box<[u8]>,
    path: Box<Path>,
}

pub struct Volume(u8);

#[derive(Serialize)]
pub struct Playlist {
    songs: Vec<Song>,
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
            .map(|pairs| -> Result<Song, SongError> { Song::from_pairs(pairs) })
            .collect::<Vec<Result<Song, SongError>>>();

        for result in results {
            match result {
                Err(song_error) => match song_error {
                    SongError::Empty => continue,
                    SongError::NoPlaying => return Err(PlaylistError::NoPlaying),
                    SongError::Io(error) => continue,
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

impl Volume {
    pub fn from_pair(pair: &(String, String)) -> Result<u8, ParseIntError> {
        pair.1.parse()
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

impl<'a> Mpd<'a> {
    pub fn new(stream: Stream, addr: &'a str) -> Self {
        Self { stream, addr }
    }

    pub async fn next(&mut self) -> std::io::Result<()> {
        static COMMAND: &str = "next";

        self.stream.command(COMMAND, &self.addr).await?;

        Ok(())
    }

    pub async fn prev(&mut self) -> std::io::Result<()> {
        static COMMAND: &str = "previous";

        self.stream.command(COMMAND, &self.addr).await?;

        Ok(())
    }

    pub async fn update(&mut self, arg: Option<&str>) -> std::io::Result<()> {
        static COMMAND: &str = "update";

        let arg = arg.unwrap_or_default();

        let command = format!("{COMMAND} {arg}");

        self.stream.command(&command, &self.addr).await?;

        Ok(())
    }

    pub async fn playlist(&mut self) -> std::io::Result<Playlist> {
        static COMMAND: &str = "playlistinfo";
        static SEPERATOR: &str = "Id";

        let lines = self
            .stream
            .command_seperated(COMMAND, &self.addr, SEPERATOR)
            .await?;

        let playlist = Playlist::from_list(&lines);
        match playlist {
            Ok(playlist) => return Ok(playlist),
            Err(_) => return Err(std::io::Error::other("song error")),
        }
    }

    pub async fn add(&mut self, uri: &str, position: Option<u64>) -> std::io::Result<u64> {
        static COMMAND: &str = "add";
        let position = position.unwrap_or_default();

        println!("{position}");

        let command = format!("{COMMAND} {uri} {position}");

        let lines = self.stream.command(&command, &self.addr).await?;

        println!("{lines:?}");

        if let Some(id) = lines.first() {
            Ok(id
                .1
                .parse::<u64>()
                .map_err(|error| std::io::Error::other(error))?)
        } else {
            Err(std::io::Error::other("how did this even happen?"))
        }
    }

    pub async fn song(&mut self, arg: &str) -> Result<Song, SongError> {
        todo!()
    }

    pub async fn seek(&mut self, interval: f64, increase: bool) -> Result<(), SongError> {
        static COMMAND: &str = "seekcur";

        let sign = if increase { '+' } else { '-' };

        let command = &*format!("{COMMAND} {sign}{interval}");

        self.stream.command(command, &self.addr).await?;

        Ok(())
    }

    pub async fn picture(
        &mut self,
        arg: &str,
        offset: Option<&str>,
    ) -> Result<Picture, PictureError> {
        static READ_PIC: &str = "readpicture";
        static ALBUM_ART: &str = "albumart";

        let offset = match offset {
            None => 0,
            Some(str) => str.parse()?,
        };

        let read_pic = format!("{READ_PIC} {arg} {offset}");
        let album_art = format!("{ALBUM_ART} {arg} {offset}");

        let picture = match self.stream.command(&read_pic, &self.addr).await {
            Ok(pairs) => Picture::from_pairs(&pairs),
            Err(_) => match self.stream.command(&album_art, &self.addr).await {
                Ok(pairs) => Picture::from_pairs(&pairs),
                Err(_) => return Err(PictureError::NoPicture),
            },
        };

        Ok(picture)
    }

    pub async fn current_song(&mut self) -> Result<Song, SongError> {
        static COMMAND: &str = "currentsong";

        let lines = self.stream.command(COMMAND, &self.addr).await?;

        let song = Song::from_pairs(&lines)?;

        Ok(song)
    }

    pub async fn stop(&mut self) -> std::io::Result<()> {
        static COMMAND: &str = "stop";

        self.stream.command(COMMAND, &self.addr).await?;

        Ok(())
    }

    pub async fn status(&mut self) -> std::io::Result<Status> {
        static COMMAND: &str = "status";

        let lines = self.stream.command(COMMAND, &self.addr).await?;

        let status = Status::from_pairs(&lines);

        status.ok_or(std::io::Error::other("couldn't get status"))
    }

    pub async fn getvol(&mut self) -> Result<u8, String> {
        static COMMAND: &str = "getvol";

        let lines = self
            .stream
            .command(COMMAND, &self.addr)
            .await
            .expect("getvol");

        let vol = lines
            .iter()
            .find(|(key, value)| !key.is_empty() || !value.is_empty());

        let Some(keyed) = vol else {
            return Err(String::from("no volume"));
        };

        let Ok(result) = Volume::from_pair(keyed) else {
            return Err(String::from("failed to getvol"));
        };

        Ok(result)
    }

    pub async fn volume(&mut self, interval: u8, increase: bool) -> Result<String, String> {
        static COMMAND: &str = "volume";

        let delta = {
            if increase {
                interval as i8
            } else {
                -(interval as i8)
            }
        };

        let command = format!("{} {}", COMMAND, delta);

        self.stream.command(&command, &self.addr).await;

        let vol = self.getvol().await?;

        Ok(vol.to_string())
    }

    pub async fn play(&mut self, index: Option<usize>) -> std::io::Result<()> {
        static COMMAND: &str = "play";

        let arg = match index {
            Some(index) => &*index.to_string(),
            None => "",
        };

        let command = format!("{COMMAND}{}", arg);

        self.stream.command(&command, &self.addr).await?;

        Ok(())
    }

    pub async fn toggle(&mut self) -> Result<(), Error> {
        static COMMAND: &str = "pause";

        if self.status().await.expect("couldn't get state").state == State::Stop {
            return Err(Error::NoPlaying);
        };

        self.stream
            .command(COMMAND, &self.addr)
            .await
            .map(|_| ())
            .map_err(|error| Error::from(error))
    }

    pub async fn listall(&mut self) -> std::io::Result<Vec<Track>> {
        static COMMAND: &str = "listall";

        let command = self.stream.command(COMMAND, &self.addr).await?;

        let tracks = command
            .iter()
            .map(|pair| Track::from_pair(pair))
            .collect::<Vec<Track>>();

        Ok(tracks)
    }
}
