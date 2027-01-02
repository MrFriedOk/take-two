use std::{
    sync::{
        Arc,
        mpsc::{Receiver, RecvError, Sender, TryRecvError, channel},
    },
    thread::{self},
};

use mpd::{
    idle::Idle,
    io::{Command, Event},
    mpd::Mpd,
    song::Track,
    stream::Stream,
};
use std::sync::Mutex;

pub struct Backend<'a> {
    tx: Sender<Event>,
    rx: Receiver<Command<'a>>,
    tracks: Arc<Mutex<Vec<Track>>>,
}

pub struct IdleBackend {
    idle: Idle,
}

impl IdleBackend {
    pub fn new(subsystem: &str, tx: Sender<Event>) -> Self {
        let idle = Idle::new(subsystem, tx);
        Self { idle }
    }

    pub async fn listen(&self, addr: &str) -> std::io::Result<()> {
        self.idle.command(addr).await?;

        Ok(())
    }
}

impl<'a> Backend<'a> {
    pub fn new(
        tracks: Arc<Mutex<Vec<Track>>>,
        tx: Sender<Event>,
        rx: Receiver<Command<'a>>,
    ) -> Self {
        Self { tracks, tx, rx }
    }

    #[tokio::main]
    pub async fn init(&mut self, addr: &str) -> std::io::Result<()> {
        let stream = Stream::connect(addr).await?;

        let mut mpd = Mpd::new(stream, addr);

        self.load_tracks(&mut mpd).await?;

        while let Ok(command) = self.rx.recv() {
            match command {
                Command::Status => {
                    println!("in");
                    let status = mpd.status().await?;
                    if let Err(error) = self.tx.send(Event::Status(status)) {
                        eprintln!("{}", error.0);
                    };
                }
                Command::Play(option) => {
                    mpd.play(option).await?;
                    self.send_event(Event::State);
                }
                Command::Image(yuri) => {
                    let picture = mpd
                        .picture(&yuri.to_string(), None)
                        .await
                        .expect("get picture");

                    self.send_event(Event::Image(picture));
                }
                Command::Add(yuri, position) => {
                    let lines = mpd.add(&yuri, position).await.expect("add song");
                }
                Command::Seek(interval, increase) => {
                    mpd.seek(interval, increase)
                        .await
                        .map_err(|_| std::io::Error::other("i should do real error handling"))?;
                }
                Command::Search {
                    value,
                    filter,
                    sort,
                    window,
                    case_sensitive,
                } => {
                    mpd.search(
                        &value,
                        filter,
                        None,
                        window,
                        case_sensitive,
                        false,
                        false,
                        None,
                    )
                    .await
                    .map_err(|_| std::io::Error::other("yeah i'll do this later"))?;
                }
                Command::SearchAdd {
                    value,
                    filter,
                    sort,
                    window,
                    playlist,
                    case_sensitive,
                    position,
                    name,
                } => {
                    mpd.search(
                        &value,
                        filter,
                        position,
                        window,
                        case_sensitive,
                        true,
                        playlist,
                        name,
                    )
                    .await
                    .map_err(|_| std::io::Error::other("blah blah blah"))?;
                }
                Command::GetPlaylists { list } => {
                    let playlists = mpd.stored_playlists().await?;

                    let mut arc = list.lock().expect("lock mutex");

                    for playlis in playlists {
                        arc.push(playlis);
                    }
                }
                Command::GetTracks { list } => {}
                Command::Volume(volume) => {
                    mpd.volume(None, false, true, Some(volume))
                        .await
                        .map_err(|_| std::io::Error::other("well i was doing pretty good"))?;
                }
                Command::Toggle => {
                    mpd.toggle()
                        .await
                        .map_err(|_| std::io::Error::other("toggle"))?;
                    self.send_event(Event::State);
                }
                Command::Stop => {
                    mpd.stop()
                        .await
                        .map_err(|_| std::io::Error::other("stop"))?;
                    self.send_event(Event::State);
                }
                Command::CurrentSong => {
                    let song = mpd
                        .current_song()
                        .await
                        .map_err(|_| std::io::Error::other("song error idk"))?;
                    self.send_event(Event::CurrentSong(song));
                }
            };
        }

        Err(std::io::Error::other("backend loop broke"))
    }

    async fn load_tracks(&mut self, mpd: &mut Mpd<'_>) -> std::io::Result<()> {
        let tracks = mpd.listall().await?;

        let mut destination = self.tracks.lock().expect("lock mutex");

        for track in tracks {
            destination.push(track);
        }

        Ok(())
    }

    fn send_event(&self, event: Event) {
        if let Err(error) = self.tx.send(event) {
            eprintln!("{}", error.0);
        }
    }
}
