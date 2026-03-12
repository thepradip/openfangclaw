//! Centralized health registry for tracking component status (adapted from ZeroClaw).
//!
//! Monitors the health of all major subsystems: providers, channels, memory, etc.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Health status of a component.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComponentHealth {
    Starting,
    Healthy,
    Degraded,
    Unhealthy,
    Stopped,
}

impl std::fmt::Display for ComponentHealth {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Starting => write!(f, "Starting"),
            Self::Healthy => write!(f, "Healthy"),
            Self::Degraded => write!(f, "Degraded"),
            Self::Unhealthy => write!(f, "Unhealthy"),
            Self::Stopped => write!(f, "Stopped"),
        }
    }
}

/// Status record for a single component.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentStatus {
    pub name: String,
    pub health: ComponentHealth,
    pub last_error: Option<String>,
    pub last_success: Option<String>,
    pub restart_count: u32,
    pub uptime_secs: Option<u64>,
    pub metadata: HashMap<String, String>,
}

/// Thread-safe health registry.
#[derive(Clone)]
pub struct HealthRegistry {
    components: Arc<RwLock<HashMap<String, ComponentStatus>>>,
    started_at: std::time::Instant,
}

impl HealthRegistry {
    pub fn new() -> Self {
        Self {
            components: Arc::new(RwLock::new(HashMap::new())),
            started_at: std::time::Instant::now(),
        }
    }

    /// Register a new component as starting.
    pub fn register(&self, name: &str) {
        let mut components = self.components.write().unwrap();
        components.insert(name.to_string(), ComponentStatus {
            name: name.to_string(),
            health: ComponentHealth::Starting,
            last_error: None,
            last_success: None,
            restart_count: 0,
            uptime_secs: None,
            metadata: HashMap::new(),
        });
    }

    /// Mark a component as healthy.
    pub fn mark_healthy(&self, name: &str) {
        let mut components = self.components.write().unwrap();
        if let Some(c) = components.get_mut(name) {
            c.health = ComponentHealth::Healthy;
            c.last_success = Some(chrono::Utc::now().to_rfc3339());
            c.uptime_secs = Some(self.started_at.elapsed().as_secs());
        }
    }

    /// Mark a component as unhealthy with an error message.
    pub fn mark_unhealthy(&self, name: &str, error: &str) {
        let mut components = self.components.write().unwrap();
        if let Some(c) = components.get_mut(name) {
            c.health = ComponentHealth::Unhealthy;
            c.last_error = Some(error.to_string());
        }
    }

    /// Mark a component as degraded.
    pub fn mark_degraded(&self, name: &str, reason: &str) {
        let mut components = self.components.write().unwrap();
        if let Some(c) = components.get_mut(name) {
            c.health = ComponentHealth::Degraded;
            c.last_error = Some(reason.to_string());
        }
    }

    /// Record a restart for a component.
    pub fn record_restart(&self, name: &str) {
        let mut components = self.components.write().unwrap();
        if let Some(c) = components.get_mut(name) {
            c.restart_count += 1;
            c.health = ComponentHealth::Starting;
        }
    }

    /// Set metadata on a component.
    pub fn set_metadata(&self, name: &str, key: &str, value: &str) {
        let mut components = self.components.write().unwrap();
        if let Some(c) = components.get_mut(name) {
            c.metadata.insert(key.to_string(), value.to_string());
        }
    }

    /// Get the status of all components.
    pub fn all_statuses(&self) -> Vec<ComponentStatus> {
        let components = self.components.read().unwrap();
        components.values().cloned().collect()
    }

    /// Get the status of a specific component.
    pub fn get_status(&self, name: &str) -> Option<ComponentStatus> {
        let components = self.components.read().unwrap();
        components.get(name).cloned()
    }

    /// Get overall system health (worst component health).
    pub fn overall_health(&self) -> ComponentHealth {
        let components = self.components.read().unwrap();
        if components.is_empty() {
            return ComponentHealth::Starting;
        }
        let mut worst = ComponentHealth::Healthy;
        for c in components.values() {
            match c.health {
                ComponentHealth::Unhealthy | ComponentHealth::Stopped => return c.health.clone(),
                ComponentHealth::Degraded => worst = ComponentHealth::Degraded,
                ComponentHealth::Starting if worst == ComponentHealth::Healthy => {
                    worst = ComponentHealth::Starting;
                }
                _ => {}
            }
        }
        worst
    }

    /// Get total system uptime.
    pub fn uptime_secs(&self) -> u64 {
        self.started_at.elapsed().as_secs()
    }
}

impl Default for HealthRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_register_and_mark() {
        let registry = HealthRegistry::new();
        registry.register("provider");
        registry.mark_healthy("provider");

        let status = registry.get_status("provider").unwrap();
        assert_eq!(status.health, ComponentHealth::Healthy);
    }

    #[test]
    fn test_overall_health() {
        let registry = HealthRegistry::new();
        registry.register("a");
        registry.register("b");
        registry.mark_healthy("a");
        registry.mark_healthy("b");
        assert_eq!(registry.overall_health(), ComponentHealth::Healthy);

        registry.mark_degraded("b", "slow");
        assert_eq!(registry.overall_health(), ComponentHealth::Degraded);

        registry.mark_unhealthy("a", "down");
        assert_eq!(registry.overall_health(), ComponentHealth::Unhealthy);
    }

    #[test]
    fn test_restart_count() {
        let registry = HealthRegistry::new();
        registry.register("svc");
        registry.record_restart("svc");
        registry.record_restart("svc");
        let status = registry.get_status("svc").unwrap();
        assert_eq!(status.restart_count, 2);
    }

    #[test]
    fn test_metadata() {
        let registry = HealthRegistry::new();
        registry.register("provider");
        registry.set_metadata("provider", "model", "gpt-4o");
        let status = registry.get_status("provider").unwrap();
        assert_eq!(status.metadata.get("model").unwrap(), "gpt-4o");
    }
}
