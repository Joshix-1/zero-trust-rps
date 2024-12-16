use std::path::PathBuf;

use crate::common::constants::{CLAP_LONG_VERSION, DEFAULT_PORT};
use clap::Parser;

#[derive(Parser)]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
#[command(long_version = CLAP_LONG_VERSION)]
pub struct ServerOptions {
    #[arg(short, long, default_value_t = DEFAULT_PORT)]
    pub port: u16,
    #[arg(long, default_value_t = false)]
    pub public: bool,
    #[arg(long)]
    pub domain: String,
    #[arg(long)]
    pub public_pem: PathBuf,
    #[arg(long)]
    pub private_pem: PathBuf,
}
