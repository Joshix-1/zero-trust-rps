use async_std::net::TcpStream;

use crate::common::{
    connection::{ConnectionWrapper, Reader, Writer},
    message::{ClientMessage, ServerMessage, PROTOCOL_VERSION},
};

use super::ClientOptions;

async fn create_connection(
    options: &ClientOptions,
) -> Result<impl ConnectionWrapper, Box<dyn std::error::Error>> {
    let stream = TcpStream::connect(options.address).await?;

    Ok(crate::common::tcp::wrapper::TcpWrapper::from(stream))
}

pub async fn initialize_connection(
    options: &ClientOptions,
) -> Result<impl ConnectionWrapper, Box<dyn std::error::Error>> {
    eprintln!("Connecting to {}", options.address);

    let mut stream = create_connection(options).await?;

    let (server_version, hash) = match stream.get_next_message::<ServerMessage>().await? {
        Some(ServerMessage::Hello(vprot, vcrate, hash)) => {
            if vprot == PROTOCOL_VERSION {
                (vcrate, hash)
            } else {
                Err(format!(
                    "Server ({vcrate}) using unsupported protocol {vprot}"
                ))?
            }
        }
        Some(other) => Err(format!("Got unexpected first message: {other:?}"))?,
        None => Err("Got no message.")?,
    };

    let random_num = rand::random();
    stream
        .write_message(ClientMessage::Ping { c: random_num })
        .await?;

    match stream.get_next_message::<ServerMessage>().await? {
        Some(ServerMessage::Pong { c }) if c == random_num => {
            eprintln!("Connected to Server ({server_version}, {hash})");
            Ok(stream)
        }
        Some(other) => Err(format!("Got unexpected second message: {other:?}"))?,
        None => Err("Got no message.")?,
    }
}
