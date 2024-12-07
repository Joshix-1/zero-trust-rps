use clap::Parser as _;
use server::{server_main, ServerOptions};

pub mod constants;
pub mod server;

#[async_std::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = ServerOptions::parse();

    server_main(&options).await
}
