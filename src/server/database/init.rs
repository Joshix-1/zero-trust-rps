use sqlx::{Any, AnyPool, Pool, any::install_default_drivers, migrate};

use crate::server::ServerOptions;

pub(crate) async fn create_database_pool(
    options: &ServerOptions,
) -> Result<Pool<Any>, sqlx::Error> {
    install_default_drivers();

    let pool = AnyPool::connect(&options.database).await?;

    migrate!("src/server/database/migrations")
        .run(&pool)
        .await?;

    Ok(pool)
}
