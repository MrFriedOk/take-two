use std::{
    sync::{
        Arc,
        mpsc::{Receiver, Sender, TryRecvError, channel},
    },
    thread,
};

use mpd::{idle::Idle, mpd::Mpd, song::Track, stream::Stream};
use std::sync::Mutex;

use crate::gui::{Command, Event};

pub struct Backend {
    tx: Sender<Event>,
    rx: Receiver<Command>,
    tracks: Arc<Mutex<Vec<Track>>>,
}

pub struct IdleBackend {
    idle: Idle,
    tx: Sender<Event>,
}

impl IdleBackend {
    pub fn new(idle: Idle, tx: Sender<Event>) -> Self {
        Self { idle, tx }
    }

    pub fn listen(&self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Backend {
    pub fn new(tracks: Arc<Mutex<Vec<Track>>>, tx: Sender<Event>, rx: Receiver<Command>) -> Self {
        Self { tracks, tx, rx }
    }

    #[tokio::main]
    pub async fn init(&mut self) -> std::io::Result<()> {
        static ADDR: &str = "127.0.0.1:6600";

        let stream = Stream::connect(&ADDR).await?;

        let mut mpd = Mpd::new(stream, ADDR);

        self.load_tracks(&mut mpd).await?;

        loop {
            match self.rx.try_recv() {
                Ok(command) => match command {
                    Command::Status => {
                        let status = mpd.status().await?;
                        if let Err(error) = self.tx.send(Event::Status(status)) {
                            println!("{}", error.0);
                        };
                    }
                    Command::Play(option) => {
                        mpd.play(option).await?;
                    }
                },
                Err(error) => match error {
                    TryRecvError::Empty => continue,
                    TryRecvError::Disconnected => {
                        return Err(std::io::Error::other("disconnected"));
                    }
                },
            }
        }
    }

    async fn load_tracks(&mut self, mpd: &mut Mpd<'_>) -> std::io::Result<()> {
        let tracks = mpd.listall().await?;

        let mut destination = self.tracks.lock().expect("lock mutex");

        for track in tracks {
            destination.push(track);
        }

        Ok(())
    }
}
