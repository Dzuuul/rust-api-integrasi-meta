use axum::{
    extract::{Request, State},
    http::HeaderValue,
    middleware::Next,
    response::Response,
};

use crate::{
    errors::AppError,
    infrastructure::cache::redis::rate_limiter,
    SharedState,
};

/// Middleware: Redis sliding-window rate limiter.
/// Uses the API key (or client IP as fallback) as the rate limit identity.
pub async fn rate_limit_middleware(
    State(state): State<SharedState>,
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    // Use API key as rate limit key for per-client limiting
    let limit_key = request
        .headers()
        .get("x-api-key")
        .and_then(|v| v.to_str().ok())
        .map(|k| k.to_string())
        .unwrap_or_else(|| {
            // Fallback to forwarded IP or unknown
            request
                .headers()
                .get("x-forwarded-for")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("unknown")
                .to_string()
        });

    let max = state.config.cache.rate_limit_max;
    let window = state.config.cache.rate_limit_window_secs;

    let allowed = rate_limiter::check_rate_limit(&state.redis, &limit_key, max, window).await?;

    if !allowed {
        return Err(AppError::RateLimitExceeded);
    }

    // Get current count to populate Retry-After headers
    let current = rate_limiter::get_current_count(&state.redis, &limit_key).await?;

    let mut response = next.run(request).await;
    let headers = response.headers_mut();

    // Add standard rate-limit response headers
    headers.insert(
        "x-ratelimit-limit",
        HeaderValue::from_str(&max.to_string()).unwrap(),
    );
    headers.insert(
        "x-ratelimit-remaining",
        HeaderValue::from_str(&(max.saturating_sub(current)).to_string()).unwrap(),
    );
    headers.insert(
        "x-ratelimit-window",
        HeaderValue::from_str(&format!("{}s", window)).unwrap(),
    );

    Ok(response)
}
