use clap::Parser as _;
use cli_utils::run;
use server::ServerOptions;

mod cli_utils;
mod common;
mod server;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = ServerOptions::parse();

    run(server::server_main(module_path!(), &options))
}
