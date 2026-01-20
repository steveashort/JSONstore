use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use github_push_api::{config::EndpointConfig, create_app, AppState};
use reqwest::Client;
use serde_json::json;
use std::collections::HashMap;
use std::sync::Arc;
use tower::ServiceExt; // for one_shot
use wiremock::matchers::{method, header};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn test_push_endpoint_success() {
    let mock_server = MockServer::start().await;

    Mock::given(method("PUT"))
        .and(header("Authorization", "Bearer test-token"))
        .respond_with(ResponseTemplate::new(201))
        .mount(&mock_server)
        .await;

    let endpoint_config = EndpointConfig {
        path: "test_token".to_string(),
        repo_owner: "test-owner".to_string(),
        repo_name: "test-repo".to_string(),
        branch: "main".to_string(),
        target_path: "data/".to_string(),
        github_token: "test-token".to_string(),
        github_api_url: mock_server.uri(),
    };

    let mut endpoints = HashMap::new();
    endpoints.insert("test_token".to_string(), endpoint_config);

    let client = Client::new();
    let state = Arc::new(AppState {
        endpoints,
        client,
    });

    let app = create_app(state);

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/test_token")
                .header("Content-Type", "application/json")
                .body(Body::from(serde_json::to_vec(&json!({"status": "ok"})).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_push_endpoint_not_found() {
    let endpoints = HashMap::new();
    let client = Client::new();
    let state = Arc::new(AppState {
        endpoints,
        client,
    });

    let app = create_app(state);

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/invalid_token")
                .header("Content-Type", "application/json")
                .body(Body::from(serde_json::to_vec(&json!({"status": "ok"})).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
