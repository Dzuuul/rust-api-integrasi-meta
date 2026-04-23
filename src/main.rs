use std::sync::Arc;

use axum::middleware as axum_middleware;
use dotenvy::dotenv;
use tokio::signal;
use tower_http::{
    cors::{Any, CorsLayer},
    request_id::{MakeRequestUuid, SetRequestIdLayer},
    trace::{DefaultMakeSpan, DefaultOnResponse, TraceLayer},
};
use tracing::info;

mod config;
mod domain;
mod application;
mod infrastructure;
mod handlers;
mod middleware;
mod errors;

use crate::config::AppConfig;
use crate::infrastructure::{
    database::{postgres::PgPool, mongo::MongoDb},
    cache::redis::RedisClient,
};
use crate::handlers::router::build_router;

pub type SharedState = Arc<AppState>;

pub struct AppState {
    pub config: AppConfig,
    pub pg_pool: PgPool,
    pub mongo_db: MongoDb,
    pub redis: RedisClient,
    pub http_client: reqwest::Client,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load .env
    dotenv().ok();

    // Initialize tracing / structured logging
    infrastructure::logging::init_tracing();

    let config = AppConfig::from_env()?;
    info!(
        app = %config.app.name,
        env = %config.app.env,
        port = config.app.port,
        "Starting application"
    );

    // Initialize database connections
    let pg_pool = infrastructure::database::postgres::connect(&config.database.postgres_url).await?;
    let mongo_db = infrastructure::database::mongo::connect(
        &config.database.mongo_uri,
        &config.database.mongo_db_name,
    )
    .await?;
    let redis = infrastructure::cache::redis::connect(&config.cache.redis_url).await?;

    // Run PostgreSQL migrations
    infrastructure::database::postgres::run_migrations(&pg_pool).await?;

    let http_client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .user_agent(format!("api-integrasi-meta/{}", env!("CARGO_PKG_VERSION")))
        .build()?;

    let state = Arc::new(AppState {
        config: config.clone(),
        pg_pool,
        mongo_db,
        redis,
        http_client,
    });

    let app = build_router(state)
        .layer(TraceLayer::new_for_http()
            .make_span_with(DefaultMakeSpan::new().include_headers(false))
            .on_response(DefaultOnResponse::new()))
        .layer(CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any))
        .layer(axum_middleware::from_fn(middleware::timeout::timeout_middleware))
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid));

    let bind_addr = format!("0.0.0.0:{}", config.app.port);
    let listener = tokio::net::TcpListener::bind(&bind_addr).await?;
    info!(address = %bind_addr, "Server listening");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("Failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("Failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => info!("Received Ctrl+C, shutting down gracefully"),
        _ = terminate => info!("Received SIGTERM, shutting down gracefully"),
    }
}
