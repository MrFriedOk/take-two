use std::error::Error;

use crate::status::Status;
use crate::stream::Stream;

pub const ACK: &str = "ACK";
pub const OK: &str = "OK";

pub enum StatusError {
    None,
}

pub enum VolError {
    NoPlaying
}

pub struct Mpd {
    stream: Stream,
    //status: Status,
}

pub struct Volume(u8);

impl Volume {
    pub fn from_pair(pair: &(String, String)) -> Option<u8> {}
}

impl Mpd {
    pub fn new(stream: Stream) -> Self {
        //let status = Status::from(&stream.command())
        Self { stream }
    }
    pub async fn status(&mut self) -> Result<Status, Box<dyn Error>> {
        static COMMAND: &str = "status";

        let lines = self.stream.command(COMMAND).await?;

        let status = Status::from_pairs(&lines);

        status.ok_or(ACK.into())
    }

    pub async fn getvol(&mut self) -> Result<u8, std::io::Error> {
        static COMMAND: &str = "getvol";

        let lines = self.stream.command(COMMAND).await?;

        let vol = lines
            .iter()
            .find(|(key, value)| !key.is_empty() || !value.is_empty());

        let Some(keyed) = vol else {return Err(VolError::NoPlaying.into())}

        Ok(1)
    }

    pub async fn vol(&mut self) -> Result<(), std::io::Error> {
        static COMMAND: &str = "status";

        Ok(())
    }
}
