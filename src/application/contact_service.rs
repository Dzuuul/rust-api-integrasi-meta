use std::sync::Arc;

use tracing::instrument;
use uuid::Uuid;

use crate::{
    AppState,
    domain::contact::{Contact, CreateContactPayload},
    errors::{AppError, AppResult},
    infrastructure::database::postgres::repositories::contact_repo,
};

pub struct ContactService {
    state: Arc<AppState>,
}

impl ContactService {
    pub fn new(state: Arc<AppState>) -> Self {
        Self { state }
    }

    /// Create a new contact, returning conflict error if phone already exists.
    #[instrument(skip(self), fields(phone = %payload.phone_number))]
    pub async fn create_contact(&self, payload: CreateContactPayload) -> AppResult<Contact> {
        // Check for existing
        if contact_repo::find_by_phone(&self.state.pg_pool, &payload.phone_number)
            .await?
            .is_some()
        {
            return Err(AppError::Conflict(format!(
                "Contact with phone {} already exists",
                payload.phone_number
            )));
        }
        contact_repo::insert_contact(&self.state.pg_pool, &payload).await
    }

    pub async fn list_contacts(
        &self,
        page: i64,
        per_page: i64,
    ) -> AppResult<(Vec<Contact>, i64)> {
        contact_repo::list_contacts(&self.state.pg_pool, page, per_page).await
    }

    pub async fn get_contact(&self, id: Uuid) -> AppResult<Contact> {
        contact_repo::find_by_id(&self.state.pg_pool, id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Contact {} not found", id)))
    }
}
