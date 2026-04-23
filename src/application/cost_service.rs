use std::sync::Arc;

use chrono::Utc;
use rust_decimal::Decimal;
use tracing::{instrument, warn};
use uuid::Uuid;

use crate::{
    AppState,
    domain::{
        cost::{CostFilter, CostLog, CostSummary},
        message::Message,
    },
    errors::AppResult,
    infrastructure::database::postgres::repositories::cost_repo,
};

/// Record cost for a sent message based on configured pricing table.
#[instrument(skip(state, message), fields(message_id = %message.id))]
pub async fn record_cost(state: &Arc<AppState>, message: &Message) -> AppResult<()> {
    let category = message
        .category
        .clone()
        .unwrap_or_else(|| "service".to_string());

    let cost_usd = state.config.cost_for_category(&category);

    if cost_usd == Decimal::ZERO {
        // Free tier — still log with zero cost for audit purposes
        warn!(category = %category, "Zero-cost message category");
    }

    cost_repo::insert_cost_log(
        &state.pg_pool,
        &CostLog {
            id: Uuid::new_v4(),
            message_id: message.id,
            phone_number: message.phone_number.clone(),
            category: category.clone(),
            cost_usd,
            billed_at: Utc::now(),
            created_at: Utc::now(),
        },
    )
    .await
}

/// Retrieve cost summary (daily/monthly) with optional date range.
pub async fn get_cost_summary(
    state: &Arc<AppState>,
    period: &str,
    filter: &CostFilter,
) -> AppResult<CostSummary> {
    cost_repo::get_cost_summary(&state.pg_pool, period, filter).await
}

/// List individual cost records with pagination.
pub async fn list_cost_messages(
    state: &Arc<AppState>,
    filter: &CostFilter,
) -> AppResult<(Vec<CostLog>, i64)> {
    cost_repo::list_cost_logs(&state.pg_pool, filter).await
}
