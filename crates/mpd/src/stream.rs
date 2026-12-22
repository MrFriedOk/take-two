use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};

use tokio::io::Result;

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

    pub async fn command(&mut self, command: &str) -> Result<()> {
        let formatted = format!("{command}\n");
        let command_bytes = formatted.as_bytes();
        self.writer.write_all(command_bytes).await?;
        loop {
            let mut line = String::new();
            self.reader.read_line(&mut line).await?;
            println!("{line}");
        }
        Ok(())
    }
}
