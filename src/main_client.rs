use clap::Parser as _;
use client::{client_main, ClientOptions};

mod cli_utils;
mod client;
mod common;

#[async_std::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = ClientOptions::parse();

    client_main(module_path!(), &options).await
}
