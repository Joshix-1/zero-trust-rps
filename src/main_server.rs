use clap::Parser as _;
use cli_utils::run;
use server::{server_main, ServerOptions};

mod cli_utils;
mod common;
mod server;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = ServerOptions::parse();

    run(server_main(module_path!(), &options))
}
