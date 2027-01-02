use std::{error::Error, io::BufRead};

use clap::{Arg, Parser, Subcommand, ValueEnum};

use mpd::mpd::WindowError;
use mpd::stream::Stream;
use mpd::{mpd::Mpd, picture::PictureError};
use std::io::{self, Write, stdin};

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Clone, ValueEnum)]
enum ConfigKind {
    Music,
    Playlist,
    Pcre,
}

#[derive(Subcommand)]
enum Command {
    Volume {
        interval: Option<u8>,
        increase: Option<bool>,
    },
    Play,
    Toggle,
    Status,
    Current,
    Stop,
    Prev,
    Next,
    Update {
        uri: Option<String>,
    },
    Playlist,
    Add {
        uri: String,
        position: Option<usize>,
    },
    Picture {
        uri: String,
    },
    Listall,
    Search {
        value: String,
    },
    SearchAdd {
        value: String,
    },
    SearchAddNew {
        value: String,
        name: String,
    },
    Find {
        value: String,
    },
    FindAdd {
        value: String,
    },
    Config {
        config: ConfigKind,
    },
    Delete {
        position: Option<usize>,
        start: Option<usize>,
        end: Option<usize>,
    },
    DeleteId {
        id: usize,
    },
}

struct Window {
    start: usize,
    end: usize,
}

impl Window {
    fn to_lib(&self) -> Result<mpd::mpd::Window, WindowError> {
        mpd::mpd::Window::new(self.start, self.end)
    }
}

//const BAD: &str = "bad input!";

#[tokio::main]
async fn main() -> std::io::Result<()> {
    static PORT: &str = "6600";
    static IP: &str = "127.0.0.1";
    let addr: &str = &format!("{}:{}", IP, PORT);

    let mut stdout = std::io::stdout().lock();

    let stream = Stream::connect(addr).await?;
    let mut mpd = Mpd::new(stream, &addr);

    let cli = Cli::parse();

    let out: String = match cli.command {
        Command::Volume { interval, increase } => {
            if let Some(interval) = interval {
                if let Some(increase) = increase {
                    let Some(volume) = mpd
                        .volume(Some(interval), increase, false, None)
                        .await
                        .map_err(|_| std::io::Error::other("couldn't get change volume"))?
                    else {
                        return Err(std::io::Error::other("nothing playing?"));
                    };
                    volume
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
        Command::Play => {
            mpd.play(None).await?;
            String::from("")
        }
        Command::Toggle => {
            mpd.toggle()
                .await
                .map_err(|string| std::io::Error::other("couldn't toggle song"))?;
            String::from("")
        }
        Command::Status => {
            let status = mpd.status().await?;
            status.json()?
        }
        Command::Current => {
            let song = mpd
                .current_song()
                .await
                .map_err(|_| std::io::Error::other("couldn't get song"))?;
            song.json()?
        }
        Command::Stop => {
            mpd.stop().await?;
            String::from("")
        }
        Command::Next => {
            mpd.next().await?;
            String::from("")
        }
        Command::Prev => {
            mpd.prev().await?;
            String::from("")
        }
        Command::Update { uri } => {
            let uri = uri.as_ref().map(|string| string.as_str());
            mpd.update(uri).await?;
            String::from("")
        }
        Command::Playlist => {
            let playlist = mpd.playlist().await?;
            playlist.json()?
        }
        Command::Add { uri, position } => {
            let id = mpd.add(uri.as_str(), position).await?;
            let str = &*format!("{}", id.to_string());
            String::from(str)
        }
        Command::Picture { uri } => {
            let lines = mpd
                .picture(&uri, None)
                .await
                .map_err(|error| std::io::Error::other("couldn't get picture"))?;
            let pretty = &*format!("{}", lines.json()?);
            String::from(pretty)
        }
        Command::Listall => {
            let lines = mpd.listall().await?;
            let formatted = lines
                .iter()
                .map(|track| track.json().expect("serialize"))
                .collect::<Vec<String>>()
                .join(" ");
            //formatted
            String::from("")
        }
        Command::Search { value } => {
            let result = mpd
                .search(&value, None, None, None, false, false, false, None)
                .await
                .map_err(|_| std::io::Error::other("too lazy"))?;

            let pretty = result
                .iter()
                .map(|song| song.json().expect("serialize"))
                .collect::<Vec<String>>();

            pretty.join(" ")
        }
        Command::Find { value } => {
            let result = mpd
                .search(&value, None, None, None, false, false, false, None)
                .await
                .map_err(|_| std::io::Error::other("too lazy"))?;

            let pretty = result
                .iter()
                .map(|song| song.json().expect("serialize"))
                .collect::<Vec<String>>();

            pretty.join(" ")
        }
        Command::SearchAdd { value } => {
            let result = mpd
                .search(&value, None, None, None, false, true, false, None)
                .await
                .map_err(|_| std::io::Error::other("too lazy"))?;

            let pretty = result
                .iter()
                .map(|song| song.json().expect("serialize"))
                .collect::<Vec<String>>();

            pretty.join(" ")
        }
        Command::FindAdd { value } => {
            let result = mpd
                .search(&value, None, None, None, true, true, false, None)
                .await
                .map_err(|_| std::io::Error::other("too lazy"))?;

            let pretty = result
                .iter()
                .map(|song| song.json().expect("serialize"))
                .collect::<Vec<String>>();

            pretty.join(" ")
        }
        Command::SearchAddNew { value, name } => {
            let result = mpd
                .search(&value, None, None, None, false, true, true, Some(&name))
                .await
                .map_err(|_| std::io::Error::other("too lazy"))?;

            let pretty = result
                .iter()
                .map(|song| song.json().expect("serialize"))
                .collect::<Vec<String>>();

            pretty.join(" ")
        }
        Command::Delete {
            position,
            start,
            end,
        } => {
            let mut position = position;

            if start.is_some() && end.is_none() {
                return Err(std::io::Error::other("bad input"));
            };

            if end.is_some() && start.is_none() {
                return Err(std::io::Error::other("bad input"));
            };

            let window = if end.is_some() && start.is_some() {
                Some(Window {
                    start: start.unwrap(),
                    end: end.unwrap(),
                })
            } else {
                None
            };

            if window.is_some() && position.is_some() {
                position = None
            };

            let window = window.map(|window| {
                let Ok(window) = window.to_lib() else {
                    panic!()
                };
                window
            });

            mpd.delete(None, position, window);

            String::from("")
        }
        Command::DeleteId { id } => {
            mpd.delete(Some(id), None, None);

            String::from("")
        }
        Command::Config { config } => {
            let config = match config {
                ConfigKind::Music => mpd::mpd::ConfigKind::Music,
                ConfigKind::Playlist => mpd::mpd::ConfigKind::Playlist,
                ConfigKind::Pcre => mpd::mpd::ConfigKind::Pcre,
            };
            let config = mpd.show_config(config).await.map_err(|error| match error {
                mpd::config::Error::NoConfig => std::io::Error::other("no mpd config"),
                mpd::config::Error::BaseDirsFailed => {
                    std::io::Error::other("base directories failed?")
                }
                mpd::config::Error::MissingMusicDirectory => {
                    std::io::Error::other("no music directory specified")
                }
            })?;

            config.json()?
        }
    };

    writeln!(stdout, "{out}");
    Ok(())
}
