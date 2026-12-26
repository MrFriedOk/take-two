use std::{
    sync::{
        Arc,
        mpsc::{Receiver, Sender, TryRecvError, channel},
    },
    thread::{self},
};

use mpd::{idle::Idle, mpd::Mpd, song::Track, stream::Stream};
use std::sync::Mutex;
use tokio::task::yield_now;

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

    pub async fn listen(&self, addr: &str) -> std::io::Result<()> {
        self.idle.command(addr).await?;

        Ok(())
    }
}

impl Backend {
    pub fn new(tracks: Arc<Mutex<Vec<Track>>>, tx: Sender<Event>, rx: Receiver<Command>) -> Self {
        Self { tracks, tx, rx }
    }

    #[tokio::main]
    pub async fn init(&mut self, addr: &str) -> std::io::Result<()> {
        let stream = Stream::connect(addr).await?;

        let mut mpd = Mpd::new(stream, addr);

        self.load_tracks(&mut mpd).await?;

        loop {
            match self.rx.try_recv() {
                Ok(command) => match command {
                    Command::Status => {
                        println!("in");
                        let status = mpd.status().await?;
                        if let Err(error) = self.tx.send(Event::Status(status)) {
                            println!("{}", error.0);
                        };
                    }
                    Command::Play(option) => {
                        println!("in");
                        mpd.play(option).await?;
                    }
                },
                Err(error) => match error {
                    TryRecvError::Empty => {
                        yield_now().await;
                        continue;
                    }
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
