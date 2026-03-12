//! Crew orchestration and shared scratchpad types.
//!
//! A **Crew** is a named group of agents with assigned roles (leader, worker,
//! reviewer, synthesizer). The leader auto-delegates subtasks, collects results,
//! and synthesizes a final output.
//!
//! A **Scratchpad** is a shared key-value workspace scoped to a crew. Members
//! can read/write concurrently, enabling collaborative problem-solving without
//! direct messaging. Each entry tracks authorship and a monotonic version for
//! optimistic concurrency control.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

use crate::agent::AgentId;

// ─── Identifiers ─────────────────────────────────────────────────────────────

/// Unique identifier for a crew definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CrewId(pub Uuid);

impl CrewId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for CrewId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for CrewId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for CrewId {
    type Err = uuid::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Uuid::parse_str(s)?))
    }
}

// ─── Roles & Access ──────────────────────────────────────────────────────────

/// Role assigned to a crew member.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CrewRole {
    /// Decomposes tasks, delegates to workers, synthesizes final output.
    Leader,
    /// Executes assigned subtasks.
    Worker,
    /// Reviews outputs for correctness/quality.
    Reviewer,
    /// Combines multiple outputs into a unified result.
    Synthesizer,
    /// User-defined role.
    Custom(String),
}

impl std::fmt::Display for CrewRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Leader => write!(f, "leader"),
            Self::Worker => write!(f, "worker"),
            Self::Reviewer => write!(f, "reviewer"),
            Self::Synthesizer => write!(f, "synthesizer"),
            Self::Custom(s) => write!(f, "{s}"),
        }
    }
}

/// Scratchpad access level for a crew member.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScratchpadAccess {
    #[default]
    ReadWrite,
    ReadOnly,
}

// ─── Crew Definition ─────────────────────────────────────────────────────────

/// A member of a crew with an assigned role.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrewMember {
    pub agent_id: AgentId,
    pub role: CrewRole,
    #[serde(default)]
    pub scratchpad_access: ScratchpadAccess,
    pub joined_at: DateTime<Utc>,
}

/// A crew definition — a named team of agents.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrewDefinition {
    pub id: CrewId,
    pub name: String,
    pub description: String,
    pub members: Vec<CrewMember>,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub metadata: HashMap<String, serde_json::Value>,
}

impl CrewDefinition {
    /// Find the leader agent (first member with Leader role).
    pub fn leader(&self) -> Option<&CrewMember> {
        self.members.iter().find(|m| m.role == CrewRole::Leader)
    }

    /// Get all workers (non-leader, non-reviewer members).
    pub fn workers(&self) -> Vec<&CrewMember> {
        self.members
            .iter()
            .filter(|m| m.role == CrewRole::Worker)
            .collect()
    }

    /// Check if an agent is a member of this crew.
    pub fn is_member(&self, agent_id: AgentId) -> bool {
        self.members.iter().any(|m| m.agent_id == agent_id)
    }

    /// Get member access level for scratchpad.
    pub fn member_access(&self, agent_id: AgentId) -> Option<ScratchpadAccess> {
        self.members
            .iter()
            .find(|m| m.agent_id == agent_id)
            .map(|m| m.scratchpad_access)
    }
}

// ─── Scratchpad ──────────────────────────────────────────────────────────────

/// A single entry in a crew's shared scratchpad.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScratchpadEntry {
    pub key: String,
    pub value: serde_json::Value,
    pub written_by: AgentId,
    pub written_at: DateTime<Utc>,
    /// Monotonically increasing version for optimistic concurrency.
    pub version: u64,
}

// ─── Crew Tasks ──────────────────────────────────────────────────────────────

/// Lifecycle state of a crew task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CrewTaskState {
    /// Task created, not yet started.
    Pending,
    /// Leader is decomposing the task.
    Delegating,
    /// Workers are executing subtasks.
    Running,
    /// Reviewer is checking outputs.
    Reviewing,
    /// Leader is synthesizing final output.
    Synthesizing,
    /// Task completed successfully.
    Completed,
    /// Task failed.
    Failed,
}

/// A subtask assigned to a specific crew member.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrewSubtask {
    pub id: Uuid,
    pub assigned_to: AgentId,
    pub role: CrewRole,
    pub prompt: String,
    pub output: Option<String>,
    pub status: CrewSubtaskStatus,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
}

