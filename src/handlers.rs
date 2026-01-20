use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde_json::Value;
use std::sync::Arc;
use crate::AppState;
use crate::github;

pub async fn handle_push(
    State(state): State<Arc<AppState>>,
    Path(endpoint_id): Path<String>,
    Json(payload): Json<Value>,
) -> StatusCode {
    if let Some(config) = state.endpoints.get(&endpoint_id) {
        tracing::info!("Received payload for endpoint {}: {:?}", endpoint_id, config.repo_name);

        match github::push_to_github(&state.client, config, &payload).await {
            Ok(_) => {
                tracing::info!("Successfully pushed to GitHub");
                StatusCode::OK
            },
            Err(e) => {
                tracing::error!("Failed to push to GitHub: {:?}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            }
        }
    } else {
        StatusCode::NOT_FOUND
    }
}
