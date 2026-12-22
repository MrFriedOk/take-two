use std::error::Error;

use crate::status::Status;
use crate::stream::Stream;

pub const ACK: &str = "ACK";
pub const OK: &str = "OK";

pub enum StatusError {
    None,
}

pub struct Mpd {
    stream: Stream,
}

impl Mpd {
    pub fn new(stream: Stream) -> Self {
        Self { stream }
    }
    pub async fn status(&mut self) -> Result<Status, Box<dyn Error>> {
        let command = "status";
        let lines = self.stream.command(command).await?;
        for line in lines.to_owned() {
            println!("{line}");
        }
        let Some(status) = Status::from_pairs(lines) else {
            return Err(StatusError::None);
        };
        Ok(status)
    }
}
