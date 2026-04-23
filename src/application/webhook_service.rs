use std::sync::Arc;

use tracing::{error, info, instrument, warn};

use crate::{
    AppState,
    domain::{
        message::{MessageStatus, MessageType},
        webhook::{IncomingMessage, MessageStatusUpdate, MetaWebhookPayload},
    },
    errors::AppResult,
    infrastructure::{
        database::{
            mongo::repositories::webhook_repo,
            postgres::repositories::{message_repo, contact_repo},
        },
    },
};

pub struct WebhookService {
    state: Arc<AppState>,
}

impl WebhookService {
    pub fn new(state: Arc<AppState>) -> Self {
        Self { state }
    }

    /// Process a full Meta webhook payload:
    /// 1. Persist raw payload to MongoDB
    /// 2. Handle messages and status updates
    #[instrument(skip(self, payload, raw_json))]
    pub async fn process_webhook(
        &self,
        payload: MetaWebhookPayload,
        raw_json: serde_json::Value,
    ) -> AppResult<()> {
        // Always persist raw payload to MongoDB first (best-effort)
        if let Err(e) = webhook_repo::insert_webhook_log(&self.state.mongo_db, &raw_json).await {
            error!(error = %e, "Failed to store webhook log in MongoDB");
        }

        for entry in &payload.entry {
            for change in &entry.changes {
                if change.field != "messages" {
                    continue;
                }
                let value = &change.value;

                // Handle incoming messages
                if let Some(messages) = &value.messages {
                    for msg in messages {
                        let contact_profile_name = value
                            .contacts
                            .as_ref()
                            .and_then(|cs| cs.iter().find(|c| c.wa_id == msg.from))
                            .map(|c| c.profile.name.clone());

                        if let Err(e) = self.handle_incoming_message(msg, contact_profile_name).await {
                            error!(error = %e, wa_msg_id = %msg.id, "Failed to process incoming message");
                        }
                    }
                }

                // Handle status updates
                if let Some(statuses) = &value.statuses {
                    for status in statuses {
                        if let Err(e) = self.handle_status_update(status).await {
                            error!(error = %e, wa_msg_id = %status.id, "Failed to process status update");
                        }
                    }
                }
            }
        }

        Ok(())
    }

    #[instrument(skip(self, msg, profile_name))]
    async fn handle_incoming_message(
        &self,
        msg: &IncomingMessage,
        profile_name: Option<String>,
    ) -> AppResult<()> {
        info!(wa_msg_id = %msg.id, from = %msg.from, "Processing incoming message");

        // Upsert contact
        let contact = contact_repo::upsert_by_wa_id(
            &self.state.pg_pool,
            &msg.from,
            profile_name.as_deref(),
        )
        .await?;

        // Build content
        let content = build_inbound_content(msg);
        let msg_type = parse_message_type(&msg.message_type);

        // Store in PostgreSQL
        message_repo::insert_inbound_message(
            &self.state.pg_pool,
            &contact.id,
            &msg.from,
            &msg.id,
            msg_type,
            content,
        )
        .await?;

        Ok(())
    }

    #[instrument(skip(self, status_update))]
    async fn handle_status_update(&self, status_update: &MessageStatusUpdate) -> AppResult<()> {
        info!(
            wa_msg_id = %status_update.id,
            status = %status_update.status,
            "Processing message status update"
        );

        let new_status = match status_update.status.as_str() {
            "sent" => MessageStatus::Sent,
            "delivered" => MessageStatus::Delivered,
            "read" => MessageStatus::Read,
            "failed" => MessageStatus::Failed,
            unknown => {
                warn!(status = %unknown, "Unknown message status from webhook");
                return Ok(());
            }
        };

        // Update message status in PostgreSQL
        message_repo::update_status_by_wa_id(
            &self.state.pg_pool,
            &status_update.id,
            new_status,
        )
        .await?;

        // If pricing info available, update cost category
        if let Some(pricing) = &status_update.pricing {
            if pricing.billable {
                message_repo::update_category_by_wa_id(
                    &self.state.pg_pool,
                    &status_update.id,
                    &pricing.category,
                )
                .await
                .ok();
            }
        }

        Ok(())
    }
}

fn parse_message_type(raw: &str) -> MessageType {
    match raw {
        "text" => MessageType::Text,
        "image" => MessageType::Image,
        "video" => MessageType::Video,
        "audio" => MessageType::Audio,
        "document" => MessageType::Document,
        "sticker" => MessageType::Sticker,
        "location" => MessageType::Location,
        "contacts" => MessageType::Contacts,
        "interactive" => MessageType::Interactive,
        "reaction" => MessageType::Reaction,
        _ => MessageType::Unknown,
    }
}

fn build_inbound_content(msg: &IncomingMessage) -> serde_json::Value {
    if let Some(text) = &msg.text {
        return serde_json::json!({ "body": text.body });
    }
    if let Some(img) = &msg.image {
        return serde_json::to_value(img).unwrap_or_default();
    }
    if let Some(vid) = &msg.video {
        return serde_json::to_value(vid).unwrap_or_default();
    }
    if let Some(audio) = &msg.audio {
        return serde_json::to_value(audio).unwrap_or_default();
    }
    if let Some(doc) = &msg.document {
        return serde_json::to_value(doc).unwrap_or_default();
    }
    if let Some(loc) = &msg.location {
        return serde_json::to_value(loc).unwrap_or_default();
    }
    serde_json::json!({})
}
