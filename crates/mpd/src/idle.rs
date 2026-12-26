use std::{thread::sleep, time::Duration};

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
        loop {
            let Ok(mut stream) = Stream::connect(addr).await else {
                sleep(Duration::from_secs(2));
                continue;
            };

            let command = &*format!("idle {}", self.subsystem);

            let lines = stream.command(command, addr).await?;
        }
    }
}
