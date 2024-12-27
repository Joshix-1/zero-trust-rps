use std::time::Duration;
use std::{net::SocketAddr, sync::Arc};

use futures::future::select_ok;
use quinn::rustls::{crypto::aws_lc_rs::default_provider, RootCertStore};
use quinn::{ClientConfig, Connection, ConnectionError, Endpoint};

use crate::common::quic::reader::QuicReader;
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
    } else if cfg!(target_os = "android") {
        // Do not use platform verifier as that requires java
        let mut certs = RootCertStore::empty();
        certs.add_parsable_certificates(rustls_native_certs::load_native_certs()?.into_iter());
        ClientConfig::with_root_certificates(Arc::new(certs))?
    } else {
        ClientConfig::with_platform_verifier()
    };

    enum Error {
        Fatal(Box<dyn std::error::Error>),
        Conn(ConnectionError),
    }

    let futures = Box::into_iter(options.resolve_to_ips().await?)
        .enumerate()
        .map(|(i, addr)| {
            let client_config = client_config.clone();
            Box::pin(async move {
                // wait to not spam requests
                async_std::task::sleep(Duration::from_secs(i as u64)).await;

                let endpoint = Endpoint::client(SocketAddr::new(
                    if addr.is_ipv4() {
                        ZERO_ADDR4
                    } else {
                        ZERO_ADDR6
                    },
                    0,
                ))
                .map_err(|err| Error::Fatal(err.into()))?;

                let connecting = endpoint
                    .connect_with(client_config.clone(), addr, options.domain.as_str())
                    .map_err(|err| Error::Fatal(err.into()))?;

                connecting.await.map_err(Error::Conn)
            })
        });

    match select_ok(futures).await {
        Ok((connection, _)) => {
            let (writer, reader) = connection.accept_bi().await?;
            Ok((connection, writer, QuicReader::from(reader)))
        }
        Err(err) => match err {
            Error::Fatal(err) => Err(err),
            Error::Conn(err) => Err(format!(
                "Could not connect to {}:{} ({err:?})",
                options.domain, options.port
            )
            .into()),
        },
    }
}

pub async fn initialize_connection(
    options: &ClientOptions,
) -> DynResult<(Connection, impl Writer, impl Reader)> {
    println!("Connecting to {}:{}", options.domain, options.port);
    log::info!("Connecting to {}:{}", options.domain, options.port);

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
            println!(
                "Connected to Server at {:?} ({server_version}, {hash})",
                connection.remote_address()
            );
            log::info!(
                "Connected to Server at {:?} ({server_version}, {hash})",
                connection.remote_address()
            );
            Ok((connection, writer, reader))
        }
        Some(other) => Err(format!("Got unexpected second message: {other:?}"))?,
        None => Err("Got no message.")?,
    }
}
