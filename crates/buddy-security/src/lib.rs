//! buddy-security: Rust-side permission validation, approval lifecycle, and allowlist enforcement.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PermissionCheck {
    Allow,
    RequireApproval,
    Deny,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalRecord {
    pub approval_id: String,
    pub tool_name: String,
    pub scope: String,
    pub expires_at_unix: u64,
    pub consumed: bool,
    pub cancelled: bool,
}

pub struct ApprovalStore {
    records: Mutex<HashMap<String, ApprovalRecord>>,
}

impl Default for ApprovalStore {
    fn default() -> Self {
        Self::new()
    }
}

impl ApprovalStore {
    pub fn new() -> Self {
        Self {
            records: Mutex::new(HashMap::new()),
        }
    }

    fn now_unix() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }

    /// Creates a unique, time-bounded, action-scoped approval record.
    pub fn issue_approval(
        &self,
        approval_id: String,
        tool_name: &str,
        scope: &str,
        ttl_seconds: u64,
    ) -> ApprovalRecord {
        let record = ApprovalRecord {
            approval_id: approval_id.clone(),
            tool_name: tool_name.to_string(),
            scope: scope.to_string(),
            expires_at_unix: Self::now_unix() + ttl_seconds,
            consumed: false,
            cancelled: false,
        };
        if let Ok(mut map) = self.records.lock() {
            map.insert(approval_id, record.clone());
        }
        record
    }

    /// Consumes an approval once; prevents replay, expiry bypass, and scope reuse.
    pub fn consume_approval(&self, approval_id: &str, tool_name: &str, scope: &str) -> bool {
        let Ok(mut map) = self.records.lock() else {
            return false;
        };
        let Some(rec) = map.get_mut(approval_id) else {
            return false;
        };
        if rec.consumed || rec.cancelled || Self::now_unix() > rec.expires_at_unix {
            return false;
        }
        if rec.tool_name != tool_name || rec.scope != scope {
            return false;
        }
        rec.consumed = true;
        true
    }

    pub fn cancel_approval(&self, approval_id: &str) {
        if let Ok(mut map) = self.records.lock() {
            if let Some(rec) = map.get_mut(approval_id) {
                rec.cancelled = true;
            }
        }
    }
}

/// Validates a tool call on the Rust backend before execution.
/// Frontend approval buttons are never treated as sufficient authorization.
pub fn validate_tool_call(
    tool_name: &str,
    args: &serde_json::Value,
    session_approvals: &[String],
) -> PermissionCheck {
    match tool_name {
        "get_current_time" | "get_system_info" => PermissionCheck::Allow,
        "search_files" => {
            if let Some(dir) = args.get("path").and_then(|v| v.as_str()) {
                if dir.contains("..") {
                    return PermissionCheck::Deny;
                }
                if is_safe_workspace_path(dir) {
                    PermissionCheck::Allow
                } else {
                    PermissionCheck::RequireApproval
                }
            } else {
                PermissionCheck::Allow
            }
        }
        "read_file" => {
            let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
            if path.contains("..") {
                return PermissionCheck::Deny;
            }
            let scope = format!("fs:read:{path}");
            if session_approvals.iter().any(|s| s == &scope) {
                PermissionCheck::Allow
            } else {
                PermissionCheck::RequireApproval
            }
        }
        "open_application" => {
            let app = args.get("app").and_then(|v| v.as_str()).unwrap_or("");
            let scope = format!("app:open:{app}");
            if session_approvals.iter().any(|s| s == &scope) {
                PermissionCheck::Allow
            } else {
                PermissionCheck::RequireApproval
            }
        }
        _ => PermissionCheck::Deny,
    }
}

fn is_safe_workspace_path(path_str: &str) -> bool {
    let p = Path::new(path_str);
    !path_str.contains("..") && (p.starts_with("D:\\Buddy") || p.starts_with("d:\\Buddy") || p.is_relative())
}

