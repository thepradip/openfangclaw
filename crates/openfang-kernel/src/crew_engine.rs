//! Crew engine — multi-agent team orchestration with shared scratchpad.
//!
//! A crew is a named group of agents with roles (leader, worker, reviewer).
//! The engine manages crew CRUD, task execution (leader decomposes → workers
//! execute → reviewer validates → leader synthesizes), and a shared
//! key-value scratchpad for collaborative context.

use chrono::Utc;
use openfang_types::agent::AgentId;
use openfang_types::crew::*;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, info, warn};
use uuid::Uuid;

/// Maximum retained completed/failed tasks before eviction.
const MAX_RETAINED_TASKS: usize = 200;

/// The crew engine — manages crew definitions, task execution, and scratchpads.
pub struct CrewEngine {
    /// Registered crew definitions.
    crews: Arc<RwLock<HashMap<CrewId, CrewDefinition>>>,
    /// Crew task runs (active + historical).
    tasks: Arc<RwLock<HashMap<Uuid, CrewTask>>>,
    /// Shared scratchpads keyed by crew ID → (key → entry).
    scratchpads: Arc<RwLock<HashMap<CrewId, HashMap<String, ScratchpadEntry>>>>,
}

impl Default for CrewEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl CrewEngine {
    /// Create a new crew engine.
    pub fn new() -> Self {
        Self {
            crews: Arc::new(RwLock::new(HashMap::new())),
            tasks: Arc::new(RwLock::new(HashMap::new())),
            scratchpads: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    // ─── Crew CRUD ───────────────────────────────────────────────────────────

    /// Create a new crew from a list of (agent_id, role) pairs.
    pub async fn create_crew(
        &self,
        name: String,
        description: String,
        members: Vec<(AgentId, CrewRole)>,
    ) -> CrewId {
        let id = CrewId::new();
        let now = Utc::now();

        let crew_members: Vec<CrewMember> = members
            .into_iter()
            .map(|(agent_id, role)| {
                let access = match &role {
                    CrewRole::Reviewer => ScratchpadAccess::ReadOnly,
                    _ => ScratchpadAccess::ReadWrite,
                };
                CrewMember {
                    agent_id,
                    role,
                    scratchpad_access: access,
                    joined_at: now,
                }
            })
            .collect();

        let crew = CrewDefinition {
            id,
            name: name.clone(),
            description,
            members: crew_members,
            created_at: now,
            metadata: HashMap::new(),
        };

        self.crews.write().await.insert(id, crew);
        // Initialize empty scratchpad for this crew
        self.scratchpads
            .write()
            .await
            .insert(id, HashMap::new());
        info!(crew_id = %id, name = %name, "Crew created");
        id
    }

    /// Get a crew by ID.
    pub async fn get_crew(&self, id: CrewId) -> Option<CrewDefinition> {
        self.crews.read().await.get(&id).cloned()
    }

    /// List all crews.
    pub async fn list_crews(&self) -> Vec<CrewDefinition> {
        self.crews.read().await.values().cloned().collect()
    }

    /// Delete a crew and its scratchpad.
    pub async fn delete_crew(&self, id: CrewId) -> bool {
        self.scratchpads.write().await.remove(&id);
        let removed = self.crews.write().await.remove(&id).is_some();
        if removed {
            info!(crew_id = %id, "Crew deleted");
        }
        removed
    }

    /// Add a member to an existing crew.
    pub async fn add_member(
        &self,
        crew_id: CrewId,
        agent_id: AgentId,
        role: CrewRole,
    ) -> Result<(), String> {
        let mut crews = self.crews.write().await;
        let crew = crews
            .get_mut(&crew_id)
            .ok_or_else(|| "Crew not found".to_string())?;

        if crew.is_member(agent_id) {
            return Err("Agent is already a member".to_string());
        }

        let access = match &role {
            CrewRole::Reviewer => ScratchpadAccess::ReadOnly,
            _ => ScratchpadAccess::ReadWrite,
        };

        crew.members.push(CrewMember {
            agent_id,
            role,
            scratchpad_access: access,
            joined_at: Utc::now(),
        });

        debug!(crew_id = %crew_id, agent_id = %agent_id, "Member added to crew");
        Ok(())
    }

    /// Remove a member from a crew.
    pub async fn remove_member(
        &self,
        crew_id: CrewId,
        agent_id: AgentId,
    ) -> Result<(), String> {
        let mut crews = self.crews.write().await;
        let crew = crews
            .get_mut(&crew_id)
            .ok_or_else(|| "Crew not found".to_string())?;

        let before = crew.members.len();
        crew.members.retain(|m| m.agent_id != agent_id);
        if crew.members.len() == before {
            return Err("Agent not a member of this crew".to_string());
        }

        debug!(crew_id = %crew_id, agent_id = %agent_id, "Member removed from crew");
        Ok(())
    }

    // ─── Task Execution ──────────────────────────────────────────────────────

    /// Create a task record for a crew. Returns None if crew doesn't exist.
    pub async fn create_task(&self, crew_id: CrewId, input: String) -> Option<Uuid> {
        let crews = self.crews.read().await;
        if !crews.contains_key(&crew_id) {
            return None;
        }
        drop(crews);

        let task_id = Uuid::new_v4();
        let task = CrewTask {
            id: task_id,
            crew_id,
            input,
            state: CrewTaskState::Pending,
            subtasks: Vec::new(),
            final_output: None,
            error: None,
            started_at: Utc::now(),
            completed_at: None,
        };

        let mut tasks = self.tasks.write().await;
        tasks.insert(task_id, task);

        // Evict old completed tasks
        if tasks.len() > MAX_RETAINED_TASKS {
            let mut evictable: Vec<(Uuid, chrono::DateTime<Utc>)> = tasks
                .iter()
                .filter(|(_, t)| {
                    matches!(
                        t.state,
                        CrewTaskState::Completed | CrewTaskState::Failed
                    )
                })
                .map(|(id, t)| (*id, t.started_at))
                .collect();
            evictable.sort_by_key(|(_, t)| *t);
            let to_remove = tasks.len() - MAX_RETAINED_TASKS;
            for (id, _) in evictable.into_iter().take(to_remove) {
                tasks.remove(&id);
                debug!(task_id = %id, "Evicted old crew task");
            }
        }

        Some(task_id)
    }

    /// Execute a crew task end-to-end.
    ///
    /// The `send_message` closure sends a message to an agent and returns
    /// (response_text, input_tokens, output_tokens) or an error string.
    pub async fn execute_task<F, Fut>(
        &self,
        task_id: Uuid,
        send_message: F,
    ) -> Result<String, String>
    where
        F: Fn(AgentId, String) -> Fut + Send + Sync,
        Fut: std::future::Future<Output = Result<(String, u64, u64), String>> + Send,
    {
        // Load crew + task
        let (crew, input) = {
            let tasks = self.tasks.read().await;
            let task = tasks.get(&task_id).ok_or("Task not found")?;
            let crews = self.crews.read().await;
            let crew = crews
                .get(&task.crew_id)
                .ok_or("Crew not found")?
                .clone();
            (crew, task.input.clone())
        };

        let leader = crew
            .leader()
            .ok_or("Crew has no leader — assign a leader role first")?
            .clone();

        // Mark task as Delegating
        self.update_task_state(task_id, CrewTaskState::Delegating)
            .await;

        info!(task_id = %task_id, crew = %crew.name, "Crew task started — leader decomposing");

        // Step 1: Leader decomposes the task
        let worker_names: Vec<String> = crew
            .members
            .iter()
            .filter(|m| m.role == CrewRole::Worker)
            .enumerate()
            .map(|(i, _)| format!("worker_{}", i + 1))
            .collect();

        let decompose_prompt = format!(
            "You are the LEADER of a crew. Your job is to decompose this task into subtasks.\n\n\
             TASK: {input}\n\n\
             AVAILABLE WORKERS: {workers}\n\n\
             Respond with a JSON array of subtasks. Each subtask should have:\n\
             - \"worker\": the worker name (e.g. \"worker_1\")\n\
             - \"prompt\": the specific instruction for that worker\n\n\
             Example: [{{\"worker\": \"worker_1\", \"prompt\": \"Research X\"}}, {{\"worker\": \"worker_2\", \"prompt\": \"Analyze Y\"}}]\n\n\
             If the task is simple enough for one worker, assign it to worker_1.\n\
             Respond ONLY with the JSON array, no other text.",
            workers = worker_names.join(", ")
        );

        let (decomposition, _, _) = send_message(leader.agent_id, decompose_prompt)
            .await
            .map_err(|e| format!("Leader decomposition failed: {e}"))?;

        // Parse subtask assignments from leader response
        let subtask_assignments = parse_subtask_assignments(&decomposition, &crew);

        if subtask_assignments.is_empty() {
            // Fallback: if parsing fails, give the whole task to worker_1
            warn!(task_id = %task_id, "Could not parse leader decomposition — falling back to single worker");
            let workers = crew.workers();
            if workers.is_empty() {
                self.fail_task(task_id, "No workers in crew").await;
                return Err("No workers in crew".to_string());
            }

            let worker = workers[0];
            let subtask = CrewSubtask {
                id: Uuid::new_v4(),
                assigned_to: worker.agent_id,
                role: CrewRole::Worker,
                prompt: input.clone(),
                output: None,
                status: CrewSubtaskStatus::Pending,
                started_at: None,
                completed_at: None,
            };
            self.add_subtask(task_id, subtask).await;
        } else {
            for (agent_id, prompt) in &subtask_assignments {
                let subtask = CrewSubtask {
                    id: Uuid::new_v4(),
                    assigned_to: *agent_id,
                    role: CrewRole::Worker,
                    prompt: prompt.clone(),
                    output: None,
                    status: CrewSubtaskStatus::Pending,
                    started_at: None,
                    completed_at: None,
                };
                self.add_subtask(task_id, subtask).await;
            }
        }

        // Step 2: Execute all subtasks (sequentially to avoid overwhelming the system)
        self.update_task_state(task_id, CrewTaskState::Running).await;

        let subtask_ids: Vec<(Uuid, AgentId, String)> = {
            let tasks = self.tasks.read().await;
            let task = tasks.get(&task_id).ok_or("Task not found")?;
            task.subtasks
                .iter()
                .map(|s| (s.id, s.assigned_to, s.prompt.clone()))
                .collect()
        };

        let mut worker_outputs: Vec<(String, String)> = Vec::new(); // (worker_role, output)

        for (subtask_id, agent_id, prompt) in subtask_ids {
            self.update_subtask_status(task_id, subtask_id, CrewSubtaskStatus::Running)
                .await;

            match send_message(agent_id, prompt).await {
                Ok((output, _in_tok, _out_tok)) => {
                    worker_outputs.push((format!("agent_{agent_id}"), output.clone()));
                    self.complete_subtask(task_id, subtask_id, output).await;
                }
                Err(e) => {
                    warn!(subtask_id = %subtask_id, error = %e, "Subtask failed");
                    self.fail_subtask(task_id, subtask_id).await;
                    worker_outputs.push((format!("agent_{agent_id}"), format!("[FAILED: {e}]")));
                }
            }
        }

        // Step 3: Optional review step
        let reviewer = crew
            .members
            .iter()
            .find(|m| m.role == CrewRole::Reviewer);

        let reviewed_outputs = if let Some(rev) = reviewer {
            self.update_task_state(task_id, CrewTaskState::Reviewing)
                .await;

            let review_prompt = format!(
                "You are a REVIEWER. Check the following worker outputs for correctness and quality.\n\n\
                 ORIGINAL TASK: {input}\n\n\
                 WORKER OUTPUTS:\n{outputs}\n\n\
                 Provide a brief review for each output, noting any issues. \
                 Then provide the corrected/approved outputs.",
                outputs = worker_outputs
                    .iter()
                    .enumerate()
                    .map(|(i, (role, out))| format!("--- {role} (subtask {}) ---\n{out}", i + 1))
                    .collect::<Vec<_>>()
                    .join("\n\n")
            );

            match send_message(rev.agent_id, review_prompt).await {
                Ok((review, _, _)) => review,
                Err(e) => {
                    warn!("Reviewer failed, using raw outputs: {e}");
                    worker_outputs
                        .iter()
                        .map(|(_, out)| out.as_str())
                        .collect::<Vec<_>>()
                        .join("\n\n")
                }
            }
        } else {
            worker_outputs
                .iter()
                .map(|(_, out)| out.as_str())
                .collect::<Vec<_>>()
                .join("\n\n")
        };

        // Step 4: Leader synthesizes final output
        self.update_task_state(task_id, CrewTaskState::Synthesizing)
            .await;

        let synthesis_prompt = format!(
            "You are the LEADER. Synthesize these results into a final, cohesive response.\n\n\
             ORIGINAL TASK: {input}\n\n\
             COLLECTED RESULTS:\n{reviewed_outputs}\n\n\
             Provide a clear, unified final answer."
        );

        let final_output = match send_message(leader.agent_id, synthesis_prompt).await {
            Ok((output, _, _)) => output,
            Err(e) => {
                self.fail_task(task_id, &format!("Leader synthesis failed: {e}"))
                    .await;
                return Err(format!("Leader synthesis failed: {e}"));
            }
        };

        // Mark task complete
        {
            let mut tasks = self.tasks.write().await;
            if let Some(task) = tasks.get_mut(&task_id) {
                task.state = CrewTaskState::Completed;
                task.final_output = Some(final_output.clone());
                task.completed_at = Some(Utc::now());
            }
        }

        info!(task_id = %task_id, "Crew task completed");
        Ok(final_output)
    }

    /// Get a task by ID.
    pub async fn get_task(&self, task_id: Uuid) -> Option<CrewTask> {
        self.tasks.read().await.get(&task_id).cloned()
    }

    /// List all tasks for a crew.
    pub async fn list_tasks(&self, crew_id: CrewId) -> Vec<CrewTask> {
        self.tasks
            .read()
            .await
            .values()
            .filter(|t| t.crew_id == crew_id)
            .cloned()
            .collect()
    }

    // ─── Scratchpad Operations ───────────────────────────────────────────────

    /// Read a scratchpad entry.
    pub async fn scratchpad_get(
        &self,
        crew_id: CrewId,
        key: &str,
    ) -> Option<ScratchpadEntry> {
        self.scratchpads
            .read()
            .await
            .get(&crew_id)?
            .get(key)
            .cloned()
    }

    /// Write a scratchpad entry. Returns the new version number.
    /// Fails if the agent is not a member or has ReadOnly access.
    pub async fn scratchpad_set(
        &self,
        crew_id: CrewId,
        key: &str,
        value: serde_json::Value,
        agent_id: AgentId,
    ) -> Result<u64, String> {
        // Check membership and access
        let crews = self.crews.read().await;
        let crew = crews
            .get(&crew_id)
            .ok_or_else(|| "Crew not found".to_string())?;

        match crew.member_access(agent_id) {
            None => return Err("Agent is not a member of this crew".to_string()),
            Some(ScratchpadAccess::ReadOnly) => {
                return Err("Agent has read-only scratchpad access".to_string())
            }
            Some(ScratchpadAccess::ReadWrite) => {}
        }
        drop(crews);

        let mut pads = self.scratchpads.write().await;
        let pad = pads.entry(crew_id).or_default();

        let version = pad
            .get(key)
            .map(|e| e.version + 1)
            .unwrap_or(1);

        pad.insert(
            key.to_string(),
            ScratchpadEntry {
                key: key.to_string(),
                value,
                written_by: agent_id,
                written_at: Utc::now(),
                version,
            },
        );

        debug!(crew_id = %crew_id, key = %key, version = version, "Scratchpad entry written");
        Ok(version)
    }

    /// Delete a scratchpad entry.
    pub async fn scratchpad_delete(&self, crew_id: CrewId, key: &str) -> bool {
        let mut pads = self.scratchpads.write().await;
        pads.get_mut(&crew_id)
            .map(|pad| pad.remove(key).is_some())
            .unwrap_or(false)
    }

    /// List all scratchpad entries for a crew.
    pub async fn scratchpad_list(&self, crew_id: CrewId) -> Vec<ScratchpadEntry> {
        self.scratchpads
            .read()
            .await
            .get(&crew_id)
            .map(|pad| pad.values().cloned().collect())
            .unwrap_or_default()
    }

    /// Clear all scratchpad entries for a crew.
    pub async fn scratchpad_clear(&self, crew_id: CrewId) -> usize {
        let mut pads = self.scratchpads.write().await;
        pads.get_mut(&crew_id)
            .map(|pad| {
                let count = pad.len();
                pad.clear();
                count
            })
            .unwrap_or(0)
    }

    // ─── Internal Helpers ────────────────────────────────────────────────────

    async fn update_task_state(&self, task_id: Uuid, state: CrewTaskState) {
        let mut tasks = self.tasks.write().await;
        if let Some(task) = tasks.get_mut(&task_id) {
            task.state = state;
        }
    }

    async fn fail_task(&self, task_id: Uuid, error: &str) {
        let mut tasks = self.tasks.write().await;
        if let Some(task) = tasks.get_mut(&task_id) {
            task.state = CrewTaskState::Failed;
            task.error = Some(error.to_string());
            task.completed_at = Some(Utc::now());
        }
    }

    async fn add_subtask(&self, task_id: Uuid, subtask: CrewSubtask) {
        let mut tasks = self.tasks.write().await;
        if let Some(task) = tasks.get_mut(&task_id) {
            task.subtasks.push(subtask);
        }
    }

    async fn update_subtask_status(
        &self,
        task_id: Uuid,
        subtask_id: Uuid,
        status: CrewSubtaskStatus,
    ) {
        let mut tasks = self.tasks.write().await;
        if let Some(task) = tasks.get_mut(&task_id) {
            if let Some(sub) = task.subtasks.iter_mut().find(|s| s.id == subtask_id) {
                sub.status = status;
                if sub.started_at.is_none() {
                    sub.started_at = Some(Utc::now());
                }
            }
        }
    }

    async fn complete_subtask(&self, task_id: Uuid, subtask_id: Uuid, output: String) {
        let mut tasks = self.tasks.write().await;
        if let Some(task) = tasks.get_mut(&task_id) {
            if let Some(sub) = task.subtasks.iter_mut().find(|s| s.id == subtask_id) {
                sub.status = CrewSubtaskStatus::Completed;
                sub.output = Some(output);
                sub.completed_at = Some(Utc::now());
            }
        }
    }

    async fn fail_subtask(&self, task_id: Uuid, subtask_id: Uuid) {
        let mut tasks = self.tasks.write().await;
        if let Some(task) = tasks.get_mut(&task_id) {
            if let Some(sub) = task.subtasks.iter_mut().find(|s| s.id == subtask_id) {
                sub.status = CrewSubtaskStatus::Failed;
                sub.completed_at = Some(Utc::now());
            }
        }
    }
}

/// Parse the leader's decomposition JSON into (agent_id, prompt) pairs.
fn parse_subtask_assignments(
    response: &str,
    crew: &CrewDefinition,
) -> Vec<(AgentId, String)> {
    let workers: Vec<&CrewMember> = crew.workers();
    if workers.is_empty() {
        return Vec::new();
    }

    // Try to extract JSON array from the response
    let json_str = extract_json_array(response);
    let arr: Vec<serde_json::Value> = match serde_json::from_str(&json_str) {
        Ok(a) => a,
        Err(_) => return Vec::new(),
    };

    let mut assignments = Vec::new();
    for item in &arr {
        let prompt = item["prompt"]
            .as_str()
            .unwrap_or("")
            .to_string();
        if prompt.is_empty() {
            continue;
        }

        // Match worker name to actual worker index
        let worker_name = item["worker"].as_str().unwrap_or("worker_1");
        let idx = worker_name
            .strip_prefix("worker_")
            .and_then(|n| n.parse::<usize>().ok())
            .unwrap_or(1)
            .saturating_sub(1);

        let worker = workers.get(idx).unwrap_or(&workers[0]);
        assignments.push((worker.agent_id, prompt));
    }

    assignments
}

/// Extract the first JSON array from a text response (handles markdown fences).
fn extract_json_array(text: &str) -> String {
    // Try to find JSON between ```json ... ``` or ``` ... ```
    if let Some(start) = text.find('[') {
        if let Some(end) = text.rfind(']') {
            if end > start {
                return text[start..=end].to_string();
            }
        }
    }
    text.to_string()
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn make_crew_engine() -> CrewEngine {
        CrewEngine::new()
    }

    #[tokio::test]
    async fn create_and_get_crew() {
        let engine = make_crew_engine();
        let a1 = AgentId::new();
        let a2 = AgentId::new();

        let id = engine
            .create_crew(
                "research-team".into(),
                "Does research".into(),
                vec![
                    (a1, CrewRole::Leader),
                    (a2, CrewRole::Worker),
                ],
            )
            .await;

        let crew = engine.get_crew(id).await.unwrap();
        assert_eq!(crew.name, "research-team");
        assert_eq!(crew.members.len(), 2);
        assert!(crew.leader().is_some());
        assert_eq!(crew.workers().len(), 1);
    }

    #[tokio::test]
    async fn list_and_delete_crew() {
        let engine = make_crew_engine();
        let id = engine
            .create_crew("c1".into(), "".into(), vec![(AgentId::new(), CrewRole::Leader)])
            .await;

        assert_eq!(engine.list_crews().await.len(), 1);
        assert!(engine.delete_crew(id).await);
        assert_eq!(engine.list_crews().await.len(), 0);
        assert!(!engine.delete_crew(id).await); // idempotent
    }

    #[tokio::test]
    async fn add_and_remove_member() {
        let engine = make_crew_engine();
        let a1 = AgentId::new();
        let a2 = AgentId::new();

        let id = engine
            .create_crew("team".into(), "".into(), vec![(a1, CrewRole::Leader)])
            .await;

        engine.add_member(id, a2, CrewRole::Worker).await.unwrap();
        let crew = engine.get_crew(id).await.unwrap();
        assert_eq!(crew.members.len(), 2);

        // Can't add duplicate
        assert!(engine.add_member(id, a2, CrewRole::Worker).await.is_err());

        engine.remove_member(id, a2).await.unwrap();
        let crew = engine.get_crew(id).await.unwrap();
        assert_eq!(crew.members.len(), 1);
    }

    #[tokio::test]
    async fn scratchpad_read_write() {
        let engine = make_crew_engine();
        let a1 = AgentId::new();
        let id = engine
            .create_crew("team".into(), "".into(), vec![(a1, CrewRole::Leader)])
            .await;

        let v = engine
            .scratchpad_set(id, "key1", serde_json::json!("hello"), a1)
            .await
            .unwrap();
        assert_eq!(v, 1);

        let entry = engine.scratchpad_get(id, "key1").await.unwrap();
        assert_eq!(entry.value, serde_json::json!("hello"));
        assert_eq!(entry.version, 1);

        // Update increments version
        let v2 = engine
            .scratchpad_set(id, "key1", serde_json::json!("world"), a1)
            .await
            .unwrap();
        assert_eq!(v2, 2);
    }

    #[tokio::test]
    async fn scratchpad_version_increments() {
        let engine = make_crew_engine();
        let a1 = AgentId::new();
        let id = engine
            .create_crew("t".into(), "".into(), vec![(a1, CrewRole::Worker)])
            .await;

        for i in 1..=5 {
            let v = engine
                .scratchpad_set(id, "counter", serde_json::json!(i), a1)
                .await
                .unwrap();
            assert_eq!(v, i as u64);
        }
    }

    #[tokio::test]
    async fn scratchpad_access_denied_for_non_member() {
        let engine = make_crew_engine();
        let a1 = AgentId::new();
        let outsider = AgentId::new();
        let id = engine
            .create_crew("t".into(), "".into(), vec![(a1, CrewRole::Leader)])
            .await;

        let result = engine
            .scratchpad_set(id, "key", serde_json::json!(1), outsider)
            .await;
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("not a member"));
    }

    #[tokio::test]
    async fn scratchpad_readonly_denied() {
        let engine = make_crew_engine();
        let a1 = AgentId::new();
        let reviewer = AgentId::new();
        let id = engine
            .create_crew(
                "t".into(),
                "".into(),
                vec![
                    (a1, CrewRole::Leader),
                    (reviewer, CrewRole::Reviewer), // ReadOnly by default
                ],
            )
            .await;

        let result = engine
            .scratchpad_set(id, "key", serde_json::json!(1), reviewer)
            .await;
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("read-only"));
    }

