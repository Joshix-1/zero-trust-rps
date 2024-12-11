use async_std::channel::{SendError, Sender};
use reader::GetNextMessageError;
use thiserror::Error;

use crate::client::event::Event;
use crate::common::message::{ClientMessage, ServerMessage};
use crate::common::tcp::*;

#[derive(Error, Debug)]
pub enum ReadMessagesError {
    #[error("{:?}", .0)]
    ReadingFailed(#[from] GetNextMessageError),
    #[error("{:?}", .0)]
    SendingFailed(#[from] SendError<Event>),
    #[error("unexpected")]
    UnexpectedServerMessage(&'static str),
}

pub async fn read_server_messages(
    mut tcp: TcpWrapper,
    sender: Sender<Event>,
) -> Result<(), ReadMessagesError> {
    use crate::client::event::ServerEvent;
    use crate::common::message::ServerMessage::*;
    while let Some(msg) = tcp.get_next_message::<ServerMessage>().await? {
        match msg {
            Hello(_, _) => return Err(ReadMessagesError::UnexpectedServerMessage("hello")),
            Pong { c: _ } => return Err(ReadMessagesError::UnexpectedServerMessage("pong")),
            Ping { s } => tcp.write_message(ClientMessage::Pong { s }).await.unwrap(),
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
