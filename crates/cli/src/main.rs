use std::{error::Error, io::BufRead};

use clap::{Arg, Command, Parser};

use mpd::mpd::Mpd;
use mpd::stream::Stream;
use std::io::{Write, stdin};
use tokio::io::AsyncWriteExt;

#[derive(Parser, Debug)]
struct Args {
    #[arg(short, long)]
    command: String,

    #[arg(short, long)]
    options: Vec<String>,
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

    //let args = Args::parse();

    let matches = Command::new("h")
        .subcommand(
            Command::new("volume")
                .arg(Arg::new("prompt").required(true).num_args(0))
                .arg(Arg::new("interval")),
        )
        .get_matches();

    if let Some((subcommand, matches)) = matches.subcommand() {
        let args = matches
            .get_many::<String>("prompt")
            .expect("bad input")
            .map(|string| &**string)
            .collect::<Vec<&str>>();

        //let result = commands(mpd, subcommand, args).await?;

        let result = match subcommand {
            "volume" => {
                let volume = mpd.volume(2, false).await?;
                &volume
            }
            "status" => {
                let status = mpd.status().await?;
                let pretty = status.json()?;
                &*pretty
            }
            _ => return Err(Box::from("s")),
        };

        writeln!(stdout, "{result}");

        return Ok(());
    }

    Err(clap::Error::raw(clap::error::ErrorKind::InvalidValue, "s"))?
}
