//! Smart model routing with fallback chains (adapted from ZeroClaw).
//!
//! Routes LLM requests to optimal providers based on hints (cost, speed, quality),
//! with automatic failover between providers and models.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

/// A route mapping a hint to a provider and model.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelRoute {
    pub hint: String,
    pub provider: String,
    pub model: String,
    #[serde(default)]
    pub priority: u32,
}

/// Configuration for the model router.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ModelRouterConfig {
    pub enabled: bool,
    pub routes: Vec<ModelRoute>,
    pub fallback_chains: HashMap<String, Vec<String>>,
    pub default_provider: String,
    pub default_model: String,
}

/// Resolved route result.
#[derive(Debug, Clone)]
pub struct ResolvedRoute {
    pub provider: String,
    pub model: String,
    pub hint_used: Option<String>,
}

/// The model router engine.
pub struct ModelRouter {
    config: ModelRouterConfig,
    route_map: HashMap<String, Vec<ModelRoute>>,
}

impl ModelRouter {
    /// Create a new model router from config.
    pub fn new(config: ModelRouterConfig) -> Self {
        let mut route_map: HashMap<String, Vec<ModelRoute>> = HashMap::new();
        for route in &config.routes {
            route_map.entry(route.hint.clone())
                .or_default()
                .push(route.clone());
        }
        // Sort routes by priority (lower = higher priority)
        for routes in route_map.values_mut() {
            routes.sort_by_key(|r| r.priority);
        }

        Self { config, route_map }
    }

    /// Resolve a model string to a provider+model pair.
    ///
    /// Model strings can be:
    /// - `hint:reasoning` — use the routing table
    /// - `hint:fast` — use the routing table
    /// - `gpt-4o` — use default provider with this model
    pub fn resolve(&self, model: &str) -> ResolvedRoute {
        if let Some(hint) = model.strip_prefix("hint:") {
            if let Some(routes) = self.route_map.get(hint) {
                if let Some(route) = routes.first() {
                    return ResolvedRoute {
                        provider: route.provider.clone(),
                        model: route.model.clone(),
                        hint_used: Some(hint.to_string()),
                    };
                }
            }
            // Unknown hint — fall through to default
        }

        ResolvedRoute {
            provider: self.config.default_provider.clone(),
            model: if model.starts_with("hint:") {
                self.config.default_model.clone()
            } else {
                model.to_string()
            },
            hint_used: None,
        }
    }

    /// Get fallback models for a given model.
    pub fn get_fallbacks(&self, model: &str) -> Vec<String> {
        self.config.fallback_chains
            .get(model)
            .cloned()
            .unwrap_or_default()
    }

    /// List all configured routes.
    pub fn routes(&self) -> &[ModelRoute] {
        &self.config.routes
    }

    /// Check if routing is enabled.
    pub fn is_enabled(&self) -> bool {
        self.config.enabled
    }
}

/// Wrapper that adds retry + fallback logic around a provider.
pub struct ReliableRouter {
    router: ModelRouter,
    max_retries: u32,
    base_backoff_ms: u64,
    api_key_index: AtomicUsize,
}

impl ReliableRouter {
    pub fn new(router: ModelRouter, max_retries: u32, base_backoff_ms: u64) -> Self {
        Self {
            router,
            max_retries,
            base_backoff_ms,
            api_key_index: AtomicUsize::new(0),
        }
    }

    /// Resolve with fallback chain support.
    pub fn resolve_with_fallbacks(&self, model: &str) -> Vec<ResolvedRoute> {
        let primary = self.router.resolve(model);
        let mut routes = vec![primary];

        // Add fallback models
        let fallbacks = self.router.get_fallbacks(model);
        for fb_model in fallbacks {
            routes.push(self.router.resolve(&fb_model));
        }

        routes
    }

    /// Get the current retry configuration.
    pub fn max_retries(&self) -> u32 {
        self.max_retries
    }

    /// Calculate backoff delay for a retry attempt.
    pub fn backoff_ms(&self, attempt: u32) -> u64 {
        self.base_backoff_ms * 2u64.pow(attempt.min(6))
    }

