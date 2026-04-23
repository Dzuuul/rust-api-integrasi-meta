use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct CostLog {
    pub id: Uuid,
    pub message_id: Uuid,
    pub phone_number: String,
    pub category: String,
    pub cost_usd: Decimal,
    pub billed_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CostSummary {
    pub period: String,
    pub total_messages: i64,
    pub total_cost_usd: Decimal,
    pub breakdown: Vec<CategoryCost>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct CategoryCost {
    pub category: String,
    pub message_count: i64,
    pub cost_usd: Decimal,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct CostFilter {
    pub from_date: Option<DateTime<Utc>>,
    pub to_date: Option<DateTime<Utc>>,
    pub category: Option<String>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}
