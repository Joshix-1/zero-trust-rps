use clap::Parser as _;
use cli_utils::{print_error, run};
use server::ServerOptions;

mod cli_utils;
mod common;
mod server;

fn main() -> std::process::ExitCode {
    let options = ServerOptions::parse();

    print_error::<false, _>(run(server::server_main(module_path!(), &options)))
}
