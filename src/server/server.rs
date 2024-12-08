use async_std::stream::StreamExt;
use async_std::task;
use async_std::task::JoinHandle;
use std::fmt::Display;
use uuid::Uuid;

use crate::common::ip_display::IpDisplay;
use crate::common::message::{
    ClientMessage, HashWithData, ServerMessage, UserMove, CRATE_VERSION, PROTOCOL_VERSION,
};
use crate::common::tcp_wrapper::TcpWrapper;
use crate::common::tcp_writer::TcpWriterExt;

use super::options::ServerOptions;

pub async fn main(options: &ServerOptions) -> Result<(), Box<dyn std::error::Error>> {
    let mut incoming = super::sockets::listen(options).await?;

    while let Some(stream) = incoming.next().await {
        let _: JoinHandle<()> = match stream {
            Ok(stream) => task::spawn(async {
                match stream.peer_addr() {
                    Ok(peer) => {
                        let peer: IpDisplay = peer.into();
                        match process(&peer, stream.into()).await {
                            Ok(()) => (),
                            Err(err) => {
                                eprintln!("Disconnected `{peer}`: {err}")
                            }
                        };
                    }
                    Err(err) => eprintln!("Failed to get peer: {err}"),
                }
            }),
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
) -> Result<(), Box<dyn std::error::Error>> {
    eprintln!("Accepted from `{peer}`");

    stream
        .write_message(ServerMessage::Hello(PROTOCOL_VERSION, CRATE_VERSION.into()))
        .await?;

    let mut uuid: Option<Uuid> = None;

    while let Some(msg) = stream.get_next_message::<ClientMessage>().await? {
        println!("{peer}: {msg:?}");
        let _: () = match msg {
            ClientMessage::Ping { c } => {
                stream.write_message(ServerMessage::Pong { c }).await?;
            }
            ClientMessage::Join { room_id, user } => {
                if uuid.is_some() {
                    Err("Already joined")?
                }
                uuid = Some(user);
                eprintln!("User {user} joined {room_id}");
            }
            ClientMessage::Play { value } => {
                stream
                    .write_message(ServerMessage::UserPlayed {
                        value,
                        user: uuid.ok_or_else(|| format!("Not yet joined"))?,
                    })
                    .await?;
            }
            ClientMessage::ConfirmPlay(HashWithData::B3sum { hash, key, data }) => {
                let real_hash = blake3::keyed_hash(&key, data.as_bytes());
                if real_hash != hash {
                    Err(format!("Verifying {hash} failed. Got {real_hash}"))?
                }
                stream
                    .write_message(ServerMessage::Result(
                        vec![UserMove {
                            user: uuid.ok_or_else(|| format!("Not yet joined"))?,
                            data: HashWithData::B3sum { hash, key, data },
                        }]
                        .into_iter()
                        .collect(),
                    ))
                    .await?;
            }
            _ => (),
        };
    }

    eprintln!("Connection closed `{peer}`");
    Ok(())
}
