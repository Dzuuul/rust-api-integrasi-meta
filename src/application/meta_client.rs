use serde_json::Value;
use tracing::instrument;

use crate::{AppState, errors::{AppError, AppResult}};

pub struct MetaApiClient<'a> {
    state: &'a AppState,
}

impl<'a> MetaApiClient<'a> {
    pub fn new(state: &'a AppState) -> Self {
        Self { state }
    }

    /// Send a message payload to the Meta WhatsApp Cloud API.
    /// Returns the `messages[0].id` (wa_message_id) on success.
    #[instrument(skip(self, body))]
    pub async fn send_message(&self, body: &Value) -> AppResult<String> {
        let url = self.state.config.meta.messages_url();
        let token = &self.state.config.meta.access_token;

        let response = self
            .state
            .http_client
            .post(&url)
            .bearer_auth(token)
            .json(body)
            .send()
            .await?;

        let status = response.status();
        let response_body: Value = response.json().await?;

        if !status.is_success() {
            let message = response_body
                .get("error")
                .and_then(|e| e.get("message"))
                .and_then(|m| m.as_str())
                .unwrap_or("Unknown Meta API error")
                .to_string();

            return Err(AppError::MetaApi {
                status: status.as_u16(),
                message,
            });
        }

        let wa_id = response_body
            .get("messages")
            .and_then(|m| m.get(0))
            .and_then(|m| m.get("id"))
            .and_then(|id| id.as_str())
            .ok_or_else(|| AppError::MetaApi {
                status: 200,
                message: "Unexpected response format from Meta API".into(),
            })?
            .to_string();

        Ok(wa_id)
    }
}