    #[tokio::test]
    async fn scratchpad_list_and_clear() {
        let engine = make_crew_engine();
        let a1 = AgentId::new();
        let id = engine
            .create_crew("t".into(), "".into(), vec![(a1, CrewRole::Leader)])
            .await;

        engine.scratchpad_set(id, "a", serde_json::json!(1), a1).await.unwrap();
        engine.scratchpad_set(id, "b", serde_json::json!(2), a1).await.unwrap();

        assert_eq!(engine.scratchpad_list(id).await.len(), 2);

        let cleared = engine.scratchpad_clear(id).await;
        assert_eq!(cleared, 2);
        assert_eq!(engine.scratchpad_list(id).await.len(), 0);
    }

    #[tokio::test]
    async fn scratchpad_delete_key() {
        let engine = make_crew_engine();
        let a1 = AgentId::new();
        let id = engine
            .create_crew("t".into(), "".into(), vec![(a1, CrewRole::Leader)])
            .await;

        engine.scratchpad_set(id, "x", serde_json::json!(42), a1).await.unwrap();
        assert!(engine.scratchpad_delete(id, "x").await);
        assert!(!engine.scratchpad_delete(id, "x").await); // already gone
        assert!(engine.scratchpad_get(id, "x").await.is_none());
    }

    #[tokio::test]
    async fn delete_crew_cleans_scratchpad() {
        let engine = make_crew_engine();
        let a1 = AgentId::new();
        let id = engine
            .create_crew("t".into(), "".into(), vec![(a1, CrewRole::Leader)])
            .await;

        engine.scratchpad_set(id, "data", serde_json::json!("x"), a1).await.unwrap();
        engine.delete_crew(id).await;
        assert!(engine.scratchpad_list(id).await.is_empty());
    }

