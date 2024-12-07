use std::net::SocketAddr;
use async_std::{io, task};
use async_std::io::{BufReadExt, WriteExt};
use async_std::net::{TcpListener, TcpStream};
use async_std::stream::StreamExt;
use async_std::task::JoinHandle;

const BUFFER_SIZE: usize = 1024;

#[async_std::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ipv4_listener = TcpListener::bind("127.0.0.1:8080").await?;
    eprintln!("Listening on {}", ipv4_listener.local_addr()?);
    let ipv6_listener = TcpListener::bind("[::1]:8080").await?;
    eprintln!("Listening on {}", ipv6_listener.local_addr()?);

    let ipv4_incoming = ipv4_listener.incoming();
    let ipv6_incoming = ipv6_listener.incoming();

    let mut incoming = ipv4_incoming.merge(ipv6_incoming);

    while let Some(stream) = incoming.next().await {
        let _: JoinHandle<()> = match stream {
            Ok(stream) => task::spawn(async {
                match stream.peer_addr() {
                    Ok(peer) => match process(&peer, stream).await {
                        Ok(()) => (),
                        Err(err) => {
                            eprintln!("Disconnected `{peer}`: {err}")
                        },
                    },
                    Err(err) => eprintln!("Failed to get peer: {err}"),
                }
            }),
            Err(err) => {
                eprintln!("Failed to get stream: {err}");
                continue;
            },
        };
    }
    Ok(())
}

async fn process(peer: &SocketAddr, stream: TcpStream) -> Result<(), Box<dyn std::error::Error>> {
    eprintln!("Accepted from `{peer}`");

    let mut reader = io::BufReader::new(stream.clone());
    let mut writer = stream;

    writer.write(peer.port().to_string().as_bytes()).await?;
    writer.write("\r\n".as_bytes()).await?;

    let mut buffer = String::with_capacity(BUFFER_SIZE);
    while let Some(line) = get_next_line(&mut reader, &mut buffer).await? {
        writer.write(blake3::hash(line.trim_ascii_end().as_bytes()).to_hex().as_bytes()).await?;
        writer.write("\r\n".as_bytes()).await?;
        writer.flush().await?;
    }

    eprintln!("Connection closed `{peer}`");
    Ok(())
}

#[inline]
async fn get_next_line<'b>(reader: &mut io::BufReader<TcpStream>, buffer: &'b mut String) -> io::Result<Option<&'b str>> {
    buffer.clear();
    buffer.shrink_to(BUFFER_SIZE);
    reader.read_line(buffer).await?;
    Ok(if buffer.len() == 0 { None } else {Some(buffer.as_str())})
}