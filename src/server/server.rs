use async_std::stream::StreamExt;
use async_std::task;
use async_std::task::JoinHandle;
use std::fmt::Display;

use crate::common::ip_display::IpDisplay;
use crate::common::message::{ClientMessage, ServerMessage, CRATE_VERSION, PROTOCOL_VERSION};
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

    while let Some(msg) = stream.get_next_message::<ClientMessage>().await? {
        println!("{peer}: {msg:?}");
        let _: () = match msg {
            ClientMessage::Ping { c } => {
                stream.write_message(ServerMessage::Pong { c }).await?;
            }
            _ => (),
        };
    }

    eprintln!("Connection closed `{peer}`");
    Ok(())
}
