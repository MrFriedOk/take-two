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

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    static PORT: &str = "6600";
    static IP: &str = "127.0.0.1";
    let addr: &str = &format!("{}:{}", IP, PORT);

    let mut stdout = std::io::stdout().lock();
    let mut buffer = String::new();

    let stream = Stream::connect(addr).await?;
    let mut mpd = Mpd::new(stream, &addr);

    //let args = Args::parse();

    let subcommands_str = ["volume"];

    let matches = Command::new("h")
        .subcommand(Command::new("volume").arg(Arg::new("prompt").required(true).num_args(2)))
        .get_matches();

    if let Some((subcommand, matches)) = matches.subcommand() {
        let args = matches
            .get_many::<String>("prompt")
            .expect("bad input")
            .map(|string| &**string)
            .collect::<Vec<&str>>();

        commands(mpd, subcommand, args);

        return Ok(());
    }

    Err(clap::Error::raw(clap::error::ErrorKind::InvalidValue, "s"))?
}

async fn commands(mpd: Mpd<'_>, subcommand: &str, args: Vec<&str>) -> Result<String, String> {
    let parts = line.split_whitespace().collect::<Vec<&str>>();
    match parts.as_slice() {
        ["volume"] => {
            return mpd
                .getvol()
                .await
                .map(|vol| vol.to_string())
                .map_err(|_| String::from("failed to get vol"));
        }
        ["status"] => {
            return mpd
                .status()
                .await
                .map(|status| status.json().expect("serialize"))
                .map_err(|_| String::from("failed to get status"));
        }

        ["volume", interval, increase] => {
            let Ok(parsed) = interval.parse() else {
                return Err(String::from("bad input!"));
            };
            let increase = match *increase {
                "0" => false,
                "1" => true,
                _ => return Err(String::from("bad input!")),
            };
            return mpd.volume(parsed, increase).await;
        }
        ["play"] => {
            return mpd
                .play(None)
                .await
                .map(|_| String::from(""))
                .map_err(|_| String::from("couldn't play"));
        }
        ["toggle"] => return mpd.toggle().await,
        ["listall"] => {
            return mpd
                .listall()
                .await
                .map(|tracks| {
                    tracks
                        .iter()
                        .map(|track| track.json().expect("serialize"))
                        .collect::<String>()
                })
                .map_err(|_| String::from("coudln't listall"));
        }
        ["update", arg] => {
            let arg = { if arg.is_empty() { None } else { Some(*arg) } };
            return mpd
                .update(arg)
                .await
                .map(|_| String::from(""))
                .map_err(|_| {
                    if let Some(arg) = arg {
                        String::from(arg)
                    } else {
                        String::from("")
                    }
                });
        }
        ["add", arg] => {
            return mpd
                .add(*arg, None)
                .await
                .map(|_| String::from(""))
                .map_err(|_| String::from("couldn't add"));
        }
        ["update"] => {
            return mpd
                .update(None)
                .await
                .map(|_| String::from(""))
                .map_err(|_| String::from("coudln't update all"));
        }
        ["picture", arg] => mpd
            .picture(*arg, None)
            .await
            .map(|pic| pic.json().expect("serialize"))
            .map_err(|_| String::from("coudln't get picture")),
        ["picture", arg, offset] => mpd
            .picture(arg, Some(offset))
            .await
            .map(|pic| pic.json().expect("serialize"))
            .map_err(|_| String::from("couldn't get picture")),

        ["stop"] => mpd
            .stop()
            .await
            .map(|_| String::from(""))
            .map_err(|_| String::from("couldn't stop mpd")),
        ["song"] => mpd
            .current_song()
            .await
            .map(|song| song.json().expect("serialize"))
            .map_err(|_| String::from("coudln't get song info")),

        ["next"] => mpd
            .next()
            .await
            .map(|_| String::from(""))
            .map_err(|_| String::from("couldn't go next")),
        ["prev"] => mpd
            .prev()
            .await
            .map(|_| String::from(""))
            .map_err(|_| String::from("couldn't go previous")),
        ["playlist"] => mpd
            .playlist()
            .await
            .map(|playlist| playlist.json().expect("serialize"))
            .map_err(|_| String::from("couldn't get playlist")),
        _ => Err(String::from("bad input!")),
    }
}
