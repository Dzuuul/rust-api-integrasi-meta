use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Direction of a message relative to our system.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, sqlx::Type)]
#[sqlx(type_name = "message_direction", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum MessageDirection {
    Outbound,
    Inbound,
}

/// Current delivery/read status of a message.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, sqlx::Type)]
#[sqlx(type_name = "message_status", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum MessageStatus {
    Pending,
    Sent,
    Delivered,
    Read,
    Failed,
}

/// High-level content type of a message.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, sqlx::Type)]
#[sqlx(type_name = "message_type", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum MessageType {
    Text,
    Template,
    Image,
    Video,
    Audio,
    Document,
    Sticker,
    Location,
    Contacts,
    Interactive,
    Reaction,
    Unknown,
}

/// Core message domain model — maps 1:1 with the `messages` table.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Message {
    pub id: Uuid,
    pub wa_message_id: Option<String>,
    pub contact_id: Uuid,
    pub phone_number: String,
    pub direction: MessageDirection,
    pub message_type: MessageType,
    pub status: MessageStatus,
    pub content: serde_json::Value,
    /// NULL for inbound / non-template messages
    pub template_name: Option<String>,
    pub category: Option<String>,
    pub error_message: Option<String>,
    pub sent_at: Option<DateTime<Utc>>,
    pub delivered_at: Option<DateTime<Utc>>,
    pub read_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Payload for creating an outbound message.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateMessagePayload {
    pub phone_number: String,
    pub message_type: MessageType,
    pub content: serde_json::Value,
    pub template_name: Option<String>,
    pub category: Option<String>,
}

/// Query filters for listing messages.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct MessageFilter {
    pub phone_number: Option<String>,
    pub status: Option<MessageStatus>,
    pub direction: Option<MessageDirection>,
    pub from_date: Option<DateTime<Utc>>,
    pub to_date: Option<DateTime<Utc>>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}
