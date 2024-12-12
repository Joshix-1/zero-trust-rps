use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use clap::crate_version;
use const_format::{assertcp_eq, concatcp, str_splice_out};
use shadow_rs::shadow;

use crate::common::utils::strings_equal;

use super::hex::OwnedHexStr;

pub const DEFAULT_PORT: u16 = 8111;
pub const LOCALHOST4: IpAddr = IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1));
#[allow(unused)]
pub const LOCALHOST6: IpAddr = IpAddr::V6(Ipv6Addr::new(0, 0, 0, 0, 0, 0, 0, 1));
#[allow(unused)]
pub const ZERO_ADDR6: IpAddr = IpAddr::V6(Ipv6Addr::new(0, 0, 0, 0, 0, 0, 0, 0));

pub const BUFFER_SIZE: usize = 1024;

#[allow(unused)]
pub const CRATE_VERSION: &'static str = concat!("v", crate_version!());

shadow!(build);

pub type CommitHash = OwnedHexStr<32, 64>;
pub const COMMIT_HASH: CommitHash = {
    const HEAD: &'static str = include_str!("../../.git/HEAD");
    const REFPRE: &'static str = "ref: refs/heads/";
    const HASH: &'static str = if strings_equal(str_splice_out!(HEAD, REFPRE.len().., ""), REFPRE) {
        const BRANCH: &'static str = str_splice_out!(HEAD, ..REFPRE.len(), "").trim_ascii_end();
        const FILE_PATH: &'static str = concatcp!("../../.git/refs/heads/", BRANCH);
        assertcp_eq!(
            BRANCH,
            "main",
            "Branch needs to be main. Can't open {} dynamically at compile time.",
            FILE_PATH
        );
        include_str!("../../.git/refs/heads/main").trim_ascii_end()
    } else {
        HEAD.trim_ascii_end()
    };
    CommitHash::from_hex_str(HASH)
};

pub const FULL_VERSION: &'static str = build::CLAP_LONG_VERSION;
