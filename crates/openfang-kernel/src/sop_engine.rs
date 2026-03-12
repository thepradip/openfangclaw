//! SOP (Standard Operating Procedure) execution engine (adapted from ZeroClaw).
//!
//! Manages the lifecycle of multi-step procedures: trigger matching, step execution,
//! approval gates, cooldown enforcement, and concurrency limits.

use std::collections::HashMap;
use openfang_types::sop::*;

/// The SOP execution engine.
pub struct SopEngine {
    definitions: Vec<SopDefinition>,
    active_runs: HashMap<String, SopRun>,
    finished_runs: Vec<SopRun>,
    config: SopConfig,
    run_counter: u64,
}

impl SopEngine {
    /// Create a new SOP engine with the given configuration.
    pub fn new(config: SopConfig) -> Self {
        Self {
            definitions: Vec::new(),
            active_runs: HashMap::new(),
            finished_runs: Vec::new(),
            config,
            run_counter: 0,
        }
    }

    /// Load SOP definitions (typically from TOML files in sops_dir).
    pub fn load_definitions(&mut self, defs: Vec<SopDefinition>) {
        self.definitions = defs;
    }

    /// Add a single SOP definition.
    pub fn add_definition(&mut self, def: SopDefinition) {
        // Replace if same name exists
        self.definitions.retain(|d| d.name != def.name);
        self.definitions.push(def);
    }

    /// Find SOPs that match a given event.
    pub fn match_trigger(&self, event: &SopEvent) -> Vec<&SopDefinition> {
        self.definitions.iter().filter(|sop| {
            if !sop.enabled {
                return false;
            }
            match &sop.trigger {
                SopTrigger::Event { pattern, filter } => {
                    let matches_pattern = event.source.contains(pattern.as_str());
                    if let Some(f) = filter {
                        matches_pattern && event.source.contains(f.as_str())
                    } else {
                        matches_pattern
                    }
                }
                SopTrigger::Manual => event.source == "manual",
                SopTrigger::Webhook { path } => event.source == format!("webhook:{path}"),
                SopTrigger::Cron { expression: _ } => event.source == format!("cron:{}", sop.name),
            }
        }).collect()
    }

    /// Start a new SOP run. Returns the action to take, or None if blocked by limits.
    pub fn start_run(&mut self, sop_name: &str, event: SopEvent) -> Option<SopRunAction> {
        let sop = self.definitions.iter().find(|s| s.name == sop_name)?.clone();

        // Check concurrency limits
        let active_for_sop = self.active_runs.values()
            .filter(|r| r.sop_name == sop_name && r.status == SopRunStatus::Running)
            .count() as u32;
        if active_for_sop >= sop.max_concurrent {
            return None;
        }

        let total_active = self.active_runs.values()
            .filter(|r| r.status == SopRunStatus::Running)
            .count() as u32;
        if total_active >= self.config.max_concurrent_total {
            return None;
        }

        // Check cooldown
        if let Some(cooldown) = sop.cooldown_secs {
            if let Some(last) = self.finished_runs.iter().rev()
                .find(|r| r.sop_name == sop_name)
            {
                if let Some(ref finished) = last.finished_at {
                    if let Ok(finished_time) = chrono::DateTime::parse_from_rfc3339(finished) {
                        let elapsed = chrono::Utc::now().signed_duration_since(finished_time);
                        if elapsed.num_seconds() < cooldown as i64 {
                            return None; // Still in cooldown
                        }
                    }
                }
            }
        }

        self.run_counter += 1;
        let run_id = format!("sop-run-{}", self.run_counter);
        let now = chrono::Utc::now().to_rfc3339();

        let run = SopRun {
            run_id: run_id.clone(),
            sop_name: sop_name.to_string(),
            status: SopRunStatus::Running,
            current_step: 0,
            step_results: Vec::new(),
            started_at: now,
            finished_at: None,
            trigger_event: Some(event),
        };

        self.active_runs.insert(run_id.clone(), run);

        // Return the first step to execute
        if let Some(step) = sop.steps.first() {
            if step.require_approval {
                if let Some(run) = self.active_runs.get_mut(&run_id) {
                    run.status = SopRunStatus::WaitingApproval;
                }
                Some(SopRunAction::WaitApproval {
                    run_id,
                    step_name: step.name.clone(),
                })
            } else {
                Some(SopRunAction::Execute {
                    run_id,
                    step: step.clone(),
                })
            }
        } else {
            self.complete_run(&run_id);
            Some(SopRunAction::Complete { run_id })
        }
    }

