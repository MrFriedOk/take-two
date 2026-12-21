use std::error::Error;

use mpd::mpd::Mpd;
use mpd::stream::Stream;
use tokio::io::{AsyncWriteExt, stdout};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    static PORT: &str = "6600";
    static IP: &str = "127.0.0.1";
    let addr: &str = &format!("{}:{}", IP, PORT);

    let stream = Stream::connect(addr).await?;
    let mut mpd = Mpd::new(stream);
    mpd.status().await?;

    //let mut stdout = stdout();
    //stdout.write_all(b"").await?;

    Ok(())
}
