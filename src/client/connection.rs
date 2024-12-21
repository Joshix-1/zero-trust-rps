use async_std::channel::{Receiver, SendError, Sender};
use async_std::stream::StreamExt;
use thiserror::Error;

use crate::client::event::Event;
use crate::common::connection::{GetNextMessageError, Reader, WriteMessageError, Writer};
use crate::common::message::{ClientMessage, ServerMessage};

#[derive(Error, Debug)]
pub enum ReadMessagesError {
    #[error("{:?}", .0)]
    ReadingFailed(#[from] GetNextMessageError),
    #[error("{:?}", .0)]
    SendingFailed(#[from] SendError<Event>),
    #[error("{:?}", .0)]
    SendingFailed2(#[from] SendError<ClientMessage>),
    #[error("Got unexpected {} from server", .0)]
    UnexpectedServerMessage(&'static str),
}

pub async fn read_server_messages<Conn: Reader + Send>(
    mut conn: Conn,
    sender: Sender<Event>,
) -> Result<(), ReadMessagesError> {
    use crate::client::event::ServerEvent;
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
            Pong { c } => {
                sender
                    .send(Event::ServerEvent(ServerEvent::Pong { c }))
                    .await?
            }
            RoomUpdate { new_state } => {
                sender
                    .send(Event::ServerEvent(ServerEvent::RoomUpdate { new_state }))
                    .await?
            }
            Error(string) => panic!("{}", string), // TODO: improve error handling!
        }
    }

    Ok(())
}

pub async fn send_messages<Conn: Writer + Send>(
    mut conn: Conn,
    mut receiver: Receiver<ClientMessage>,
) -> Result<(), WriteMessageError> {
    log::debug!("send_messages on thread {:?}", std::thread::current().id());

    while let Some(message) = receiver.next().await {
        log::trace!(
            "Thread {:?} sending {message:?}",
            std::thread::current().id()
        );
        conn.write_message(message).await?;
    }

    Ok(())
}
