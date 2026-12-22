use std::{error::Error, io::BufRead};

use mpd::mpd::Mpd;
use mpd::stream::Stream;
use std::io::{Write, stdin};
use tokio::io::AsyncWriteExt;
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    static PORT: &str = "6600";
    static IP: &str = "127.0.0.1";
    let addr: &str = &format!("{}:{}", IP, PORT);

    let mut stdout = std::io::stdout().lock();
    let mut buffer = String::new();
    let mut stdin = stdin().lock();

    let stream = Stream::connect(addr, &mut stdout).await?;
    let mut mpd = Mpd::new(stream);

    for line in stdin.lines() {
        println!("hi");
    }

    Ok(())
}
