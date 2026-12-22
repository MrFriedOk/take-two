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
    pub async fn connect(addr: &str) -> Result<Self> {
        let stream = TcpStream::connect(addr).await?;
        let (reader, writer) = stream.into_split();

        let buffed = BufReader::new(reader);

        Ok(Self {
            writer,
            reader: buffed,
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

            if line.starts_with(ACK) {
                return Err(UnexpectedEof.into());
            }

            if line == OK {
                break;
            }

            lines.push(line);
        }
        Ok(lines)
    }
}
