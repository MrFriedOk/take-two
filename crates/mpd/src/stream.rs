use std::io::ErrorKind::UnexpectedEof;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};

use crate::mpd::{ACK, OK};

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

        let stream = Stream::new(stream);

        Ok(Self {
            writer: stream.writer,
            reader: stream.reader,
        })
    }

    pub async fn command(&mut self, command: &str) -> std::io::Result<Vec<String>> {
        let formatted = format!("{command}\n");
        let command_bytes = formatted.as_bytes();
        self.writer.write_all(command_bytes).await?;

        let mut lines = Vec::new();
        loop {
            let mut line = String::new();
            self.reader.read_line(&mut line).await?;
            println!("{line:?}");

            if line.starts_with(ACK) {
                return Err(std::io::Error::other(line));
            }

            if line == OK {
                return Ok(lines);
            }

            lines.push(line);
        }
    }
}