    /// Rotate to the next API key (round-robin).
    pub fn rotate_key(&self, num_keys: usize) -> usize {
        if num_keys == 0 {
            return 0;
        }
        self.api_key_index.fetch_add(1, Ordering::Relaxed) % num_keys
    }

    /// Classify an error as retryable or not.
    pub fn is_retryable_error(status_code: u16, error_msg: &str) -> bool {
        match status_code {
            429 => {
                // Rate limit — retryable unless it's a business limit
                !error_msg.contains("insufficient_quota")
                    && !error_msg.contains("plan doesn't include")
            }
            408 | 500 | 502 | 503 | 504 => true,
            400..=499 => false, // Other client errors are not retryable
            _ => true, // Network errors are retryable
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_config() -> ModelRouterConfig {
        ModelRouterConfig {
            enabled: true,
            routes: vec![
                ModelRoute {
                    hint: "reasoning".into(),
                    provider: "anthropic".into(),
                    model: "claude-opus-4-6".into(),
                    priority: 0,
                },
                ModelRoute {
                    hint: "fast".into(),
                    provider: "groq".into(),
                    model: "llama-3.3-70b-versatile".into(),
                    priority: 0,
                },
                ModelRoute {
                    hint: "cheap".into(),
                    provider: "openai".into(),
                    model: "gpt-4o-mini".into(),
                    priority: 0,
                },
            ],
            fallback_chains: HashMap::from([
                ("claude-opus-4-6".into(), vec!["gpt-4o".into(), "llama-3.3-70b-versatile".into()]),
            ]),
            default_provider: "openai".into(),
            default_model: "gpt-4o".into(),
        }
    }

    #[test]
    fn test_hint_routing() {
        let router = ModelRouter::new(test_config());

        let route = router.resolve("hint:reasoning");
        assert_eq!(route.provider, "anthropic");
        assert_eq!(route.model, "claude-opus-4-6");
        assert_eq!(route.hint_used, Some("reasoning".into()));
    }

    #[test]
    fn test_direct_model() {
        let router = ModelRouter::new(test_config());

        let route = router.resolve("gpt-4o-mini");
        assert_eq!(route.provider, "openai");
        assert_eq!(route.model, "gpt-4o-mini");
        assert!(route.hint_used.is_none());
    }

    #[test]
    fn test_unknown_hint_falls_to_default() {
        let router = ModelRouter::new(test_config());

        let route = router.resolve("hint:unknown");
        assert_eq!(route.provider, "openai");
        assert_eq!(route.model, "gpt-4o");
    }

    #[test]
    fn test_fallback_chains() {
        let router = ModelRouter::new(test_config());

        let fallbacks = router.get_fallbacks("claude-opus-4-6");
        assert_eq!(fallbacks.len(), 2);
        assert_eq!(fallbacks[0], "gpt-4o");
    }

    #[test]
    fn test_reliable_router() {
        let router = ModelRouter::new(test_config());
        let reliable = ReliableRouter::new(router, 3, 500);

        let routes = reliable.resolve_with_fallbacks("claude-opus-4-6");
        assert!(routes.len() >= 2); // Primary + fallbacks

        assert_eq!(reliable.backoff_ms(0), 500);
        assert_eq!(reliable.backoff_ms(1), 1000);
        assert_eq!(reliable.backoff_ms(2), 2000);
    }

    #[test]
    fn test_retryable_errors() {
        assert!(ReliableRouter::is_retryable_error(429, "rate limited"));
        assert!(!ReliableRouter::is_retryable_error(429, "insufficient_quota"));
        assert!(ReliableRouter::is_retryable_error(500, "internal server error"));
        assert!(!ReliableRouter::is_retryable_error(400, "bad request"));
        assert!(ReliableRouter::is_retryable_error(503, "service unavailable"));
    }

    #[test]
    fn test_key_rotation() {
        let router = ModelRouter::new(test_config());
        let reliable = ReliableRouter::new(router, 3, 500);

        let k1 = reliable.rotate_key(3);
        let k2 = reliable.rotate_key(3);
        let k3 = reliable.rotate_key(3);
        assert_eq!(k1, 0);
        assert_eq!(k2, 1);
        assert_eq!(k3, 2);
    }
}
