use std::sync::Arc;

use async_std::sync::Mutex;
use bytes::Bytes;
use quinn::SendStream;
use serde::Serialize;

use crate::common::connection::{WriteMessageError, Writer};

impl Writer for SendStream {
    async fn write_message<T: Serialize + Send>(
        &mut self,
        value: T,
    ) -> Result<(), WriteMessageError> {
        let mut json = serde_json::to_string(&value)?;
        json.push_str(super::MESSAGE_TERMINATION);

        self.write_chunk(Bytes::copy_from_slice(json.as_bytes()))
            .await?;

        Ok(())
    }
}

impl Writer for Arc<Mutex<SendStream>> {
    async fn write_message<T: Serialize + Send>(
        &mut self,
        value: T,
    ) -> Result<(), WriteMessageError> {
        let mut lock = self.lock().await;
        SendStream::write_message(&mut *lock, value).await
    }
}
