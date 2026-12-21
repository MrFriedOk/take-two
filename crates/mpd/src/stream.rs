use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};

pub struct Stream {
    writer: OwnedWriteHalf,
    reader: BufReader<OwnedReadHalf>,
}

impl Stream {
    pub async fn connect(addr: &str) -> Result<Self, tokio::io::Error> {
        let stream = TcpStream::connect(addr).await?;
        let (reader, mut writer) = stream.into_split();

        let buffed = BufReader::new(reader);

        Ok(Self {
            writer,
            reader: buffed,
        })
    }
}
