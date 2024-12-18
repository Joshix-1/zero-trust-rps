use std::{net::SocketAddr, num::NonZeroU64};

use clap::Parser;

use crate::common::constants::{CLAP_LONG_VERSION, DEFAULT_ADDR_STRING, LOCALHOST};

#[derive(Parser)]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
#[command(long_version = CLAP_LONG_VERSION)]
pub struct ClientOptions {
    #[arg(long, default_value = DEFAULT_ADDR_STRING, requires("domain"))]
    pub address: SocketAddr,
    #[arg(long, default_value = LOCALHOST)]
    pub domain: String,
    #[arg(long, default_value_t = false)]
    pub hide_inputs: bool,
    #[arg(long, default_value_t = 30)]
    timeout: u64,
}

impl ClientOptions {
    pub fn get_timeout(&self) -> Option<NonZeroU64> {
        NonZeroU64::new(self.timeout)
    }
}
