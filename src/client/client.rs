use async_std::net::TcpStream;
use read_stdin::prompt_until_ok;
use uuid::Uuid;

use crate::common::message::{
    B3Key, ClientMessage, Hash, HashWithData, RoomId, ServerMessage, PROTOCOL_VERSION,
};
use crate::common::tcp_wrapper::TcpWrapper;
use crate::common::tcp_writer::TcpWriterExt as _;
use crate::common::utils::get_random_bytes;

use super::ClientOptions;

pub async fn main(options: &ClientOptions) -> Result<(), Box<dyn std::error::Error>> {
    eprintln!("Connecting to {}", options.address);
    let stream = TcpStream::connect(options.address).await?;

    let mut stream: TcpWrapper = stream.into();

    let _: () = confirm_connection(&mut stream).await?;

    let user = Uuid::from_bytes(get_random_bytes());
    eprintln!("Du: {user}");

    let room_id: RoomId = prompt_until_ok("Room-Id: ");

    stream
        .write_message(ClientMessage::Join { room_id, user })
        .await?;

    let key: B3Key = get_random_bytes();
    let data: String = prompt_until_ok("Rock/Paper/Scissors: ");

    let hash = blake3::keyed_hash(&key, data.as_bytes());

    stream
        .write_message(ClientMessage::Play {
            value: Hash::B3sum(hash),
        })
        .await?;

    let _ = prompt_until_ok::<String>("Send confirm [Y]: ");

    stream
        .write_message(ClientMessage::ConfirmPlay(HashWithData::B3sum {
            hash,
            key,
            data,
        }))
        .await?;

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
