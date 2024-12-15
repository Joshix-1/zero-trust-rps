use std::{fmt::Display, future::Future};

use async_std::net::TcpStream;

use crate::common::message::{RoomId, RoomState, ServerMessage::RoomUpdate};
use crate::common::result::DynResult;
use crate::common::tcp::TcpWriterExt as _;

use super::types::{Rooms, TcpStreams};

pub async fn for_each_stream<
    'a,
    P: Display + Eq + std::hash::Hash + Clone,
    Fut: Future<Output = DynResult<()>> + 'a,
    F: Fn(TcpStream) -> Fut,
>(
    name: &'static str,
    room_id: &RoomId,
    streams: TcpStreams<P>,
    rooms: Rooms<P>,
    fun: F,
) -> DynResult<()> {
    if let Some(set) = rooms.lock().await.get(room_id) {
        for (peer, user) in set.iter() {
            let stream = {
                let mut guard = streams.lock().await;
                if let Some(stream) = guard.get_mut(&peer) {
                    stream.clone()
                } else {
                    continue;
                }
            };

            eprintln!("Calling {name} for {peer} ({}) in room {room_id}", user.id);
            fun(stream).await?;
        }
    }

    Ok(())
}

pub async fn get_room_state<P>(rooms: &Rooms<P>, room_id: RoomId) -> Option<RoomState> {
    let rooms = rooms.lock().await;

    let mut users: Box<[_]> = rooms.get(&room_id)?.values().copied().collect();

    drop(rooms);

    users.sort_by_key(|u| u.id);

    Some(RoomState { id: room_id, users })
}

pub async fn send_room_update<P: Display + Eq + std::hash::Hash + Clone>(
    room_id: RoomId,
    rooms: &Rooms<P>,
    streams: &TcpStreams<P>,
) -> DynResult<()> {
    let new_state = get_room_state(&rooms, room_id)
        .await
        .ok_or_else(|| format!("No state for {room_id:?}"))?;

    for_each_stream(
        "room_update",
        &room_id,
        streams.clone(),
        rooms.clone(),
        move |mut stream| {
            let new_state = new_state.clone();
            let future = async move { Ok(stream.write_message(RoomUpdate { new_state }).await?) };
            future
        },
    )
    .await
}
