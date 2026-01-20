pub mod config;
pub mod github;
pub mod handlers;

use axum::{routing::post, Router};
use config::EndpointConfig;
use reqwest::Client;
use std::collections::HashMap;
use std::sync::Arc;

pub struct AppState {
    pub endpoints: HashMap<String, EndpointConfig>,
    pub client: Client,
}

pub fn create_app(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/:endpoint_id", post(handlers::handle_push))
        .with_state(state)
}
