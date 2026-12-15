# BUDDY — Gap Analysis (Existing vs. Missing)

## 1. What Actually Exists Today
- **Rust Workspace**: 9 crates exist.
  - `buddy-ai`: Implemented (`OllamaClient` health/chat/stream, `GeminiClient`, `route_chat`).
  - `buddy-security`: Implemented (`ApprovalStore`, `validate_tool_call`, `canonicalize_and_verify_workspace_path`, 5 unit tests).
  - `buddy-tools`: Implemented (`list_tools`, `execute_tool` for 5 tools).
  - `buddy-core`, `buddy-memory`, `buddy-agent`, `buddy-skills`, `buddy-storage`, `buddy-voice`: **Stubs only** (`crate_name()`).
- **Tauri Backend (`apps/desktop/src-tauri/src/lib.rs`)**: Exposes `get_app_info`, `check_ollama_health`, `check_gemini_health`, `ollama_chat`, `ollama_chat_stream`, `stop_generation`, `hybrid_route_chat`, `list_available_tools`, `execute_buddy_tool`.
- **Frontend (`apps/desktop/src/`)**: 13 Control Center screens + OpenClaw-style Chat + `BuddyContext` with real Ollama streaming & simulated fallback.

## 2. Key Gaps to Close Next
1. **M4.2**: Wire `ApprovalStore` + `canonicalize_and_verify_workspace_path` into `buddy-tools` execution pipeline and Tauri commands.
2. **M4.3**: Connect frontend `ToolExecutionCard` and `PermissionApprovalCard` to real `execute_buddy_tool` IPC.
3. **M4.4**: Run `cargo test --workspace` locally with MSVC `link.exe`.
4. **M5**: Implement SQLite migrations in `buddy-storage` and memory retrieval in `buddy-memory`.
