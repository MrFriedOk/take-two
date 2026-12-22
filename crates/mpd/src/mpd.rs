use crate::stream::Stream;

pub struct Mpd {
    stream: Stream,
}

impl Mpd {
    pub fn new(stream: Stream) -> Self {
        Self { stream }
    }
    pub async fn status(&mut self) -> Result<(), std::io::Error> {
        let command = "status";
        self.stream.command(command).await?;
        Ok(())
    }
}
