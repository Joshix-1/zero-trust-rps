use std::time::Instant;

use futures::future::join3;
use tokio::sync::mpsc::channel;

use crate::{
    common::{
        client::{
            channel::{AsyncChannelReceiver, AsyncChannelSender, SendError},
            state::{ClientState, ClientStateView},
            update::handle_new_room_state,
        },
        connection::{Reader, WriteMessageError, Writer},
        message::ClientMessage,
    },
    log_result,
};

use super::{
    read::{read_server_messages, ReadMessagesError, SimplifiedServerMessage},
    write::send_messages,
};

const INTERNAL_CHANNEL_BUF_SIZE: usize = 1;

#[derive(thiserror::Error, Debug)]
pub enum RunClientError {
    #[error("{:?}", .0)]
    WriteError(#[from] WriteMessageError),
    #[error("{:?}", .0)]
    ReadError(#[from] ReadMessagesError),
    #[error("{:?}", .0)]
    ManageStateError(#[from] ManageStateError),
    #[error("{:?}", .0)]
    TokioError(#[from] tokio::task::JoinError),
}

pub async fn run_client(
    writer: impl Writer + 'static,
    reader: impl Reader + 'static,
    repeat: impl AsyncChannelSender<SimplifiedServerMessage> + 'static,
    states: impl AsyncChannelSender<ClientStateView> + 'static,
    receiv: impl AsyncChannelReceiver<ClientMessage> + 'static,
) -> Result<(), RunClientError> {
    let (smsg_send, smsg_recv) = channel::<SimplifiedServerMessage>(INTERNAL_CHANNEL_BUF_SIZE);

    let (a, b, c) = join3(
        tokio::spawn(log_result!(manage_state(smsg_recv, states, repeat))),
        tokio::spawn(log_result!(send_messages(writer, receiv))),
        tokio::spawn(log_result!(read_server_messages(reader, smsg_send))),
    )
    .await;

    let _: () = a??;
    let _: () = b??;
    let _: () = c??;

    Ok(())
}

#[derive(thiserror::Error, Debug)]
pub enum ManageStateError {
    #[error("Failed to send to channel: {:?}", .0)]
    SendError(#[from] SendError),
    #[error("{:?}", .0)]
    UpdateError(String),
}

impl From<String> for ManageStateError {
    fn from(value: String) -> Self {
        ManageStateError::UpdateError(value)
    }
}

async fn manage_state(
    smesgs: impl AsyncChannelReceiver<SimplifiedServerMessage> + 'static,
    output: impl AsyncChannelSender<ClientStateView> + 'static,
    repeat: impl AsyncChannelSender<SimplifiedServerMessage> + 'static,
) -> Result<(), ManageStateError> {
    let mut smesgs = smesgs;
    let mut state: ClientState = Default::default();

    output.send(Box::new(state.clone().into())).await?; // send state asap!

    while let Some(mesg) = smesgs.receive().await {
        log::trace!("manage_state got {mesg:?}");
        update_state(&mut state, &mesg)?;
        log::trace!("updated state");

        output.send(Box::new(state.clone().into())).await?;
        log::trace!("send state");
        repeat.send(mesg).await?;
        log::trace!("relayed server msg")
    }

    Ok(())
}

fn update_state(
    state: &mut ClientState,
    server_msg: &SimplifiedServerMessage,
) -> Result<(), String> {
    state.last_server_message = Instant::now();
    match server_msg {
        SimplifiedServerMessage::NewRoomState(room_state) => {
            handle_new_room_state(state, room_state)
        }
        SimplifiedServerMessage::Pong(_) => Ok(()),
    }
}
