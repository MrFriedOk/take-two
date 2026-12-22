use crate::status::Status;
use crate::stream::Stream;

pub const ACK: &str = "ACK";
pub const OK: &str = "OK";

pub struct Mpd {
    stream: Stream,
}

impl Mpd {
    pub fn new(stream: Stream) -> Self {
        Self { stream }
    }
    pub async fn status(&mut self) -> Result<Status, std::io::Error> {
        let command = "status";
        let lines = self.stream.command(command).await?;
        for line in lines.to_owned() {
            println!("{line}");
        }
        Ok(Status::from_pairs(lines))
    }
}
