use clap::Parser as _;
use server::{server_main, ServerOptions};

mod common;
mod server;
mod version;

#[async_std::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = ServerOptions::parse();

    server_main(module_path!(), &options).await
}
