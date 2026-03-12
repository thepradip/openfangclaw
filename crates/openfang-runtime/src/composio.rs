//! Composio integration for managed OAuth tool actions (adapted from ZeroClaw).
//!
//! Provides access to 1000+ third-party API integrations (Gmail, Notion, GitHub,
//! Slack, Salesforce, etc.) without local token storage.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::RwLock;

/// A Composio action descriptor.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComposioAction {
    pub slug: String,
    pub app_name: String,
    pub display_name: String,
    pub description: String,
    #[serde(default)]
    pub parameters: serde_json::Value,
}

/// A connected OAuth account.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComposioAccount {
    pub id: String,
    pub app_name: String,
    pub status: String,
    pub entity_id: String,
}

/// Result of executing a Composio action.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComposioActionResult {
    pub success: bool,
    pub data: serde_json::Value,
    #[serde(default)]
    pub error: Option<String>,
}

/// Configuration for Composio integration.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ComposioConfig {
    pub enabled: bool,
    pub api_key: Option<String>,
    pub default_entity_id: String,
    pub base_url: String,
}

impl ComposioConfig {
    pub fn new() -> Self {
        Self {
            enabled: false,
            api_key: None,
            default_entity_id: "default".to_string(),
            base_url: "https://backend.composio.dev".to_string(),
        }
    }
}

/// The Composio client.
pub struct ComposioClient {
    config: ComposioConfig,
    http: reqwest::Client,
    action_cache: RwLock<HashMap<String, Vec<ComposioAction>>>,
    account_cache: RwLock<HashMap<String, Vec<ComposioAccount>>>,
}

impl ComposioClient {
    /// Create a new Composio client.
    pub fn new(config: ComposioConfig) -> Self {
        Self {
            config,
            http: reqwest::Client::new(),
            action_cache: RwLock::new(HashMap::new()),
            account_cache: RwLock::new(HashMap::new()),
        }
    }

    /// Check if Composio is configured and enabled.
    pub fn is_available(&self) -> bool {
        self.config.enabled && self.config.api_key.is_some()
    }

    /// List available actions, optionally filtered by app name.
    pub async fn list_actions(&self, app_name: Option<&str>) -> Result<Vec<ComposioAction>, String> {
        let api_key = self.config.api_key.as_ref()
            .ok_or("Composio API key not configured")?;

        // Check cache first
        let cache_key = app_name.unwrap_or("all").to_string();
        if let Ok(cache) = self.action_cache.read() {
            if let Some(cached) = cache.get(&cache_key) {
                return Ok(cached.clone());
            }
        }

        let mut url = format!("{}/api/v3/tools", self.config.base_url);
        if let Some(app) = app_name {
            url = format!("{url}?appName={app}");
        }

        let resp = self.http.get(&url)
            .header("x-api-key", api_key)
            .send()
            .await
            .map_err(|e| format!("Composio API error: {e}"))?;

        if !resp.status().is_success() {
            return Err(format!("Composio API returned {}", resp.status()));
        }

        let actions: Vec<ComposioAction> = resp.json().await
            .map_err(|e| format!("Failed to parse Composio response: {e}"))?;

        // Update cache
        if let Ok(mut cache) = self.action_cache.write() {
            cache.insert(cache_key, actions.clone());
        }

        Ok(actions)
    }

    /// List connected OAuth accounts.
    pub async fn list_accounts(&self, app_name: Option<&str>) -> Result<Vec<ComposioAccount>, String> {
        let api_key = self.config.api_key.as_ref()
            .ok_or("Composio API key not configured")?;

        let mut url = format!("{}/api/v3/connected_accounts", self.config.base_url);
        if let Some(app) = app_name {
            url = format!("{url}?appName={app}");
        }

        let resp = self.http.get(&url)
            .header("x-api-key", api_key)
            .send()
            .await
            .map_err(|e| format!("Composio API error: {e}"))?;

        if !resp.status().is_success() {
            return Err(format!("Composio API returned {}", resp.status()));
        }

        let accounts: Vec<ComposioAccount> = resp.json().await
            .map_err(|e| format!("Failed to parse accounts: {e}"))?;

        Ok(accounts)
    }

    /// Execute a Composio action.
    pub async fn execute_action(
        &self,
        action_slug: &str,
        entity_id: Option<&str>,
        inputs: serde_json::Value,
    ) -> Result<ComposioActionResult, String> {
        let api_key = self.config.api_key.as_ref()
            .ok_or("Composio API key not configured")?;

        let entity = entity_id.unwrap_or(&self.config.default_entity_id);

        let url = format!(
            "{}/api/v3/integrations/{}/execute",
            self.config.base_url, entity
        );

        let body = serde_json::json!({
            "action": action_slug,
            "params": inputs,
        });

        let resp = self.http.post(&url)
            .header("x-api-key", api_key)
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("Composio execute error: {e}"))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(format!("Composio action failed ({status}): {text}"));
        }

        let result: ComposioActionResult = resp.json().await
            .map_err(|e| format!("Failed to parse action result: {e}"))?;

        Ok(result)
    }

    /// Clear the action cache.
    pub fn clear_cache(&self) {
        if let Ok(mut cache) = self.action_cache.write() {
            cache.clear();
        }
        if let Ok(mut cache) = self.account_cache.write() {
            cache.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composio_config_defaults() {
        let cfg = ComposioConfig::new();
        assert!(!cfg.enabled);
        assert_eq!(cfg.default_entity_id, "default");
    }

    #[test]
    fn composio_not_available_without_key() {
        let client = ComposioClient::new(ComposioConfig::new());
        assert!(!client.is_available());
    }

    #[test]
    fn composio_available_with_key() {
        let mut cfg = ComposioConfig::new();
        cfg.enabled = true;
        cfg.api_key = Some("test-key".into());
        let client = ComposioClient::new(cfg);
        assert!(client.is_available());
    }

    #[test]
    fn composio_action_serde() {
        let action = ComposioAction {
            slug: "github_star_repo".into(),
            app_name: "github".into(),
            display_name: "Star a Repository".into(),
            description: "Stars a GitHub repository".into(),
            parameters: serde_json::json!({"repo": "string"}),
        };
        let json = serde_json::to_string(&action).unwrap();
        let back: ComposioAction = serde_json::from_str(&json).unwrap();
        assert_eq!(back.slug, "github_star_repo");
    }
}
