use buddy_agent::{AgentRuntime, InterventionAction, InterventionResult, RuntimeState};
use buddy_ai::{AiMode, ChatMessage, GeminiClient, OllamaClient, OllamaStatus, route_chat};
use buddy_core::BuddyIdentity;
use buddy_memory::{Memory, MemoryStatus};
use buddy_security::{
    ApprovalRecord, ApprovalStore, PermissionCheck, PermissionManager, PermissionProfile,
    PermissionSnapshot,
};
use buddy_storage::{MemoryFilter, Storage};
use buddy_tools::{
    execute_tool_with_approval, list_tools, ToolDefinition, ToolExecutionResult,
};
use serde::Serialize;
use std::sync::Mutex;
use tauri::{Emitter, State};
use tokio::sync::watch;

pub struct ActiveGenerationState {
    cancel_tx: Mutex<Option<watch::Sender<bool>>>,
}

impl Default for ActiveGenerationState {
    fn default() -> Self {
        Self {
            cancel_tx: Mutex::new(None),
        }
    }
}

#[derive(Serialize)]
pub struct AppInfo {
    name: &'static str,
    version: &'static str,
    status: &'static str,
}

#[tauri::command]
fn get_app_info() -> AppInfo {
    AppInfo {
        name: "BUDDY",
        version: env!("CARGO_PKG_VERSION"),
        status: "Core engine online (M3.3-M3.5 Ready)",
    }
}

#[tauri::command]
async fn check_ollama_health(base_url: Option<String>) -> OllamaStatus {
    OllamaClient::new(base_url).check_health().await
}

#[tauri::command]
fn check_gemini_health() -> bool {
    GeminiClient::is_configured()
}

