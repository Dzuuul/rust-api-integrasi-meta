use chrono::Utc;
use mongodb::{
    bson::{doc, to_document},
    Database,
};
use serde_json::Value;
use tracing::warn;

use crate::errors::AppResult;

const COLLECTION: &str = "webhook_logs";

pub async fn insert_webhook_log(db: &Database, payload: &Value) -> AppResult<()> {
    let collection = db.collection::<mongodb::bson::Document>(COLLECTION);

    let mut doc = to_document(payload).unwrap_or_else(|e| {
        warn!(error = %e, "Failed to convert webhook payload to BSON, storing raw");
        doc! { "raw": payload.to_string() }
    });

    // Enrich with server-side metadata
    doc.insert("_received_at", Utc::now().to_rfc3339());
    doc.insert("_schema_version", "1");

    collection.insert_one(doc, None).await?;
    Ok(())
}