/// Status of a crew subtask.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CrewSubtaskStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

/// A task executed by a crew — tracks delegation, subtasks, and final output.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrewTask {
    pub id: Uuid,
    pub crew_id: CrewId,
    pub input: String,
    pub state: CrewTaskState,
    pub subtasks: Vec<CrewSubtask>,
    pub final_output: Option<String>,
    pub error: Option<String>,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crew_id_uniqueness() {
        let a = CrewId::new();
        let b = CrewId::new();
        assert_ne!(a, b);
    }

    #[test]
    fn crew_id_display_roundtrip() {
        let id = CrewId::new();
        let s = id.to_string();
        let parsed: CrewId = s.parse().unwrap();
        assert_eq!(id, parsed);
    }

    #[test]
    fn crew_id_serde_roundtrip() {
        let id = CrewId::new();
        let json = serde_json::to_string(&id).unwrap();
        let parsed: CrewId = serde_json::from_str(&json).unwrap();
        assert_eq!(id, parsed);
    }

    #[test]
    fn crew_role_serde() {
        assert_eq!(
            serde_json::to_string(&CrewRole::Leader).unwrap(),
            "\"leader\""
        );
        assert_eq!(
            serde_json::to_string(&CrewRole::Worker).unwrap(),
            "\"worker\""
        );
        assert_eq!(
            serde_json::to_string(&CrewRole::Custom("analyst".into())).unwrap(),
            "{\"custom\":\"analyst\"}"
        );
        let parsed: CrewRole = serde_json::from_str("\"reviewer\"").unwrap();
        assert_eq!(parsed, CrewRole::Reviewer);
    }

    #[test]
    fn crew_task_state_serde() {
        let state = CrewTaskState::Delegating;
        let json = serde_json::to_string(&state).unwrap();
        assert_eq!(json, "\"delegating\"");
        let parsed: CrewTaskState = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, state);
    }

    #[test]
    fn scratchpad_entry_serde() {
        let entry = ScratchpadEntry {
            key: "findings".into(),
            value: serde_json::json!({"count": 42}),
            written_by: AgentId::new(),
            written_at: Utc::now(),
            version: 3,
        };
        let json = serde_json::to_string(&entry).unwrap();
        let parsed: ScratchpadEntry = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.key, "findings");
        assert_eq!(parsed.version, 3);
    }

    #[test]
    fn crew_definition_helpers() {
        let leader_id = AgentId::new();
        let worker_id = AgentId::new();
        let outsider_id = AgentId::new();

        let crew = CrewDefinition {
            id: CrewId::new(),
            name: "test-crew".into(),
            description: "test".into(),
            members: vec![
                CrewMember {
                    agent_id: leader_id,
                    role: CrewRole::Leader,
                    scratchpad_access: ScratchpadAccess::ReadWrite,
                    joined_at: Utc::now(),
                },
                CrewMember {
                    agent_id: worker_id,
                    role: CrewRole::Worker,
                    scratchpad_access: ScratchpadAccess::ReadOnly,
                    joined_at: Utc::now(),
                },
            ],
            created_at: Utc::now(),
            metadata: HashMap::new(),
        };

        assert!(crew.leader().is_some());
        assert_eq!(crew.leader().unwrap().agent_id, leader_id);
        assert_eq!(crew.workers().len(), 1);
        assert!(crew.is_member(leader_id));
        assert!(crew.is_member(worker_id));
        assert!(!crew.is_member(outsider_id));
        assert_eq!(
            crew.member_access(worker_id),
            Some(ScratchpadAccess::ReadOnly)
        );
        assert_eq!(crew.member_access(outsider_id), None);
    }

    #[test]
    fn crew_definition_serde_roundtrip() {
        let crew = CrewDefinition {
            id: CrewId::new(),
            name: "research-team".into(),
            description: "Researches topics".into(),
            members: vec![CrewMember {
                agent_id: AgentId::new(),
                role: CrewRole::Leader,
                scratchpad_access: ScratchpadAccess::ReadWrite,
                joined_at: Utc::now(),
            }],
            created_at: Utc::now(),
            metadata: HashMap::new(),
        };
        let json = serde_json::to_string(&crew).unwrap();
        let parsed: CrewDefinition = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.id, crew.id);
        assert_eq!(parsed.name, "research-team");
        assert_eq!(parsed.members.len(), 1);
    }
}
