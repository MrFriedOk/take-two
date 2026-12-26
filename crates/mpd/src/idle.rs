use crate::stream::Stream;

pub const MIXER: &str = "mixer";
pub const OUTPUT: &str = "output";
pub const PLAYLIST: &str = "playlist";

pub struct Idle {
    subsystem: Box<str>,
    stream: Stream,
}

impl Idle {
    pub async fn new(subsystem: &str, addr: &str) -> std::io::Result<Self> {
        let subsystem = subsystem.to_string();
        let stream = Stream::connect(addr).await?;
        Ok(Self {
            subsystem: subsystem.into_boxed_str(),
            stream,
        })
    }
}
