use serde::Deserialize;
use std::fs;
use anyhow::Context;

#[derive(Clone, Debug, Deserialize)]
pub struct AppConfig {
    pub endpoints: Vec<EndpointConfig>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct EndpointConfig {
    pub path: String,
    pub repo_owner: String,
    pub repo_name: String,
    pub branch: String,
    pub target_path: String,
    pub github_token: String,
    #[serde(default = "default_github_api_url")]
    pub github_api_url: String,
}

fn default_github_api_url() -> String {
    "https://api.github.com".to_string()
}

impl AppConfig {
    pub fn load(path: &str) -> anyhow::Result<Self> {
        let content = fs::read_to_string(path)
            .with_context(|| format!("Failed to read config file at {}", path))?;
        let config: AppConfig = toml::from_str(&content)
            .with_context(|| "Failed to parse config file")?;
        Ok(config)
    }
}
