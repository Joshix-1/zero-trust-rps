use async_std::channel::{Receiver, SendError, Sender};
use async_std::stream::StreamExt;
use thiserror::Error;

use crate::client::event::Event;
use crate::common::connection::{
    ConnectionWrapper, GetNextMessageError, WriteMessageError, Writer,
};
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

pub async fn read_server_messages<Conn: ConnectionWrapper>(
    mut conn: Conn,
    sender: Sender<Event>,
) -> Result<(), ReadMessagesError> {
    use crate::client::event::ServerEvent;
    use crate::common::message::ServerMessage::*;
    // eprintln!("READ: {:?}", std::thread::current());
    while let Some(msg) = conn.get_next_message::<ServerMessage>().await? {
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

pub async fn send_messages<Conn: Writer>(
    mut conn: Conn,
    mut receiver: Receiver<ClientMessage>,
) -> Result<(), WriteMessageError> {
    // eprintln!("SEND: {:?}", std::thread::current());

    while let Some(message) = receiver.next().await {
        conn.write_message(message).await?;
    }

    Ok(())
}
