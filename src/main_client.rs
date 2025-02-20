use clap::Parser as _;
use cli_utils::{print_error, run};
use client::{ClientOptions, client_main};

mod cli_utils;
mod client;
mod common;

fn main() -> std::process::ExitCode {
    let options = ClientOptions::parse();

    print_error::<true, _>(run(client_main(module_path!(), options)))
}
