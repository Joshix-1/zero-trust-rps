use async_std::net::TcpStream;

use crate::common::message::{ClientMessage, ServerMessage, PROTOCOL_VERSION};
use crate::common::tcp_wrapper::TcpWrapper;
use crate::common::tcp_writer::TcpWriterExt as _;

use super::ClientOptions;

pub async fn main(options: &ClientOptions) -> Result<(), Box<dyn std::error::Error>> {
    eprintln!("Connecting to {}", options.address);
    let stream = TcpStream::connect(options.address).await?;

    let mut stream: TcpWrapper = stream.into();

    let _: () = confirm_connection(&mut stream).await?;

    while let Some(msg) = stream.get_next_message::<ServerMessage>().await? {
        println!("{:?}", msg);
        let _: () = match msg {
            ServerMessage::Ping { s } => stream.write_message(ClientMessage::Pong { s }).await?,
            _ => (),
        };
    }

    Ok(())
}

async fn confirm_connection(stream: &mut TcpWrapper) -> Result<(), Box<dyn std::error::Error>> {
    let server_version = match stream.get_next_message::<ServerMessage>().await? {
        Some(ServerMessage::Hello(vprot, vcrate)) => {
            if vprot == PROTOCOL_VERSION {
                vcrate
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
            eprintln!("Connected to Server ({server_version})");
            Ok(())
        }
        Some(other) => Err(format!("Got unexpected second message: {other:?}"))?,
        None => Err("Got no message.")?,
    }
}
