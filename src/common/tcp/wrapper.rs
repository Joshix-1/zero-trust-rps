use std::future::Future;

use async_std::{io::BufReader, net::TcpStream};
use serde::de::DeserializeOwned;

use crate::common::connection::{GetNextMessageError, Reader, WriteMessageError, Writer};

use super::super::connection::ConnectionWrapper;
use super::super::constants::BUFFER_SIZE;
use super::reader::get_next_message;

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

impl ConnectionWrapper for TcpWrapper {
    fn get_writer(&self) -> impl Writer + Clone + 'static {
        self.writer.clone()
    }
}

impl Reader for TcpWrapper {
    #[inline]
    fn get_next_message<T: DeserializeOwned>(
        &mut self,
    ) -> impl Future<Output = Result<Option<T>, GetNextMessageError>> {
        get_next_message(&mut self.reader, &mut self.buffer)
    }
}

impl Writer for TcpWrapper {
    #[inline]
    fn write_message<T: serde::Serialize>(
        &mut self,
        value: T,
    ) -> impl std::future::Future<Output = Result<(), WriteMessageError>> {
        self.writer.write_message(value)
    }
}
