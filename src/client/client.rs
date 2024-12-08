use async_std::io::BufReader;
use async_std::net::TcpStream;

use crate::common::constants::BUFFER_SIZE;
use crate::common::message::{ClientMessage, ServerMessage, PROTOCOL_VERSION};
use crate::common::tcp_writer::TcpWriterExt as _;
use crate::common::utils::get_next_message;

use super::ClientOptions;

pub async fn main(options: &ClientOptions) -> Result<(), Box<dyn std::error::Error>> {
    eprintln!("Connecting to {}", options.address);
    let stream = TcpStream::connect(options.address).await?;

    let mut reader = BufReader::new(stream.clone());
    let mut writer = stream.clone();
    let mut buffer = String::with_capacity(BUFFER_SIZE);

    let _: () = confirm_connection(&mut writer, &mut reader, &mut buffer).await?;

    while let Some(msg) = get_next_message::<ServerMessage>(&mut reader, &mut buffer).await? {
        println!("{:?}", msg);
        let _: () = match msg {
            ServerMessage::Ping { s } => writer.write_message(ClientMessage::Pong { s }).await?,
            _ => (),
        };
    }

    Ok(())
}

async fn confirm_connection(
    writer: &mut TcpStream,
    reader: &mut BufReader<TcpStream>,
    buffer: &mut String,
) -> Result<(), Box<dyn std::error::Error>> {
    let server_version = match get_next_message::<ServerMessage>(reader, buffer).await? {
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
    writer
        .write_message(ClientMessage::Ping { c: random_num })
        .await?;

    match get_next_message::<ServerMessage>(reader, buffer).await? {
        Some(ServerMessage::Pong { c }) if c == random_num => {
            eprintln!("Connected to Server ({server_version})");
            Ok(())
        }
        Some(other) => Err(format!("Got unexpected second message: {other:?}"))?,
        None => Err("Got no message.")?,
    }
}
