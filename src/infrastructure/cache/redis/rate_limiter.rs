use redis::{aio::ConnectionManager, AsyncCommands};

use crate::errors::{AppError, AppResult};

/// Sliding window rate limiter using Redis INCR + EXPIRE.
///
/// Returns `Ok(true)` if the request is allowed, `Ok(false)` if rate-limited.
pub async fn check_rate_limit(
    redis: &ConnectionManager,
    key: &str,
    max_requests: u32,
    window_secs: u64,
) -> AppResult<bool> {
    let redis_key = format!("rate_limit:{}", key);
    let mut conn = redis.clone();

    let count: u32 = conn
        .incr(&redis_key, 1u32)
        .await
        .map_err(AppError::Redis)?;

    if count == 1 {
        // First request in window — set TTL
        conn.expire::<_, ()>(&redis_key, window_secs as i64)
            .await
            .map_err(AppError::Redis)?;
    }

    Ok(count <= max_requests)
}

/// Return current request count for a key (for monitoring headers).
pub async fn get_current_count(
    redis: &ConnectionManager,
    key: &str,
) -> AppResult<u32> {
    let redis_key = format!("rate_limit:{}", key);
    let mut conn = redis.clone();
    let count: Option<u32> = conn.get(&redis_key).await.map_err(AppError::Redis)?;
    Ok(count.unwrap_or(0))
}
