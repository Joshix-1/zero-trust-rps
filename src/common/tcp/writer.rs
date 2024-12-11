use async_std::io::WriteExt;
use async_std::net::TcpStream;
use serde::Serialize;

#[derive(thiserror::Error, Debug)]
pub enum WriteMessageError {
    #[error("Serializing failed: {:?}", .0)]
    Serialize(#[from] serde_json::error::Error),
    #[error("Writing failed: {:?}", .0)]
    Writing(#[from] std::io::Error),
}

pub trait TcpWriterExt {
    fn write_message<T: Serialize>(
        &mut self,
        value: T,
    ) -> impl std::future::Future<Output = Result<(), WriteMessageError>>;
}

impl TcpWriterExt for TcpStream {
    async fn write_message<T: Serialize>(&mut self, value: T) -> Result<(), WriteMessageError> {
        self.write(serde_json::to_string(&value)?.as_bytes())
            .await?;
        self.write("\r\n".as_bytes()).await?;
        self.flush().await?;

        Ok(())
    }
}
