//! Types for the observability system (adapted from ZeroClaw).
//!
//! Supports OpenTelemetry, Prometheus, and structured logging.

use serde::{Deserialize, Serialize};

/// Observability event types.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ObserverEvent {
    AgentStart { agent_id: String, provider: String, model: String },
    AgentEnd { agent_id: String, duration_ms: u64, success: bool },
    LlmRequest { agent_id: String, provider: String, model: String },
    LlmResponse { agent_id: String, provider: String, model: String, tokens_in: u64, tokens_out: u64, duration_ms: u64, success: bool, cost_usd: Option<f64> },
    ToolCallStart { agent_id: String, tool: String },
    ToolCallEnd { agent_id: String, tool: String, duration_ms: u64, success: bool },
    ChannelMessage { direction: String, channel: String, agent_id: Option<String> },
    HeartbeatTick { agent_id: String },
    Error { component: String, message: String },
}

/// Metric data points.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ObserverMetric {
    RequestLatency { duration_ms: u64 },
    TokensUsed { count: u64 },
    ActiveSessions { count: u64 },
    QueueDepth { count: u64 },
}

/// Configuration for which observer backends to enable.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ObservabilityConfig {
    pub enabled: bool,
    pub prometheus: PrometheusConfig,
    pub opentelemetry: OpenTelemetryConfig,
    pub verbose_logging: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PrometheusConfig {
    pub enabled: bool,
    pub endpoint: String,
}

impl Default for PrometheusConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            endpoint: "/metrics".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct OpenTelemetryConfig {
    pub enabled: bool,
    pub otlp_endpoint: String,
    pub service_name: String,
}

impl Default for OpenTelemetryConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            otlp_endpoint: "http://localhost:4318".to_string(),
            service_name: "openfang".to_string(),
        }
    }
}

/// Summary of observability status.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObservabilityStatus {
    pub prometheus_active: bool,
    pub opentelemetry_active: bool,
    pub events_recorded: u64,
    pub metrics_recorded: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn observability_config_defaults() {
        let cfg = ObservabilityConfig::default();
        assert!(!cfg.enabled);
        assert!(!cfg.prometheus.enabled);
        assert!(!cfg.opentelemetry.enabled);
    }

    #[test]
    fn observer_event_serde() {
        let event = ObserverEvent::LlmResponse {
            agent_id: "test".into(),
            provider: "openai".into(),
            model: "gpt-4o".into(),
            tokens_in: 100,
            tokens_out: 50,
            duration_ms: 1200,
            success: true,
            cost_usd: Some(0.005),
        };
        let json = serde_json::to_string(&event).unwrap();
        assert!(json.contains("llm_response"));
    }
}
