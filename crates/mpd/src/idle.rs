use std::{sync::mpsc::Sender, thread::sleep, time::Duration};

use tokio::task::yield_now;

use crate::{
    io::{Event, IdleEvent},
    stream::Stream,
};

pub const MIXER: &str = "mixer";
pub const OUTPUT: &str = "output";
pub const PLAYLIST: &str = "playlist";
pub const PLAYER: &str = "player";
pub const UPDATE: &str = "update";
pub const DATABASE: &str = "database";
pub const OPTIONS: &str = "options";
pub const STORED_PLAYLIST: &str = "stored_playlist";
pub const PARTITION: &str = "partition";
pub const STICKER: &str = "sticker";
pub const SUBSCRIPTION: &str = "subscription";
pub const MESSAGE: &str = "message";
pub const NEIGHBOR: &str = "neighbor";
pub const MOUNT: &str = "mount";

pub struct Idle {
    subsystem: Box<str>,
    tx: Sender<Event>,
}

impl Idle {
    pub fn new(subsystem: &str, tx: Sender<Event>) -> Self {
        let subsystem = subsystem.to_string();
        Self {
            subsystem: subsystem.into_boxed_str(),
            tx,
        }
    }

    pub async fn command(&self, addr: &str) -> std::io::Result<()> {
        let send = |event: Event| {
            let result = self.tx.send(event);

            match result {
                Ok(()) => (),
                Err(send_error) => eprintln!("{send_error}"),
            }
        };

        let command = &*format!("idle {}", self.subsystem);

        let mut stream = Stream::connect(addr).await?;

        while let Ok(lines) = stream.idle(command).await {
            for line in lines {
                let (key, value) = line;
                match &*value {
                    MIXER => send(Event::Idle(IdleEvent::Mixer)),
                    PLAYER => send(Event::Idle(IdleEvent::Player)),
                    _ => continue,
                };
            }
        }

        //while let Ok(pairs) = stream.command(command, addr).await {
        //    match &*pairs.first().expect("should have been a thing here").0 {
        //        MIXER => println!("d"),
        //        _ => (),
        //    }
        //}
        Err(std::io::Error::other("idle command loop broke"))
    }
}
