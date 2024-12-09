use std::any::type_name;

use async_std::io::stdin;
use async_std::net::TcpStream;
use async_std::task::spawn;
use futures::future::try_join;
use read_stdin::prompt_until_ok;
use uuid::Uuid;

use crate::common::message::{
    B3Key, ClientMessage, Hash, HashWithData, RoomId, ServerMessage, UserMove, PROTOCOL_VERSION,
};
use crate::common::tcp_reader::GetNextMessageError;
use crate::common::tcp_wrapper::TcpWrapper;
use crate::common::tcp_writer::TcpWriterExt as _;
use crate::common::utils::get_random_bytes;

use super::ClientOptions;

#[derive(thiserror::Error, Debug)]
enum Error {
    #[error("error")]
    Err(String),
    #[error("failed to get next message")]
    GNME(#[from] GetNextMessageError),
    #[error("io error")]
    IO(#[from] std::io::Error),
}

impl From<Box<dyn std::error::Error>> for Error {
    fn from(value: Box<dyn std::error::Error>) -> Self {
        Error::Err(format!("{value:?}"))
    }
}

pub async fn main(options: &ClientOptions) -> Result<(), Box<dyn std::error::Error>> {
    eprintln!("Connecting to {}", options.address);
    let stream = TcpStream::connect(options.address).await?;

    let mut stream: TcpWrapper = stream.into();

    let _: () = confirm_connection(&mut stream).await?;

    let user = Uuid::from_bytes(get_random_bytes());
    eprintln!("Du: {user}");

    let room_id: RoomId = prompt_until_ok(&format!("Room-Id ({}): ", type_name::<RoomId>()));

    stream
        .write_message(ClientMessage::Join { room_id, user })
        .await?;

    loop {
        let mut writer = stream.get_stream().clone();

        let confirm_play = spawn(async move {
            let key: B3Key = get_random_bytes();
            let data: String = prompt_until_ok("Rock/Paper/Scissors (str): ");

            let data = data.trim_end().to_owned();

            let hash = blake3::keyed_hash(&key, data.as_bytes());

            writer
                .write_message(ClientMessage::Play {
                    value: Hash::B3sum(hash),
                })
                .await?;
            eprintln!("Send confirm on new line input");

            {
                let mut buffer = String::new();
                let stdin = stdin();
                stdin.read_line(&mut buffer).await?;
            }

            writer
                .write_message(ClientMessage::ConfirmPlay(HashWithData::B3sum {
                    hash,
                    key,
                    data,
                }))
                .await?;

            Result::<(), Error>::Ok(())
        });

        let print_messages = async {
            println!("messages");
            let mut play_count = 0;
            while let Some(msg) = stream.get_next_message::<ServerMessage>().await? {
                println!("{msg:?}");
                let _: () = match msg {
                    ServerMessage::Ping { s } => {
                        stream.write_message(ClientMessage::Pong { s }).await?
                    }
                    ServerMessage::UserJoined { room_id, user } => {
                        eprintln!("{user} joined {room_id}")
                    }
                    ServerMessage::UserPlayed {
                        value: Hash::B3sum(hash),
                        user,
                    } => {
                        play_count += 1usize;
                        eprintln!("{user} played {hash}")
                    }
                    ServerMessage::Hello(_, _) => unreachable!("Hello not acceptable now"),
                    ServerMessage::Pong { c: _ } => unreachable!("Pong can only follow Ping"),
                    ServerMessage::Result(moves) => {
                        play_count = play_count.saturating_sub(moves.len());
                        for m in moves {
                            match m {
                                UserMove { user, data } => match data.verify() {
                                    Ok(()) => eprintln!(
                                        "  {user} played: {} (secret: `{:?}` hash: `{}`)",
                                        data.get_data(),
                                        data.get_secret(),
                                        data.get_hash(),
                                    ),
                                    Err(err) => {
                                        eprintln!(
                                            "  {user} tried to play {}: ({err})",
                                            data.get_data()
                                        )
                                    }
                                },
                            }
                        }
                        if play_count == 0 {
                            return Ok(());
                        }
                    }
                };
            }
            Result::<(), Error>::Ok(())
        };

        try_join(confirm_play, print_messages).await?;
    }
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
