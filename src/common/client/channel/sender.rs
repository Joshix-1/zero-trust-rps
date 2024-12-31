use std::{fmt::Debug, future::Future};

use tokio::sync::mpsc::{Sender, UnboundedSender};

#[derive(thiserror::Error, Debug)]
pub enum SendError {
    #[error("Channel closed")]
    ChannelClosed,
}

pub trait AsyncChannelSender<T: Send>: Send {
    fn send(&self, value: T) -> impl Future<Output = Result<(), SendError>> + Send;
}

impl<TFrom: Send, TTo: From<TFrom> + Debug + Send> AsyncChannelSender<TFrom>
    for UnboundedSender<TTo>
{
    async fn send(&self, value: TFrom) -> Result<(), SendError> {
        let value: TTo = value.into();
        log::trace!("Sending {value:?} to channel");
        match UnboundedSender::<TTo>::send(self, value) {
            Err(value) => {
                log::debug!("Wanted send {:?} to channel, but {:?}", value.0, value);
                Err(SendError::ChannelClosed)
            }
            Ok(()) => Ok(()),
        }
    }
}

impl<TFrom: Send, TTo: From<TFrom> + Debug + Send> AsyncChannelSender<TFrom> for Sender<TTo> {
    async fn send(&self, value: TFrom) -> Result<(), SendError> {
        match Sender::<TTo>::send(self, value.into()).await {
            Err(value) => {
                log::debug!("Wanted send {:?} to channel, but {:?}", value.0, value);
                Err(SendError::ChannelClosed)
            }
            Ok(()) => Ok(()),
        }
    }
}
