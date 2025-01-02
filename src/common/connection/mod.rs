pub mod quic;
mod reader;
mod writer;

use std::{
    net::{IpAddr, SocketAddr},
    sync::Arc,
    time::Duration,
};

use futures::future::select_ok;
use quinn::{
    rustls::{self, RootCertStore},
    ClientConfig, ConnectError, Connection, ConnectionError, Endpoint, TransportConfig,
};
pub use reader::*;
pub use writer::*;

use crate::common::{
    constants::{LOCALHOST, ZERO_ADDR4, ZERO_ADDR6},
    dns::resolve_to_ips,
    tls_debug::get_public_key,
};

use super::dns::DomainResolveError;

pub fn get_default_transport_config() -> Arc<TransportConfig> {
    let mut config = TransportConfig::default();
    config.keep_alive_interval(Some(Duration::from_secs(10)));
    config.max_idle_timeout(Some(
        Duration::from_secs(31)
            .try_into()
            .expect("hard-coded shouldn't panic"),
    ));

    config.into()
}

#[derive(thiserror::Error, Debug)]
#[allow(clippy::enum_variant_names)]
pub enum CreateQuicConnectionError {
    #[error("RustlsError {:?}", .0)]
    RustlsError(#[from] rustls::Error),
    #[error("Could not resolve domain: {:?}", .0)]
    DomainResolveError(#[from] DomainResolveError),
    #[error("Could not establish connection: {:?}", .0)]
    QuinnConnectionError(#[from] ConnectionError),
    #[error("Errors in the parameters being used to create a new connection: {:?}", .0)]
    QuinnConnectError(#[from] ConnectError),
    #[error("Io error: {:?}", .0)]
    IoError(#[from] std::io::Error),
    #[error("Tls config error: {:?}", .0)]
    RustlsVerifierBuilderError(#[from] rustls::client::VerifierBuilderError),
}

pub async fn create_quic_connection(
    domain: &str,
    port: u16,
    ip_addr: Option<IpAddr>,
) -> Result<Connection, CreateQuicConnectionError> {
    let mut client_config = if domain == LOCALHOST {
        let mut certs = RootCertStore::empty();
        certs.add(get_public_key())?;
        ClientConfig::with_root_certificates(Arc::new(certs))?
    } else if cfg!(target_os = "android") {
        // Do not use platform verifier as that requires java
        let mut certs = RootCertStore::empty();
        certs.add_parsable_certificates(rustls_native_certs::load_native_certs()?.into_iter());
        ClientConfig::with_root_certificates(Arc::new(certs))?
    } else {
        ClientConfig::with_platform_verifier()
    };

    client_config.transport_config(get_default_transport_config());

    enum Error {
        Fatal1(std::io::Error),
        Fatal2(ConnectError),
        Conn(ConnectionError),
    }

    let socket_addrs = if let Some(addr) = ip_addr {
        vec![SocketAddr::new(addr, port)].into_boxed_slice()
    } else {
        resolve_to_ips(domain, port).await?
    };

    let futures = Box::into_iter(socket_addrs).enumerate().map(|(i, addr)| {
        let client_config = client_config.clone();
        Box::pin(async move {
            // wait to not spam requests
            tokio::time::sleep(Duration::from_secs(i as u64)).await;

            let endpoint = Endpoint::client(SocketAddr::new(
                if addr.is_ipv4() {
                    ZERO_ADDR4
                } else {
                    ZERO_ADDR6
                },
                0,
            ))
            .map_err(Error::Fatal1)?;

            let connecting = endpoint
                .connect_with(client_config.clone(), addr, domain)
                .map_err(Error::Fatal2)?;

            connecting.await.map_err(Error::Conn)
        })
    });

    match select_ok(futures).await {
        Ok((connection, _)) => Ok(connection),
        Err(err) => match err {
            Error::Fatal1(err) => Err(err.into()),
            Error::Fatal2(err) => Err(err.into()),
            Error::Conn(err) => Err(err.into()),
        },
    }
}
