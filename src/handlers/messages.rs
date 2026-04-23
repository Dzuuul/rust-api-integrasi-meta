use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use crate::{
    application::message_service::MessageService,
    domain::message::{CreateMessagePayload, MessageFilter, MessageType},
    errors::AppResult,
    SharedState,
};

// ─── Request / Response DTOs ──────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct SendMessageRequest {
    pub to: String,
    #[serde(rename = "type")]
    pub message_type: String,
    pub content: serde_json::Value,
    pub template_name: Option<String>,
    pub category: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ListMessagesQuery {
    pub phone_number: Option<String>,
    pub status: Option<String>,
    pub direction: Option<String>,
    pub from_date: Option<chrono::DateTime<chrono::Utc>>,
    pub to_date: Option<chrono::DateTime<chrono::Utc>>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

// ─── Handlers ─────────────────────────────────────────────────────────────────

/// POST /api/v1/messages/send
pub async fn send_message(
    State(state): State<SharedState>,
    Json(body): Json<SendMessageRequest>,
) -> AppResult<(StatusCode, Json<serde_json::Value>)> {
    let msg_type = parse_message_type(&body.message_type);
    let payload = CreateMessagePayload {
        phone_number: body.to,
        message_type: msg_type,
        content: body.content,
        template_name: body.template_name,
        category: body.category,
    };

    let service = MessageService::new(state);
    let message = service.send_message(payload).await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({ "data": message, "success": true })),
    ))
}

/// GET /api/v1/messages
pub async fn list_messages(
    State(state): State<SharedState>,
    Query(query): Query<ListMessagesQuery>,
) -> AppResult<Json<serde_json::Value>> {
    use crate::domain::message::{MessageDirection, MessageStatus};

    let filter = MessageFilter {
        phone_number: query.phone_number,
        status: query.status.as_deref().and_then(parse_status),
        direction: query.direction.as_deref().and_then(parse_direction),
        from_date: query.from_date,
        to_date: query.to_date,
        page: query.page,
        per_page: query.per_page,
    };

    let service = MessageService::new(state);
    let (messages, total) = service.list_messages(filter).await?;

    Ok(Json(json!({
        "data": messages,
        "meta": {
            "total": total,
            "page": query.page.unwrap_or(1),
            "per_page": query.per_page.unwrap_or(20),
        },
        "success": true,
    })))
}

/// GET /api/v1/messages/:id
pub async fn get_message(
    State(state): State<SharedState>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    let service = MessageService::new(state);
    let message = service.get_message(id).await?;
    Ok(Json(json!({ "data": message, "success": true })))
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

fn parse_message_type(s: &str) -> MessageType {
    match s {
        "text" => MessageType::Text,
        "template" => MessageType::Template,
        "image" => MessageType::Image,
        "video" => MessageType::Video,
        "audio" => MessageType::Audio,
        "document" => MessageType::Document,
        _ => MessageType::Text,
    }
}

fn parse_status(s: &str) -> Option<crate::domain::message::MessageStatus> {
    use crate::domain::message::MessageStatus;
    match s {
        "pending" => Some(MessageStatus::Pending),
        "sent" => Some(MessageStatus::Sent),
        "delivered" => Some(MessageStatus::Delivered),
        "read" => Some(MessageStatus::Read),
        "failed" => Some(MessageStatus::Failed),
        _ => None,
    }
}

fn parse_direction(s: &str) -> Option<crate::domain::message::MessageDirection> {
    use crate::domain::message::MessageDirection;
    match s {
        "outbound" => Some(MessageDirection::Outbound),
        "inbound" => Some(MessageDirection::Inbound),
        _ => None,
    }
}
