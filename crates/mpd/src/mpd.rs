use crate::stream::Stream;

struct Mpd {
    stream: Stream,
}

impl Mpd {
    pub async fn greeting() -> Result<()> {
        Ok(())
    }
}
