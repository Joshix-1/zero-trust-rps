use std::{collections::HashMap, fmt::Display};

use uuid::Uuid;

use crate::{
    common::{
        constants::{COMMIT_HASH, CRATE_VERSION},
        message::{ClientMessage, RoomId, ServerMessage, UserMove, PROTOCOL_VERSION},
        tcp::*,
    },
    server::utils::for_each_stream,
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

    let mut uuid: Option<Uuid> = None;
    let mut room: Option<RoomId> = None;

    while let Some(msg) = stream.get_next_message::<ClientMessage>().await? {
        eprintln!("{peer}: {msg:?}");
        let _: () = match msg {
            ClientMessage::Ping { c } => {
                stream.write_message(ServerMessage::Pong { c }).await?;
            }
            ClientMessage::Join { room_id, user } => {
                if let Some(old_room_id) = room {
                    // remove from old room
                    if let Some(set) = rooms.lock().await.get_mut(&old_room_id) {
                        set.remove(&peer);
                    }
                    // TODO: room update??
                }
                let already_in_room: Box<[Uuid]> = {
                    let mut guard = rooms.lock().await;

                    let map = guard.entry(room_id).or_insert_with(HashMap::new);

                    let already_in_room = map.values().copied().collect();

                    map.insert(peer.clone(), user);

                    already_in_room
                };
                uuid = Some(user);
                room = Some(room_id);
                eprintln!("User {user} joined {room_id}");
                for_each_stream(
                    "user_joined",
                    &room_id,
                    streams.clone(),
                    rooms.clone(),
                    move |mut stream| async move {
                        Ok(stream
                            .write_message(ServerMessage::UserJoined { room_id, user })
                            .await?)
                    },
                )
                .await?;
                for user in already_in_room {
                    stream
                        .write_message(ServerMessage::UserJoined { room_id, user })
                        .await?;
                }
            }
            ClientMessage::Play { value } => {
                for_each_stream(
                    "user_played",
                    &room.ok_or_else(|| format!("{peer} not yet in room"))?,
                    streams.clone(),
                    rooms.clone(),
                    move |mut stream| async move {
                        Ok(stream
                            .write_message(ServerMessage::UserPlayed {
                                value,
                                user: uuid.ok_or_else(|| format!("Not yet joined"))?,
                            })
                            .await?)
                    },
                )
                .await?;
            }
            ClientMessage::ConfirmPlay(hash_with_data) => {
                hash_with_data.verify()?;
                for_each_stream(
                    "send_result",
                    &room.ok_or_else(|| format!("{peer} not yet in room"))?,
                    streams.clone(),
                    rooms.clone(),
                    move |mut stream| {
                        let hash_with_data = hash_with_data.clone();
                        let future = async move {
                            Ok(stream
                                .write_message(ServerMessage::Result(
                                    vec![UserMove {
                                        user: uuid.ok_or_else(|| format!("Not yet joined"))?,
                                        data: hash_with_data,
                                    }]
                                    .into_iter()
                                    .collect(),
                                ))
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
