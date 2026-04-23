use redis::{aio::ConnectionManager, AsyncCommands};

use crate::{domain::message::CreateMessagePayload, errors::AppResult};

const FAILED_MESSAGES_QUEUE: &str = "failed_messages_queue";

/// Push a failed outbound message onto the Redis retry queue.
pub async fn enqueue_failed_message(
    redis: &ConnectionManager,
    payload: &CreateMessagePayload,
) -> AppResult<()> {
    let serialized = serde_json::to_string(payload)
        .map_err(|e| crate::errors::AppError::Internal(e.to_string()))?;

    let mut conn = redis.clone();
    conn.lpush::<_, _, ()>(FAILED_MESSAGES_QUEUE, serialized)
        .await
        .map_err(crate::errors::AppError::Redis)?;

    Ok(())
}

/// Pop the next failed message from the retry queue.
/// Returns None if the queue is empty.
pub async fn dequeue_failed_message(
    redis: &ConnectionManager,
) -> AppResult<Option<CreateMessagePayload>> {
    let mut conn = redis.clone();
    let result: Option<String> = conn
        .rpop(FAILED_MESSAGES_QUEUE, None)
        .await
        .map_err(crate::errors::AppError::Redis)?;

    match result {
        Some(s) => {
            let payload: CreateMessagePayload = serde_json::from_str(&s)
                .map_err(|e| crate::errors::AppError::Internal(e.to_string()))?;
            Ok(Some(payload))
        }
        None => Ok(None),
    }
}

/// Return current queue length (for monitoring).
pub async fn queue_length(redis: &ConnectionManager) -> AppResult<i64> {
    let mut conn = redis.clone();
    let len: i64 = conn
        .llen(FAILED_MESSAGES_QUEUE)
        .await
        .map_err(crate::errors::AppError::Redis)?;
    Ok(len)
}
