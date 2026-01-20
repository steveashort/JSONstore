use crate::config::EndpointConfig;
use anyhow::{Context, Result};
use base64::prelude::*;
use chrono::Utc;
use reqwest::Client;
use serde_json::{json, Value};
use uuid::Uuid;

pub async fn push_to_github(
    client: &Client,
    config: &EndpointConfig,
    payload: &Value,
) -> Result<()> {
    let now = Utc::now();
    let filename = format!("update-{}-{}.json", now.format("%Y%m%d-%H%M%S"), Uuid::new_v4());
    let path = if config.target_path.ends_with('/') {
        format!("{}{}", config.target_path, filename)
    } else {
        format!("{}/{}", config.target_path, filename)
    };

    // Ensure path doesn't start with / for the API url construction
    let clean_path = path.trim_start_matches('/');

    let content_str = serde_json::to_string_pretty(payload)?;
    let content_b64 = BASE64_STANDARD.encode(content_str);

    let url = format!(
        "{}/repos/{}/{}/contents/{}",
        config.github_api_url.trim_end_matches('/'),
        config.repo_owner, config.repo_name, clean_path
    );

    let body = json!({
        "message": format!("Update from API at {}", now),
        "content": content_b64,
        "branch": config.branch
    });

    let response = client
        .put(&url)
        .header("User-Agent", "github-push-api")
        .header("Authorization", format!("Bearer {}", config.github_token))
        .header("X-GitHub-Api-Version", "2022-11-28")
        .json(&body)
        .send()
        .await
        .with_context(|| "Failed to send request to GitHub")?;

    if !response.status().is_success() {
        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        return Err(anyhow::anyhow!("GitHub API failed with status {}: {}", status, text));
    }

    Ok(())
}
