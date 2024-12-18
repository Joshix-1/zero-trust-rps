use std::net::SocketAddr;

use quinn::{Endpoint, ServerConfig};
use rustls_pki_types::{pem::PemObject, CertificateDer, PrivateKeyDer};

use crate::common::{
    constants::{LOCALHOST4, LOCALHOST6, ZERO_ADDR6},
    result::DynResult,
    tls_debug::get_localhost_keys,
};

use super::ServerOptions;

pub fn read_certs_from_file(
    options: &ServerOptions,
) -> DynResult<(Vec<CertificateDer<'static>>, PrivateKeyDer<'static>)> {
    if options.domain == "localhost" {
        return Ok(get_localhost_keys());
    }
    let certs = CertificateDer::pem_file_iter(
        options
            .public_pem
            .as_ref()
            .ok_or("public_pem argument is required if domain isn't localhost")?,
    )?
    .collect::<Result<Vec<_>, _>>()?;

    let key = PrivateKeyDer::from_pem_file(
        options
            .private_pem
            .as_ref()
            .ok_or("private_pem argument is required if domain isn't localhost")?,
    )?;

    Ok((certs, key))
}

pub async fn listen(options: &ServerOptions) -> DynResult<Endpoint> {
    let addresses = if options.public {
        vec![ZERO_ADDR6]
    } else {
        vec![LOCALHOST4, LOCALHOST6]
    };

    let (cert_chain, key) = read_certs_from_file(options)?;
    let server_config = ServerConfig::with_single_cert(cert_chain, key)?;

    Ok(Endpoint::server(
        server_config,
        // TODO: listen on ipv6 if not public
        SocketAddr::new(*addresses.first().unwrap(), options.port),
    )?)
}
