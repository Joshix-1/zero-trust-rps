use async_std::{io, net::TcpStream};
use futures::AsyncBufReadExt as _;

use super::constants::BUFFER_SIZE;

#[inline]
pub async fn get_next_line<'b>(
    reader: &mut io::BufReader<TcpStream>,
    buffer: &'b mut String,
) -> io::Result<Option<&'b str>> {
    buffer.clear();
    buffer.shrink_to(BUFFER_SIZE);
    reader.read_line(buffer).await?;
    Ok(if buffer.is_empty() {
        None
    } else {
        Some(buffer.as_str())
    })
}
