# BUDDY — Architecture V2

## 1. Modular Monolith (Preserved)
All 9 existing Rust crates remain the backend foundation:
- `buddy-core`: identity, events, behavior
- `buddy-ai`: Ollama streaming, Gemini adapter, Hybrid Router (`route_chat`), capabilities, structured_output
- `buddy-memory`: consolidation, retrieval, provenance
- `buddy-agent`: supervisor, planner, orchestrator, recovery, responsibilities
- `buddy-tools`: computer, browser, connectors, handoff, tool registry
- `buddy-security`: `ApprovalStore`, `validate_tool_call`, `canonicalize_and_verify_workspace_path`, policy_engine, custom_rules
- `buddy-storage`: SQLite repositories, task_queue, event_store
- `buddy-voice`: voice_sessions, interruption, channel_bridge
- `buddy-skills`: skill_manifest, skill_permissions, skill_runtime

## 2. Tauri 2 IPC Commands (Current Baseline)
Implemented in `apps/desktop/src-tauri/src/lib.rs`:
- `get_app_info`
- `check_ollama_health`, `check_gemini_health`
- `ollama_chat`, `ollama_chat_stream`, `stop_generation`, `hybrid_route_chat`
- `list_available_tools`, `execute_buddy_tool`
