use std::{net::SocketAddr, sync::Arc};

use quinn::{ClientConfig, Connection, Endpoint};
use rustls::{crypto::aws_lc_rs::default_provider, RootCertStore};

use crate::common::{
    connection::{Reader, Writer},
    constants::{LOCALHOST, ZERO_ADDR4, ZERO_ADDR6},
    message::{ClientMessage, ServerMessage, PROTOCOL_VERSION},
    result::DynResult,
    tls_debug::get_public_key,
};

use super::ClientOptions;

async fn create_connection(
    options: &ClientOptions,
) -> DynResult<(Connection, impl Writer, impl Reader)> {
    if let Err(err) = default_provider().install_default() {
        Err(format!("Failed to set default provider: {err:?}"))?
    }
    let client_config = if options.domain == LOCALHOST {
        let mut certs = RootCertStore::empty();
        certs.add(get_public_key())?;
        ClientConfig::with_root_certificates(Arc::new(certs))?
    } else {
        ClientConfig::with_platform_verifier()
    };

    let endpoint = Endpoint::client(SocketAddr::new(
        if options.get_addr().is_ipv4() {
            ZERO_ADDR4
        } else {
            ZERO_ADDR6
        },
        0,
    ))?;
    let connecting =
        endpoint.connect_with(client_config, options.get_addr(), options.domain.as_str())?;

    let connection = connecting.await?;

    let (writer, reader) = connection.accept_bi().await?;

    Ok((connection, writer, reader))
}

pub async fn initialize_connection(
    options: &ClientOptions,
) -> DynResult<(Connection, impl Writer, impl Reader)> {
    eprintln!("Connecting to {}", options.get_addr());

    let (connection, mut writer, mut reader) = create_connection(options).await?;

    let (server_version, hash) = match reader.get_next_message::<ServerMessage>().await? {
        Some(ServerMessage::Hello(vprot, vcrate, hash)) => {
            if vprot == PROTOCOL_VERSION {
                (vcrate, hash)
            } else {
                Err(format!(
                    "Server ({vcrate}) using unsupported protocol {vprot}"
                ))?
            }
        }
        Some(other) => Err(format!("Got unexpected first message: {other:?}"))?,
        None => Err("Got no message.")?,
    };

    let random_num = rand::random();
    writer
        .write_message(ClientMessage::Ping { c: random_num })
        .await?;

    match reader.get_next_message::<ServerMessage>().await? {
        Some(ServerMessage::Pong { c }) if c == random_num => {
            eprintln!("Connected to Server ({server_version}, {hash})");
            Ok((connection, writer, reader))
        }
        Some(other) => Err(format!("Got unexpected second message: {other:?}"))?,
        None => Err("Got no message.")?,
    }
}
