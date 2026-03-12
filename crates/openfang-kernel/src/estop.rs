//! Emergency Stop (Estop) manager (adapted from ZeroClaw).
//!
//! Provides multi-level safety controls for autonomous agents.
//! State is persisted to disk for crash recovery (fail-closed design).

use openfang_types::estop::*;
use std::path::{Path, PathBuf};

/// Manages the emergency stop system.
pub struct EstopManager {
    #[allow(dead_code)]
    config: EstopConfig,
    state_path: PathBuf,
    state: EstopState,
}

impl EstopManager {
    /// Create a new EstopManager, loading persisted state if available.
    pub fn new(config: EstopConfig, base_dir: &Path) -> Self {
        let state_path = base_dir.join(&config.state_file);
        let state = Self::load_state(&state_path).unwrap_or_else(|_| {
            // Fail-closed: if we can't read state, assume kill_all
            if state_path.exists() {
                tracing::warn!("Corrupted estop state file — engaging kill_all (fail-closed)");
                EstopState { kill_all: true, ..Default::default() }
            } else {
                EstopState::default()
            }
        });

        Self { config, state_path, state }
    }

    /// Engage an emergency stop level.
    pub fn engage(&mut self, level: EstopLevel) -> Result<(), String> {
        let now = chrono::Utc::now().to_rfc3339();
        match level {
            EstopLevel::KillAll => {
                self.state.kill_all = true;
            }
            EstopLevel::NetworkKill => {
                self.state.network_kill = true;
            }
            EstopLevel::DomainBlock { domains } => {
                for d in domains {
                    let normalized = d.to_lowercase();
                    if !self.state.blocked_domains.contains(&normalized) {
                        self.state.blocked_domains.push(normalized);
                    }
                }
                self.state.blocked_domains.sort();
            }
            EstopLevel::ToolFreeze { tools } => {
                for t in tools {
                    if Self::is_valid_tool_name(&t) && !self.state.frozen_tools.contains(&t) {
                        self.state.frozen_tools.push(t);
                    }
                }
                self.state.frozen_tools.sort();
            }
        }
        self.state.updated_at = Some(now);
        self.persist_state()
    }

    /// Resume from an estop engagement.
    pub fn resume(&mut self, selector: ResumeSelector) -> Result<(), String> {
        let now = chrono::Utc::now().to_rfc3339();
        match selector {
            ResumeSelector::KillAll => {
                self.state.kill_all = false;
                self.state.network_kill = false;
                self.state.blocked_domains.clear();
                self.state.frozen_tools.clear();
            }
            ResumeSelector::Network => {
                self.state.network_kill = false;
            }
            ResumeSelector::Domains { domains } => {
                for d in &domains {
                    let normalized = d.to_lowercase();
                    self.state.blocked_domains.retain(|b| *b != normalized);
                }
            }
            ResumeSelector::Tools { tools } => {
                for t in &tools {
                    self.state.frozen_tools.retain(|f| f != t);
                }
            }
        }
        self.state.updated_at = Some(now);
        self.persist_state()
    }

    /// Get the current estop state.
    pub fn status(&self) -> &EstopState {
        &self.state
    }

    /// Check if a tool is currently frozen.
    pub fn is_tool_allowed(&self, tool_name: &str) -> bool {
        !self.state.is_tool_frozen(tool_name)
    }

    /// Check if a domain is currently allowed.
    pub fn is_domain_allowed(&self, domain: &str) -> bool {
        !self.state.is_domain_blocked(domain)
    }

    /// Check if the system is in kill-all mode.
    pub fn is_killed(&self) -> bool {
        self.state.kill_all
    }

    fn persist_state(&self) -> Result<(), String> {
        let json = serde_json::to_string_pretty(&self.state)
            .map_err(|e| format!("Failed to serialize estop state: {e}"))?;

        // Atomic write: write to temp file, then rename
        let tmp_path = self.state_path.with_extension("tmp");
        std::fs::write(&tmp_path, &json)
            .map_err(|e| format!("Failed to write estop state: {e}"))?;
        std::fs::rename(&tmp_path, &self.state_path)
            .map_err(|e| format!("Failed to rename estop state file: {e}"))?;

        // Set file permissions (Unix only)
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(
                &self.state_path,
                std::fs::Permissions::from_mode(0o600),
            );
        }

        Ok(())
    }

    fn load_state(path: &Path) -> Result<EstopState, String> {
        if !path.exists() {
            return Ok(EstopState::default());
        }
        let data = std::fs::read_to_string(path)
            .map_err(|e| format!("Failed to read estop state: {e}"))?;
        serde_json::from_str(&data)
            .map_err(|e| format!("Failed to parse estop state: {e}"))
    }

    fn is_valid_tool_name(name: &str) -> bool {
        !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-')
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn test_manager() -> (EstopManager, TempDir) {
        let dir = TempDir::new().unwrap();
        let mgr = EstopManager::new(EstopConfig::default(), dir.path());
        (mgr, dir)
    }

    #[test]
    fn test_engage_kill_all() {
        let (mut mgr, _dir) = test_manager();
        assert!(!mgr.is_killed());

        mgr.engage(EstopLevel::KillAll).unwrap();
        assert!(mgr.is_killed());
        assert!(!mgr.is_tool_allowed("shell_exec"));
    }

    #[test]
    fn test_engage_tool_freeze() {
        let (mut mgr, _dir) = test_manager();

        mgr.engage(EstopLevel::ToolFreeze {
            tools: vec!["shell_exec".into(), "file_write".into()],
        }).unwrap();

        assert!(!mgr.is_tool_allowed("shell_exec"));
        assert!(!mgr.is_tool_allowed("file_write"));
        assert!(mgr.is_tool_allowed("file_read"));
    }

    #[test]
    fn test_engage_domain_block() {
        let (mut mgr, _dir) = test_manager();

        mgr.engage(EstopLevel::DomainBlock {
            domains: vec!["evil.com".into()],
        }).unwrap();

        assert!(!mgr.is_domain_allowed("evil.com"));
        assert!(!mgr.is_domain_allowed("sub.evil.com"));
        assert!(mgr.is_domain_allowed("good.com"));
    }

    #[test]
    fn test_resume() {
        let (mut mgr, _dir) = test_manager();

        mgr.engage(EstopLevel::KillAll).unwrap();
        assert!(mgr.is_killed());

        mgr.resume(ResumeSelector::KillAll).unwrap();
        assert!(!mgr.is_killed());
    }

    #[test]
    fn test_persistence() {
        let dir = TempDir::new().unwrap();
        let config = EstopConfig::default();

        {
            let mut mgr = EstopManager::new(config.clone(), dir.path());
            mgr.engage(EstopLevel::ToolFreeze {
                tools: vec!["shell_exec".into()],
            }).unwrap();
        }

        // Reload
        let mgr = EstopManager::new(config, dir.path());
        assert!(!mgr.is_tool_allowed("shell_exec"));
    }

    #[test]
    fn test_network_kill() {
        let (mut mgr, _dir) = test_manager();

        mgr.engage(EstopLevel::NetworkKill).unwrap();
        assert!(!mgr.is_domain_allowed("any.domain.com"));
        assert!(mgr.is_tool_allowed("file_read")); // Tools still work

        mgr.resume(ResumeSelector::Network).unwrap();
        assert!(mgr.is_domain_allowed("any.domain.com"));
    }
}
