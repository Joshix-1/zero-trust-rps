use tokio::sync::mpsc::UnboundedReceiver;

use crate::common::{
    connection::{WriteMessageError, Writer},
    message::ClientMessage,
};

pub async fn send_messages(
    mut conn: impl Writer + Send,
    mut receiver: UnboundedReceiver<ClientMessage>,
) -> Result<(), WriteMessageError> {
    log::debug!("send_messages on thread {:?}", std::thread::current().id());

    while let Some(message) = receiver.recv().await {
        log::trace!(
            "Thread {:?} sending {message:?}",
            std::thread::current().id()
        );
        conn.write_message(message).await?;
    }

    Ok(())
}
