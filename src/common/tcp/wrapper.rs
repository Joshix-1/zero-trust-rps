use std::future::Future;

use async_std::{io::BufReader, net::TcpStream};
use serde::Deserialize;

use super::super::constants::BUFFER_SIZE;
use super::writer::WriteMessageError;
use super::{
    reader::{get_next_message, GetNextMessageError},
    writer::TcpWriterExt,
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
    pub fn get_stream(&self) -> TcpStream {
        self.writer.clone()
    }
}

pub trait TcpReaderExt {
    fn get_next_message<'b, T: Deserialize<'b>>(
        &'b mut self,
    ) -> impl Future<Output = Result<Option<T>, GetNextMessageError>> + Unpin;
}

impl TcpReaderExt for TcpWrapper {
    #[inline]
    fn get_next_message<'b, T: Deserialize<'b>>(
        &'b mut self,
    ) -> impl Future<Output = Result<Option<T>, GetNextMessageError>> + Unpin {
        Box::pin(get_next_message(&mut self.reader, &mut self.buffer))
    }
}

impl TcpWriterExt for TcpWrapper {
    #[inline]
    fn write_message<T: serde::Serialize>(
        &mut self,
        value: T,
    ) -> impl std::future::Future<Output = Result<(), WriteMessageError>> {
        self.writer.write_message(value)
    }
}
