use crate::common::ip_display::IpDisplay;
use async_std::stream::StreamExt;
use async_std::sync::Mutex;
use async_std::task;
use async_std::task::JoinHandle;
use std::collections::HashMap;
use std::sync::Arc;

use super::options::ServerOptions;
use super::process::process;
use super::pub_sub::{create_pub_sub, Rooms};

pub async fn main(options: &ServerOptions) -> Result<(), Box<dyn std::error::Error>> {
    let rooms: Rooms = Arc::new(Mutex::new(HashMap::new()));

    let pub_sub = create_pub_sub();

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