/// Resolves symlinks/junctions and verifies the canonical path is within D:\Buddy.
pub fn canonicalize_and_verify_workspace_path(path_str: &str) -> Result<PathBuf, &'static str> {
    if path_str.contains("..") {
        return Err("Path traversal ('..') is not allowed");
    }
    let canonical = std::fs::canonicalize(path_str).map_err(|_| "Path does not exist or cannot be resolved")?;
    let root = std::fs::canonicalize("D:\\Buddy").map_err(|_| "Workspace root unavailable")?;
    if canonical.starts_with(&root) {
        Ok(canonical)
    } else {
        Err("Canonical path escapes workspace boundary")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn read_only_tools_are_allowed() {
        assert_eq!(validate_tool_call("get_current_time", &json!({}), &[]), PermissionCheck::Allow);
        assert_eq!(validate_tool_call("get_system_info", &json!({}), &[]), PermissionCheck::Allow);
        assert_eq!(
            validate_tool_call("search_files", &json!({"path": "D:\\Buddy\\crates"}), &[]),
            PermissionCheck::Allow
        );
    }

    #[test]
    fn path_traversal_is_denied() {
        assert_eq!(
            validate_tool_call("search_files", &json!({"path": "D:\\Buddy\\..\\Windows"}), &[]),
            PermissionCheck::Deny
        );
        assert_eq!(
            validate_tool_call("read_file", &json!({"path": "..\\secret.txt"}), &[]),
            PermissionCheck::Deny
        );
    }

    #[test]
    fn sensitive_tools_require_approval_and_unknown_denied() {
        assert_eq!(
            validate_tool_call("read_file", &json!({"path": "D:\\Buddy\\Cargo.toml"}), &[]),
            PermissionCheck::RequireApproval
        );
        assert_eq!(
            validate_tool_call("open_application", &json!({"app": "notepad.exe"}), &[]),
            PermissionCheck::RequireApproval
        );
        assert_eq!(validate_tool_call("rm_rf", &json!({}), &[]), PermissionCheck::Deny);
    }

    #[test]
    fn approval_store_prevents_replay_and_scope_reuse() {
        let store = ApprovalStore::new();
        store.issue_approval("apr-1".into(), "read_file", "fs:read:D:\\Buddy\\Cargo.toml", 60);

        // Wrong scope fails
        assert!(!store.consume_approval("apr-1", "read_file", "fs:read:D:\\Buddy\\other.txt"));
        // Exact match succeeds once
        assert!(store.consume_approval("apr-1", "read_file", "fs:read:D:\\Buddy\\Cargo.toml"));
        // Replay fails
        assert!(!store.consume_approval("apr-1", "read_file", "fs:read:D:\\Buddy\\Cargo.toml"));
    }

    #[test]
    fn cancelled_approval_fails() {
        let store = ApprovalStore::new();
        store.issue_approval("apr-2".into(), "open_application", "app:open:notepad.exe", 60);
        store.cancel_approval("apr-2");
        assert!(!store.consume_approval("apr-2", "open_application", "app:open:notepad.exe"));
    }

    #[test]
    fn concurrent_consume_allows_only_one_winner() {
        use std::sync::Arc;
        let store = Arc::new(ApprovalStore::new());
        store.issue_approval("apr-race".into(), "read_file", "fs:read:D:\\Buddy\\Cargo.toml", 60);

        let handles: Vec<_> = (0..8)
            .map(|_| {
                let s = Arc::clone(&store);
                std::thread::spawn(move || {
                    s.consume_approval("apr-race", "read_file", "fs:read:D:\\Buddy\\Cargo.toml")
                })
            })
            .collect();

        let successes = handles
            .into_iter()
            .map(|h| h.join().unwrap_or(false))
            .filter(|&ok| ok)
            .count();
        assert_eq!(successes, 1);
    }

    #[test]
    fn emergency_pause_blocks_execution_and_records_audit() {
        let mgr = PermissionManager::new();
        assert!(!mgr.is_paused());
        mgr.set_emergency_pause(true, "user");
        assert!(mgr.is_paused());
        assert_eq!(mgr.resolve_with_policy("get_current_time", &json!({}), &[]), PermissionCheck::Deny);
        assert!(!mgr.audit_events().is_empty());
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PermissionProfile {
    Default,
    Restricted,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BehaviorRule {
    pub id: String,
    pub instruction: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionAuditEvent {
    pub timestamp_unix: u64,
    pub actor: String,
    pub action: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionSnapshot {
    pub profile: PermissionProfile,
    pub emergency_pause: bool,
    pub tool_policies: HashMap<String, PermissionCheck>,
    pub behavior_rules: Vec<BehaviorRule>,
    pub audit_events: Vec<PermissionAuditEvent>,
}

pub struct PermissionManager {
    state: Mutex<PermissionSnapshot>,
}

impl Default for PermissionManager {
    fn default() -> Self {
        Self::new()
    }
}

impl PermissionManager {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(PermissionSnapshot {
                profile: PermissionProfile::Default,
                emergency_pause: false,
                tool_policies: HashMap::new(),
                behavior_rules: vec![BehaviorRule {
                    id: "rule-1".into(),
                    instruction: "Ask before modifying existing files".into(),
                    enabled: true,
                }],
                audit_events: vec![],
            }),
        }
    }

    pub fn snapshot(&self) -> PermissionSnapshot {
        self.state.lock().map(|s| s.clone()).unwrap_or_else(|_| PermissionSnapshot {
            profile: PermissionProfile::Default,
            emergency_pause: true,
            tool_policies: HashMap::new(),
            behavior_rules: vec![],
            audit_events: vec![],
        })
    }

    pub fn is_paused(&self) -> bool {
        self.state.lock().map(|s| s.emergency_pause).unwrap_or(true)
    }

    pub fn set_emergency_pause(&self, paused: bool, actor: &str) {
        if let Ok(mut s) = self.state.lock() {
            s.emergency_pause = paused;
            s.audit_events.push(PermissionAuditEvent {
                timestamp_unix: ApprovalStore::now_unix(),
                actor: actor.to_string(),
                action: "emergency_pause".into(),
                detail: format!("emergency_pause={paused}"),
            });
        }
    }

    pub fn set_profile(&self, profile: PermissionProfile, actor: &str) {
        if let Ok(mut s) = self.state.lock() {
            s.profile = profile;
            s.audit_events.push(PermissionAuditEvent {
                timestamp_unix: ApprovalStore::now_unix(),
                actor: actor.to_string(),
                action: "set_profile".into(),
                detail: format!("profile={profile:?}"),
            });
        }
    }

    pub fn set_tool_policy(&self, tool_name: &str, policy: PermissionCheck, actor: &str) {
        if let Ok(mut s) = self.state.lock() {
            s.tool_policies.insert(tool_name.to_string(), policy);
            s.audit_events.push(PermissionAuditEvent {
                timestamp_unix: ApprovalStore::now_unix(),
                actor: actor.to_string(),
                action: "set_tool_policy".into(),
                detail: format!("{tool_name}={policy:?}"),
            });
        }
    }

    pub fn add_behavior_rule(&self, id: String, instruction: String, actor: &str) {
        if let Ok(mut s) = self.state.lock() {
            s.behavior_rules.push(BehaviorRule {
                id,
                instruction: instruction.clone(),
                enabled: true,
            });
            s.audit_events.push(PermissionAuditEvent {
                timestamp_unix: ApprovalStore::now_unix(),
                actor: actor.to_string(),
                action: "add_behavior_rule".into(),
                detail: instruction,
            });
        }
    }

    pub fn audit_events(&self) -> Vec<PermissionAuditEvent> {
        self.state.lock().map(|s| s.audit_events.clone()).unwrap_or_default()
    }

    pub fn resolve_with_policy(
        &self,
        tool_name: &str,
        args: &serde_json::Value,
        session_approvals: &[String],
    ) -> PermissionCheck {
        let base = validate_tool_call(tool_name, args, session_approvals);
        if base == PermissionCheck::Deny {
            return PermissionCheck::Deny;
        }
        let Ok(s) = self.state.lock() else {
            return PermissionCheck::Deny;
        };
        if s.emergency_pause {
            return PermissionCheck::Deny;
        }
        if s.profile == PermissionProfile::Restricted {
            return PermissionCheck::RequireApproval;
        }
        if let Some(&override_policy) = s.tool_policies.get(tool_name) {
            return override_policy;
        }
        base
    }
}
