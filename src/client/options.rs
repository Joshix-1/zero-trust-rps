use std::{
    net::{IpAddr, SocketAddr},
    num::NonZeroU64,
    sync::Arc,
    time::Duration,
};

use async_std::task::spawn_blocking;
use clap::Parser;
use system_dns::{system_resolve_ipv4, system_resolve_ipv6};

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
        let domain1 = self.domain.clone();
        let domain2 = self.domain.clone();
        let (ipv4s, ipv6s) = futures::join!(
            spawn_blocking(move || system_resolve_ipv4(domain2.as_str())),
            spawn_blocking(move || system_resolve_ipv6(domain1.as_str())),
        );
        let ipv4s = ipv4s?;
        let ipv6s = ipv6s?;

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
