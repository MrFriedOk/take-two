use std::{error::Error, io::BufRead};

use clap::{Arg, Parser, Subcommand};

use mpd::mpd::Mpd;
use mpd::stream::Stream;
use std::io::{Write, stdin};
use tokio::io::AsyncWriteExt;

#[derive(Parser, Debug)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Volume {
        interval: Option<u8>,
        increase: Option<bool>,
    },
}

//const BAD: &str = "bad input!";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    static PORT: &str = "6600";
    static IP: &str = "127.0.0.1";
    let addr: &str = &format!("{}:{}", IP, PORT);

    let mut stdout = std::io::stdout().lock();

    let stream = Stream::connect(addr).await?;
    let mut mpd = Mpd::new(stream, &addr);

    let cli = Cli::parse();

    let out = match cli.command {
        Command::Volume { interval, increase } => {
            if let Some(interval) = interval {
                if let Some(increase) = increase {
                    mpd.volume(interval, increase)
                        .await
                        .map_err(|string| std::io::Error::other(string))?
                } else {
                    return Err(std::io::Error::other(
                        "you might have forgotten to specify increase field",
                    ));
                }
            } else {
                mpd.getvol()
                    .await
                    .map_err(|string| std::io::Error::other(string))?
                    .to_string()
            }
        }
    };

    writeln!(stdout, "{out}");
    Ok(())
}
