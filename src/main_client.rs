use clap::Parser as _;
use cli_utils::{print_error, run};
use client::{client_main, ClientOptions};

mod cli_utils;
mod client;
mod common;

fn main() -> std::process::ExitCode {
    let options = ClientOptions::parse();

    print_error::<true, _>(run(client_main(module_path!(), &options)))
}
