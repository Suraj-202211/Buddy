# BUDDY M8 — Implementation-Ready Frontend Specification

## 1. Product Direction
**BUDDY** is a chat-first, agent-centred local-first Windows desktop workspace combining conversational simplicity with persistent agent activity, responsibilities, and user control.

## 2. Visual Identity & Design Tokens
- **Dark-first (Default)**: Neutral charcoal palette (`#0c0d10` background, `#14161b` surface, `#1c1f26` elevated surface, `#262a34` border, `#f3f4f6` primary text, `#9ca3af` muted text).
- **Light Theme (Complete Alternative)**: `#f8fafc` background, `#ffffff` surface, `#f1f5f9` elevated, `#e2e8f0` border, `#0f172a` primary text, `#475569` muted text.
- **Restrained Accent**: Single primary accent (`#2563eb` / `#3b82f6` in dark) used only for active states, primary actions, and attention badges.
- **No decorative clutter**: No excessive glassmorphism, particles, or background animations.

## 3. Navigation Architecture
Grouped into 3 concise sections:
- **YOUR SPACE**: `Chat` (default landing), `Projects`, `Agents`
- **YOUR WORK**: `Activity` (with live badge), `Schedules`, `Tasks`, `Inbox` (approvals & decisions)
- **INTELLIGENCE**: `Memory`, `Connections`, `Skills`, `Settings`

## 4. Frontend State & Tauri IPC Mapping
All state is backed by Rust Tauri commands (no fabricated metrics):
- **Identity & Settings**: `get_buddy_identity`, `save_buddy_identity`, `get_permission_state`, `set_permission_profile`, `toggle_emergency_pause`
- **AI & Chat**: `check_ollama_health`, `check_gemini_health`, `ollama_chat_stream`, `stop_generation`, `hybrid_route_chat`
- **Agent & Activity**: `get_runtime_state`, `intervene_runtime`, `list_available_tools`, `request_tool_approval`, `execute_tool_pipeline`
- **Memory**: `list_memories`, `approve_memory_candidate`, `reject_memory_candidate`, `delete_memory_record`

## 5. Screen-by-Screen Behavior
- **Chat**: 3-part workspace (collapsible sidebar, streaming conversation thread, adaptive right-hand context panel showing active tools, files, or research sources).
- **Activity**: Live timeline of runtime events, verification evidence (`Verified`/`Failed`/`Uncertain`), and `Pause`/`Resume`/`Cancel`/`Takeover` controls.
- **Inbox**: Pending `ApprovalStore` requests, candidate memories, and completed deliverables awaiting review.
- **Schedules & Tasks**: Recurring/one-time schedules, timezone, misfire policy, and unified pipeline task status.
- **Memory, Skills, Connections, Settings**: Full management UIs with explicit delete confirmations and honest offline/degraded states.

## 6. M8 Milestones (M8.1–M8.8)
- **M8.1**: Design system & application shell (dark/light themes, new sidebar, command palette).
- **M8.2**: Chat & conversation experience.
- **M8.3**: Agent identity & Projects workspace.
- **M8.4**: Activity & Intervention Center.
- **M8.5**: Tasks, Schedules & Inbox.
- **M8.6**: Memory, Skills & Connections.
- **M8.7**: Settings & First-run Onboarding.
- **M8.8**: Full IPC integration, accessibility & Windows packaging.
