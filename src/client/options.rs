use std::{
    net::{IpAddr, SocketAddr},
    num::NonZeroU64,
    sync::Arc,
    time::Duration,
};

use async_std::net::ToSocketAddrs as _;
use clap::Parser;

use crate::common::{
    constants::{CLAP_LONG_VERSION, DEFAULT_PORT, LOCALHOST},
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
    port: u16,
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

    async fn fetch_ip(&self) -> DynResult<IpAddr> {
        const TIMEOUT: Duration = Duration::from_secs(1);

        let addrs = (self.domain.as_str(), 0u16).to_socket_addrs().await?;

        let (ipv4s, ipv6s) = addrs
            .into_iter()
            .map(|s| s.ip())
            .partition::<Vec<_>, _>(|ip| ip.is_ipv4());

        if ipv4s.is_empty() && ipv6s.is_empty() {
            Err(format!("Failed to resolve {}", self.domain))?
        }

        let mut left = ipv6s.into_iter();
        let mut right = ipv4s.into_iter();

        let interlaced: Vec<IpAddr> = (&mut left)
            .zip(&mut right)
            .flat_map(|(a, b)| [a, b])
            .collect();

        for ip in interlaced.into_iter().chain(left).chain(right) {
            // TODO: replace ping with UDP on configured port
            match ping_rs::send_ping_async(&ip, TIMEOUT, Arc::new(&[]), None).await {
                Ok(result) => {
                    return Ok(result.address);
                }
                _ => continue,
            }
        }

        Err(format!(
            "Failed to establish a connection to {}",
            self.domain
        ))?
    }

    pub async fn fetch_socket_addr(&self) -> DynResult<SocketAddr> {
        Ok(SocketAddr::new(
            match self.ip {
                Some(ip) => ip,
                None => self.fetch_ip().await?,
            },
            self.port,
        ))
    }
}
