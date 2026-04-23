use axum::{
    extract::{Query, State},
    Json,
};
use serde::Deserialize;
use serde_json::json;

use crate::{
    application::cost_service,
    domain::cost::CostFilter,
    errors::AppResult,
    SharedState,
};

#[derive(Debug, Deserialize)]
pub struct CostSummaryQuery {
    /// "daily" or "monthly"
    pub period: Option<String>,
    pub from_date: Option<chrono::DateTime<chrono::Utc>>,
    pub to_date: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct CostMessagesQuery {
    pub from_date: Option<chrono::DateTime<chrono::Utc>>,
    pub to_date: Option<chrono::DateTime<chrono::Utc>>,
    pub category: Option<String>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

/// GET /api/v1/costs/summary
pub async fn get_cost_summary(
    State(state): State<SharedState>,
    Query(query): Query<CostSummaryQuery>,
) -> AppResult<Json<serde_json::Value>> {
    let period = query.period.as_deref().unwrap_or("daily");
    let filter = CostFilter {
        from_date: query.from_date,
        to_date: query.to_date,
        ..Default::default()
    };

    let summary = cost_service::get_cost_summary(&state, period, &filter).await?;

    Ok(Json(json!({
        "data": summary,
        "success": true,
    })))
}

/// GET /api/v1/costs/messages
pub async fn list_cost_messages(
    State(state): State<SharedState>,
    Query(query): Query<CostMessagesQuery>,
) -> AppResult<Json<serde_json::Value>> {
    let page = query.page.unwrap_or(1);
    let per_page = query.per_page.unwrap_or(20);

    let filter = CostFilter {
        from_date: query.from_date,
        to_date: query.to_date,
        category: query.category,
        page: Some(page),
        per_page: Some(per_page),
    };

    let (logs, total) = cost_service::list_cost_messages(&state, &filter).await?;

    Ok(Json(json!({
        "data": logs,
        "meta": { "total": total, "page": page, "per_page": per_page },
        "success": true,
    })))
}
