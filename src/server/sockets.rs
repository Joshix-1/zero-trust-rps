use std::net::SocketAddr;

use async_std::{
    io,
    net::{TcpListener, TcpStream},
    stream::Stream,
};
use futures::stream::select_all;

use crate::common::constants::{LOCALHOST4, LOCALHOST6, ZERO_ADDR6};

use super::ServerOptions;

pub async fn listen(
    options: &ServerOptions,
) -> Result<impl Stream<Item = io::Result<TcpStream>> + Unpin, Box<dyn std::error::Error>> {
    let addresses = if options.public {
        vec![ZERO_ADDR6]
    } else {
        vec![LOCALHOST4, LOCALHOST6]
    };

    let mut listeners = Vec::with_capacity(addresses.len());

    let addresses = addresses
        .into_iter()
        .map(|addr| SocketAddr::new(addr, options.port))
        .map(|addr| create_listener(addr));

    for addr in addresses {
        listeners.push(addr.await?);
    }

    Ok(select_all(
        listeners
            .into_iter()
            .map(TcpListener::into_incoming)
            .map(Box::pin),
    ))
}

async fn create_listener(addr: SocketAddr) -> Result<TcpListener, Box<dyn std::error::Error>> {
    let listener = TcpListener::bind(addr).await?;
    eprintln!("Listening on {}", listener.local_addr()?);
    Ok(listener)
}
