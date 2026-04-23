use axum::{
    body::Bytes,
    extract::{Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};
use tracing::{error, info, warn};

use crate::{
    application::webhook_service::WebhookService,
    domain::webhook::MetaWebhookPayload,
    errors::AppResult,
    SharedState,
};

#[derive(Debug, Deserialize)]
pub struct WebhookVerifyQuery {
    #[serde(rename = "hub.mode")]
    pub mode: Option<String>,
    #[serde(rename = "hub.verify_token")]
    pub verify_token: Option<String>,
    #[serde(rename = "hub.challenge")]
    pub challenge: Option<String>,
}

/// GET /webhook/meta
/// Meta webhook verification (challenge-response handshake).
pub async fn verify_webhook(
    State(state): State<SharedState>,
    Query(query): Query<WebhookVerifyQuery>,
) -> Result<(StatusCode, String), StatusCode> {
    let mode = query.mode.as_deref().unwrap_or("");
    let token = query.verify_token.as_deref().unwrap_or("");
    let challenge = query.challenge.as_deref().unwrap_or("");

    if mode == "subscribe" && token == state.config.meta.webhook_verify_token {
        info!("Webhook verification successful");
        Ok((StatusCode::OK, challenge.to_string()))
    } else {
        warn!(mode = %mode, "Webhook verification failed — invalid token or mode");
        Err(StatusCode::FORBIDDEN)
    }
}

/// POST /webhook/meta
/// Receives incoming messages and status updates from Meta.
pub async fn handle_webhook(
    State(state): State<SharedState>,
    body: Bytes,
) -> StatusCode {
    // Parse raw bytes for MongoDB storage
    let raw_json: Value = match serde_json::from_slice(&body) {
        Ok(v) => v,
        Err(e) => {
            error!(error = %e, "Failed to parse webhook body as JSON");
            return StatusCode::BAD_REQUEST;
        }
    };

    // Deserialize into typed payload
    let payload: MetaWebhookPayload = match serde_json::from_slice(&body) {
        Ok(p) => p,
        Err(e) => {
            error!(error = %e, "Failed to deserialize webhook payload");
            // Still return 200 to prevent Meta from retrying a malformed payload
            return StatusCode::OK;
        }
    };

    // Process asynchronously — always acknowledge immediately to Meta
    let service = WebhookService::new(state);
    tokio::spawn(async move {
        if let Err(e) = service.process_webhook(payload, raw_json).await {
            error!(error = %e, "Webhook processing failed");
        }
    });

    StatusCode::OK
}
