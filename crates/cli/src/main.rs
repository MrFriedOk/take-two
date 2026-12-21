use std::error::Error;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, stdout};
use tokio::net::TcpStream;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    static PORT: &str = "6600";
    static IP: &str = "127.0.0.1";
    let addr: &str = &format!("{}:{}", IP, PORT);

    let stream = TcpStream::connect(addr).await?;

    let (reader, mut writer) = stream.into_split();

    let mut lines = BufReader::new(reader).lines();
    let Some(greeting) = lines.next_line().await? else {
        panic!();
    };

    let mut stdout = stdout();
    stdout.write_all(b"{greeting}").await?;

    Ok(())
}
