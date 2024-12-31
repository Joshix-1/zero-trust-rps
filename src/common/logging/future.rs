use std::{fmt::Debug, future::Future};

#[macro_export]
macro_rules! log_result {
    ($expression:expr) => {
        $crate::common::logging::future::log_result(stringify!($expression).trim(), $expression)
    };
}

#[inline]
pub async fn log_result<T: Debug + Send, E: Debug + Send>(
    name: &'static str,
    future: impl Future<Output = Result<T, E>> + Send,
) -> Result<T, E> {
    match future.await {
        Ok(value) => {
            log::trace!("{name} returned: {value:?}");

            Ok(value)
        }
        Err(error) => {
            log::warn!("{name} failed with: {error:?}");

            Err(error)
        }
    }
}
