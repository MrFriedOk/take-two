use std::io::StdoutLock;

use std::io::Write;
use std::sync::mpsc::RecvTimeoutError;
use std::sync::mpsc::RecvTimeoutError::Timeout;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};

use crate::mpd::{ACK, OK};

#[derive(Debug)]
enum Error<'a> {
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
    pub async fn connect(addr: &str, stdout: &mut StdoutLock<'_>) -> tokio::io::Result<Self> {
        let stream = TcpStream::connect(addr).await?;

        let mut stream = Stream::new(stream);

        let mut greeting = String::new();

        stream.reader.read_line(&mut greeting).await?;

        writeln!(stdout, "{greeting}")?;

        Ok(Self {
            writer: stream.writer,
            reader: stream.reader,
        })
    }

    pub async fn command(
        &mut self,
        command: &str,
        addr: &str,
        stdout: &mut StdoutLock<'_>,
    ) -> std::io::Result<Vec<(String, String)>> {
        match self.try_command(command).await {
            Err(error) => match error {
                Error::Timeout => {
                    let stream = Self::connect(addr, stdout).await.unwrap();
                    let lines = self.try_command(command).await.unwrap();
                    return Ok(lines);
                }
                other => Err(std::io::Error::other("hi")),
            },
            Ok(lines) => return Ok(lines),
        }
    }

    pub async fn try_command(&mut self, command: &str) -> Result<Vec<(String, String)>, Error> {
        let formatted = format!("{command}\n");
        let command_bytes = formatted.as_bytes();
        self.writer.write_all(command_bytes).await?;

        let mut lines = Vec::new();
        loop {
            let mut line = String::new();
            self.reader.read_line(&mut line).await?;

            let line = line.trim_end().to_string();

            if line.is_empty() {
                return Err(Error::Timeout);
            }

            if line.starts_with(ACK) {
                return Err(Error::Ack(ACK));
            }

            if line == OK {
                return Ok(lines);
            }

            if let Some((key, value)) = line.split_once(":") {
                lines.push((key.to_string(), value.to_string().replace(" ", "")));
            };
        }
    }
}
