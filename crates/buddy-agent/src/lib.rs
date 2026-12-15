//! buddy-agent: Persistent responsibilities, executable agent tasks, and checkpoints.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Pending,
    Active,
    Paused,
    Completed,
    Failed,
    Cancelled,
}

impl TaskStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            TaskStatus::Pending => "pending",
            TaskStatus::Active => "active",
            TaskStatus::Paused => "paused",
            TaskStatus::Completed => "completed",
            TaskStatus::Failed => "failed",
            TaskStatus::Cancelled => "cancelled",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "pending" => Some(TaskStatus::Pending),
            "active" => Some(TaskStatus::Active),
            "paused" => Some(TaskStatus::Paused),
            "completed" => Some(TaskStatus::Completed),
            "failed" => Some(TaskStatus::Failed),
            "cancelled" => Some(TaskStatus::Cancelled),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TaskPriority {
    Low,
    Medium,
    High,
    Critical,
}

impl TaskPriority {
    pub fn as_str(&self) -> &'static str {
        match self {
            TaskPriority::Low => "low",
            TaskPriority::Medium => "medium",
            TaskPriority::High => "high",
            TaskPriority::Critical => "critical",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "low" => Some(TaskPriority::Low),
            "medium" => Some(TaskPriority::Medium),
            "high" => Some(TaskPriority::High),
            "critical" => Some(TaskPriority::Critical),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Responsibility {
    pub id: String,
    pub title: String,
    pub objective: String,
    pub project_id: Option<String>,
    pub priority: TaskPriority,
    pub status: TaskStatus,
    pub created_at: u64,
    pub updated_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentTask {
    pub id: String,
    pub responsibility_id: Option<String>,
    pub title: String,
    pub status: TaskStatus,
    pub priority: TaskPriority,
    pub created_at: u64,
    pub updated_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskCheckpoint {
    pub task_id: String,
    pub step_index: u32,
    pub state_json: String,
    pub updated_at: u64,
}

pub fn crate_name() -> &'static str {
    "buddy-agent"
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RuntimeState {
    Running,
    Paused,
    Stopping,
    Stopped,
}

pub struct AgentRuntime {
    state: std::sync::Mutex<RuntimeState>,
    claimed_tasks: std::sync::Mutex<std::collections::HashSet<String>>,
}

impl Default for AgentRuntime {
    fn default() -> Self {
        Self::new()
    }
}

impl AgentRuntime {
    pub fn new() -> Self {
        Self {
            state: std::sync::Mutex::new(RuntimeState::Running),
            claimed_tasks: std::sync::Mutex::new(std::collections::HashSet::new()),
        }
    }

    pub fn state(&self) -> RuntimeState {
        self.state.lock().map(|s| *s).unwrap_or(RuntimeState::Stopped)
    }

    pub fn set_state(&self, next: RuntimeState) {
        if let Ok(mut s) = self.state.lock() {
            *s = next;
        }
    }

    /// Atomically claims a task for execution. Respects RuntimeState and Emergency Pause,
    /// and prevents two workers from claiming the same task concurrently.
    pub fn claim_task(&self, task_id: &str, perms: &buddy_security::PermissionManager) -> bool {
        if self.state() != RuntimeState::Running || perms.is_paused() {
            return false;
        }
        let Ok(mut claimed) = self.claimed_tasks.lock() else {
            return false;
        };
        claimed.insert(task_id.to_string())
    }

    pub fn release_task(&self, task_id: &str) {
        if let Ok(mut claimed) = self.claimed_tasks.lock() {
            claimed.remove(task_id);
        }
    }

    /// Identifies tasks that were `Active` when the previous process exited
    /// so they can be resumed from their last saved `TaskCheckpoint`.
    pub fn recover_interrupted_tasks(tasks: &[AgentTask]) -> Vec<String> {
        tasks
            .iter()
            .filter(|t| t.status == TaskStatus::Active)
            .map(|t| t.id.clone())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_workers_cannot_claim_same_task() {
        let rt = AgentRuntime::new();
        let perms = buddy_security::PermissionManager::new();
        assert!(rt.claim_task("t-1", &perms));
        assert!(!rt.claim_task("t-1", &perms));
        rt.release_task("t-1");
        assert!(rt.claim_task("t-1", &perms));
    }

    #[test]
    fn paused_runtime_or_emergency_pause_blocks_claim() {
        let rt = AgentRuntime::new();
        let perms = buddy_security::PermissionManager::new();
        rt.set_state(RuntimeState::Paused);
        assert!(!rt.claim_task("t-1", &perms));

        rt.set_state(RuntimeState::Running);
        perms.set_emergency_pause(true, "user");
        assert!(!rt.claim_task("t-1", &perms));
    }

    #[test]
    fn recovery_identifies_interrupted_active_tasks() {
        let tasks = vec![
            AgentTask {
                id: "t-done".into(),
                responsibility_id: None,
                title: "Done".into(),
                status: TaskStatus::Completed,
                priority: TaskPriority::Low,
                created_at: 1,
                updated_at: 1,
            },
            AgentTask {
                id: "t-interrupted".into(),
                responsibility_id: None,
                title: "Interrupted".into(),
                status: TaskStatus::Active,
                priority: TaskPriority::High,
                created_at: 2,
                updated_at: 2,
            },
        ];
        assert_eq!(AgentRuntime::recover_interrupted_tasks(&tasks), vec!["t-interrupted"]);
    }

    #[test]
    fn orchestrator_delegates_to_matching_specialist() {
        let orch = AgentOrchestrator::default();
        let rt = AgentRuntime::new();
        let perms = buddy_security::PermissionManager::new();
        let assign = orch.delegate("t-research", AgentRole::Research, 1, &rt, &perms).unwrap();
        assert_eq!(assign.agent_id, "agent-research");
    }

    #[test]
    fn orchestrator_enforces_depth_limit_and_emergency_pause() {
        let orch = AgentOrchestrator::default();
        let rt = AgentRuntime::new();
        let perms = buddy_security::PermissionManager::new();
        assert!(orch.delegate("t-deep", AgentRole::Planning, 4, &rt, &perms).is_err());

        perms.set_emergency_pause(true, "user");
        assert!(orch.delegate("t-paused", AgentRole::Planning, 1, &rt, &perms).is_err());
    }

    #[test]
    fn intervention_pause_takeover_and_resume_rechecks_permissions() {
        let rt = AgentRuntime::new();
        let perms = buddy_security::PermissionManager::new();

        let res = rt.intervene(InterventionAction::Pause, None, &perms);
        assert!(res.accepted);
        assert_eq!(rt.state(), RuntimeState::Paused);

        perms.set_emergency_pause(true, "user");
        let res_resume = rt.intervene(InterventionAction::Resume, None, &perms);
        assert!(!res_resume.accepted);
        assert_eq!(rt.state(), RuntimeState::Paused);

        perms.set_emergency_pause(false, "user");
        let res_ok = rt.intervene(InterventionAction::Resume, None, &perms);
        assert!(res_ok.accepted);
        assert_eq!(rt.state(), RuntimeState::Running);
    }

    #[test]
    fn delegation_guard_rejects_cycles_and_privilege_escalation() {
        let orch = AgentOrchestrator::default();
        let rt = AgentRuntime::new();
        let perms = buddy_security::PermissionManager::new();

        // Cycle: agent-research already in chain
        assert!(orch
            .delegate_guarded("t-cyc", AgentRole::Research, true, &["agent-research"], &rt, &perms)
            .is_err());

        // Privilege escalation: read-only parent cannot delegate to Development (read_only: false)
        assert!(orch
            .delegate_guarded("t-esc", AgentRole::Development, true, &["agent-planning"], &rt, &perms)
            .is_err());
    }

    #[test]
    fn recovery_validates_checkpoint_and_blocks_cancelled_or_paused() {
        let perms = buddy_security::PermissionManager::new();
        let cp = TaskCheckpoint {
            task_id: "t-1".into(),
            step_index: 3,
            state_json: "{}".into(),
            updated_at: 100,
        };
        let cancelled = AgentTask {
            id: "t-1".into(),
            responsibility_id: None,
            title: "Cancelled".into(),
            status: TaskStatus::Cancelled,
            priority: TaskPriority::Medium,
            created_at: 1,
            updated_at: 2,
        };
        assert!(validate_checkpoint_for_recovery(&cancelled, &cp, &perms).is_err());

        let active = AgentTask {
            status: TaskStatus::Active,
            ..cancelled
        };
        assert_eq!(validate_checkpoint_for_recovery(&active, &cp, &perms).unwrap(), 3);
    }

    #[test]
    fn unified_pipeline_executes_read_only_task_with_approved_memories() {
        let rt = AgentRuntime::new();
        let orch = AgentOrchestrator::default();
        let perms = buddy_security::PermissionManager::new();
        let store = buddy_security::ApprovalStore::new();

        let memories = vec![
            buddy_memory::Memory {
                id: "m1".into(),
                memory_type: buddy_memory::MemoryType::Project,
                status: buddy_memory::MemoryStatus::Approved,
                content: "Buddy uses Rust".into(),
                source_id: None,
                metadata: buddy_memory::MemoryMetadata {
                    confidence: 1.0,
                    project_id: Some("buddy".into()),
                    task_id: None,
                },
                created_at: 1,
                updated_at: 1,
            },
            buddy_memory::Memory {
                id: "m2".into(),
                memory_type: buddy_memory::MemoryType::Personal,
                status: buddy_memory::MemoryStatus::Candidate,
                content: "Unapproved Rust note".into(),
                source_id: None,
                metadata: buddy_memory::MemoryMetadata {
                    confidence: 1.0,
                    project_id: None,
                    task_id: None,
                },
                created_at: 2,
                updated_at: 2,
            },
        ];

        let outcome = execute_unified_task_pipeline(
            UnifiedPipelineRequest {
                task_id: "t-uni-1".into(),
                role: AgentRole::Research,
                parent_read_only: true,
                query: "Rust".into(),
                project_id: Some("buddy".into()),
                tool_name: "get_current_time".into(),
                tool_args: serde_json::json!({}),
                approval_id: None,
                session_approvals: vec![],
            },
            &rt,
            &orch,
            &perms,
            &store,
            memories,
        )
        .unwrap();

        assert_eq!(outcome.agent_id, "agent-research");
        assert_eq!(outcome.retrieved_memories_count, 1);
        assert_eq!(outcome.tool_result.status, "completed");
    }

    #[test]
    fn unified_pipeline_blocks_unapproved_tool_and_respects_emergency_pause() {
        let rt = AgentRuntime::new();
        let orch = AgentOrchestrator::default();
        let perms = buddy_security::PermissionManager::new();
        let store = buddy_security::ApprovalStore::new();

        let outcome = execute_unified_task_pipeline(
            UnifiedPipelineRequest {
                task_id: "t-uni-2".into(),
                role: AgentRole::Development,
                parent_read_only: false,
                query: "Cargo".into(),
                project_id: Some("buddy".into()),
                tool_name: "read_file".into(),
                tool_args: serde_json::json!({"path": "D:\\Buddy\\Cargo.toml"}),
                approval_id: None,
                session_approvals: vec![],
            },
            &rt,
            &orch,
            &perms,
            &store,
            vec![],
        )
        .unwrap();
        assert_eq!(outcome.tool_result.status, "approval_required");

        perms.set_emergency_pause(true, "user");
        assert!(execute_unified_task_pipeline(
            UnifiedPipelineRequest {
                task_id: "t-uni-3".into(),
                role: AgentRole::Research,
                parent_read_only: true,
                query: "time".into(),
                project_id: None,
                tool_name: "get_current_time".into(),
                tool_args: serde_json::json!({}),
                approval_id: None,
                session_approvals: vec![],
            },
            &rt,
            &orch,
            &perms,
            &store,
            vec![],
        )
        .is_err());
    }

    #[test]
    fn background_worker_processes_queue_through_unified_pipeline() {
        let worker = BackgroundWorker::new(16);
        let rt = AgentRuntime::new();
        let orch = AgentOrchestrator::default();
        let perms = buddy_security::PermissionManager::new();
        let store = buddy_security::ApprovalStore::new();

        worker
            .enqueue(UnifiedPipelineRequest {
                task_id: "bg-1".into(),
                role: AgentRole::Research,
                parent_read_only: true,
                query: "time".into(),
                project_id: None,
                tool_name: "get_current_time".into(),
                tool_args: serde_json::json!({}),
                approval_id: None,
                session_approvals: vec![],
            })
            .unwrap();
        assert_eq!(worker.pending_count(), 1);

        let res = worker.process_next(&rt, &orch, &perms, &store, vec![]).unwrap().unwrap();
        assert_eq!(res.task_id, "bg-1");
        assert_eq!(res.tool_result.status, "completed");
        assert_eq!(worker.pending_count(), 0);
    }

    #[test]
    fn background_worker_respects_pause_and_preserves_queue() {
        let worker = BackgroundWorker::new(16);
        let rt = AgentRuntime::new();
        let orch = AgentOrchestrator::default();
        let perms = buddy_security::PermissionManager::new();
        let store = buddy_security::ApprovalStore::new();

        worker
            .enqueue(UnifiedPipelineRequest {
                task_id: "bg-2".into(),
                role: AgentRole::Research,
                parent_read_only: true,
                query: "time".into(),
                project_id: None,
                tool_name: "get_current_time".into(),
                tool_args: serde_json::json!({}),
                approval_id: None,
                session_approvals: vec![],
            })
            .unwrap();

        perms.set_emergency_pause(true, "user");
        assert!(worker.process_next(&rt, &orch, &perms, &store, vec![]).is_none());
        assert_eq!(worker.pending_count(), 1);
    }

    #[test]
    fn result_verifier_gates_completion_on_valid_output() {
        let ok_res = buddy_tools::ToolExecutionResult {
            execution_id: "ex-1".into(),
            tool_name: "get_current_time".into(),
            status: "completed".into(),
            output: "unix_timestamp=12345".into(),
            requires_approval: false,
        };
        let ev = verify_tool_result(&ok_res);
        assert_eq!(ev.verification, VerificationStatus::Verified);
    }

    #[test]
    fn result_verifier_rejects_failed_or_empty_output() {
        let empty_res = buddy_tools::ToolExecutionResult {
            execution_id: "ex-2".into(),
            tool_name: "get_current_time".into(),
            status: "completed".into(),
            output: "   ".into(),
            requires_approval: false,
        };
        assert_eq!(verify_tool_result(&empty_res).verification, VerificationStatus::Failed);

        let denied_res = buddy_tools::ToolExecutionResult {
            execution_id: "ex-3".into(),
            tool_name: "read_file".into(),
            status: "denied".into(),
            output: "denied".into(),
            requires_approval: false,
        };
        assert_eq!(verify_tool_result(&denied_res).verification, VerificationStatus::Failed);
    }

    #[test]
    fn plan_validator_rejects_cycles_and_oversized_plans() {
        let cyclic = ExecutionPlan {
            id: "p-cyc".into(),
            goal: "Cycle".into(),
            max_steps: 5,
            steps: vec![
                PlanStep {
                    id: "s1".into(),
                    role: AgentRole::Research,
                    tool_name: "get_current_time".into(),
                    tool_args: serde_json::json!({}),
                    depends_on: vec!["s2".into()],
                },
                PlanStep {
                    id: "s2".into(),
                    role: AgentRole::Planning,
                    tool_name: "get_system_info".into(),
                    tool_args: serde_json::json!({}),
                    depends_on: vec!["s1".into()],
                },
            ],
        };
        assert!(validate_plan(&cyclic).is_err());

        let oversized = ExecutionPlan {
            id: "p-big".into(),
            goal: "Too big".into(),
            max_steps: 1,
            steps: cyclic.steps,
        };
        assert!(validate_plan(&oversized).is_err());
    }

    #[test]
    fn plan_executor_runs_steps_in_dependency_order() {
        let plan = ExecutionPlan {
            id: "p-ok".into(),
            goal: "Check time then system".into(),
            max_steps: 5,
            steps: vec![
                PlanStep {
                    id: "step-2".into(),
                    role: AgentRole::Planning,
                    tool_name: "get_system_info".into(),
                    tool_args: serde_json::json!({}),
                    depends_on: vec!["step-1".into()],
                },
                PlanStep {
                    id: "step-1".into(),
                    role: AgentRole::Research,
                    tool_name: "get_current_time".into(),
                    tool_args: serde_json::json!({}),
                    depends_on: vec![],
                },
            ],
        };

        let rt = AgentRuntime::new();
        let orch = AgentOrchestrator::default();
        let perms = buddy_security::PermissionManager::new();
        let store = buddy_security::ApprovalStore::new();

        let outcomes = execute_plan(&plan, &rt, &orch, &perms, &store, vec![]).unwrap();
        assert_eq!(outcomes.len(), 2);
        assert_eq!(outcomes[0].task_id, "step-1");
        assert_eq!(outcomes[1].task_id, "step-2");
    }

    #[test]
    fn collaboration_enforces_bounds_and_executes_verified_handoffs() {
        let plan = ExecutionPlan {
            id: "collab-1".into(),
            goal: "Research and review".into(),
            max_steps: 4,
            steps: vec![
                PlanStep {
                    id: "c-1".into(),
                    role: AgentRole::Research,
                    tool_name: "get_current_time".into(),
                    tool_args: serde_json::json!({}),
                    depends_on: vec![],
                },
                PlanStep {
                    id: "c-2".into(),
                    role: AgentRole::Review,
                    tool_name: "get_system_info".into(),
                    tool_args: serde_json::json!({}),
                    depends_on: vec!["c-1".into()],
                },
            ],
        };
        let rt = AgentRuntime::new();
        let orch = AgentOrchestrator::default();
        let perms = buddy_security::PermissionManager::new();
        let store = buddy_security::ApprovalStore::new();

        let res = execute_bounded_collaboration(
            "grp-1",
            &plan,
            true,
            CollaborationLimits { max_agents: 4, max_handoffs: 4 },
            &rt,
            &orch,
            &perms,
            &store,
            vec![],
        )
        .unwrap();
        assert_eq!(res.outcomes.len(), 2);
        assert_eq!(res.handoff_count, 1);
    }

    #[test]
    fn collaboration_rejects_privilege_escalation_in_read_only_parent() {
        let plan = ExecutionPlan {
            id: "collab-esc".into(),
            goal: "Escalate".into(),
            max_steps: 2,
            steps: vec![PlanStep {
                id: "c-dev".into(),
                role: AgentRole::Development,
                tool_name: "get_current_time".into(),
                tool_args: serde_json::json!({}),
                depends_on: vec![],
            }],
        };
        let rt = AgentRuntime::new();
        let orch = AgentOrchestrator::default();
        let perms = buddy_security::PermissionManager::new();
        let store = buddy_security::ApprovalStore::new();

        assert!(execute_bounded_collaboration(
            "grp-esc",
            &plan,
            true,
            CollaborationLimits { max_agents: 2, max_handoffs: 2 },
            &rt,
            &orch,
            &perms,
            &store,
            vec![],
        )
        .is_err());
    }

    #[test]
    fn retry_policy_retries_transient_within_bounds_and_blocks_permanent() {
        let perms = buddy_security::PermissionManager::new();
        let policy = RetryPolicy { max_retries: 2, backoff_ms: 100 };

        assert_eq!(
            decide_retry(FailureCategory::Transient, 0, &policy, &perms),
            RetryDecision::Retry { delay_ms: 100 }
        );
        assert_eq!(
            decide_retry(FailureCategory::Transient, 2, &policy, &perms),
            RetryDecision::DoNotRetry { reason: "Max retries reached".into() }
        );
        assert!(matches!(
            decide_retry(FailureCategory::Permanent, 0, &policy, &perms),
            RetryDecision::DoNotRetry { .. }
        ));
    }

    #[test]
    fn retry_policy_blocks_uncertain_and_emergency_pause() {
        let perms = buddy_security::PermissionManager::new();
        let policy = RetryPolicy { max_retries: 3, backoff_ms: 50 };

        assert!(matches!(
            decide_retry(FailureCategory::Uncertain, 0, &policy, &perms),
            RetryDecision::RequireReconciliation { .. }
        ));
        assert_eq!(
            decide_retry(FailureCategory::ApprovalRequired, 0, &policy, &perms),
            RetryDecision::AwaitApproval
        );

        perms.set_emergency_pause(true, "user");
        assert!(matches!(
            decide_retry(FailureCategory::Transient, 0, &policy, &perms),
            RetryDecision::DoNotRetry { .. }
        ));
    }

    #[test]
    fn schedule_recurrence_computes_next_run_and_validates() {
        let sched = TaskSchedule {
            id: "sch-1".into(),
            responsibility_id: None,
            title: "Daily check".into(),
            schedule_type: ScheduleType::Daily,
            interval_seconds: 86400,
            timezone: "Asia/Kolkata".into(),
            next_run_at: 1000,
            misfire_policy: MisfirePolicy::RunOnce,
            status: ScheduleStatus::Active,
            created_at: 1000,
            updated_at: 1000,
        };
        assert!(validate_schedule(&sched).is_ok());
        assert_eq!(compute_next_run_at(&sched, 1000), Some(87400));
    }

    #[test]
    fn misfire_policy_skip_vs_run_once() {
        let mut sched = TaskSchedule {
            id: "sch-mis".into(),
            responsibility_id: None,
            title: "Misfire".into(),
            schedule_type: ScheduleType::Interval,
            interval_seconds: 60,
            timezone: "UTC".into(),
            next_run_at: 100,
            misfire_policy: MisfirePolicy::RunOnce,
            status: ScheduleStatus::Active,
            created_at: 0,
            updated_at: 0,
        };
        // RunOnce fires for 100 and advances past now_utc (250)
        assert_eq!(apply_misfire_policy(&sched, 250), (true, Some(310)));

        // Skip does not fire for missed 100 and advances to future
        sched.misfire_policy = MisfirePolicy::Skip;
        assert_eq!(apply_misfire_policy(&sched, 250), (false, Some(310)));
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum InterventionAction {
    Pause,
    Resume,
    Cancel,
    Takeover,
    ReturnControl,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterventionResult {
    pub accepted: bool,
    pub runtime_state: RuntimeState,
    pub message: String,
}

impl AgentRuntime {
    pub fn intervene(
        &self,
        action: InterventionAction,
        task_id: Option<&str>,
        perms: &buddy_security::PermissionManager,
    ) -> InterventionResult {
        match action {
            InterventionAction::Pause | InterventionAction::Takeover => {
                self.set_state(RuntimeState::Paused);
                if let Some(tid) = task_id {
                    self.release_task(tid);
                }
                InterventionResult {
                    accepted: true,
                    runtime_state: self.state(),
                    message: format!("{action:?} applied"),
                }
            }
            InterventionAction::Resume | InterventionAction::ReturnControl => {
                if perms.is_paused() {
                    return InterventionResult {
                        accepted: false,
                        runtime_state: self.state(),
                        message: "Cannot resume while Emergency Pause is active".into(),
                    };
                }
                self.set_state(RuntimeState::Running);
                InterventionResult {
                    accepted: true,
                    runtime_state: self.state(),
                    message: "Runtime resumed".into(),
                }
            }
            InterventionAction::Cancel => {
                if let Some(tid) = task_id {
                    self.release_task(tid);
                }
                InterventionResult {
                    accepted: true,
                    runtime_state: self.state(),
                    message: "Task cancelled".into(),
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AgentRole {
    Research,
    Planning,
    Development,
    Review,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentDefinition {
    pub id: String,
    pub role: AgentRole,
    pub read_only: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentAssignment {
    pub task_id: String,
    pub agent_id: String,
    pub depth: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentResult {
    pub task_id: String,
    pub agent_id: String,
    pub status: TaskStatus,
    pub output: String,
}

pub struct AgentOrchestrator {
    pub agents: Vec<AgentDefinition>,
    pub max_depth: u32,
}

impl Default for AgentOrchestrator {
    fn default() -> Self {
        Self {
            agents: vec![
                AgentDefinition { id: "agent-research".into(), role: AgentRole::Research, read_only: true },
                AgentDefinition { id: "agent-planning".into(), role: AgentRole::Planning, read_only: true },
                AgentDefinition { id: "agent-dev".into(), role: AgentRole::Development, read_only: false },
                AgentDefinition { id: "agent-review".into(), role: AgentRole::Review, read_only: true },
            ],
            max_depth: 3,
        }
    }
}

impl AgentOrchestrator {
    pub fn delegate(
        &self,
        task_id: &str,
        role: AgentRole,
        depth: u32,
        runtime: &AgentRuntime,
        perms: &buddy_security::PermissionManager,
    ) -> Result<AgentAssignment, &'static str> {
        if depth > self.max_depth {
            return Err("Delegation depth limit exceeded");
        }
        let agent = self
            .agents
            .iter()
            .find(|a| a.role == role)
            .ok_or("No specialist agent registered for role")?;
        if !runtime.claim_task(task_id, perms) {
            return Err("Task cannot be claimed (paused, emergency pause, or already claimed)");
        }
        Ok(AgentAssignment {
            task_id: task_id.to_string(),
            agent_id: agent.id.clone(),
            depth,
        })
    }

    /// Guarded delegation: enforces cycle detection, permission inheritance, and depth limits.
    pub fn delegate_guarded(
        &self,
        task_id: &str,
        role: AgentRole,
        parent_read_only: bool,
        delegation_chain: &[&str],
        runtime: &AgentRuntime,
        perms: &buddy_security::PermissionManager,
    ) -> Result<AgentAssignment, &'static str> {
        let depth = delegation_chain.len() as u32 + 1;
        if depth > self.max_depth {
            return Err("Delegation depth limit exceeded");
        }
        let agent = self
            .agents
            .iter()
            .find(|a| a.role == role)
            .ok_or("No specialist agent registered for role")?;
        if delegation_chain.contains(&agent.id.as_str()) {
            return Err("Delegation cycle detected");
        }
        if parent_read_only && !agent.read_only {
            return Err("Permission inheritance violation: read-only parent cannot delegate to write-capable specialist");
        }
        if !runtime.claim_task(task_id, perms) {
            return Err("Task cannot be claimed");
        }
        Ok(AgentAssignment {
            task_id: task_id.to_string(),
            agent_id: agent.id.clone(),
            depth,
        })
    }
}

/// Validates checkpoint ownership, task status, and Emergency Pause before recovery.
pub fn validate_checkpoint_for_recovery(
    task: &AgentTask,
    cp: &TaskCheckpoint,
    perms: &buddy_security::PermissionManager,
) -> Result<u32, &'static str> {
    if perms.is_paused() {
        return Err("Emergency Pause is active");
    }
    if task.status == TaskStatus::Cancelled || task.status == TaskStatus::Paused {
        return Err("Cancelled or paused/takeover tasks cannot auto-resume");
    }
    if cp.task_id != task.id {
        return Err("Checkpoint task_id mismatch");
    }
    Ok(cp.step_index)
}

#[derive(Debug, Clone)]
pub struct UnifiedPipelineRequest {
    pub task_id: String,
    pub role: AgentRole,
    pub parent_read_only: bool,
    pub query: String,
    pub project_id: Option<String>,
    pub tool_name: String,
    pub tool_args: serde_json::Value,
    pub approval_id: Option<String>,
    pub session_approvals: Vec<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum VerificationStatus {
    Verified,
    Failed,
    Uncertain,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionEvidence {
    pub execution_id: String,
    pub tool_name: String,
    pub verification: VerificationStatus,
    pub reason: String,
}

/// Mandatory M7.3 completion gate: verifies tool output before a task can be marked completed.
pub fn verify_tool_result(res: &buddy_tools::ToolExecutionResult) -> ExecutionEvidence {
    let (verification, reason) = match res.status.as_str() {
        "completed" if !res.output.trim().is_empty() => {
            (VerificationStatus::Verified, "Tool completed with non-empty output".into())
        }
        "completed" => (
            VerificationStatus::Failed,
            "Tool reported completed but output was empty".into(),
        ),
        "failed" | "denied" | "approval_required" => (
            VerificationStatus::Failed,
            format!("Tool did not complete: {}", res.status),
        ),
        other => (
            VerificationStatus::Uncertain,
            format!("Uncertain tool status '{other}'; requires reconciliation"),
        ),
    };
    ExecutionEvidence {
        execution_id: res.execution_id.clone(),
        tool_name: res.tool_name.clone(),
        verification,
        reason,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnifiedPipelineOutcome {
    pub task_id: String,
    pub agent_id: String,
    pub retrieved_memories_count: usize,
    pub tool_result: buddy_tools::ToolExecutionResult,
    pub verification: ExecutionEvidence,
    pub checkpoint: TaskCheckpoint,
}

/// M7.1 Unified Task Execution Pipeline:
/// Intake -> Guarded Delegation -> Approved Memory Retrieval -> Secure Tool Execution -> Checkpoint.
pub fn execute_unified_task_pipeline(
    req: UnifiedPipelineRequest,
    runtime: &AgentRuntime,
    orchestrator: &AgentOrchestrator,
    perms: &buddy_security::PermissionManager,
    approvals: &buddy_security::ApprovalStore,
    memories: Vec<buddy_memory::Memory>,
) -> Result<UnifiedPipelineOutcome, String> {
    let assignment = orchestrator
        .delegate_guarded(&req.task_id, req.role, req.parent_read_only, &[], runtime, perms)
        .map_err(|e| e.to_string())?;

    let ranked = buddy_memory::rank_and_budget_memories(
        memories,
        &buddy_memory::MemoryQuery {
            query: req.query,
            project_id: req.project_id,
            task_id: Some(req.task_id.clone()),
            max_items: 5,
            max_chars: 2048,
        },
    );

    let tool_result = buddy_tools::execute_tool_with_approval(
        &format!("exec-{}", req.task_id),
        &req.tool_name,
        &req.tool_args,
        req.approval_id.as_deref(),
        approvals,
        &req.session_approvals,
    );

    let verification = verify_tool_result(&tool_result);

    runtime.release_task(&req.task_id);

    let checkpoint = TaskCheckpoint {
        task_id: req.task_id.clone(),
        step_index: 1,
        state_json: serde_json::json!({
            "tool_status": tool_result.status,
            "verification": verification.verification,
        })
        .to_string(),
        updated_at: 0,
    };

    Ok(UnifiedPipelineOutcome {
        task_id: req.task_id,
        agent_id: assignment.agent_id,
        retrieved_memories_count: ranked.len(),
        tool_result,
        verification,
        checkpoint,
    })
}

/// M7.2 Persistent Background Worker:
/// Bounded task queue that executes tasks exclusively through `execute_unified_task_pipeline`.
pub struct BackgroundWorker {
    queue: std::sync::Mutex<std::collections::VecDeque<UnifiedPipelineRequest>>,
    max_queue_size: usize,
}

impl BackgroundWorker {
    pub fn new(max_queue_size: usize) -> Self {
        Self {
            queue: std::sync::Mutex::new(std::collections::VecDeque::new()),
            max_queue_size,
        }
    }

    pub fn enqueue(&self, req: UnifiedPipelineRequest) -> Result<(), &'static str> {
        let Ok(mut q) = self.queue.lock() else {
            return Err("Worker queue lock poisoned");
        };
        if q.iter().any(|r| r.task_id == req.task_id) {
            return Ok(());
        }
        if q.len() >= self.max_queue_size {
            return Err("Worker queue is full");
        }
        q.push_back(req);
        Ok(())
    }

    pub fn pending_count(&self) -> usize {
        self.queue.lock().map(|q| q.len()).unwrap_or(0)
    }

    pub fn process_next(
        &self,
        runtime: &AgentRuntime,
        orchestrator: &AgentOrchestrator,
        perms: &buddy_security::PermissionManager,
        approvals: &buddy_security::ApprovalStore,
        memories: Vec<buddy_memory::Memory>,
    ) -> Option<Result<UnifiedPipelineOutcome, String>> {
        if runtime.state() != RuntimeState::Running || perms.is_paused() {
            return None;
        }
        let req = {
            let mut q = self.queue.lock().ok()?;
            q.pop_front()?
        };
        Some(execute_unified_task_pipeline(
            req,
            runtime,
            orchestrator,
            perms,
            approvals,
            memories,
        ))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanStep {
    pub id: String,
    pub role: AgentRole,
    pub tool_name: String,
    pub tool_args: serde_json::Value,
    pub depends_on: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionPlan {
    pub id: String,
    pub goal: String,
    pub steps: Vec<PlanStep>,
    pub max_steps: usize,
}

/// Validates plan bounds, dependency existence, and acyclicity.
pub fn validate_plan(plan: &ExecutionPlan) -> Result<Vec<String>, &'static str> {
    if plan.steps.is_empty() {
        return Err("Plan cannot be empty");
    }
    if plan.steps.len() > plan.max_steps {
        return Err("Plan exceeds max_steps limit");
    }
    let ids: std::collections::HashSet<&str> = plan.steps.iter().map(|s| s.id.as_str()).collect();
    for s in &plan.steps {
        for dep in &s.depends_on {
            if !ids.contains(dep.as_str()) {
                return Err("Plan references unknown dependency");
            }
        }
    }

    // Kahn's topological sort for cycle detection & execution ordering
    let mut completed = std::collections::HashSet::new();
    let mut order = Vec::with_capacity(plan.steps.len());
    while order.len() < plan.steps.len() {
        let mut progressed = false;
        for s in &plan.steps {
            if completed.contains(s.id.as_str()) {
                continue;
            }
            if s.depends_on.iter().all(|d| completed.contains(d.as_str())) {
                completed.insert(s.id.as_str());
                order.push(s.id.clone());
                progressed = true;
            }
        }
        if !progressed {
            return Err("Plan contains cyclic dependencies");
        }
    }
    Ok(order)
}

/// Executes a validated multi-step plan in dependency order through M7.1.
pub fn execute_plan(
    plan: &ExecutionPlan,
    runtime: &AgentRuntime,
    orchestrator: &AgentOrchestrator,
    perms: &buddy_security::PermissionManager,
    approvals: &buddy_security::ApprovalStore,
    memories: Vec<buddy_memory::Memory>,
) -> Result<Vec<UnifiedPipelineOutcome>, String> {
    let order = validate_plan(plan).map_err(|e| e.to_string())?;
    let mut outcomes = Vec::with_capacity(order.len());

    for step_id in order {
        let step = plan
            .steps
            .iter()
            .find(|s| s.id == step_id)
            .ok_or_else(|| "Missing plan step".to_string())?;
        let outcome = execute_unified_task_pipeline(
            UnifiedPipelineRequest {
                task_id: step.id.clone(),
                role: step.role,
                parent_read_only: true,
                query: plan.goal.clone(),
                project_id: None,
                tool_name: step.tool_name.clone(),
                tool_args: step.tool_args.clone(),
                approval_id: None,
                session_approvals: vec![],
            },
            runtime,
            orchestrator,
            perms,
            approvals,
            memories.clone(),
        )?;
        if outcome.verification.verification != VerificationStatus::Verified {
            return Err(format!(
                "Step '{}' failed verification: {}",
                step.id, outcome.verification.reason
            ));
        }
        outcomes.push(outcome);
    }
    Ok(outcomes)
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct CollaborationLimits {
    pub max_agents: usize,
    pub max_handoffs: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollaborationOutcome {
    pub group_id: String,
    pub handoff_count: usize,
    pub outcomes: Vec<UnifiedPipelineOutcome>,
}

/// M7.5 Bounded Agent Collaboration:
/// Coordinates multiple specialists over a validated plan while enforcing bounds and parent permissions.
pub fn execute_bounded_collaboration(
    group_id: &str,
    plan: &ExecutionPlan,
    parent_read_only: bool,
    limits: CollaborationLimits,
    runtime: &AgentRuntime,
    orchestrator: &AgentOrchestrator,
    perms: &buddy_security::PermissionManager,
    approvals: &buddy_security::ApprovalStore,
    memories: Vec<buddy_memory::Memory>,
) -> Result<CollaborationOutcome, String> {
    if plan.steps.len() > limits.max_agents {
        return Err("Collaboration exceeds max_agents bound".into());
    }
    let handoff_count = plan.steps.len().saturating_sub(1);
    if handoff_count > limits.max_handoffs {
        return Err("Collaboration exceeds max_handoffs bound".into());
    }
    let order = validate_plan(plan).map_err(|e| e.to_string())?;
    let mut outcomes = Vec::with_capacity(order.len());

    for step_id in order {
        let step = plan
            .steps
            .iter()
            .find(|s| s.id == step_id)
            .ok_or_else(|| "Missing plan step".to_string())?;
        let outcome = execute_unified_task_pipeline(
            UnifiedPipelineRequest {
                task_id: step.id.clone(),
                role: step.role,
                parent_read_only,
                query: plan.goal.clone(),
                project_id: None,
                tool_name: step.tool_name.clone(),
                tool_args: step.tool_args.clone(),
                approval_id: None,
                session_approvals: vec![],
            },
            runtime,
            orchestrator,
            perms,
            approvals,
            memories.clone(),
        )?;
        if outcome.verification.verification != VerificationStatus::Verified {
            return Err(format!(
                "Collaboration step '{}' failed verification: {}",
                step.id, outcome.verification.reason
            ));
        }
        outcomes.push(outcome);
    }

    Ok(CollaborationOutcome {
        group_id: group_id.to_string(),
        handoff_count,
        outcomes,
    })
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FailureCategory {
    Transient,
    Permanent,
    ApprovalRequired,
    Uncertain,
    Cancelled,
    PolicyBlocked,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct RetryPolicy {
    pub max_retries: u32,
    pub backoff_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RetryDecision {
    Retry { delay_ms: u64 },
    DoNotRetry { reason: String },
    RequireReconciliation { reason: String },
    AwaitApproval,
}

/// M7.6 Failure Handling & Retry Policy:
/// Enforces Emergency Pause, bounded retries, and prevents blind retries of uncertain outcomes.
pub fn decide_retry(
    category: FailureCategory,
    attempt: u32,
    policy: &RetryPolicy,
    perms: &buddy_security::PermissionManager,
) -> RetryDecision {
    if perms.is_paused() {
        return RetryDecision::DoNotRetry {
            reason: "Emergency Pause is active".into(),
        };
    }
    match category {
        FailureCategory::Transient => {
            if attempt < policy.max_retries {
                RetryDecision::Retry {
                    delay_ms: policy.backoff_ms * (attempt as u64 + 1),
                }
            } else {
                RetryDecision::DoNotRetry {
                    reason: "Max retries reached".into(),
                }
            }
        }
        FailureCategory::Uncertain => RetryDecision::RequireReconciliation {
            reason: "Uncertain external outcome; reconciliation required before retry".into(),
        },
        FailureCategory::ApprovalRequired => RetryDecision::AwaitApproval,
        FailureCategory::Permanent | FailureCategory::Cancelled | FailureCategory::PolicyBlocked => {
            RetryDecision::DoNotRetry {
                reason: format!("Non-retryable failure category: {category:?}"),
            }
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ScheduleType {
    Once,
    Interval,
    Daily,
    Weekly,
}

impl ScheduleType {
    pub fn as_str(&self) -> &'static str {
        match self {
            ScheduleType::Once => "once",
            ScheduleType::Interval => "interval",
            ScheduleType::Daily => "daily",
            ScheduleType::Weekly => "weekly",
        }
    }
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "once" => Some(ScheduleType::Once),
            "interval" => Some(ScheduleType::Interval),
            "daily" => Some(ScheduleType::Daily),
            "weekly" => Some(ScheduleType::Weekly),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MisfirePolicy {
    Skip,
    RunOnce,
    BoundedCatchUp,
}

impl MisfirePolicy {
    pub fn as_str(&self) -> &'static str {
        match self {
            MisfirePolicy::Skip => "skip",
            MisfirePolicy::RunOnce => "run_once",
            MisfirePolicy::BoundedCatchUp => "bounded_catch_up",
        }
    }
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "skip" => Some(MisfirePolicy::Skip),
            "run_once" => Some(MisfirePolicy::RunOnce),
            "bounded_catch_up" => Some(MisfirePolicy::BoundedCatchUp),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ScheduleStatus {
    Active,
    Paused,
    Completed,
    Cancelled,
}

impl ScheduleStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            ScheduleStatus::Active => "active",
            ScheduleStatus::Paused => "paused",
            ScheduleStatus::Completed => "completed",
            ScheduleStatus::Cancelled => "cancelled",
        }
    }
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "active" => Some(ScheduleStatus::Active),
            "paused" => Some(ScheduleStatus::Paused),
            "completed" => Some(ScheduleStatus::Completed),
            "cancelled" => Some(ScheduleStatus::Cancelled),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskSchedule {
    pub id: String,
    pub responsibility_id: Option<String>,
    pub title: String,
    pub schedule_type: ScheduleType,
    pub interval_seconds: u64,
    pub timezone: String,
    pub next_run_at: u64,
    pub misfire_policy: MisfirePolicy,
    pub status: ScheduleStatus,
    pub created_at: u64,
    pub updated_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleOccurrence {
    pub id: String,
    pub schedule_id: String,
    pub scheduled_for: u64,
    pub created_task_id: Option<String>,
    pub status: String,
    pub attempt_count: u32,
}

pub fn validate_schedule(s: &TaskSchedule) -> Result<(), &'static str> {
    if s.id.trim().is_empty() || s.title.trim().is_empty() {
        return Err("Schedule id and title cannot be empty");
    }
    if s.timezone.trim().is_empty() {
        return Err("Timezone cannot be empty");
    }
    if s.schedule_type == ScheduleType::Interval && s.interval_seconds == 0 {
        return Err("Interval schedule must have interval_seconds > 0");
    }
    Ok(())
}

pub fn compute_next_run_at(s: &TaskSchedule, from_utc: u64) -> Option<u64> {
    match s.schedule_type {
        ScheduleType::Once => None,
        ScheduleType::Interval => Some(from_utc + s.interval_seconds.max(1)),
        ScheduleType::Daily => Some(from_utc + 86_400),
        ScheduleType::Weekly => Some(from_utc + 604_800),
    }
}

/// M7.7.4: Evaluates whether a due schedule should fire now and computes its next_run_at.
pub fn apply_misfire_policy(s: &TaskSchedule, now_utc: u64) -> (bool, Option<u64>) {
    if s.status != ScheduleStatus::Active || s.next_run_at > now_utc {
        return (false, Some(s.next_run_at));
    }
    let next = compute_next_run_at(s, now_utc);
    match s.misfire_policy {
        MisfirePolicy::Skip if s.next_run_at < now_utc => (false, next),
        _ => (true, next),
    }
}
