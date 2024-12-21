pub mod client;
pub mod common;
pub mod server;

use crate::common::constants::CLAP_LONG_VERSION;
use clap::{Parser, Subcommand};
use client::ClientOptions;
use common::constants::CRATE_VERSION;
use server::ServerOptions;

#[derive(Parser)]
#[command(about, long_about = None)]
#[command(propagate_version = true)]
#[command(long_version = CLAP_LONG_VERSION, version = CRATE_VERSION)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Server(ServerOptions),
    Client(ClientOptions),
}

#[async_std::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Server(opts) => server::server_main(module_path!(), opts).await,
        Commands::Client(opts) => client::client_main(module_path!(), opts).await,
    }
}
