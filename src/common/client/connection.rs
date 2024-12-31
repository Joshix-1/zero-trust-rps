use thiserror::Error;
use tokio::sync::mpsc::UnboundedReceiver;

use crate::common::connection::{GetNextMessageError, Reader, WriteMessageError, Writer};
use crate::common::message::RoomState;
use crate::common::message::{ClientMessage, ServerMessage};

use super::channel_sender::{AsyncChannelSender, SendError};

pub enum SimplifiedServerMessage {
    NewRoomState(RoomState),
    Pong(u8),
}

#[derive(Error, Debug)]
pub enum ReadMessagesError {
    #[error("{:?}", .0)]
    ReadingFailed(#[from] GetNextMessageError),
    #[error("{:?}", .0)]
    SendError(#[from] SendError),
    #[error("Got unexpected {} from server", .0)]
    UnexpectedServerMessage(&'static str),
    #[error("Got error from server: {:?}", .0)]
    ErrorFromServer(String),
}

pub async fn read_server_messages<Conn: Reader + Send>(
    mut conn: Conn,
    sender: impl AsyncChannelSender<SimplifiedServerMessage>,
) -> Result<(), ReadMessagesError> {
    use crate::common::message::ServerMessage::*;
    log::debug!(
        "read_server_messages on thread {:?}",
        std::thread::current().id()
    );
    while let Some(msg) = conn.get_next_message::<ServerMessage>().await? {
        log::debug!("Thread {:?} recieved: {msg:?}", std::thread::current().id());
        match msg {
            Hello(_, _, _) => return Err(ReadMessagesError::UnexpectedServerMessage("hello")),
            // Ping { s } => tcp_sender.send(ClientMessage::Pong { s }).await?,
            Pong { c } => sender.send(SimplifiedServerMessage::Pong(c)).await?,
            RoomUpdate { new_state } => {
                sender
                    .send(SimplifiedServerMessage::NewRoomState(new_state))
                    .await?
            }
            Error(string) => return Err(ReadMessagesError::ErrorFromServer(string)), // TODO: improve error handling!
        }
    }

    Ok(())
}

pub async fn send_messages<Conn: Writer + Send>(
    mut conn: Conn,
    mut receiver: UnboundedReceiver<ClientMessage>,
) -> Result<(), WriteMessageError> {
    log::debug!("send_messages on thread {:?}", std::thread::current().id());

    while let Some(message) = receiver.recv().await {
        log::trace!(
            "Thread {:?} sending {message:?}",
            std::thread::current().id()
        );
        conn.write_message(message).await?;
    }

    Ok(())
}
