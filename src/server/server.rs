use async_std::net::TcpStream;
use async_std::stream::StreamExt;
use async_std::task::JoinHandle;
use async_std::{io, task};
use std::fmt::Display;

use crate::common::constants::BUFFER_SIZE;
use crate::common::ip_display::IpDisplay;
use crate::common::message::{ClientMessage, ServerMessage, CRATE_VERSION, PROTOCOL_VERSION};
use crate::common::tcp_writer::TcpWriterExt;
use crate::common::utils::get_next_message;

use super::options::ServerOptions;

pub async fn main(options: &ServerOptions) -> Result<(), Box<dyn std::error::Error>> {
    let mut incoming = super::sockets::listen(options).await?;

    while let Some(stream) = incoming.next().await {
        let _: JoinHandle<()> = match stream {
            Ok(stream) => task::spawn(async {
                match stream.peer_addr() {
                    Ok(peer) => {
                        let peer: IpDisplay = peer.into();
                        match process(&peer, stream).await {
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
    stream: TcpStream,
) -> Result<(), Box<dyn std::error::Error>> {
    eprintln!("Accepted from `{peer}`");

    let mut reader = io::BufReader::new(stream.clone());
    let mut writer = stream;

    writer
        .write_message(ServerMessage::Hello(PROTOCOL_VERSION, CRATE_VERSION.into()))
        .await?;

    let mut buffer = String::with_capacity(BUFFER_SIZE);
    while let Some(msg) = get_next_message::<ClientMessage>(&mut reader, &mut buffer).await? {
        println!("{peer}: {msg:?}");
        let _: () = match msg {
            ClientMessage::Ping { c } => {
                writer.write_message(ServerMessage::Pong { c }).await?;
            }
            _ => (),
        };
    }

    eprintln!("Connection closed `{peer}`");
    Ok(())
}
