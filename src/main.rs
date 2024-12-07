pub mod client;
pub mod constants;
pub mod server;

use clap::{Parser, Subcommand};
use client::ClientOptions;
use server::ServerOptions;

#[derive(Parser)]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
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
        Commands::Server(opts) => server::server_main(opts).await,
        Commands::Client(opts) => client::client_main(opts).await,
    }
}
