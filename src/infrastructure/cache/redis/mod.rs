pub mod queue;
pub mod rate_limiter;

use redis::aio::ConnectionManager;
use tracing::info;

use crate::errors::{AppError, AppResult};

pub type RedisClient = ConnectionManager;

pub async fn connect(redis_url: &str) -> AppResult<RedisClient> {
    info!("Connecting to Redis...");
    let client = redis::Client::open(redis_url).map_err(AppError::Redis)?;
    let manager = ConnectionManager::new(client)
        .await
        .map_err(AppError::Redis)?;
    info!("Redis connection established");
    Ok(manager)
}
