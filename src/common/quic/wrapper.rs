use std::sync::Arc;

use async_std::sync::Mutex;
use quinn::{RecvStream, SendStream};

use crate::common::connection::{GetNextMessageError, Reader, WriteMessageError, Writer};

use super::super::connection::ConnectionWrapper;

pub struct QuicWrapper {
    // TODO: make not pub!!
    pub writer: Arc<Mutex<SendStream>>,
    reader: RecvStream,
}

impl From<(SendStream, RecvStream)> for QuicWrapper {
    fn from((writer, reader): (SendStream, RecvStream)) -> Self {
        QuicWrapper {
            writer: Arc::new(Mutex::new(writer)),
            reader,
        }
    }
}

impl Writer for QuicWrapper {
    fn write_message<T: serde::Serialize>(
        &mut self,
        value: T,
    ) -> impl std::future::Future<Output = Result<(), WriteMessageError>> {
        self.writer.write_message(value)
    }
}

impl Reader for QuicWrapper {
    fn get_next_message<T: serde::de::DeserializeOwned>(
        &mut self,
    ) -> impl std::future::Future<Output = Result<Option<T>, GetNextMessageError>> {
        self.reader.get_next_message()
    }
}

impl ConnectionWrapper for QuicWrapper {
    fn get_writer(&self) -> impl Writer + Clone + 'static {
        self.writer.clone()
    }
}
