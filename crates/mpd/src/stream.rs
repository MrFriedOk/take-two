use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;

pub struct Stream {
    writer: AsyncWriteExt,
    reader: BufReader<AsyncBufReadExt>,
}
