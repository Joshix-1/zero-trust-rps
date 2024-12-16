use quinn::RecvStream;
use serde::de::DeserializeOwned;

use crate::common::{
    connection::{GetNextMessageError, Reader},
    constants::MAX_CHUNK_SIZE,
};

impl Reader for RecvStream {
    async fn get_next_message<T: DeserializeOwned>(
        &mut self,
    ) -> Result<Option<T>, GetNextMessageError> {
        match self.read_chunk(MAX_CHUNK_SIZE, true).await? {
            None => Ok(None),
            Some(chunk) => match serde_json::from_slice(&chunk.bytes) {
                Err(err) => {
                    eprintln!("Failed to parse {chunk:?}");
                    Err(err.into())
                }
                Ok(val) => Ok(val),
            },
        }
    }
}
