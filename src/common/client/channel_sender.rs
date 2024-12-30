use std::fmt::Debug;

use tokio::sync::mpsc::UnboundedSender;

#[derive(thiserror::Error, Debug)]
pub enum SendError {
    #[error("Channel closed")]
    ChannelClosed,
}

pub trait ChannelSender<T> {
    fn send(&self, value: T) -> Result<(), SendError>;
}

impl<TFrom, TTo: From<TFrom> + Debug> ChannelSender<TFrom> for UnboundedSender<TTo> {
    fn send(&self, value: TFrom) -> Result<(), SendError> {
        match UnboundedSender::<TTo>::send(self, value.into()) {
            Err(value) => {
                log::debug!("Wanted send {:?} to channel, but {:?}", value.0, value);
                Err(SendError::ChannelClosed)
            }
            Ok(()) => Ok(()),
        }
    }
}
