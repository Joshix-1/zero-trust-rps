use std::{fmt::Display, future::Future};

use async_std::net::TcpStream;

use crate::common::message::RoomId;
use crate::common::result::DynResult;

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

            eprintln!("Calling {name} for {peer} ({user}) in room {room_id}");
            fun(stream).await?;
        }
    }

    Ok(())
}
