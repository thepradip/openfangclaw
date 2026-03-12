//! Types for the Standard Operating Procedures (SOP) engine (adapted from ZeroClaw).
//!
//! SOPs are persistent, auditable, multi-step procedures that agents execute
//! with approval gates, conditions, and concurrency controls.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A Standard Operating Procedure definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SopDefinition {
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub tags: Vec<String>,
    pub trigger: SopTrigger,
    pub steps: Vec<SopStep>,
    #[serde(default)]
    pub priority: SopPriority,
    #[serde(default = "default_one")]
    pub max_concurrent: u32,
    #[serde(default)]
    pub cooldown_secs: Option<u64>,
    #[serde(default)]
    pub enabled: bool,
}

fn default_one() -> u32 {
    1
}

/// How an SOP is triggered.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SopTrigger {
    Cron { expression: String },
    Event { pattern: String, #[serde(default)] filter: Option<String> },
    Webhook { path: String },
    Manual,
}

/// A single step in an SOP.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SopStep {
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub agent_prompt: Option<String>,
    #[serde(default)]
    pub tool_call: Option<SopToolCall>,
    #[serde(default)]
    pub require_approval: bool,
    #[serde(default)]
    pub condition: Option<String>,
    #[serde(default)]
    pub timeout_secs: Option<u64>,
    #[serde(default)]
    pub on_failure: StepFailureAction,
}

/// What to do when a step fails.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepFailureAction {
    #[default]
    Abort,
    Skip,
    Retry { max_retries: u32 },
}

/// A tool call embedded in an SOP step.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SopToolCall {
    pub tool: String,
    #[serde(default)]
    pub args: serde_json::Value,
}

/// SOP priority levels.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SopPriority {
    Low,
    #[default]
    Normal,
    High,
    Critical,
}

/// Runtime state of an SOP execution.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SopRun {
    pub run_id: String,
    pub sop_name: String,
    pub status: SopRunStatus,
    pub current_step: usize,
    pub step_results: Vec<SopStepResult>,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub trigger_event: Option<SopEvent>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SopRunStatus {
    Running,
    WaitingApproval,
    Completed,
    Failed,
    Cancelled,
}

impl std::fmt::Display for SopRunStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Running => write!(f, "Running"),
            Self::WaitingApproval => write!(f, "Waiting Approval"),
            Self::Completed => write!(f, "Completed"),
            Self::Failed => write!(f, "Failed"),
            Self::Cancelled => write!(f, "Cancelled"),
        }
    }
}

/// Result of executing a single SOP step.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SopStepResult {
    pub step_name: String,
    pub success: bool,
    pub output: Option<String>,
    pub error: Option<String>,
    pub duration_ms: u64,
    pub approved_by: Option<String>,
}

/// An event that triggers an SOP.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SopEvent {
    pub source: String,
    #[serde(default)]
    pub payload: HashMap<String, serde_json::Value>,
    pub timestamp: String,
}

/// What the SOP engine tells the orchestrator to do next.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum SopRunAction {
    Execute { run_id: String, step: SopStep },
    WaitApproval { run_id: String, step_name: String },
    Complete { run_id: String },
    Abort { run_id: String, reason: String },
}

/// SOP engine configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SopConfig {
    pub enabled: bool,
    pub sops_dir: String,
    pub max_concurrent_total: u32,
    pub default_timeout_secs: u64,
}

impl Default for SopConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            sops_dir: "sops".to_string(),
            max_concurrent_total: 10,
            default_timeout_secs: 300,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sop_priority_ordering() {
        assert!(SopPriority::Critical > SopPriority::High);
        assert!(SopPriority::High > SopPriority::Normal);
        assert!(SopPriority::Normal > SopPriority::Low);
    }

    #[test]
    fn sop_run_status_display() {
        assert_eq!(SopRunStatus::Running.to_string(), "Running");
        assert_eq!(SopRunStatus::WaitingApproval.to_string(), "Waiting Approval");
    }

    #[test]
    fn sop_trigger_serde() {
        let trigger = SopTrigger::Cron { expression: "0 */6 * * *".into() };
        let json = serde_json::to_string(&trigger).unwrap();
        let back: SopTrigger = serde_json::from_str(&json).unwrap();
        matches!(back, SopTrigger::Cron { .. });
    }

    #[test]
    fn sop_config_defaults() {
        let cfg = SopConfig::default();
        assert!(!cfg.enabled);
        assert_eq!(cfg.max_concurrent_total, 10);
    }
}
