use chrono::Utc;
use mongodb::{bson::doc, Database};
use serde::Serialize;

use crate::errors::AppResult;

const COLLECTION: &str = "error_logs";

#[derive(Debug, Serialize)]
pub struct ErrorLog {
    pub context: String,
    pub error: String,
    pub metadata: Option<serde_json::Value>,
    pub occurred_at: String,
}

pub async fn insert_error_log(
    db: &Database,
    context: &str,
    error: &str,
    metadata: Option<serde_json::Value>,
) -> AppResult<()> {
    let collection = db.collection::<mongodb::bson::Document>(COLLECTION);

    let log = ErrorLog {
        context: context.to_string(),
        error: error.to_string(),
        metadata,
        occurred_at: Utc::now().to_rfc3339(),
    };

    let doc = mongodb::bson::to_document(&log)
        .unwrap_or_else(|_| doc! { "error": "Failed to serialize error log" });

    collection.insert_one(doc, None).await?;
    Ok(())
}
