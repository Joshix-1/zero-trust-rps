use quinn::RecvStream;
use serde::de::DeserializeOwned;

use crate::common::{
    connection::{GetNextMessageError, Reader},
    constants::MAX_CHUNK_SIZE,
};

const BUFFER_SIZE: usize = 1024;

pub struct QuicReader {
    stream: RecvStream,
    buffer: Vec<u8>,
}

impl From<RecvStream> for QuicReader {
    fn from(value: RecvStream) -> Self {
        QuicReader {
            stream: value,
            buffer: Vec::with_capacity(BUFFER_SIZE),
        }
    }
}

impl QuicReader {
    fn handle_bytes<T: DeserializeOwned>(
        &mut self,
        bytes: &[u8],
    ) -> Result<Option<T>, GetNextMessageError> {
        let mut split = bytes.splitn(2, |&b| b == 0);
        let result = match serde_json::from_slice(split.next().expect("should get one")) {
            Err(err) => {
                log::warn!("Failed to parse {bytes:?}");
                Err(err.into())
            }
            Ok(val) => Ok(val),
        };
        if let Some(next) = split.next() {
            if !next.is_empty() {
                log::info!("Got chunk with zero byte, part 2: {next:?}");
                assert!(self.buffer.is_empty());
                self.buffer.extend_from_slice(next);
            }
        }
        self.buffer.shrink_to(BUFFER_SIZE);

        result
    }
}

impl Reader for QuicReader {
    async fn get_next_message<T: DeserializeOwned>(
        &mut self,
    ) -> Result<Option<T>, GetNextMessageError> {
        // TODO: fix message reading for messages that do not adhere to chunk boundaries
        //       Maybe it's a good idea to ditch json and use MSGPACK https://github.com/3Hren/msgpack-rust?
        if self.buffer.is_empty() {
            match self.stream.read_chunk(MAX_CHUNK_SIZE, true).await? {
                None => Ok(None),
                Some(chunk) => self.handle_bytes(&chunk.bytes),
            }
        } else {
            let copy = self.buffer.clone();
            self.buffer.clear();
            self.handle_bytes(&copy)
        }
    }
}
