//! buddy-tools: Structured AI tool registry and permission-enforced execution pipeline.

use buddy_security::{
    canonicalize_and_verify_workspace_path, validate_tool_call, ApprovalStore, PermissionCheck,
};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDefinition {
    pub name: &'static str,
    pub description: &'static str,
    pub read_only: bool,
    pub requires_approval: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolExecutionResult {
    pub execution_id: String,
    pub tool_name: String,
    pub status: String,
    pub output: String,
    pub requires_approval: bool,
}

pub fn list_tools() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition {
            name: "get_current_time",
            description: "Return the current system UNIX timestamp in seconds.",
            read_only: true,
            requires_approval: false,
        },
        ToolDefinition {
            name: "get_system_info",
            description: "Return basic OS and CPU architecture metadata.",
            read_only: true,
            requires_approval: false,
        },
        ToolDefinition {
            name: "search_files",
            description: "List files in a safe workspace directory (read-only).",
            read_only: true,
            requires_approval: false,
        },
        ToolDefinition {
            name: "read_file",
            description: "Read a text file (requires explicit approval).",
            read_only: true,
            requires_approval: true,
        },
        ToolDefinition {
            name: "open_application",
            description: "Launch an allowlisted Windows application (requires explicit approval).",
            read_only: false,
            requires_approval: true,
        },
    ]
}

pub fn execute_tool(
    tool_name: &str,
    args: &serde_json::Value,
    session_approvals: &[String],
) -> ToolExecutionResult {
    let store = ApprovalStore::new();
    execute_tool_with_approval("exec-direct", tool_name, args, None, &store, session_approvals)
}

/// Secure execution gateway: validates permissions, atomically consumes single-use approvals,
/// and enforces canonical workspace path boundaries.
pub fn execute_tool_with_approval(
    execution_id: &str,
    tool_name: &str,
    args: &serde_json::Value,
    approval_id: Option<&str>,
    store: &ApprovalStore,
    session_approvals: &[String],
) -> ToolExecutionResult {
    match validate_tool_call(tool_name, args, session_approvals) {
        PermissionCheck::Deny => ToolExecutionResult {
            execution_id: execution_id.to_string(),
            tool_name: tool_name.to_string(),
            status: "denied".to_string(),
            output: format!("Tool '{tool_name}' is not in the allowlist or failed validation."),
            requires_approval: false,
        },
        PermissionCheck::RequireApproval => {
            let scope = compute_scope(tool_name, args);
            let Some(aid) = approval_id else {
                return ToolExecutionResult {
                    execution_id: execution_id.to_string(),
                    tool_name: tool_name.to_string(),
                    status: "approval_required".to_string(),
                    output: format!("Explicit user approval required for '{tool_name}' ({scope})."),
                    requires_approval: true,
                };
            };
            if !store.consume_approval(aid, tool_name, &scope) {
                return ToolExecutionResult {
                    execution_id: execution_id.to_string(),
                    tool_name: tool_name.to_string(),
                    status: "denied".to_string(),
                    output: "Approval invalid, expired, cancelled, or scope mismatch.".to_string(),
                    requires_approval: false,
                };
            }
            run_allowed_tool(execution_id, tool_name, args)
        }
        PermissionCheck::Allow => run_allowed_tool(execution_id, tool_name, args),
    }
}

fn compute_scope(tool_name: &str, args: &serde_json::Value) -> String {
    match tool_name {
        "read_file" => format!("fs:read:{}", args.get("path").and_then(|v| v.as_str()).unwrap_or("")),
        "open_application" => format!("app:open:{}", args.get("app").and_then(|v| v.as_str()).unwrap_or("")),
        _ => tool_name.to_string(),
    }
}

