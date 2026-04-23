use std::sync::Arc;

use serde_json::{json, Value};
use tracing::{error, info, instrument};
use uuid::Uuid;

use crate::{
    AppState,
    domain::message::{
        CreateMessagePayload, Message, MessageFilter, MessageStatus, MessageType,
    },
    errors::{AppError, AppResult},
    infrastructure::{
        database::postgres::repositories::message_repo,
        cache::redis::queue,
    },
};
use super::meta_client::MetaApiClient;

pub struct MessageService {
    state: Arc<AppState>,
}

impl MessageService {
    pub fn new(state: Arc<AppState>) -> Self {
        Self { state }
    }

    /// Send a message via Meta API and persist it to the database.
    #[instrument(skip(self), fields(phone = %payload.phone_number))]
    pub async fn send_message(&self, payload: CreateMessagePayload) -> AppResult<Message> {
        // 1. Upsert contact
        let contact = message_repo::upsert_contact_by_phone(
            &self.state.pg_pool,
            &payload.phone_number,
        )
        .await?;

        // 2. Build Meta API body
        let meta_body = build_meta_body(&payload)?;

        // 3. Send to Meta API
        let client = MetaApiClient::new(&self.state);
        let wa_message_id = match client.send_message(&meta_body).await {
            Ok(id) => {
                info!(wa_message_id = %id, "Message sent to Meta API");
                Some(id)
            }
            Err(e) => {
                error!(error = %e, "Failed to send message, queuing for retry");
                // Push to retry queue
                queue::enqueue_failed_message(
                    &self.state.redis,
                    &payload,
                )
                .await
                .ok();
                return Err(e);
            }
        };

        // 4. Persist to PostgreSQL
        let message = message_repo::insert_message(
            &self.state.pg_pool,
            &contact.id,
            &payload,
            wa_message_id.as_deref(),
            MessageStatus::Sent,
        )
        .await?;

        // 5. Calculate and record cost (fire-and-forget)
        let state_clone = Arc::clone(&self.state);
        let msg_clone = message.clone();
        tokio::spawn(async move {
            if let Err(e) = crate::application::cost_service::record_cost(&state_clone, &msg_clone).await {
                error!(error = %e, "Failed to record message cost");
            }
        });

        Ok(message)
    }

    /// Retrieve messages with filters and pagination.
    pub async fn list_messages(&self, filter: MessageFilter) -> AppResult<(Vec<Message>, i64)> {
        message_repo::list_messages(&self.state.pg_pool, &filter).await
    }

    /// Get a single message by ID.
    pub async fn get_message(&self, id: Uuid) -> AppResult<Message> {
        message_repo::get_message_by_id(&self.state.pg_pool, id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Message {} not found", id)))
    }
}

fn build_meta_body(payload: &CreateMessagePayload) -> AppResult<Value> {
    let body = match &payload.message_type {
        MessageType::Text => {
            let text = payload.content.get("body")
                .and_then(|v| v.as_str())
                .ok_or_else(|| AppError::Validation("text messages require content.body".into()))?;
            json!({
                "messaging_product": "whatsapp",
                "recipient_type": "individual",
                "to": payload.phone_number,
                "type": "text",
                "text": { "preview_url": false, "body": text }
            })
        }
        MessageType::Template => {
            let name = payload.template_name.as_deref()
                .ok_or_else(|| AppError::Validation("template messages require template_name".into()))?;
            json!({
                "messaging_product": "whatsapp",
                "to": payload.phone_number,
                "type": "template",
                "template": {
                    "name": name,
                    "language": payload.content.get("language").unwrap_or(&json!({"code": "en_US"})),
                    "components": payload.content.get("components").unwrap_or(&json!([])),
                }
            })
        }
        MessageType::Image | MessageType::Video | MessageType::Audio | MessageType::Document => {
            let type_str = format!("{:?}", payload.message_type).to_lowercase();
            json!({
                "messaging_product": "whatsapp",
                "to": payload.phone_number,
                "type": type_str,
                type_str: payload.content,
            })
        }
        _ => {
            return Err(AppError::Validation(
                "Unsupported message type for outbound sending".into(),
            ))
        }
    };
    Ok(body)
}
