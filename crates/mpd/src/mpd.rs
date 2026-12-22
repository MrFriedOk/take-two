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
    //status: Status,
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

        Ok(1)
    }

    pub async fn vol(&mut self) -> Result<(), std::io::Error> {
        static COMMAND: &str = "status";

        Ok(())
    }
}
