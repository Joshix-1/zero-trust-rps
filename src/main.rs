use async_std::{io, task};
use async_std::net::{TcpListener, TcpStream};
use async_std::stream::StreamExt;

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
        let stream = stream?;
        task::spawn(async {
            process(stream).await.unwrap();
        });
    }
    Ok(())
}

async fn process(stream: TcpStream) -> io::Result<()> {
    let addr = stream.peer_addr()?;
    eprintln!("Accepted from: {}", addr);

    let mut reader = stream.clone();
    let mut writer = stream;
    io::copy(&mut reader, &mut writer).await?;

    Ok(())
}