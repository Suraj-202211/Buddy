# BUDDY — UI/UX V2

## 1. Current Baseline (`apps/desktop/src/`)
- **Design System**: `#090d16` background, `#0d1421` sidebar, `#111827` surface, `#182235` elevated, `#06b6d4` primary cyan, `#3b82f6` secondary blue.
- **Persistent Shell**: `TitleBar.tsx`, `Sidebar.tsx` (grouped: `WORKSPACE`, `AUTOMATION`, `INTELLIGENCE`, `SYSTEM`), `StatusBar.tsx`, `CommandPalette.tsx` (`Ctrl+K`), `ToastContainer.tsx`.
- **OpenClaw-style Chat**: `ChatScreen.tsx`, `ChatMessage.tsx` (left/right bubbles with `B`/`U` avatars), `MessageComposer.tsx` (with Voice toggle), `ToolExecutionCard.tsx`, `PermissionApprovalCard.tsx`.

## 2. Target Dots-Parity Navigation Evolution
Existing screens will be migrated incrementally into:
- **PERSONAL**: Overview, Chat, Memory, Responsibilities
- **WORK**: Goals & Projects, Tasks, Sessions, Deliverables
- **AGENTS**: Agent Center, Background Activity, Computer, Research
- **AUTOMATION**: Schedules, Monitoring, Notifications
- **INTELLIGENCE**: Models, Skills, Connections
- **CONTROL**: Permissions, Approvals, Activity Logs, Settings
