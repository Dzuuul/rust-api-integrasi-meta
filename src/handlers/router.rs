use std::sync::Arc;

use axum::{
    middleware,
    routing::{get, post},
    Router,
};

use crate::{
    handlers::{contacts, costs, health, messages, webhook},
    middleware::{api_key::auth_middleware, rate_limit::rate_limit_middleware},
    SharedState,
};

pub fn build_router(state: SharedState) -> Router {
    // Public routes (no auth)
    let public_routes = Router::new()
        .route("/health", get(health::health_check))
        .route("/webhook/meta", get(webhook::verify_webhook))
        .route("/webhook/meta", post(webhook::handle_webhook));

    // Protected routes (require API key + rate limit)
    let protected_routes = Router::new()
        // Messages
        .route("/messages", get(messages::list_messages))
        .route("/messages/:id", get(messages::get_message))
        .route("/messages/send", post(messages::send_message))
        // Contacts
        .route("/contacts", get(contacts::list_contacts))
        .route("/contacts", post(contacts::create_contact))
        .route("/contacts/:id", get(contacts::get_contact))
        // Costs
        .route("/costs/summary", get(costs::get_cost_summary))
        .route("/costs/messages", get(costs::list_cost_messages))
        .route_layer(middleware::from_fn_with_state(
            Arc::clone(&state),
            rate_limit_middleware,
        ))
        .route_layer(middleware::from_fn_with_state(
            Arc::clone(&state),
            auth_middleware,
        ));

    Router::new()
        .merge(public_routes)
        .nest("/api/v1", protected_routes)
        .with_state(state)
}
