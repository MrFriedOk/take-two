use std::{sync::mpsc::Sender, thread::sleep, time::Duration};

use tokio::task::yield_now;

use crate::stream::Stream;

pub const MIXER: &str = "mixer";
pub const OUTPUT: &str = "output";
pub const PLAYLIST: &str = "playlist";

pub struct Idle<T> {
    subsystem: Box<str>,
    tx: Sender<T>,
}

impl<T> Idle<T> {
    pub fn new(subsystem: &str, tx: Sender<T>) -> Self {
        let subsystem = subsystem.to_string();
        Self {
            subsystem: subsystem.into_boxed_str(),
            tx,
        }
    }

    pub async fn command(&self, addr: &str) -> std::io::Result<()> {
        let command = &*format!("idle {}", self.subsystem);

        let mut stream = Stream::connect(addr).await?;

        while let Ok(pairs) = stream.command(command, addr).await {
            match &*pairs.first().expect("should have been a thing here").0 {
                MIXER => println!("d"),
                _ => (),
            }
        }
        Err(std::io::Error::other("command loop broke"))
    }
}