    #[tokio::test]
    async fn create_task_for_nonexistent_crew() {
        let engine = make_crew_engine();
        let fake_id = CrewId::new();
        assert!(engine.create_task(fake_id, "test".into()).await.is_none());
    }

    #[tokio::test]
    async fn task_lifecycle() {
        let engine = make_crew_engine();
        let a1 = AgentId::new();
        let id = engine
            .create_crew("t".into(), "".into(), vec![(a1, CrewRole::Leader)])
            .await;

        let task_id = engine.create_task(id, "do something".into()).await.unwrap();
        let task = engine.get_task(task_id).await.unwrap();
        assert_eq!(task.state, CrewTaskState::Pending);
        assert_eq!(task.input, "do something");

        let tasks = engine.list_tasks(id).await;
        assert_eq!(tasks.len(), 1);
    }

    #[test]
    fn parse_subtask_assignments_valid() {
        let a1 = AgentId::new();
        let a2 = AgentId::new();
        let crew = CrewDefinition {
            id: CrewId::new(),
            name: "test".into(),
            description: "".into(),
            members: vec![
                CrewMember {
                    agent_id: AgentId::new(),
                    role: CrewRole::Leader,
                    scratchpad_access: ScratchpadAccess::ReadWrite,
                    joined_at: Utc::now(),
                },
                CrewMember {
                    agent_id: a1,
                    role: CrewRole::Worker,
                    scratchpad_access: ScratchpadAccess::ReadWrite,
                    joined_at: Utc::now(),
                },
                CrewMember {
                    agent_id: a2,
                    role: CrewRole::Worker,
                    scratchpad_access: ScratchpadAccess::ReadWrite,
                    joined_at: Utc::now(),
                },
            ],
            created_at: Utc::now(),
            metadata: HashMap::new(),
        };

        let response = r#"[{"worker": "worker_1", "prompt": "Do A"}, {"worker": "worker_2", "prompt": "Do B"}]"#;
        let result = parse_subtask_assignments(response, &crew);
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].0, a1);
        assert_eq!(result[0].1, "Do A");
        assert_eq!(result[1].0, a2);
        assert_eq!(result[1].1, "Do B");
    }

    #[test]
    fn parse_subtask_assignments_with_markdown() {
        let a1 = AgentId::new();
        let crew = CrewDefinition {
            id: CrewId::new(),
            name: "test".into(),
            description: "".into(),
            members: vec![
                CrewMember {
                    agent_id: AgentId::new(),
                    role: CrewRole::Leader,
                    scratchpad_access: ScratchpadAccess::ReadWrite,
                    joined_at: Utc::now(),
                },
                CrewMember {
                    agent_id: a1,
                    role: CrewRole::Worker,
                    scratchpad_access: ScratchpadAccess::ReadWrite,
                    joined_at: Utc::now(),
                },
            ],
            created_at: Utc::now(),
            metadata: HashMap::new(),
        };

        let response = "```json\n[{\"worker\": \"worker_1\", \"prompt\": \"Research topic\"}]\n```";
        let result = parse_subtask_assignments(response, &crew);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].1, "Research topic");
    }

    #[test]
    fn parse_subtask_invalid_json() {
        let crew = CrewDefinition {
            id: CrewId::new(),
            name: "test".into(),
            description: "".into(),
            members: vec![],
            created_at: Utc::now(),
            metadata: HashMap::new(),
        };

        let result = parse_subtask_assignments("not json at all", &crew);
        assert!(result.is_empty());
    }

    #[test]
    fn extract_json_array_basic() {
        assert_eq!(extract_json_array("[1,2,3]"), "[1,2,3]");
        assert_eq!(
            extract_json_array("Here is the result: [1,2] and more"),
            "[1,2]"
        );
    }
}
