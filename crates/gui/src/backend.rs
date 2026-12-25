use std::sync::{
    Arc,
    mpsc::{Receiver, Sender, channel},
};

use mpd::{mpd::Mpd, song::Track, stream::Stream};

use crate::gui::{Command, Event};

pub struct Backend {
    tx: Sender<Event>,
    rx: Receiver<Command>,
    tracks: Arc<Vec<Track>>,
}

impl Backend {
    pub fn new(tracks: Arc<Vec<Track>>, tx: Sender<Event>, rx: Receiver<Command>) -> Self {
        Self { tracks, tx, rx }
    }

    #[tokio::main]
    pub async fn init(&self) -> std::io::Result<()> {
        static ADDR: &str = "127.0.0.1:6600";

        let stream = Stream::connect(&ADDR).await?;

        let mpd = Mpd::new(stream, ADDR);
        println!("hello from thread2 idk");

        Ok(())
    }

    async fn load_tracks(&mut self) {}
}
