use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use clap::crate_version;

pub const LOCALHOST: &str = "localhost";
pub const DEFAULT_PORT: u16 = 8111;
#[allow(unused)]
pub const LOCALHOST4: IpAddr = IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1));
#[allow(unused)]
pub const ZERO_ADDR4: IpAddr = IpAddr::V4(Ipv4Addr::new(0, 0, 0, 0));
#[allow(unused)]
pub const LOCALHOST6: IpAddr = IpAddr::V6(Ipv6Addr::new(0, 0, 0, 0, 0, 0, 0, 1));
#[allow(unused)]
pub const ZERO_ADDR6: IpAddr = IpAddr::V6(Ipv6Addr::new(0, 0, 0, 0, 0, 0, 0, 0));

pub const MAX_CHUNK_SIZE: usize = 1024 * 1024;

#[allow(unused)]
pub const CRATE_VERSION: &str = concat!("v", crate_version!());
