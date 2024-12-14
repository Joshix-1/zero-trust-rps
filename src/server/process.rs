use std::{collections::HashMap, fmt::Display};

use crate::{
    common::{
        constants::{COMMIT_HASH, CRATE_VERSION},
        message::{ClientMessage, RoomId, ServerMessage, User, UserState, PROTOCOL_VERSION},
        tcp::*,
    },
    server::utils::{for_each_stream, get_room_state},
};

use super::types::{Rooms, TcpStreams};

pub(crate) async fn process<P: Display + Eq + std::hash::Hash + Clone>(
    peer: &P,
    mut stream: TcpWrapper,
    streams: TcpStreams<P>,
    rooms: Rooms<P>,
) -> Result<(), Box<dyn std::error::Error>> {
    eprintln!("Accepted from `{peer}`");

    stream
        .write_message(ServerMessage::Hello(
            PROTOCOL_VERSION,
            CRATE_VERSION.into(),
            COMMIT_HASH,
        ))
        .await?;

    let mut user: Option<User> = None;
    let mut room: Option<RoomId> = None;

    while let Some(msg) = stream.get_next_message::<ClientMessage>().await? {
        eprintln!("{peer}: {msg:?}");
        let _: () = match msg {
            ClientMessage::Ping { c } => {
                stream.write_message(ServerMessage::Pong { c }).await?;
            }
            ClientMessage::Join {
                room_id,
                user: uuid,
            } => {
                if let Some(old_room_id) = room {
                    // remove from old room
                    if let Some(set) = rooms.lock().await.get_mut(&old_room_id) {
                        set.remove(&peer);
                    }
                    // TODO: room update??
                }
                rooms
                    .lock()
                    .await
                    .entry(room_id)
                    .or_insert_with(HashMap::new)
                    .insert(
                        peer.clone(),
                        User {
                            id: uuid,
                            state: UserState::InRoom,
                        },
                    );

                user = Some(User {
                    id: uuid,
                    state: UserState::InRoom,
                });
                room = Some(room_id);
                eprintln!("User {uuid} joined {room_id}");
                let new_state = get_room_state(&rooms, room_id)
                    .await
                    .ok_or_else(|| format!("No state for {room:?}"))?;
                for_each_stream(
                    "user_joined",
                    &room_id,
                    streams.clone(),
                    rooms.clone(),
                    move |mut stream| {
                        let new_state = new_state.clone();
                        let future = async move {
                            Ok(stream
                                .write_message(ServerMessage::RoomUpdate { new_state })
                                .await?)
                        };
                        future
                    },
                )
                .await?;
            }
            ClientMessage::Play { value } => {
                let mut u = user.ok_or_else(|| format!("{peer} not yet in room"))?;
                u.state = UserState::Played(value);
                user = Some(u);
                eprintln!("{user:?}");
                let room_id = room.expect("should exist if user exists");
                rooms
                    .lock()
                    .await
                    .entry(room_id)
                    .or_insert_with(HashMap::new)
                    .insert(peer.clone(), u);
                let new_state = get_room_state(&rooms, room_id)
                    .await
                    .ok_or_else(|| format!("No state for {room:?}"))?;
                for_each_stream(
                    "user_played",
                    &room.expect("checked room above"),
                    streams.clone(),
                    rooms.clone(),
                    move |mut stream| {
                        let new_state = new_state.clone();
                        let future = async move {
                            Ok(stream
                                .write_message(ServerMessage::RoomUpdate { new_state })
                                .await?)
                        };
                        future
                    },
                )
                .await?;
            }
            ClientMessage::ConfirmPlay(hash_with_data) => {
                hash_with_data.verify()?;
                let mut u = user.ok_or_else(|| format!("{peer} not yet in room"))?;
                if let UserState::Played(hash) = u.state {
                    if &hash_with_data.get_hash() != hash.as_ref() {
                        Err(format!(
                            "User played wrong hash {} expected {}",
                            hash_with_data.get_hash(),
                            hash.as_ref()
                        ))?
                    }
                } else {
                    Err(format!(
                        "User tried to confirm play when state was {:?}",
                        u.state
                    ))?
                }
                let room_id = room.expect("should exist if user exists");
                u.state = UserState::Confirmed(hash_with_data);
                user = Some(u);
                rooms
                    .lock()
                    .await
                    .entry(room_id)
                    .or_insert_with(HashMap::new)
                    .insert(peer.clone(), u);
                let new_state = get_room_state(&rooms, room_id)
                    .await
                    .ok_or_else(|| format!("No state for {room:?}"))?;
                for_each_stream(
                    "send_result",
                    &room.ok_or_else(|| format!("{peer} not yet in room"))?,
                    streams.clone(),
                    rooms.clone(),
                    move |mut stream| {
                        let new_state = new_state.clone();
                        let future = async move {
                            Ok(stream
                                .write_message(ServerMessage::RoomUpdate { new_state })
                                .await?)
                        };
                        future
                    },
                )
                .await?;

                eprintln!("Sent result to `{peer}`");
            }
            _ => (),
        };
    }

    eprintln!("Connection closed `{peer}`");
    Ok(())
}
