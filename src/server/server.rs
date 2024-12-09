use async_std::stream::StreamExt;
use async_std::sync::Mutex;
use async_std::task;
use async_std::task::JoinHandle;
use std::collections::HashMap;
use std::sync::Arc;

use crate::common::ip_display::IpDisplay;

use super::options::ServerOptions;
use super::process::process;

pub async fn main(options: &ServerOptions) -> Result<(), Box<dyn std::error::Error>> {
    let streams = Arc::new(Mutex::new(HashMap::new()));
    let rooms = Arc::new(Mutex::new(HashMap::new()));

    let mut incoming = super::sockets::listen(options).await?;

    while let Some(stream) = incoming.next().await {
        let _: JoinHandle<()> = match stream {
            Ok(stream) => {
                let streams = streams.clone();
                let rooms = rooms.clone();
                task::spawn(async move {
                    match stream.peer_addr() {
                        Ok(peer) => {
                            let peer: IpDisplay = peer.into();
                            {
                                let mut guard = streams.lock().await;
                                (*guard).insert(peer, stream.clone());
                            };
                            match process(&peer, stream.into(), streams.clone(), rooms.clone())
                                .await
                            {
                                Ok(()) => (),
                                Err(err) => {
                                    eprintln!("Disconnected `{peer}`: {err}")
                                }
                            };
                            // CLEAN UP
                            {
                                let mut guard = rooms.lock().await;
                                for value in guard.values_mut() {
                                    value.remove(&peer);
                                }
                            };
                            {
                                let mut guard = streams.lock().await;
                                (*guard).remove(&peer);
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
