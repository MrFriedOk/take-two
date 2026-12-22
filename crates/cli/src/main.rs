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
        let out = match line {
            Ok(string) => match input(string) {
                Ok(str) => Some(str),
                Err(str) => Some(str),
            },
            Err(error) => None,
        };



        writeln!(&mut stdout, "{}",?;
    }
    Ok(())
}

fn output(line: Option<String>) -> Result<String, String> {
    let Some(line) = line else {
        return Err(String::from("unkown"));
    };
    match line {
        _ => Err(String::from("bad input!")),
    }
}
