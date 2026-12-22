use std::error::Error;

use mpd::mpd::Mpd;
use mpd::stream::Stream;
use std::io::Write;
use tokio::io::AsyncWriteExt;
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    static PORT: &str = "6600";
    static IP: &str = "127.0.0.1";
    let addr: &str = &format!("{}:{}", IP, PORT);

    let mut stdout = std::io::stdout().lock();

    let stream = Stream::connect(addr, &mut stdout).await?;
    let mut mpd = Mpd::new(stream);
    let status = mpd.status().await?;

    writeln!(&mut stdout, "{status:?}")?;

    //let mut stdout = stdout();
    //stdout.write_all(b"").await?;

    Ok(())
}
