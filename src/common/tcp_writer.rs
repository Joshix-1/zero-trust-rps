use async_std::io::WriteExt;
use async_std::net::TcpStream;
use serde::Serialize;

pub trait TcpWriterExt {
    fn write_message<T: Serialize>(
        &mut self,
        value: T,
    ) -> impl std::future::Future<Output = Result<(), Box<dyn std::error::Error>>>;
}

impl TcpWriterExt for TcpStream {
    async fn write_message<T: Serialize>(
        &mut self,
        value: T,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.write(serde_json::to_string(&value)?.as_bytes())
            .await?;
        self.write("\r\n".as_bytes()).await?;
        self.flush().await?;

        Ok(())
    }
}
