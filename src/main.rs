pub mod client;
pub mod common;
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
    println!("is_debug:{}", shadow_rs::is_debug());
    println!("branch:{}", shadow_rs::branch());
    println!("tag:{}", shadow_rs::tag());
    println!("git_clean:{}", shadow_rs::git_clean());
    println!("git_status_file:{}", shadow_rs::git_status_file());
    let cli = Cli::parse();

    match &cli.command {
        Commands::Server(opts) => server::server_main(opts).await,
        Commands::Client(opts) => client::client_main(opts).await,
    }
}
