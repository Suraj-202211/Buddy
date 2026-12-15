# BUDDY — Database V2 (SQLite Schema & Migrations)

## Implemented (M5.1)
`crates/buddy-storage` uses `rusqlite` (bundled SQLite) with `PRAGMA foreign_keys = ON` and transactional migrations tracked via `PRAGMA user_version`.

### Migration v1 (`memories` & provenance)
- `memory_sources` (`id`, `source_type`, `reference`, `created_at`)
- `memories` (`id`, `memory_type`, `status`, `content`, `source_id`, `confidence`, `project_id`, `created_at`, `updated_at`)
- `memory_tags` (`id`, `name`)
- `memory_tag_assignments` (`memory_id`, `tag_id`)

## Planned Future Migrations (M5.2–M16)
- **Identity & Behavior**: `buddy_identity`, `behavior_rules`
- **Goals & Responsibilities**: `goals`, `projects`, `responsibilities`, `responsibility_sources`
- **Tasks & Agent Runtime**: `tasks`, `task_steps`, `agent_runs`, `agent_assignments`, `agent_checkpoints`, `agent_events`
- **Automation & Monitoring**: `scheduled_jobs`, `monitoring_rules`, `monitoring_observations`
- **Computer, Apps & Security**: `computer_sessions`, `connected_apps`, `app_permissions`, `approvals`, `tool_executions`
- **Outputs & Notifications**: `deliverables`, `notifications`
