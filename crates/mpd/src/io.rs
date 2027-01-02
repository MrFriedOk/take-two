use std::{
    fmt::{Display, Formatter},
    sync::{Arc, Mutex},
};

use crate::{
    filter::Filter,
    mpd::Window,
    picture::Picture,
    playlist::StoredPlaylist,
    song::{Song, Track},
    status::Status,
};

pub enum Event {
    Status(Status),
    State,
    Idle(IdleEvent),
    Image(Picture),
    Add(usize),
    Search(Option<Track>),
    CurrentSong(Song),
    Error(crate::mpd::Error),
}

pub enum IdleEvent {
    Mixer,
    Output,
    Playlist,
    Options,
    Player,
    StoredPlaylist,
    Partition,
    Sticker,
    Subscription,
    Message,
    Neighbor,
    Mount,
    Update,
    Database,
}

pub enum Command<'a> {
    Status,
    Play(Option<usize>),
    Stop,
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
        list: Arc<Mutex<Vec<StoredPlaylist>>>,
    },
    GetTracks {
        list: Arc<Mutex<Vec<Track>>>,
    },
    Volume(u8),
    Toggle,
    CurrentSong,
}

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
                IdleEvent::Options => write(None),
                IdleEvent::Player => write(None),
                IdleEvent::StoredPlaylist => write(None),
                IdleEvent::Partition => write(None),
                IdleEvent::Sticker => write(None),
                IdleEvent::Subscription => write(None),
                IdleEvent::Message => write(None),
                IdleEvent::Neighbor => write(None),
                IdleEvent::Mount => write(None),
                IdleEvent::Update => write(None),
                IdleEvent::Database => write(None),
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
            Event::Error(error) => write(Some(String::from("Received error from thread"))),
            Event::State => write(Some(String::from("State updated"))),
            Event::CurrentSong(_) => write(Some(String::from("Song changed"))),
        }
    }
}
