use async_std::io::BufReader;
use async_std::net::TcpStream;

use crate::common::constants::BUFFER_SIZE;
use crate::common::message::{ClientMessage, ServerMessage};
use crate::common::tcp_writer::TcpWriterExt as _;
use crate::common::utils::get_next_message;

use super::ClientOptions;

pub async fn main(options: &ClientOptions) -> Result<(), Box<dyn std::error::Error>> {
    eprintln!("Connecting to {}", options.address);
    let stream = TcpStream::connect(options.address).await?;

    let mut reader = BufReader::new(stream.clone());
    let mut writer = stream.clone();

    writer
        .write_message(ClientMessage::Ping { c: rand::random() })
        .await?;

    let mut buffer = String::with_capacity(BUFFER_SIZE);
    while let Some(msg) = get_next_message::<ServerMessage>(&mut reader, &mut buffer).await? {
        println!("{:?}", msg);
        let _: () = match msg {
            ServerMessage::Ping { s } => writer.write_message(ClientMessage::Pong { s }).await?,
            _ => (),
        };
    }

    Ok(())
}
