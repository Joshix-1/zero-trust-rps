use quinn::Connection;

use crate::common::client::connection::init::initialize_connection_private;
use crate::common::connection::create_quic_connection;
use crate::common::{
    connection::{Reader, Writer},
    result::DynResult,
};

use super::ClientOptions;

pub async fn initialize_connection(
    options: &ClientOptions,
) -> DynResult<(Connection, impl Writer, impl Reader)> {
    let connection =
        create_quic_connection(options.domain.as_str(), options.port, options.ip).await?;

    initialize_connection_private(connection, &options.domain, options.port, true).await
}
