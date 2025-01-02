use std::net::IpAddr;

use quinn::VarInt;
use rand::Rng;
use tokio::{
    sync::mpsc::{error::SendError, unbounded_channel},
    task::JoinError,
};

use crate::common::{
    connection::{create_quic_connection, CreateQuicConnectionError},
    message::{RoomId, RpsData},
};

use super::{
    connection::{
        conn::{run_client, RunClientError},
        init::initialize_connection,
    },
    simple_move::SimpleUserMove,
    state::ClientStateView,
};

const RPS_CHOICES: [RpsData; 3] = unsafe {
    [
        RpsData::new_unchecked([
            240, 159, 170, 168, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ]),
        RpsData::new_unchecked([
            240, 159, 147, 156, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ]),
        RpsData::new_unchecked([
            226, 156, 130, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ]),
    ]
};

#[derive(thiserror::Error, Debug)]
pub enum RunBotError {
    #[error("Failed to connect: {:?}", .0)]
    ConnFailure(#[from] CreateQuicConnectionError),
    #[error("Could not send over channel: {:?}", .0)]
    ChannelSendError(#[from] SendError<SimpleUserMove>),
    #[error("Failed to initialize Connection: {}", .0)]
    InitError(String),
    #[error("Error while running: {:?}", .0)]
    RunClientError(#[from] RunClientError),
    #[error("Could not join: {:?}", .0)]
    TokioError(#[from] JoinError),
}

pub async fn run_bot(
    room_id: RoomId,
    domain: String,
    port: u16,
    ip: Option<IpAddr>,
) -> Result<(), RunBotError> {
    let connection = create_quic_connection(domain.as_str(), port, ip).await?;

    let (connection, writer, reader) = initialize_connection(connection, domain.as_str(), port)
        .await
        .map_err(|err| RunBotError::InitError(format!("{err}")))?;

    let (umove_send, umove_recv) = unbounded_channel::<SimpleUserMove>();
    let (state_send, mut state_recv) = unbounded_channel::<ClientStateView>();

    let jh = tokio::spawn(run_client(None, writer, reader, (), state_send, umove_recv));

    while let Some(state) = state_recv.recv().await {
        // TODO: only do move if client would allow it!
        use super::state::RpsState::*;
        match state.state {
            BeforeRoom => umove_send.send(SimpleUserMove::JoinRoom(room_id))?,
            InRoom => umove_send.send(SimpleUserMove::Play(
                RPS_CHOICES[rand::thread_rng().gen_range(0..RPS_CHOICES.len())],
            ))?,
            Played => umove_send.send(SimpleUserMove::ConfirmPlay)?,
            Confirmed => umove_send.send(SimpleUserMove::BackToRoom)?,
        }
    }

    let _: () = jh.await??;

    connection.close(VarInt::from_u32(0), &[]);

    Ok(())
}
