use async_std::net::TcpStream;

use crate::common::{
    message::{ClientMessage, ServerMessage, PROTOCOL_VERSION},
    tcp::*,
};

use super::ClientOptions;

pub async fn initialize_connection(
    options: &ClientOptions,
) -> Result<TcpWrapper, Box<dyn std::error::Error>> {
    eprintln!("Connecting to {}", options.address);

    let stream = TcpStream::connect(options.address).await?;

    let mut stream: TcpWrapper = stream.into();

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
