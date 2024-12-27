use clap::Parser as _;
use cli_utils::run;
use client::{client_main, ClientOptions};

mod cli_utils;
mod client;
mod common;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = ClientOptions::parse();

    run(client_main(module_path!(), &options))
}
