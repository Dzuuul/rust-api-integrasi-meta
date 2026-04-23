use axum::{extract::State, http::StatusCode, Json};
use serde_json::json;

use crate::SharedState;

/// GET /health
/// Lightweight liveness check — no DB ping so it never blocks.
pub async fn health_check(State(state): State<SharedState>) -> (StatusCode, Json<serde_json::Value>) {
    (
        StatusCode::OK,
        Json(json!({
            "status": "ok",
            "version": env!("CARGO_PKG_VERSION"),
            "name": state.config.app.name,
            "environment": state.config.app.env,
        })),
    )
}
