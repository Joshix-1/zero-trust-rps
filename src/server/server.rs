use async_std::io::WriteExt;
use async_std::net::TcpStream;
use async_std::stream::StreamExt;
use async_std::task::JoinHandle;
use async_std::{io, task};
use std::io::Read;
use std::net::SocketAddr;

use crate::common::constants::BUFFER_SIZE;
use crate::common::utils::get_next_line;
use crate::server::secret::RANDOM_SECRET;

use super::options::ServerOptions;

pub async fn main(options: &ServerOptions) -> Result<(), Box<dyn std::error::Error>> {
    let mut incoming = super::sockets::listen(options).await?;

    while let Some(stream) = incoming.next().await {
        let _: JoinHandle<()> = match stream {
            Ok(stream) => task::spawn(async {
                match stream.peer_addr() {
                    Ok(peer) => match process(&peer, stream).await {
                        Ok(()) => (),
                        Err(err) => {
                            eprintln!("Disconnected `{peer}`: {err}")
                        }
                    },
                    Err(err) => eprintln!("Failed to get peer: {err}"),
                }
            }),
            Err(err) => {
                eprintln!("Failed to get stream: {err}");
                continue;
            }
        };
    }
    Ok(())
}

fn socket_addr_to_id<const BYTES: usize>(peer: &SocketAddr) -> impl AsRef<[u8]> {
    let mut buffer = [0; BYTES];

    blake3::Hasher::new_keyed(&*RANDOM_SECRET)
        .update(format!("{peer}").as_bytes())
        .finalize_xof()
        .read(&mut buffer)
        .expect("Hashing should work");

    base36::encode(&buffer).into_bytes()
}

async fn process(peer: &SocketAddr, stream: TcpStream) -> Result<(), Box<dyn std::error::Error>> {
    eprintln!("Accepted from `{peer}`");

    let mut reader = io::BufReader::new(stream.clone());
    let mut writer = stream;

    let id = socket_addr_to_id::<8>(peer);

    writer.write(id.as_ref()).await?;
    writer.write("\r\n".as_bytes()).await?;

    let mut buffer = String::with_capacity(BUFFER_SIZE);
    while let Some(line) = get_next_line(&mut reader, &mut buffer).await? {
        writer
            .write(
                blake3::hash(line.trim_ascii_end().as_bytes())
                    .to_hex()
                    .as_bytes(),
            )
            .await?;
        writer.write("\r\n".as_bytes()).await?;
        writer.flush().await?;
    }

    eprintln!("Connection closed `{peer}`");
    Ok(())
}
