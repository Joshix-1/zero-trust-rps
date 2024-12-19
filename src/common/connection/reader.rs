use std::future::Future;

use serde::de::DeserializeOwned;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum GetNextMessageError {
    #[error("read error: {:?}", .0)]
    ReadErr(#[from] quinn::ReadError),
    #[error("invalid json: {:?}", .0)]
    JsonErr(#[from] serde_json::Error),
}

pub trait Reader {
    fn get_next_message<T: DeserializeOwned + Send>(
        &mut self,
    ) -> impl Future<Output = Result<Option<T>, GetNextMessageError>> + Send;
}
