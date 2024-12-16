use async_std::io::WriteExt;
use async_std::net::TcpStream;
use serde::Serialize;

use crate::common::connection::{WriteMessageError, Writer};

impl Writer for TcpStream {
    async fn write_message<T: Serialize>(&mut self, value: T) -> Result<(), WriteMessageError> {
        self.write(serde_json::to_string(&value)?.as_bytes())
            .await?;
        self.write("\r\n".as_bytes()).await?;
        self.flush().await?;

        Ok(())
    }
}