fn run_allowed_tool(
    execution_id: &str,
    tool_name: &str,
    args: &serde_json::Value,
) -> ToolExecutionResult {
    match tool_name {
        "get_current_time" => {
            let secs = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            ToolExecutionResult {
                execution_id: execution_id.to_string(),
                tool_name: tool_name.to_string(),
                status: "completed".to_string(),
                output: format!("unix_timestamp={secs}"),
                requires_approval: false,
            }
        }
        "get_system_info" => ToolExecutionResult {
            execution_id: execution_id.to_string(),
            tool_name: tool_name.to_string(),
            status: "completed".to_string(),
            output: format!("os={}, arch={}", std::env::consts::OS, std::env::consts::ARCH),
            requires_approval: false,
        },
        "search_files" => {
            let dir = args.get("path").and_then(|v| v.as_str()).unwrap_or("D:\\Buddy");
            let canonical = match canonicalize_and_verify_workspace_path(dir) {
                Ok(p) => p,
                Err(err) => {
                    return ToolExecutionResult {
                        execution_id: execution_id.to_string(),
                        tool_name: tool_name.to_string(),
                        status: "denied".to_string(),
                        output: err.to_string(),
                        requires_approval: false,
                    };
                }
            };
            match std::fs::read_dir(canonical) {
                Ok(entries) => {
                    let names: Vec<String> = entries
                        .filter_map(|e| e.ok())
                        .take(50)
                        .map(|e| e.file_name().to_string_lossy().to_string())
                        .collect();
                    ToolExecutionResult {
                        execution_id: execution_id.to_string(),
                        tool_name: tool_name.to_string(),
                        status: "completed".to_string(),
                        output: names.join("\n"),
                        requires_approval: false,
                    }
                }
                Err(e) => ToolExecutionResult {
                    execution_id: execution_id.to_string(),
                    tool_name: tool_name.to_string(),
                    status: "failed".to_string(),
                    output: format!("Failed to read directory: {e}"),
                    requires_approval: false,
                },
            }
        }
        "read_file" => {
            let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
            let canonical = match canonicalize_and_verify_workspace_path(path) {
                Ok(p) => p,
                Err(err) => {
                    return ToolExecutionResult {
                        execution_id: execution_id.to_string(),
                        tool_name: tool_name.to_string(),
                        status: "denied".to_string(),
                        output: err.to_string(),
                        requires_approval: false,
                    };
                }
            };
            match std::fs::read_to_string(canonical) {
                Ok(content) => {
                    let truncated: String = content.chars().take(8192).collect();
                    ToolExecutionResult {
                        execution_id: execution_id.to_string(),
                        tool_name: tool_name.to_string(),
                        status: "completed".to_string(),
                        output: truncated,
                        requires_approval: false,
                    }
                }
                Err(e) => ToolExecutionResult {
                    execution_id: execution_id.to_string(),
                    tool_name: tool_name.to_string(),
                    status: "failed".to_string(),
                    output: format!("Failed to read file: {e}"),
                    requires_approval: false,
                },
            }
        }
        _ => ToolExecutionResult {
            execution_id: execution_id.to_string(),
            tool_name: tool_name.to_string(),
            status: "failed".to_string(),
            output: "Tool execution not implemented.".to_string(),
            requires_approval: false,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn pipeline_enforces_single_use_approval() {
        let store = ApprovalStore::new();
        let args = json!({"path": "D:\\Buddy\\Cargo.toml"});

        let res1 = execute_tool_with_approval("ex-1", "read_file", &args, None, &store, &[]);
        assert_eq!(res1.status, "approval_required");

        store.issue_approval("apr-1".into(), "read_file", "fs:read:D:\\Buddy\\Cargo.toml", 60);
        let res2 = execute_tool_with_approval("ex-2", "read_file", &args, Some("apr-1"), &store, &[]);
        assert_eq!(res2.status, "completed");

        // Replay must fail
        let res3 = execute_tool_with_approval("ex-3", "read_file", &args, Some("apr-1"), &store, &[]);
        assert_eq!(res3.status, "denied");
    }
}
