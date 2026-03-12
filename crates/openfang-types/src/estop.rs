//! Types for the Emergency Stop (Estop) safety system (adapted from ZeroClaw).
//!
//! Multi-level kill switches for autonomous agent safety:
//! - KillAll: Complete system halt
//! - NetworkKill: Block all external network access
//! - DomainBlock: Block specific domains
//! - ToolFreeze: Disable specific tools

use serde::{Deserialize, Serialize};

/// Current state of the emergency stop system.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EstopState {
    /// Complete system halt — all agent activity stopped.
    #[serde(default)]
    pub kill_all: bool,
    /// Network isolation — all external API calls blocked.
    #[serde(default)]
    pub network_kill: bool,
    /// Specific domains blocked from access.
    #[serde(default)]
    pub blocked_domains: Vec<String>,
    /// Specific tools frozen (cannot be invoked).
    #[serde(default)]
    pub frozen_tools: Vec<String>,
    /// When the estop state was last updated.
    #[serde(default)]
    pub updated_at: Option<String>,
}

impl EstopState {
    /// Returns true if any estop level is engaged.
    pub fn is_engaged(&self) -> bool {
        self.kill_all || self.network_kill || !self.blocked_domains.is_empty() || !self.frozen_tools.is_empty()
    }

    /// Check if a specific tool is frozen.
    pub fn is_tool_frozen(&self, tool_name: &str) -> bool {
        self.kill_all || self.frozen_tools.iter().any(|t| t == tool_name)
    }

    /// Check if a specific domain is blocked.
    pub fn is_domain_blocked(&self, domain: &str) -> bool {
        self.network_kill || self.blocked_domains.iter().any(|d| {
            let d_lower = d.to_lowercase();
            let domain_lower = domain.to_lowercase();
            domain_lower == d_lower || domain_lower.ends_with(&format!(".{d_lower}"))
        })
    }
}

/// Estop engagement levels (hierarchical).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "level", rename_all = "snake_case")]
pub enum EstopLevel {
    KillAll,
    NetworkKill,
    DomainBlock { domains: Vec<String> },
    ToolFreeze { tools: Vec<String> },
}

/// Selector for what to resume.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "selector", rename_all = "snake_case")]
pub enum ResumeSelector {
    KillAll,
    Network,
    Domains { domains: Vec<String> },
    Tools { tools: Vec<String> },
}

/// Configuration for the estop system.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct EstopConfig {
    pub enabled: bool,
    pub state_file: String,
    pub require_otp_to_resume: bool,
}

impl Default for EstopConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            state_file: "estop-state.json".to_string(),
            require_otp_to_resume: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estop_state_defaults() {
        let state = EstopState::default();
        assert!(!state.is_engaged());
        assert!(!state.is_tool_frozen("shell_exec"));
        assert!(!state.is_domain_blocked("example.com"));
    }

    #[test]
    fn estop_kill_all_freezes_everything() {
        let state = EstopState { kill_all: true, ..Default::default() };
        assert!(state.is_engaged());
        assert!(state.is_tool_frozen("any_tool"));
    }

    #[test]
    fn estop_domain_matching() {
        let state = EstopState {
            blocked_domains: vec!["evil.com".into()],
            ..Default::default()
        };
        assert!(state.is_domain_blocked("evil.com"));
        assert!(state.is_domain_blocked("sub.evil.com"));
        assert!(!state.is_domain_blocked("good.com"));
    }

    #[test]
    fn estop_network_kill_blocks_all_domains() {
        let state = EstopState { network_kill: true, ..Default::default() };
        assert!(state.is_domain_blocked("any.domain.com"));
    }
}
