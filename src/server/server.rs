use async_std::sync::Mutex;
use async_std::task::{self, JoinHandle};
use futures::future::join_all;
use quinn::{Endpoint, SendStream, VarInt};
use std::collections::HashMap;
use std::sync::Arc;

use crate::common::ip_display::IpDisplay;
use crate::common::quic::reader::QuicReader;
use crate::common::result::DynResult;

use super::options::ServerOptions;
use super::process::process;
use super::types::{Connections, Rooms};
use super::utils::send_room_update;

pub async fn main(options: &ServerOptions) -> Result<(), Box<dyn std::error::Error>> {
    let streams = Arc::new(Mutex::new(HashMap::new()));
    let rooms = Arc::new(Mutex::new(HashMap::new()));

    let futures = super::sockets::listen(options)
        .await?
        .into_iter()
        .map(|endpoint| {
            eprintln!(
                "Accepting connections on {} ({})",
                endpoint
                    .local_addr()
                    .map(|addr| format!("{addr}"))
                    .unwrap_or_else(|err| format!("{err:?}")),
                options.domain
            );
            handle_endpoint(endpoint, streams.clone(), rooms.clone())
        })
        .collect::<Vec<_>>();

    join_all(futures).await;

    Ok(())
}

async fn handle_endpoint(
    endpoint: Endpoint,
    streams: Connections<IpDisplay, SendStream>,
    rooms: Rooms<IpDisplay>,
) -> DynResult<()> {
    while let Some(stream) = endpoint.accept().await {
        let jh: JoinHandle<()> = match stream.accept() {
            Ok(stream) => {
                let peer: IpDisplay = stream.remote_address().into();
                match stream.await {
                    Ok(connection) => match connection.open_bi().await {
                        Ok((writer, reader)) => {
                            let streams = streams.clone();
                            let rooms = rooms.clone();
                            // TODO: SPAWN not LOCAL!
                            task::spawn_local(async move {
                                {
                                    let mut guard = streams.lock().await;
                                    (*guard).insert(peer, writer);
                                };
                                match process(
                                    &peer,
                                    QuicReader::from(reader),
                                    streams.clone(),
                                    rooms.clone(),
                                )
                                .await
                                {
                                    Ok(()) => (),
                                    Err(err) => {
                                        connection
                                            .close(VarInt::from_u32(0), format!("{err}").as_ref());
                                        eprintln!("Disconnected `{peer}`: {err}")
                                    }
                                };
                                // CLEAN UP
                                let mut updated_rooms = vec![];
                                {
                                    let mut guard = rooms.lock().await;
                                    let mut empty_keys = Vec::new();
                                    for (key, value) in guard.iter_mut() {
                                        let updated = value.users.remove(&peer).is_some();
                                        if value.users.is_empty() {
                                            empty_keys.push(*key);
                                        } else if updated {
                                            updated_rooms.push(*key);
                                        }
                                    }
                                    for key in empty_keys {
                                        guard.remove(&key);
                                    }
                                    eprintln!("ROOMS: {:?}", *guard);
                                };
                                {
                                    let mut guard = streams.lock().await;
                                    (*guard).remove(&peer);
                                    eprintln!("STREAMS: {:?}", guard.keys());
                                };
                                for room in updated_rooms {
                                    if let Err(err) = send_room_update(room, &rooms, &streams).await
                                    {
                                        eprintln!("Failed to send room update: {err:?}");
                                    }
                                }
                            })
                        }
                        Err(err) => {
                            eprintln!("Failed to accept bi: {err:?}");
                            continue;
                        }
                    },
                    Err(err) => {
                        eprintln!("Failed to await connecting: {err:?}");
                        continue;
                    }
                }
            }
            Err(err) => {
                eprintln!("Failed to get stream: {err}");
                continue;
            }
        };
        drop(jh);
    }
    Ok(())
}
