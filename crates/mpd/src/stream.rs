use std::io::StdoutLock;

use std::io::Write;
use std::sync::mpsc::RecvTimeoutError;
use std::sync::mpsc::RecvTimeoutError::Timeout;
use std::sync::mpsc::Sender;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};

use crate::mpd::Event;
use crate::mpd::{ACK, OK};

#[derive(Debug)]
pub enum Error<'a> {
    Ack(&'a str),
    Timeout,
    Io(std::io::Error),
}

impl<'a> From<std::io::Error> for Error<'a> {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl<'a> From<RecvTimeoutError> for Error<'a> {
    fn from(_: RecvTimeoutError) -> Self {
        Self::Timeout
    }
}

pub struct Stream {
    writer: OwnedWriteHalf,
    reader: BufReader<OwnedReadHalf>,
}

impl Stream {
    fn new(stream: TcpStream) -> Self {
        let (reader, writer) = stream.into_split();
        Self {
            writer,
            reader: BufReader::new(reader),
        }
    }
    pub async fn connect(addr: &str) -> tokio::io::Result<Self> {
        let stream = TcpStream::connect(addr).await?;

        let mut stream = Stream::new(stream);

        let mut greeting = String::new();

        stream.reader.read_line(&mut greeting).await?;

        //println!("{greeting}");

        Ok(Self {
            writer: stream.writer,
            reader: stream.reader,
        })
    }

    pub async fn command(
        &mut self,
        command: &str,
        addr: &str,
    ) -> std::io::Result<Vec<(String, String)>> {
        match self.try_command(command).await {
            Err(error) => match error {
                Error::Timeout => {
                    println!("timeout");
                    let stream = Self::connect(addr).await?;
                    self.reader = stream.reader;
                    self.writer = stream.writer;
                    let lines = self.try_command(command).await.unwrap();
                    Ok(lines)
                }
                Error::Ack(str) => {
                    eprintln!("{str}");
                    Err(std::io::Error::other("unkown"))
                }
                _ => Err(std::io::Error::other("unkown")),
            },
            Ok(lines) => Ok(lines),
        }
    }

    async fn try_command(&mut self, command: &str) -> Result<Vec<(String, String)>, Error<'_>> {
        println!("{}", command.trim_end());
        self.write_all(command.trim_end()).await?;

        let mut lines = Vec::new();
        loop {
            let line = self.read_line().await?;

            if line.is_empty() {
                return Err(Error::Timeout);
            }

            if line.starts_with(ACK) {
                //let line: &str = AsRef::as_ref(&line);
                //let message = format!("{ACK}: {}", line).as_ref();
                return Err(Error::Ack("HOIUHGEUWGHEWIUGH"));
            }

            if line == OK {
                return Ok(lines);
            }

            if let Some((key, value)) = line.split_once(":") {
                lines.push((key.to_string(), value.to_string().replace(" ", "")));
            };
        }
    }

    pub async fn command_seperated(
        &mut self,
        command: &str,
        addr: &str,
        seperator: &str,
    ) -> std::io::Result<Vec<Vec<(String, String)>>> {
        let mut destination: Vec<Vec<(String, String)>> = Vec::new();
        let lines = self.command(command, addr).await?;

        for line in lines.clone() {
            println!("{line:?}");
        }

        let seperated = lines
            .split_inclusive(|(key, _)| key.contains(seperator))
            .collect::<Vec<&[(String, String)]>>();

        for pairs in seperated {
            destination.push(pairs.to_vec());
        }

        Ok(destination
            .into_iter()
            .filter(|vec| !vec.is_empty())
            .collect::<Vec<Vec<(String, String)>>>())
    }

    pub async fn write_all(&mut self, command: &str) -> std::io::Result<()> {
        let formatted = format!("{command}\n");
        let bytes = formatted.as_bytes();
        self.writer.write_all(bytes).await?;
        Ok(())
    }

    pub async fn read_line(&mut self) -> std::io::Result<String> {
        let mut line = String::new();
        self.reader.read_line(&mut line).await?;
        Ok(line.trim_end().to_string())
    }

    pub async fn idle(&mut self, command: &str) -> Result<Vec<(String, String)>, Error<'_>> {
        self.try_command(command).await
    }
}
