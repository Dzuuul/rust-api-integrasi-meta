use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::{
    application::contact_service::ContactService,
    domain::contact::CreateContactPayload,
    errors::AppResult,
    SharedState,
};

#[derive(Debug, Deserialize)]
pub struct ListContactsQuery {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

/// POST /api/v1/contacts
pub async fn create_contact(
    State(state): State<SharedState>,
    Json(body): Json<CreateContactPayload>,
) -> AppResult<(StatusCode, Json<serde_json::Value>)> {
    let service = ContactService::new(state);
    let contact = service.create_contact(body).await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "data": contact, "success": true })),
    ))
}

/// GET /api/v1/contacts
pub async fn list_contacts(
    State(state): State<SharedState>,
    Query(query): Query<ListContactsQuery>,
) -> AppResult<Json<serde_json::Value>> {
    let page = query.page.unwrap_or(1);
    let per_page = query.per_page.unwrap_or(20);

    let service = ContactService::new(state);
    let (contacts, total) = service.list_contacts(page, per_page).await?;

    Ok(Json(json!({
        "data": contacts,
        "meta": { "total": total, "page": page, "per_page": per_page },
        "success": true,
    })))
}

/// GET /api/v1/contacts/:id
pub async fn get_contact(
    State(state): State<SharedState>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    let service = ContactService::new(state);
    let contact = service.get_contact(id).await?;
    Ok(Json(json!({ "data": contact, "success": true })))
}
