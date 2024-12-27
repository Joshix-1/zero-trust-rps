use std::net::SocketAddr;
use std::{net::IpAddr, num::NonZeroU64};

use async_std::net::ToSocketAddrs as _;
use clap::Parser;

use crate::cli_utils::CLAP_LONG_VERSION;
use crate::common::{
    constants::{DEFAULT_PORT, LOCALHOST},
    result::DynResult,
};

#[derive(Parser)]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
#[command(long_version = CLAP_LONG_VERSION)]
pub struct ClientOptions {
    #[arg(long, required(false), requires("domain"))]
    ip: Option<IpAddr>,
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

    pub async fn resolve_to_ips(&self) -> DynResult<Box<[SocketAddr]>> {
        if let Some(ip) = self.ip {
            return Ok(Box::new([SocketAddr::new(ip, self.port)]));
        }

        let addrs = (self.domain.as_str(), self.port).to_socket_addrs().await?;

        let (ipv4s, ipv6s) = addrs.into_iter().partition::<Vec<_>, _>(|ip| ip.is_ipv4());

        let ips_count = ipv4s.len() + ipv6s.len();

        if ips_count == 0 {
            Err(format!("Failed to resolve {}", self.domain))?
        }

        let mut left = ipv6s.into_iter();
        let mut right = ipv4s.into_iter();

        let mut interlaced = Vec::with_capacity(ips_count);
        for (l, r) in (&mut left).zip(&mut right) {
            interlaced.push(l);
            interlaced.push(r);
        }
        interlaced.extend(left);
        interlaced.extend(right);

        Ok(interlaced.into_boxed_slice())
    }
}
