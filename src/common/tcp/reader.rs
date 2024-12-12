use async_std::{
    io::{self, BufReadExt as _},
    net::TcpStream,
};
use serde::de::DeserializeOwned;
use thiserror::Error;

use super::super::constants::BUFFER_SIZE;

#[inline]
async fn get_next_line<'b>(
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

#[derive(Error, Debug)]
pub enum GetNextMessageError {
    #[error("io error: {:?}", .0)]
    IoErr(#[from] io::Error),
    #[error("invalid json: {:?}", .0)]
    JsonErr(#[from] serde_json::Error),
}

#[inline]
pub(super) async fn get_next_message<T: DeserializeOwned>(
    reader: &mut io::BufReader<TcpStream>,
    buffer: &mut String,
) -> Result<Option<T>, GetNextMessageError> {
    if let Some(data) = get_next_line(reader, buffer).await? {
        match serde_json::from_str(data) {
            Err(err) => {
                eprintln!("Failed to parse {data:?}");
                Err(err.into())
            }
            Ok(val) => Ok(val),
        }
    } else {
        Ok(None)
    }
}
