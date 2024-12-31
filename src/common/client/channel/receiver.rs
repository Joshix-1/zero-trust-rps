use std::future::Future;

use tokio::sync::mpsc::{Receiver, UnboundedReceiver};

pub trait AsyncChannelReceiver<T: Send>: Send {
    fn receive(&mut self) -> impl Future<Output = Option<T>> + Send;
}

impl<TFrom: Send, TTo: From<TFrom> + Send> AsyncChannelReceiver<TTo> for UnboundedReceiver<TFrom> {
    async fn receive(&mut self) -> Option<TTo> {
        self.recv().await.map(|value| value.into())
    }
}

impl<TFrom: Send, TTo: From<TFrom> + Send> AsyncChannelReceiver<TTo> for Receiver<TFrom> {
    async fn receive(&mut self) -> Option<TTo> {
        self.recv().await.map(|value| value.into())
    }
}
