use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use clap::crate_version;
use shadow_rs::{concatcp, shadow};

use super::hex::OwnedHexStr;

pub const LOCALHOST: &str = "localhost";
pub const DEFAULT_PORT: u16 = 8111;
pub const DEFAULT_ADDR_STRING: &str = concatcp!("127.0.0.1", ':', DEFAULT_PORT);
#[allow(unused)]
pub const LOCALHOST4: IpAddr = IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1));
#[allow(unused)]
pub const ZERO_ADDR4: IpAddr = IpAddr::V4(Ipv4Addr::new(0, 0, 0, 0));
#[allow(unused)]
pub const LOCALHOST6: IpAddr = IpAddr::V6(Ipv6Addr::new(0, 0, 0, 0, 0, 0, 0, 1));
#[allow(unused)]
pub const ZERO_ADDR6: IpAddr = IpAddr::V6(Ipv6Addr::new(0, 0, 0, 0, 0, 0, 0, 0));

pub const MAX_CHUNK_SIZE: usize = 10 * 1024 * 1024;

#[allow(unused)]
pub const CRATE_VERSION: &str = concat!("v", crate_version!());

shadow!(build);

pub type CommitHash = OwnedHexStr<32, 64>;
pub const COMMIT_HASH: CommitHash = CommitHash::from_hex_str(build::COMMIT_HASH);

#[expect(clippy::const_is_empty)]
const TAG_BRANCH: &str = {
    if build::TAG.is_empty() {
        concatcp!("\ntag:          ", build::TAG)
    } else if build::BRANCH.is_empty() {
        concatcp!("\nbranch:       ", build::BRANCH)
    } else {
        ""
    }
};

pub const CLAP_LONG_VERSION: &str = concatcp!(
    CRATE_VERSION,
    TAG_BRANCH,
    "\ncommit:       ",
    COMMIT_HASH.as_str(),
    "\nbuild time:   ",
    build::BUILD_TIME_3339,
    "\nbuild arch:   ",
    build::BUILD_TARGET_ARCH,
    "\nbuild target: ",
    build::BUILD_TARGET,
    "\nrust version: ",
    build::RUST_VERSION,
);
