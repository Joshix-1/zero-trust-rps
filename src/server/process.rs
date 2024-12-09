use std::fmt::Display;

use uuid::Uuid;

use crate::common::{
    message::{ClientMessage, RoomId, ServerMessage, UserMove, CRATE_VERSION, PROTOCOL_VERSION},
    tcp_wrapper::TcpWrapper,
    tcp_writer::TcpWriterExt,
};

use super::pub_sub::Rooms;

pub(super) async fn process<P: Display>(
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
