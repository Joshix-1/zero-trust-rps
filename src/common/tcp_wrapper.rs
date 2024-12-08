use async_std::{io::BufReader, net::TcpStream};
use serde::Deserialize;

use super::{
    constants::BUFFER_SIZE,
    tcp_reader::{get_next_message, GetNextMessageError},
    tcp_writer::TcpWriterExt,
};

pub struct TcpWrapper {
    writer: TcpStream,
    reader: BufReader<TcpStream>,
    buffer: String,
}

impl From<TcpStream> for TcpWrapper {
    #[inline]
    fn from(value: TcpStream) -> Self {
        TcpWrapper {
            writer: value.clone(),
            reader: BufReader::new(value),
            buffer: String::with_capacity(BUFFER_SIZE),
        }
    }
}

impl TcpWrapper {
    #[inline]
    pub async fn get_next_message<'b, T: Deserialize<'b>>(
        &'b mut self,
    ) -> Result<Option<T>, GetNextMessageError> {
        get_next_message(&mut self.reader, &mut self.buffer).await
    }

    pub fn get_stream(&self) -> TcpStream {
        self.writer.clone()
    }
}

impl TcpWriterExt for TcpWrapper {
    #[inline]
    fn write_message<T: serde::Serialize>(
        &mut self,
        value: T,
    ) -> impl std::future::Future<Output = Result<(), Box<dyn std::error::Error>>> {
        self.writer.write_message(value)
    }
}
