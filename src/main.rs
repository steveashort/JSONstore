use github_push_api::{config::AppConfig, create_app, AppState};
use reqwest::Client;
use std::collections::HashMap;
use std::env;
use std::net::SocketAddr;
use std::sync::Arc;

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    let args: Vec<String> = env::args().collect();
    let config_path = if args.len() > 1 {
        &args[1]
    } else {
        "config.toml"
    };

    tracing::info!("Loading config from {}", config_path);
    let config = match AppConfig::load(config_path) {
        Ok(cfg) => cfg,
        Err(e) => {
            tracing::error!("Error loading config: {:?}", e);
            std::process::exit(1);
        }
    };

    let mut endpoints_map = HashMap::new();
    for endpoint in config.endpoints {
        endpoints_map.insert(endpoint.path.clone(), endpoint);
    }

    let shared_state = Arc::new(AppState {
        endpoints: endpoints_map,
        client: Client::new(),
    });

    let app = create_app(shared_state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    tracing::info!("Listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
