#[cfg(not(debug_assertions))]
use std::sync::LazyLock;
use std::{fmt::Display, net::SocketAddr};

#[cfg(not(debug_assertions))]
static SECRET: LazyLock<[u8; 32]> = LazyLock::new(|| {
    use rand::RngCore;

    let mut data = [0; 32];
    rand::thread_rng().fill_bytes(&mut data);
    data
});

pub struct IpDisplay {
    addr: SocketAddr,
}

impl From<SocketAddr> for IpDisplay {
    fn from(value: SocketAddr) -> Self {
        IpDisplay { addr: value }
    }
}

impl Display for IpDisplay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if cfg!(debug_assertions) {
            self.addr.fmt(f)
        } else {
            #[cfg(debug_assertions)]
            unreachable!();
            #[cfg(not(debug_assertions))]
            {
                use std::net::IpAddr;

                let mut hasher = blake3::Hasher::new_keyed(&*SECRET);

                hasher.update(&[self.addr.is_ipv4() as u8]);
                match self.addr.ip().to_canonical() {
                    IpAddr::V4(addr) => hasher.update(&addr.octets()),
                    IpAddr::V6(addr) => hasher.update(&addr.octets()),
                };

                let hex = hasher.finalize().to_hex();
                write!(f, "{}:{}", &hex[..10], self.addr.port())
            }
        }
    }
}