#[tauri::command]
async fn ollama_chat(
    model: String,
    messages: Vec<ChatMessage>,
    base_url: Option<String>,
) -> Result<String, String> {
    OllamaClient::new(base_url)
        .chat(&model, &messages)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn ollama_chat_stream(
    window: tauri::Window,
    state: State<'_, ActiveGenerationState>,
    model: String,
    messages: Vec<ChatMessage>,
    base_url: Option<String>,
) -> Result<(), String> {
    let (tx, rx) = watch::channel(false);
    {
        let mut guard = state.cancel_tx.lock().map_err(|e| e.to_string())?;
        if let Some(prev) = guard.take() {
            let _ = prev.send(true);
        }
        *guard = Some(tx);
    }

    let client = OllamaClient::new(base_url);
    let res = client
        .chat_stream(&model, &messages, rx, |chunk| {
            let _ = window.emit("ai:stream:chunk", chunk);
        })
        .await;

    if let Ok(mut guard) = state.cancel_tx.lock() {
        *guard = None;
    }

    match res {
        Ok(()) => {
            let _ = window.emit("ai:stream:done", ());
            Ok(())
        }
        Err(e) => {
            let msg = e.to_string();
            let _ = window.emit("ai:stream:error", msg.clone());
            Err(msg)
        }
    }
}

#[tauri::command]
fn stop_generation(state: State<'_, ActiveGenerationState>) -> Result<(), String> {
    let mut guard = state.cancel_tx.lock().map_err(|e| e.to_string())?;
    if let Some(tx) = guard.take() {
        let _ = tx.send(true);
    }
    Ok(())
}

#[tauri::command]
async fn hybrid_route_chat(
    mode: AiMode,
    local_only: bool,
    local_model: String,
    cloud_model: String,
    messages: Vec<ChatMessage>,
) -> Result<String, String> {
    route_chat(mode, local_only, &local_model, &cloud_model, &messages)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn list_available_tools() -> Vec<ToolDefinition> {
    list_tools()
}

#[tauri::command]
fn request_tool_approval(
    store: State<'_, ApprovalStore>,
    approval_id: String,
    tool_name: String,
    scope: String,
) -> ApprovalRecord {
    store.issue_approval(approval_id, &tool_name, &scope, 300)
}

#[tauri::command]
fn execute_tool_pipeline(
    store: State<'_, ApprovalStore>,
    execution_id: String,
    tool_name: String,
    args: serde_json::Value,
    approval_id: Option<String>,
    session_approvals: Vec<String>,
) -> ToolExecutionResult {
    execute_tool_with_approval(
        &execution_id,
        &tool_name,
        &args,
        approval_id.as_deref(),
        &store,
        &session_approvals,
    )
}

#[tauri::command]
fn get_permission_state(mgr: State<'_, PermissionManager>) -> PermissionSnapshot {
    mgr.snapshot()
}

#[tauri::command]
fn set_permission_profile(
    mgr: State<'_, PermissionManager>,
    profile: PermissionProfile,
) -> PermissionSnapshot {
    mgr.set_profile(profile, "user");
    mgr.snapshot()
}

#[tauri::command]
fn toggle_emergency_pause(
    mgr: State<'_, PermissionManager>,
    paused: bool,
) -> PermissionSnapshot {
    mgr.set_emergency_pause(paused, "user");
    mgr.snapshot()
}

#[tauri::command]
fn set_tool_policy(
    mgr: State<'_, PermissionManager>,
    tool_name: String,
    policy: PermissionCheck,
) -> PermissionSnapshot {
    mgr.set_tool_policy(&tool_name, policy, "user");
    mgr.snapshot()
}

#[tauri::command]
fn add_behavior_rule(
    mgr: State<'_, PermissionManager>,
    id: String,
    instruction: String,
) -> PermissionSnapshot {
    mgr.add_behavior_rule(id, instruction, "user");
    mgr.snapshot()
}

#[tauri::command]
fn list_memories(
    storage: State<'_, Mutex<Storage>>,
    status: Option<String>,
) -> Result<Vec<Memory>, String> {
    let guard = storage.lock().map_err(|e| e.to_string())?;
    let parsed_status = status.and_then(|s| MemoryStatus::from_str(&s));
    guard
        .query_memories(&MemoryFilter {
            status: parsed_status,
            ..Default::default()
        })
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn approve_memory_candidate(
    storage: State<'_, Mutex<Storage>>,
    id: String,
    edited_content: Option<String>,
) -> Result<bool, String> {
    let guard = storage.lock().map_err(|e| e.to_string())?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    guard
        .approve_candidate(&id, edited_content.as_deref(), now)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn reject_memory_candidate(
    storage: State<'_, Mutex<Storage>>,
    id: String,
) -> Result<bool, String> {
    let guard = storage.lock().map_err(|e| e.to_string())?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    guard.reject_candidate(&id, now).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_memory_record(
    storage: State<'_, Mutex<Storage>>,
    id: String,
) -> Result<bool, String> {
    let guard = storage.lock().map_err(|e| e.to_string())?;
    guard.delete_memory(&id).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_buddy_identity(storage: State<'_, Mutex<Storage>>) -> Result<BuddyIdentity, String> {
    let guard = storage.lock().map_err(|e| e.to_string())?;
    guard.get_identity().map_err(|e| e.to_string())
}

#[tauri::command]
fn save_buddy_identity(
    storage: State<'_, Mutex<Storage>>,
    identity: BuddyIdentity,
) -> Result<BuddyIdentity, String> {
    let guard = storage.lock().map_err(|e| e.to_string())?;
    guard.upsert_identity(&identity).map_err(|e| e.to_string())?;
    guard.get_identity().map_err(|e| e.to_string())
}

#[tauri::command]
fn get_runtime_state(rt: State<'_, AgentRuntime>) -> RuntimeState {
    rt.state()
}

#[tauri::command]
fn intervene_runtime(
    rt: State<'_, AgentRuntime>,
    perms: State<'_, PermissionManager>,
    action: InterventionAction,
    task_id: Option<String>,
) -> InterventionResult {
    rt.intervene(action, task_id.as_deref(), &perms)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let db = Storage::open("D:\\Buddy\\buddy.db")
        .or_else(|_| Storage::open_in_memory())
        .expect("failed to initialize Buddy SQLite storage");

    tauri::Builder::default()
        .manage(ActiveGenerationState::default())
        .manage(ApprovalStore::default())
        .manage(PermissionManager::default())
        .manage(AgentRuntime::default())
        .manage(Mutex::new(db))
        .invoke_handler(tauri::generate_handler![
            get_app_info,
            check_ollama_health,
            check_gemini_health,
            ollama_chat,
            ollama_chat_stream,
            stop_generation,
            hybrid_route_chat,
            list_available_tools,
            request_tool_approval,
            execute_tool_pipeline,
            get_permission_state,
            set_permission_profile,
            toggle_emergency_pause,
            set_tool_policy,
            add_behavior_rule,
            list_memories,
            approve_memory_candidate,
            reject_memory_candidate,
            delete_memory_record,
            get_buddy_identity,
            save_buddy_identity,
            get_runtime_state,
            intervene_runtime
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
