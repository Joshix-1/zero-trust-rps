use async_std::io::BufReader;
use async_std::net::TcpStream;

use crate::common::constants::BUFFER_SIZE;
use crate::common::utils::get_next_line;

use super::ClientOptions;

pub async fn main(options: &ClientOptions) -> Result<(), Box<dyn std::error::Error>> {
    eprintln!("Connecting to {}", options.address);
    let stream = TcpStream::connect(options.address).await?;

    let mut reader = BufReader::new(stream.clone());

    let mut buffer = String::with_capacity(BUFFER_SIZE);
    while let Some(line) = get_next_line(&mut reader, &mut buffer).await? {
        print!("{}", line);
    }

    Ok(())
}
