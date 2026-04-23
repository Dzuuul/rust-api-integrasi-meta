pub mod repositories;

use sqlx::postgres::PgPoolOptions;
use tracing::info;

use crate::errors::{AppError, AppResult};

pub type PgPool = sqlx::PgPool;

pub async fn connect(database_url: &str) -> AppResult<PgPool> {
    info!("Connecting to PostgreSQL...");
    let pool = PgPoolOptions::new()
        .max_connections(20)
        .min_connections(2)
        .acquire_timeout(std::time::Duration::from_secs(10))
        .connect(database_url)
        .await
        .map_err(AppError::Database)?;

    info!("PostgreSQL connection pool established");
    Ok(pool)
}

pub async fn run_migrations(pool: &PgPool) -> AppResult<()> {
    info!("Running PostgreSQL migrations...");
    sqlx::migrate!("./migrations")
        .run(pool)
        .await
        .map_err(|e| AppError::Internal(format!("Migration failed: {}", e)))?;
    info!("Migrations applied successfully");
    Ok(())
}
