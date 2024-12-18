use std::{
    net::{IpAddr, SocketAddr},
    num::NonZeroU64,
};

use clap::Parser;

use crate::common::constants::{CLAP_LONG_VERSION, DEFAULT_PORT, LOCALHOST, LOCALHOST4};

#[derive(Parser)]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
#[command(long_version = CLAP_LONG_VERSION)]
pub struct ClientOptions {
    #[arg(long, default_value_t = LOCALHOST4, requires("domain"))]
    pub ip: IpAddr,
    #[arg(long, default_value_t = DEFAULT_PORT)]
    pub port: u16,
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

    pub fn get_addr(&self) -> SocketAddr {
        SocketAddr::new(self.ip, self.port)
    }
}
