use async_std::channel::Sender;
use async_std::stream::StreamExt;
use async_std::sync::Mutex;
use async_std::task;
use async_std::task::JoinHandle;
use std::collections::HashMap;
use std::fmt::Display;
use std::sync::Arc;
use uuid::Uuid;

use crate::common::ip_display::IpDisplay;
use crate::common::message::{
    ClientMessage, HashWithData, RoomId, ServerMessage, UserMove, CRATE_VERSION, PROTOCOL_VERSION,
};
use crate::common::tcp_wrapper::TcpWrapper;
use crate::common::tcp_writer::TcpWriterExt;

use super::options::ServerOptions;

type Rooms = Arc<Mutex<HashMap<RoomId, HashMap<Uuid, RoomUser>>>>;

enum RoomUser {
    Exists,
    Moved(crate::common::message::Hash),
    Confirmed(HashWithData),
}

pub async fn main(options: &ServerOptions) -> Result<(), Box<dyn std::error::Error>> {
    let rooms: Rooms = Arc::new(Mutex::new(HashMap::new()));

    let mut incoming = super::sockets::listen(options).await?;

    while let Some(stream) = incoming.next().await {
        let _: JoinHandle<()> = match stream {
            Ok(stream) => {
                let rooms = rooms.clone();
                task::spawn(async {
                    match stream.peer_addr() {
                        Ok(peer) => {
                            let peer: IpDisplay = peer.into();
                            match process(&peer, stream.into(), rooms).await {
                                Ok(()) => (),
                                Err(err) => {
                                    eprintln!("Disconnected `{peer}`: {err}")
                                }
                            };
                        }
                        Err(err) => eprintln!("Failed to get peer: {err}"),
                    }
                })
            }
            Err(err) => {
                eprintln!("Failed to get stream: {err}");
                continue;
            }
        };
    }
    Ok(())
}

async fn process<P: Display>(
    peer: &P,
    mut stream: TcpWrapper,
    rooms: Rooms,
) -> Result<(), Box<dyn std::error::Error>> {
    eprintln!("Accepted from `{peer}`");

    stream
        .write_message(ServerMessage::Hello(PROTOCOL_VERSION, CRATE_VERSION.into()))
        .await?;

    let mut uuid: Option<Uuid> = None;
    let mut room: Option<RoomId> = None;

    while let Some(msg) = stream.get_next_message::<ClientMessage>().await? {
        println!("{peer}: {msg:?}");
        let _: () = match msg {
            ClientMessage::Ping { c } => {
                stream.write_message(ServerMessage::Pong { c }).await?;
            }
            ClientMessage::Join { room_id, user } => {
                if uuid.is_some() || room.is_some() {
                    Err("Already joined")?
                }
                uuid = Some(user);
                room = Some(room_id);
                eprintln!("User {user} joined {room_id}");
                stream
                    .write_message(ServerMessage::UserJoined { room_id, user })
                    .await?;
            }
            ClientMessage::Play { value } => {
                stream
                    .write_message(ServerMessage::UserPlayed {
                        value,
                        user: uuid.ok_or_else(|| format!("Not yet joined"))?,
                    })
                    .await?;
            }
            ClientMessage::ConfirmPlay(hash_with_data) => {
                hash_with_data.verify()?;
                stream
                    .write_message(ServerMessage::Result(
                        vec![UserMove {
                            user: uuid.ok_or_else(|| format!("Not yet joined"))?,
                            data: hash_with_data,
                        }]
                        .into_iter()
                        .collect(),
                    ))
                    .await?;
                eprintln!("Sent result tos `{peer}`");
                return Ok(());
            }
            _ => (),
        };
    }

    eprintln!("Connection closed `{peer}`");
    Ok(())
}
