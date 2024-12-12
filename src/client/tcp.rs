use async_std::channel::{Receiver, SendError, Sender};
use async_std::net::TcpStream;
use async_std::stream::StreamExt;
use reader::GetNextMessageError;
use thiserror::Error;
use writer::WriteMessageError;

use crate::client::event::Event;
use crate::common::message::{ClientMessage, ServerMessage};
use crate::common::tcp::*;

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

pub async fn read_server_messages(
    mut tcp: TcpWrapper,
    sender: Sender<Event>,
    tcp_sender: Sender<ClientMessage>,
) -> Result<(), ReadMessagesError> {
    use crate::client::event::ServerEvent;
    use crate::common::message::ServerMessage::*;
    while let Some(msg) = tcp.get_next_message::<ServerMessage>().await? {
        match msg {
            Hello(_, _, _) => return Err(ReadMessagesError::UnexpectedServerMessage("hello")),
            Pong { c: _ } => return Err(ReadMessagesError::UnexpectedServerMessage("pong")),
            Ping { s } => tcp_sender.send(ClientMessage::Pong { s }).await?,
            UserJoined { room_id, user } => {
                sender
                    .send(Event::ServerEvent(ServerEvent::UserJoined {
                        room_id,
                        user,
                    }))
                    .await?
            }
            UserPlayed { value, user } => {
                sender
                    .send(Event::ServerEvent(ServerEvent::UserPlayed { value, user }))
                    .await?
            }
            Result(moves) => {
                sender
                    .send(Event::ServerEvent(ServerEvent::Result(moves)))
                    .await?
            }
        }
    }

    Ok(())
}

pub async fn send_messages(
    mut tcp: TcpStream,
    mut receiver: Receiver<ClientMessage>,
) -> Result<(), WriteMessageError> {
    while let Some(message) = receiver.next().await {
        tcp.write_message(message).await?;
    }

    Ok(())
}
