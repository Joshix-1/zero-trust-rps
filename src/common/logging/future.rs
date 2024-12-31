#[macro_export]
macro_rules! log_result {
    ($expression:expr) => {
        async {
            const NAME: &str = stringify!($expression).trim_ascii();
            match ($expression).await {
                Ok(value) => {
                    log::trace!("{NAME} returned: {value:?}");

                    Ok(value)
                }
                Err(error) => {
                    log::warn!("{NAME} failed with: {error:?}");

                    Err(error)
                }
            }
        }
    };
}
