use std::fmt::{Display, Formatter};
use std::num::ParseIntError;
use std::sync::{Arc, Mutex};

use serde::Serialize;
use serde_json::{json, to_string};

use crate::config::Config;
use crate::filter::{Filter, FilterOption, Operator};
use crate::picture::{Picture, PictureError};
use crate::song::{self, Song, SongError, Track};
use crate::status::{State, Status};
use crate::stream::Stream;
use crate::tag::Tag;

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
            Event::Search(result) => {
                if let Some(result) = result {
                    write(Some(result.json().map_err(|_| std::fmt::Error::default())?))
                } else {
                    write(Some(String::from("Playlist updated")))
                }
            }
        }
    }
}

pub enum Command<'a> {
    Status,
    Play(Option<usize>),
    Image(Box<str>),
    Add(Box<str>, Option<usize>),
    Seek(f64, bool),
    Search {
        value: String,
        filter: Option<Filter<'a>>,
        sort: Option<char>,
        window: Option<Window>,
        case_sensitive: bool,
    },
    SearchAdd {
        value: String,
        filter: Option<Filter<'a>>,
        sort: Option<char>,
        position: Option<usize>,
        window: Option<Window>,
        playlist: bool,
        case_sensitive: bool,
        name: Option<&'a str>,
    },
    GetPlaylists {
        list: Arc<Mutex<Vec<Playlist>>>,
    },
}

pub struct Window {
    start: usize,
    end: usize,
}

pub enum WindowError {
    Invalid,
}

impl Window {
    pub fn new(start: usize, end: usize) -> Result<Self, WindowError> {
        if start >= end {
            return Err(WindowError::Invalid);
        };
        Ok(Self { start, end })
    }

    pub fn string(&self) -> String {
        format!("{}:{}", self.start, self.end)
    }
}

pub enum Event {
    Status(Status),
    Idle(IdleEvent),
    Image(Picture),
    Add(usize),
    Search(Option<Track>),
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

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

pub enum Error {
    NoPlaying,
    Io(std::io::Error),
    BadInput,
}

pub struct Mpd<'a> {
    stream: Stream,
    //status: Status,
    addr: &'a str,
}

pub enum ConfigKind {
    Music,
    Playlist,
    Pcre,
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

impl Volume {
    pub fn from_pair(pair: &(String, String)) -> Result<u8, ParseIntError> {
        pair.1.parse()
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

    pub async fn stored_playlists(&mut self) -> std::io::Result<Vec<Playlist>> {
        static COMMAND: &str = "listplaylists";
        static SEPERATOR: &str = "Last-Modified";

        let lines = self
            .stream
            .command_seperated(COMMAND, &self.addr, SEPERATOR)
            .await?;

        println!("{lines:?}");

        //let playlists = lines
        //    .iter()
        //    .map(|list| Playlist::from_list(list))
        //    .collect::<Vec<Playlist>>();

        let playlists = Vec::new();

        Ok(playlists)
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

    pub async fn add(&mut self, uri: &str, position: Option<usize>) -> std::io::Result<usize> {
        static COMMAND: &str = "add";
        let position = position.unwrap_or_default();

        println!("{position}");

        let command = format!("{COMMAND} {uri} {position}");

        let lines = self.stream.command(&command, &self.addr).await?;

        println!("{lines:?}");

        if let Some(id) = lines.first() {
            Ok(id
                .1
                .parse::<usize>()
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

    pub async fn search(
        &mut self,
        value: &str,
        filter: Option<Filter<'_>>,
        position: Option<usize>,
        window: Option<Window>,
        case_sensitive: bool,
        add: bool,
        addpl: bool,
        name: Option<&str>,
    ) -> Result<Vec<Song>, Error> {
        static SEPRATOR: &str = "duration";

        if addpl && !add {
            return Err(Error::BadInput);
        };

        if addpl && case_sensitive {
            return Err(Error::BadInput);
        };

        if addpl && name.is_none() {
            return Err(Error::BadInput);
        };

        let command = if case_sensitive { "find" } else { "search" };

        let add = if add { "add" } else { "" };

        let pl = if addpl { "pl" } else { "" };

        let window = match window {
            None => "",
            Some(window) => &window.string(),
        };

        let mut command = format!("{command}{add}{pl}");

        let filter = match filter {
            Some(filter) => filter,
            None => Filter {
                option: FilterOption::Tag(Tag::Any),
                operator: Operator::Contains,
                value,
            },
        };

        command.push_str(&format!(" {}", filter.string()));

        if let Some(name) = name
            && addpl
        {
            command.push_str(&format!(" {name}"));
        }

        command.push_str(window);

        if let Some(position) = position {
            command.push_str(&format!(" {position}"));
        }

        let lines = self
            .stream
            .command_seperated(&command, &self.addr, SEPRATOR)
            .await?;

        let mut destination: Vec<Song> = Vec::new();

        build_songs(lines, &mut destination);

        Ok(destination)
    }

    pub async fn delete(
        &mut self,
        id: Option<usize>,
        position: Option<usize>,
        window: Option<Window>,
    ) -> Result<(), Error> {
        if position.is_some() && window.is_some() {
            return Err(Error::BadInput);
        };

        let mut args = String::new();

        if id.is_none() {
            let selector = match position {
                Some(position) => position.to_string(),
                None => match window {
                    Some(window) => window.string(),
                    None => return Err(Error::BadInput),
                },
            };
            args = selector
        };

        let command = match id {
            Some(id) => &format!("deleteid {id}"),
            None => &format!("delete {args}"),
        };

        println!("{command}");

        Ok(())
    }

    pub async fn show_config(
        &mut self,
        config: ConfigKind,
    ) -> Result<Config, crate::config::Error> {
        //'a: {
        //idk why i didn't delete this
        //    static COMMAND: &str = "config";

        //    let attribute = match config {
        //        ConfigKind::Music => "music_directory",
        //        ConfigKind::Playlist => "playlist_directory",
        //        ConfigKind::Pcre => "pcre",
        //    };

        //    let command = format!("{COMMAND}");

        //    let lines = self.stream.command(&command, &self.addr).await?;
        //}

        let config = Config::new()?;

        Ok(config)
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

fn build_songs(separated: Vec<Vec<(String, String)>>, destination: &mut Vec<Song>) {
    let songs = separated
        .iter()
        .map(|pairs| -> Result<Song, SongError> { Song::from_pairs(pairs) })
        .collect::<Vec<Result<Song, SongError>>>();
    for song_result in songs {
        if let Ok(mut song) = song_result {
            song.build_real_uri();
            destination.push(song)
        } else {
            //println!("failed");
            continue;
        }
    }
}
