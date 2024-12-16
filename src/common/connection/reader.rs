use std::future::Future;

use serde::de::DeserializeOwned;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum GetNextMessageError {
    #[error("io error: {:?}", .0)]
    IoErr(#[from] std::io::Error),
    #[error("invalid json: {:?}", .0)]
    JsonErr(#[from] serde_json::Error),
}

pub trait Reader {
    fn get_next_message<T: DeserializeOwned>(
        &mut self,
    ) -> impl Future<Output = Result<Option<T>, GetNextMessageError>>;
}
