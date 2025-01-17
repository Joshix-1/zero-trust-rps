use std::time::Duration;

use quinn::{Connection, VarInt};
use rand::{thread_rng, Rng};
use tokio::{
    sync::mpsc::{channel, error::SendError},
    task::JoinError,
};

use crate::common::{
    message::{RoomId, RpsData, UserState},
    rps::{simple_move::SimpleUserMove, state::RpsState},
};

use super::{
    connection::{
        conn::{run_client, RunClientError},
        init::initialize_connection,
    },
    state::ClientStateView,
};

#[allow(unused)]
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
#[allow(clippy::enum_variant_names)]
pub enum RunBotError {
    #[error("Could not send over channel: {}", .0)]
    ChannelSendError(#[from] SendError<SimpleUserMove>),
    #[error("Failed to initialize Connection: {}", .0)]
    #[allow(unused)]
    InitError(String),
    #[error("Error while running: {}", .0)]
    RunClientError(#[from] RunClientError),
    #[error("Could not join: {}", .0)]
    TokioError(#[from] JoinError),
}

#[allow(dead_code)]
pub async fn run_bot(
    id: usize,
    connection: Connection,
    room_id: RoomId,
    domain: String,
    port: u16,
) -> Result<(), RunBotError> {
    log::info!("Run bot {id} for room {room_id}, connect to {domain}:{port} ({connection:?})");
    match _run_bot(connection, room_id, domain.as_str(), port).await {
        Ok(()) => {
            log::info!("Bot {id} finished");
            Ok(())
        }
        Err(err) => {
            log::error!("Bot {id} exited with error: {err:?}");
            Err(err)
        }
    }
}

async fn _run_bot(
    connection: Connection,
    room_id: RoomId,
    domain: &str,
    port: u16,
) -> Result<(), RunBotError> {
    let (connection, writer, reader) = initialize_connection(connection, domain, port)
        .await
        .map_err(|err| RunBotError::InitError(format!("{err}")))?;

    let (umove_send, umove_recv) = channel::<SimpleUserMove>(1);
    let (state_send, mut state_recv) = channel::<ClientStateView>(1);

    let jh = tokio::spawn(run_client(None, writer, reader, (), state_send, umove_recv));

    let mut error = None;
    let mut last_state = RpsState::BeforeRoom;
    let mut requested_state_change = false;

    while let Some(state) = state_recv.recv().await {
        log::trace!("Got new state: {state:?}");
        // TODO on error
        if state.state != last_state || error != state.last_error {
            requested_state_change = false;
            last_state = state.state;
            error = state.last_error.clone();
        } else {
            let duration = Duration::from_millis(thread_rng().gen_range(500..900));
            log::trace!("Waiting for: {duration:?}");
            tokio::time::sleep(duration).await;
        }
        if requested_state_change {
            continue;
        }
        use super::super::rps::state::RpsState::*;
        match state.state {
            BeforeRoom => {
                requested_state_change = true;
                umove_send.send(SimpleUserMove::JoinRoom(room_id)).await?
            }
            InRoom => {
                if let Some(room) = state.room.as_ref() {
                    if let Some(round) = room.round.as_ref() {
                        if room
                            .users
                            .iter()
                            .filter(|u| round.users.contains(&u.id))
                            .all(|u| matches!(u.state, UserState::InRoom | UserState::Played(_)))
                        {
                            requested_state_change = true;
                            let choice: usize = rand::thread_rng().gen_range(0..RPS_CHOICES.len());
                            let choice: RpsData = RPS_CHOICES[choice];
                            umove_send.send(SimpleUserMove::Play(choice)).await?
                        }
                    } else if room.users.len() > 1 {
                        requested_state_change = true;
                        let choice: usize = rand::thread_rng().gen_range(0..RPS_CHOICES.len());
                        let choice: RpsData = RPS_CHOICES[choice];
                        umove_send.send(SimpleUserMove::Play(choice)).await?
                    }
                }
            }
            Played => {
                if let Some(room) = state.room.as_ref() {
                    if let Some(round) = room.round.as_ref() {
                        if room
                            .users
                            .iter()
                            .filter(|u| round.users.contains(&u.id))
                            .all(|u| {
                                matches!(u.state, UserState::Played(_) | UserState::Confirmed(_))
                            })
                        {
                            requested_state_change = true;
                            umove_send.send(SimpleUserMove::ConfirmPlay).await?
                        }
                    }
                }
            }
            Confirmed => {
                if let Some(room) = state.room.as_ref() {
                    if let Some(round) = room.round.as_ref() {
                        if room
                            .users
                            .iter()
                            .filter(|u| round.users.contains(&u.id))
                            .all(|u| matches!(u.state, UserState::InRoom | UserState::Confirmed(_)))
                        {
                            requested_state_change = true;
                            umove_send.send(SimpleUserMove::BackToRoom).await?
                        }
                    }
                }
            }
        }
    }

    let _: () = jh.await??;

    connection.close(VarInt::from_u32(0), &[]);

    Ok(())
}
