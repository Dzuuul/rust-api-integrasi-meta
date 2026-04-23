pub mod repositories;

use mongodb::{Client, Database};
use tracing::info;

use crate::errors::{AppError, AppResult};

pub type MongoDb = Database;

pub async fn connect(mongo_uri: &str, db_name: &str) -> AppResult<MongoDb> {
    info!("Connecting to MongoDB...");
    let client = Client::with_uri_str(mongo_uri)
        .await
        .map_err(AppError::MongoDb)?;

    // Ping to verify connectivity
    client
        .database("admin")
        .run_command(mongodb::bson::doc! { "ping": 1 }, None)
        .await
        .map_err(AppError::MongoDb)?;

    info!("MongoDB connection established, db = {}", db_name);
    Ok(client.database(db_name))
}
