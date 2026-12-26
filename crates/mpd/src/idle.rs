use std::{thread::sleep, time::Duration};

use tokio::task::yield_now;

use crate::stream::Stream;

pub const MIXER: &str = "mixer";
pub const OUTPUT: &str = "output";
pub const PLAYLIST: &str = "playlist";

pub struct Idle {
    subsystem: Box<str>,
}

impl Idle {
    pub fn new(subsystem: &str) -> Self {
        let subsystem = subsystem.to_string();
        Self {
            subsystem: subsystem.into_boxed_str(),
        }
    }

    pub async fn command(&self, addr: &str) -> std::io::Result<()> {
        let command = &*format!("idle {}", self.subsystem);
        loop {
            let Ok(mut stream) = Stream::connect(addr).await else {
                yield_now().await;
                continue;
            };

            match stream.command(command, addr).await {
                Ok(lines) => println!("{lines:?}"),
                Err(_) => break,
            };
        }
        Err(std::io::Error::other("command loop broke"))
    }
}
