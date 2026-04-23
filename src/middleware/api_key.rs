use axum::{
    extract::{Request, State},
    http::HeaderMap,
    middleware::Next,
    response::Response,
};

use crate::{errors::AppError, SharedState};

/// Extract the API key from the `X-API-Key` or `Authorization: Bearer <key>` header.
fn extract_api_key(headers: &HeaderMap) -> Option<&str> {
    // Prefer X-API-Key header
    if let Some(val) = headers.get("x-api-key") {
        return val.to_str().ok();
    }
    // Fallback: Authorization: Bearer <token>
    if let Some(val) = headers.get("authorization") {
        let s = val.to_str().ok()?;
        if let Some(key) = s.strip_prefix("Bearer ") {
            return Some(key.trim());
        }
    }
    None
}

/// Middleware: validates the API key on every protected request.
pub async fn auth_middleware(
    State(state): State<SharedState>,
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let key = extract_api_key(request.headers())
        .ok_or(AppError::Unauthorized)?;

    if key != state.config.app.api_key {
        return Err(AppError::Unauthorized);
    }

    Ok(next.run(request).await)
}