    /// Record a step result and advance to the next step.
    pub fn advance_step(&mut self, run_id: &str, result: SopStepResult) -> Option<SopRunAction> {
        let sop_name = self.active_runs.get(run_id)?.sop_name.clone();
        let sop = self.definitions.iter().find(|s| s.name == sop_name)?.clone();

        let run = self.active_runs.get_mut(run_id)?;
        run.step_results.push(result.clone());

        if !result.success {
            let step = sop.steps.get(run.current_step)?;
            match &step.on_failure {
                StepFailureAction::Abort => {
                    run.status = SopRunStatus::Failed;
                    run.finished_at = Some(chrono::Utc::now().to_rfc3339());
                    let run_id = run_id.to_string();
                    let reason = result.error.unwrap_or_else(|| "Step failed".into());
                    self.archive_run(&run_id);
                    return Some(SopRunAction::Abort { run_id, reason });
                }
                StepFailureAction::Skip => {
                    // Fall through to advance
                }
                StepFailureAction::Retry { max_retries } => {
                    let retry_count = run.step_results.iter()
                        .filter(|r| r.step_name == result.step_name && !r.success)
                        .count() as u32;
                    if retry_count <= *max_retries {
                        let step = sop.steps.get(run.current_step)?.clone();
                        return Some(SopRunAction::Execute {
                            run_id: run_id.to_string(),
                            step,
                        });
                    }
                    // Max retries exceeded — abort
                    run.status = SopRunStatus::Failed;
                    run.finished_at = Some(chrono::Utc::now().to_rfc3339());
                    let run_id = run_id.to_string();
                    self.archive_run(&run_id);
                    return Some(SopRunAction::Abort {
                        run_id,
                        reason: format!("Step '{}' failed after {} retries", result.step_name, max_retries),
                    });
                }
            }
        }

        run.current_step += 1;

        if run.current_step >= sop.steps.len() {
            let run_id_str = run_id.to_string();
            self.complete_run(&run_id_str);
            return Some(SopRunAction::Complete { run_id: run_id_str });
        }

        let next_step = sop.steps.get(run.current_step)?.clone();
        if next_step.require_approval {
            run.status = SopRunStatus::WaitingApproval;
            Some(SopRunAction::WaitApproval {
                run_id: run_id.to_string(),
                step_name: next_step.name.clone(),
            })
        } else {
            Some(SopRunAction::Execute {
                run_id: run_id.to_string(),
                step: next_step,
            })
        }
    }

    /// Approve a step that's waiting for approval.
    pub fn approve_step(&mut self, run_id: &str, _approved_by: &str) -> Option<SopRunAction> {
        let sop_name = self.active_runs.get(run_id)?.sop_name.clone();
        let sop = self.definitions.iter().find(|s| s.name == sop_name)?.clone();

        let run = self.active_runs.get_mut(run_id)?;
        if run.status != SopRunStatus::WaitingApproval {
            return None;
        }

        run.status = SopRunStatus::Running;
        let step = sop.steps.get(run.current_step)?.clone();

        Some(SopRunAction::Execute {
            run_id: run_id.to_string(),
            step,
        })
    }

    /// Cancel an active run.
    pub fn cancel_run(&mut self, run_id: &str) -> bool {
        if let Some(run) = self.active_runs.get_mut(run_id) {
            run.status = SopRunStatus::Cancelled;
            run.finished_at = Some(chrono::Utc::now().to_rfc3339());
            self.archive_run(run_id);
            true
        } else {
            false
        }
    }

    /// Get all active runs.
    pub fn active_runs(&self) -> Vec<&SopRun> {
        self.active_runs.values().collect()
    }

    /// Get run history (finished runs).
    pub fn run_history(&self) -> &[SopRun] {
        &self.finished_runs
    }

    /// Get a specific run by ID.
    pub fn get_run(&self, run_id: &str) -> Option<&SopRun> {
        self.active_runs.get(run_id)
            .or_else(|| self.finished_runs.iter().find(|r| r.run_id == run_id))
    }

    /// Get all loaded SOP definitions.
    pub fn definitions(&self) -> &[SopDefinition] {
        &self.definitions
    }

    fn complete_run(&mut self, run_id: &str) {
        if let Some(run) = self.active_runs.get_mut(run_id) {
            run.status = SopRunStatus::Completed;
            run.finished_at = Some(chrono::Utc::now().to_rfc3339());
        }
        self.archive_run(run_id);
    }

