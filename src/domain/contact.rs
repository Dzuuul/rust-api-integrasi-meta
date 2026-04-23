use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Contact {
    pub id: Uuid,
    pub phone_number: String,
    pub name: Option<String>,
    pub wa_id: Option<String>,
    pub profile_name: Option<String>,
    pub is_blocked: bool,
    pub metadata: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateContactPayload {
    pub phone_number: String,
    pub name: Option<String>,
    pub metadata: Option<serde_json::Value>,
}