    fn archive_run(&mut self, run_id: &str) {
        if let Some(run) = self.active_runs.remove(run_id) {
            self.finished_runs.push(run);
            // Keep history bounded
            if self.finished_runs.len() > 1000 {
                self.finished_runs.drain(..100);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_sop() -> SopDefinition {
        SopDefinition {
            name: "test-sop".into(),
            description: "A test SOP".into(),
            version: "1.0".into(),
            tags: vec![],
            trigger: SopTrigger::Manual,
            steps: vec![
                SopStep {
                    name: "step-1".into(),
                    description: "First step".into(),
                    agent_prompt: Some("Do something".into()),
                    tool_call: None,
                    require_approval: false,
                    condition: None,
                    timeout_secs: None,
                    on_failure: StepFailureAction::Abort,
                },
                SopStep {
                    name: "step-2".into(),
                    description: "Second step".into(),
                    agent_prompt: Some("Do another thing".into()),
                    tool_call: None,
                    require_approval: true,
                    condition: None,
                    timeout_secs: None,
                    on_failure: StepFailureAction::Abort,
                },
            ],
            priority: SopPriority::Normal,
            max_concurrent: 1,
            cooldown_secs: None,
            enabled: true,
        }
    }

    #[test]
    fn test_start_and_advance() {
        let mut engine = SopEngine::new(SopConfig::default());
        engine.add_definition(test_sop());

        let event = SopEvent {
            source: "manual".into(),
            payload: HashMap::new(),
            timestamp: chrono::Utc::now().to_rfc3339(),
        };

        // Should trigger
        let matches = engine.match_trigger(&event);
        assert_eq!(matches.len(), 1);

        // Start run
        let action = engine.start_run("test-sop", event).unwrap();
        let run_id = match &action {
            SopRunAction::Execute { run_id, step } => {
                assert_eq!(step.name, "step-1");
                run_id.clone()
            }
            _ => panic!("Expected Execute action"),
        };

        // Advance to step 2 (requires approval)
        let result = SopStepResult {
            step_name: "step-1".into(),
            success: true,
            output: Some("Done".into()),
            error: None,
            duration_ms: 100,
            approved_by: None,
        };
        let action = engine.advance_step(&run_id, result).unwrap();
        match &action {
            SopRunAction::WaitApproval { step_name, .. } => {
                assert_eq!(step_name, "step-2");
            }
            _ => panic!("Expected WaitApproval action"),
        }

        // Approve
        let action = engine.approve_step(&run_id, "admin").unwrap();
        match &action {
            SopRunAction::Execute { step, .. } => {
                assert_eq!(step.name, "step-2");
            }
            _ => panic!("Expected Execute action after approval"),
        }

        // Complete
        let result = SopStepResult {
            step_name: "step-2".into(),
            success: true,
            output: Some("Done".into()),
            error: None,
            duration_ms: 200,
            approved_by: Some("admin".into()),
        };
        let action = engine.advance_step(&run_id, result).unwrap();
        matches!(action, SopRunAction::Complete { .. });
    }

    #[test]
    fn test_concurrency_limit() {
        let mut engine = SopEngine::new(SopConfig::default());
        engine.add_definition(test_sop()); // max_concurrent = 1

        let event = SopEvent {
            source: "manual".into(),
            payload: HashMap::new(),
            timestamp: chrono::Utc::now().to_rfc3339(),
        };

        // First run — should succeed
        let action = engine.start_run("test-sop", event.clone());
        assert!(action.is_some());

        // Second run — should be blocked (max_concurrent = 1)
        let action = engine.start_run("test-sop", event);
        assert!(action.is_none());
    }

    #[test]
    fn test_cancel_run() {
        let mut engine = SopEngine::new(SopConfig::default());
        engine.add_definition(test_sop());

        let event = SopEvent {
            source: "manual".into(),
            payload: HashMap::new(),
            timestamp: chrono::Utc::now().to_rfc3339(),
        };

        let action = engine.start_run("test-sop", event).unwrap();
        let run_id = match action {
            SopRunAction::Execute { run_id, .. } => run_id,
            _ => panic!("Expected Execute"),
        };

        assert!(engine.cancel_run(&run_id));
        let run = engine.get_run(&run_id).unwrap();
        assert_eq!(run.status, SopRunStatus::Cancelled);
    }
}
