//! buddy-storage: Local SQLite persistence with versioned migrations and memory repositories.

use buddy_agent::{
    apply_misfire_policy, AgentRole, AgentTask, BackgroundWorker, MisfirePolicy, Responsibility,
    ScheduleOccurrence, ScheduleStatus, ScheduleType, TaskCheckpoint, TaskPriority, TaskSchedule,
    TaskStatus, UnifiedPipelineRequest,
};
use buddy_core::{BehaviorRule, BuddyIdentity};
use buddy_memory::{Memory, MemoryMetadata, MemorySource, MemoryStatus, MemoryType};
use rusqlite::{params, Connection};
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("Invalid data in database: {0}")]
    InvalidData(String),
    #[error("Validation error: {0}")]
    Validation(String),
}

#[derive(Debug, Clone, Default)]
pub struct MemoryFilter {
    pub memory_type: Option<MemoryType>,
    pub status: Option<MemoryStatus>,
    pub project_id: Option<String>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
}

pub struct Storage {
    conn: Connection,
}

const MIGRATIONS: &[(i32, &str)] = &[(
    1,
    r#"
    CREATE TABLE IF NOT EXISTS memory_sources (
        id TEXT PRIMARY KEY,
        source_type TEXT NOT NULL,
        reference TEXT NOT NULL,
        created_at INTEGER NOT NULL
    );

    CREATE TABLE IF NOT EXISTS memories (
        id TEXT PRIMARY KEY,
        memory_type TEXT NOT NULL,
        status TEXT NOT NULL,
        content TEXT NOT NULL,
        source_id TEXT REFERENCES memory_sources(id) ON DELETE SET NULL,
        confidence REAL NOT NULL DEFAULT 1.0,
        project_id TEXT,
        created_at INTEGER NOT NULL,
        updated_at INTEGER NOT NULL
    );

    CREATE TABLE IF NOT EXISTS memory_tags (
        id TEXT PRIMARY KEY,
        name TEXT NOT NULL UNIQUE
    );

    CREATE TABLE IF NOT EXISTS memory_tag_assignments (
        memory_id TEXT NOT NULL REFERENCES memories(id) ON DELETE CASCADE,
        tag_id TEXT NOT NULL REFERENCES memory_tags(id) ON DELETE CASCADE,
        PRIMARY KEY (memory_id, tag_id)
    );

    CREATE INDEX IF NOT EXISTS idx_memories_type ON memories(memory_type);
    CREATE INDEX IF NOT EXISTS idx_memories_project ON memories(project_id);
    "#,
),
(
    2,
    r#"
    CREATE TABLE IF NOT EXISTS buddy_identity (
        id TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        description TEXT NOT NULL,
        communication_style TEXT NOT NULL,
        default_language TEXT NOT NULL,
        preferred_model TEXT NOT NULL,
        local_only_default INTEGER NOT NULL DEFAULT 1,
        updated_at INTEGER NOT NULL
    );

    CREATE TABLE IF NOT EXISTS behavior_rules (
        id TEXT PRIMARY KEY,
        instruction TEXT NOT NULL,
        enabled INTEGER NOT NULL DEFAULT 1,
        created_at INTEGER NOT NULL
    );
    "#,
),
(
    3,
    r#"
    CREATE TABLE IF NOT EXISTS responsibilities (
        id TEXT PRIMARY KEY,
        title TEXT NOT NULL,
        objective TEXT NOT NULL,
        project_id TEXT,
        priority TEXT NOT NULL,
        status TEXT NOT NULL,
        created_at INTEGER NOT NULL,
        updated_at INTEGER NOT NULL
    );

    CREATE TABLE IF NOT EXISTS agent_tasks (
        id TEXT PRIMARY KEY,
        responsibility_id TEXT REFERENCES responsibilities(id) ON DELETE CASCADE,
        title TEXT NOT NULL,
        status TEXT NOT NULL,
        priority TEXT NOT NULL,
        created_at INTEGER NOT NULL,
        updated_at INTEGER NOT NULL
    );

    CREATE TABLE IF NOT EXISTS task_checkpoints (
        task_id TEXT PRIMARY KEY REFERENCES agent_tasks(id) ON DELETE CASCADE,
        step_index INTEGER NOT NULL,
        state_json TEXT NOT NULL,
        updated_at INTEGER NOT NULL
    );
    "#,
),
(
    4,
    r#"
    CREATE TABLE IF NOT EXISTS task_schedules (
        id TEXT PRIMARY KEY,
        responsibility_id TEXT REFERENCES responsibilities(id) ON DELETE SET NULL,
        title TEXT NOT NULL,
        schedule_type TEXT NOT NULL,
        interval_seconds INTEGER NOT NULL DEFAULT 0,
        timezone TEXT NOT NULL,
        next_run_at INTEGER NOT NULL,
        misfire_policy TEXT NOT NULL,
        status TEXT NOT NULL,
        created_at INTEGER NOT NULL,
        updated_at INTEGER NOT NULL
    );

    CREATE TABLE IF NOT EXISTS schedule_occurrences (
        id TEXT PRIMARY KEY,
        schedule_id TEXT NOT NULL REFERENCES task_schedules(id) ON DELETE CASCADE,
        scheduled_for INTEGER NOT NULL,
        created_task_id TEXT,
        status TEXT NOT NULL,
        attempt_count INTEGER NOT NULL DEFAULT 0,
        UNIQUE(schedule_id, scheduled_for)
    );

    CREATE INDEX IF NOT EXISTS idx_schedules_due ON task_schedules(status, next_run_at);
    "#,
)];

impl Storage {
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self, StorageError> {
        let mut conn = Connection::open(path)?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        Self::run_migrations(&mut conn)?;
        Ok(Self { conn })
    }

    pub fn open_in_memory() -> Result<Self, StorageError> {
        let mut conn = Connection::open_in_memory()?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        Self::run_migrations(&mut conn)?;
        Ok(Self { conn })
    }

    pub fn user_version(&self) -> Result<i32, StorageError> {
        let v: i32 = self
            .conn
            .query_row("PRAGMA user_version;", [], |row| row.get(0))?;
        Ok(v)
    }

    fn run_migrations(conn: &mut Connection) -> Result<(), StorageError> {
        let current: i32 = conn.query_row("PRAGMA user_version;", [], |row| row.get(0))?;
        for &(version, sql) in MIGRATIONS {
            if version > current {
                let tx = conn.transaction()?;
                tx.execute_batch(sql)?;
                tx.pragma_update(None, "user_version", version)?;
                tx.commit()?;
            }
        }
        Ok(())
    }

    fn validate_memory(mem: &Memory) -> Result<(), StorageError> {
        if mem.id.trim().is_empty() {
            return Err(StorageError::Validation("Memory id cannot be empty".into()));
        }
        if mem.content.trim().is_empty() {
            return Err(StorageError::Validation("Memory content cannot be empty".into()));
        }
        if !(0.0..=1.0).contains(&mem.metadata.confidence) {
            return Err(StorageError::Validation(
                "Memory confidence must be between 0.0 and 1.0".into(),
            ));
        }
        Ok(())
    }

    pub fn insert_memory(&self, mem: &Memory) -> Result<(), StorageError> {
        Self::validate_memory(mem)?;
        self.conn.execute(
            "INSERT INTO memories (id, memory_type, status, content, source_id, confidence, project_id, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                mem.id,
                mem.memory_type.as_str(),
                mem.status.as_str(),
                mem.content,
                mem.source_id,
                mem.metadata.confidence,
                mem.metadata.project_id,
                mem.created_at as i64,
                mem.updated_at as i64,
            ],
        )?;
        Ok(())
    }

    pub fn update_memory(&self, mem: &Memory) -> Result<bool, StorageError> {
        Self::validate_memory(mem)?;
        let affected = self.conn.execute(
            "UPDATE memories
             SET memory_type = ?2, status = ?3, content = ?4, source_id = ?5, confidence = ?6, project_id = ?7, updated_at = ?8
             WHERE id = ?1",
            params![
                mem.id,
                mem.memory_type.as_str(),
                mem.status.as_str(),
                mem.content,
                mem.source_id,
                mem.metadata.confidence,
                mem.metadata.project_id,
                mem.updated_at as i64,
            ],
        )?;
        Ok(affected > 0)
    }

    pub fn get_memory(&self, id: &str) -> Result<Option<Memory>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, memory_type, status, content, source_id, confidence, project_id, created_at, updated_at
             FROM memories WHERE id = ?1",
        )?;
        let mut rows = stmt.query(params![id])?;
        if let Some(row) = rows.next()? {
            Ok(Some(Self::row_to_memory(row)?))
        } else {
            Ok(None)
        }
    }

    /// Queries memories with deterministic ordering. Defaults to Approved-only if status is None
    /// to prevent accidental retrieval of unapproved Candidate memories.
    pub fn query_memories(&self, filter: &MemoryFilter) -> Result<Vec<Memory>, StorageError> {
        let status = filter.status.unwrap_or(MemoryStatus::Approved);
        let limit = filter.limit.unwrap_or(50) as i64;
        let offset = filter.offset.unwrap_or(0) as i64;

        let mut stmt = self.conn.prepare(
            "SELECT id, memory_type, status, content, source_id, confidence, project_id, created_at, updated_at
             FROM memories
             WHERE status = ?1
               AND (?2 IS NULL OR memory_type = ?2)
               AND (?3 IS NULL OR project_id = ?3)
             ORDER BY updated_at DESC, id ASC
             LIMIT ?4 OFFSET ?5",
        )?;

        let mt_str = filter.memory_type.map(|m| m.as_str().to_string());
        let rows = stmt.query_map(
            params![status.as_str(), mt_str, filter.project_id, limit, offset],
            Self::row_to_memory_sqlite,
        )?;

        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    fn row_to_memory_sqlite(row: &rusqlite::Row<'_>) -> rusqlite::Result<Memory> {
        let mt_str: String = row.get(1)?;
        let st_str: String = row.get(2)?;
        let memory_type = MemoryType::from_str(&mt_str).unwrap_or(MemoryType::Working);
        let status = MemoryStatus::from_str(&st_str).unwrap_or(MemoryStatus::Candidate);
        Ok(Memory {
            id: row.get(0)?,
            memory_type,
            status,
            content: row.get(3)?,
            source_id: row.get(4)?,
            metadata: MemoryMetadata {
                confidence: row.get(5)?,
                project_id: row.get(6)?,
                task_id: None,
            },
            created_at: row.get::<_, i64>(7)? as u64,
            updated_at: row.get::<_, i64>(8)? as u64,
        })
    }

    fn row_to_memory(row: &rusqlite::Row<'_>) -> Result<Memory, StorageError> {
        let mt_str: String = row.get(1)?;
        let st_str: String = row.get(2)?;
        let memory_type = MemoryType::from_str(&mt_str)
            .ok_or_else(|| StorageError::InvalidData(format!("unknown memory_type: {mt_str}")))?;
        let status = MemoryStatus::from_str(&st_str)
            .ok_or_else(|| StorageError::InvalidData(format!("unknown status: {st_str}")))?;
        Ok(Memory {
            id: row.get(0)?,
            memory_type,
            status,
            content: row.get(3)?,
            source_id: row.get(4)?,
            metadata: MemoryMetadata {
                confidence: row.get(5)?,
                project_id: row.get(6)?,
                task_id: None,
            },
            created_at: row.get::<_, i64>(7)? as u64,
            updated_at: row.get::<_, i64>(8)? as u64,
        })
    }

    pub fn delete_memory(&self, id: &str) -> Result<bool, StorageError> {
        let affected = self
            .conn
            .execute("DELETE FROM memories WHERE id = ?1", params![id])?;
        Ok(affected > 0)
    }

    pub fn approve_candidate(
        &self,
        id: &str,
        edited_content: Option<&str>,
        now: u64,
    ) -> Result<bool, StorageError> {
        let affected = if let Some(content) = edited_content {
            if content.trim().is_empty() {
                return Err(StorageError::Validation("Memory content cannot be empty".into()));
            }
            self.conn.execute(
                "UPDATE memories SET status = 'approved', content = ?2, updated_at = ?3
                 WHERE id = ?1 AND status = 'candidate'",
                params![id, content, now as i64],
            )?
        } else {
            self.conn.execute(
                "UPDATE memories SET status = 'approved', updated_at = ?2
                 WHERE id = ?1 AND status = 'candidate'",
                params![id, now as i64],
            )?
        };
        Ok(affected > 0)
    }

    pub fn reject_candidate(&self, id: &str, now: u64) -> Result<bool, StorageError> {
        let affected = self.conn.execute(
            "UPDATE memories SET status = 'disabled', updated_at = ?2
             WHERE id = ?1 AND status = 'candidate'",
            params![id, now as i64],
        )?;
        Ok(affected > 0)
    }

    // --- MemorySourceRepository ---
    pub fn insert_source(&self, src: &MemorySource) -> Result<(), StorageError> {
        if src.id.trim().is_empty() {
            return Err(StorageError::Validation("Source id cannot be empty".into()));
        }
        self.conn.execute(
            "INSERT INTO memory_sources (id, source_type, reference, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![src.id, src.source_type, src.reference, src.created_at as i64],
        )?;
        Ok(())
    }

    pub fn get_source(&self, id: &str) -> Result<Option<MemorySource>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, source_type, reference, created_at FROM memory_sources WHERE id = ?1",
        )?;
        let mut rows = stmt.query(params![id])?;
        if let Some(row) = rows.next()? {
            Ok(Some(MemorySource {
                id: row.get(0)?,
                source_type: row.get(1)?,
                reference: row.get(2)?,
                created_at: row.get::<_, i64>(3)? as u64,
            }))
        } else {
            Ok(None)
        }
    }

    // --- MemoryTagRepository ---
    pub fn create_tag(&self, id: &str, name: &str) -> Result<(), StorageError> {
        if id.trim().is_empty() || name.trim().is_empty() {
            return Err(StorageError::Validation("Tag id and name cannot be empty".into()));
        }
        self.conn.execute(
            "INSERT INTO memory_tags (id, name) VALUES (?1, ?2)",
            params![id, name],
        )?;
        Ok(())
    }

    pub fn assign_tag(&self, memory_id: &str, tag_id: &str) -> Result<(), StorageError> {
        self.conn.execute(
            "INSERT OR IGNORE INTO memory_tag_assignments (memory_id, tag_id) VALUES (?1, ?2)",
            params![memory_id, tag_id],
        )?;
        Ok(())
    }

    pub fn remove_tag(&self, memory_id: &str, tag_id: &str) -> Result<bool, StorageError> {
        let affected = self.conn.execute(
            "DELETE FROM memory_tag_assignments WHERE memory_id = ?1 AND tag_id = ?2",
            params![memory_id, tag_id],
        )?;
        Ok(affected > 0)
    }

    pub fn get_tags_for_memory(&self, memory_id: &str) -> Result<Vec<String>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT t.name FROM memory_tags t
             INNER JOIN memory_tag_assignments a ON a.tag_id = t.id
             WHERE a.memory_id = ?1
             ORDER BY t.name ASC",
        )?;
        let rows = stmt.query_map(params![memory_id], |r| r.get(0))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    // --- BuddyIdentity & BehaviorRules (M6.1) ---
    pub fn upsert_identity(&self, id: &BuddyIdentity) -> Result<(), StorageError> {
        if id.name.trim().is_empty() {
            return Err(StorageError::Validation("Identity name cannot be empty".into()));
        }
        self.conn.execute(
            "INSERT INTO buddy_identity (id, name, description, communication_style, default_language, preferred_model, local_only_default, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(id) DO UPDATE SET
               name = excluded.name,
               description = excluded.description,
               communication_style = excluded.communication_style,
               default_language = excluded.default_language,
               preferred_model = excluded.preferred_model,
               local_only_default = excluded.local_only_default,
               updated_at = excluded.updated_at",
            params![
                id.id,
                id.name,
                id.description,
                id.communication_style,
                id.default_language,
                id.preferred_model,
                if id.local_only_default { 1i64 } else { 0i64 },
                id.updated_at as i64,
            ],
        )?;
        Ok(())
    }

    pub fn get_identity(&self) -> Result<BuddyIdentity, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, description, communication_style, default_language, preferred_model, local_only_default, updated_at
             FROM buddy_identity WHERE id = 'primary'",
        )?;
        let mut rows = stmt.query([])?;
        if let Some(row) = rows.next()? {
            Ok(BuddyIdentity {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                communication_style: row.get(3)?,
                default_language: row.get(4)?,
                preferred_model: row.get(5)?,
                local_only_default: row.get::<_, i64>(6)? != 0,
                updated_at: row.get::<_, i64>(7)? as u64,
            })
        } else {
            Ok(BuddyIdentity::default())
        }
    }

    pub fn upsert_behavior_rule(&self, rule: &BehaviorRule) -> Result<(), StorageError> {
        if rule.id.trim().is_empty() || rule.instruction.trim().is_empty() {
            return Err(StorageError::Validation("BehaviorRule id and instruction cannot be empty".into()));
        }
        self.conn.execute(
            "INSERT INTO behavior_rules (id, instruction, enabled, created_at)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET
               instruction = excluded.instruction,
               enabled = excluded.enabled",
            params![
                rule.id,
                rule.instruction,
                if rule.enabled { 1i64 } else { 0i64 },
                rule.created_at as i64,
            ],
        )?;
        Ok(())
    }

    pub fn list_behavior_rules(&self) -> Result<Vec<BehaviorRule>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, instruction, enabled, created_at FROM behavior_rules ORDER BY created_at ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(BehaviorRule {
                id: row.get(0)?,
                instruction: row.get(1)?,
                enabled: row.get::<_, i64>(2)? != 0,
                created_at: row.get::<_, i64>(3)? as u64,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    // --- Responsibilities, Tasks & Checkpoints (M6.2) ---
    pub fn upsert_responsibility(&self, r: &Responsibility) -> Result<(), StorageError> {
        if r.id.trim().is_empty() || r.title.trim().is_empty() {
            return Err(StorageError::Validation("Responsibility id and title cannot be empty".into()));
        }
        self.conn.execute(
            "INSERT INTO responsibilities (id, title, objective, project_id, priority, status, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(id) DO UPDATE SET
               title = excluded.title,
               objective = excluded.objective,
               project_id = excluded.project_id,
               priority = excluded.priority,
               status = excluded.status,
               updated_at = excluded.updated_at",
            params![
                r.id,
                r.title,
                r.objective,
                r.project_id,
                r.priority.as_str(),
                r.status.as_str(),
                r.created_at as i64,
                r.updated_at as i64,
            ],
        )?;
        Ok(())
    }

    pub fn upsert_task(&self, t: &AgentTask) -> Result<(), StorageError> {
        if t.id.trim().is_empty() || t.title.trim().is_empty() {
            return Err(StorageError::Validation("Task id and title cannot be empty".into()));
        }
        self.conn.execute(
            "INSERT INTO agent_tasks (id, responsibility_id, title, status, priority, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(id) DO UPDATE SET
               title = excluded.title,
               status = excluded.status,
               priority = excluded.priority,
               updated_at = excluded.updated_at",
            params![
                t.id,
                t.responsibility_id,
                t.title,
                t.status.as_str(),
                t.priority.as_str(),
                t.created_at as i64,
                t.updated_at as i64,
            ],
        )?;
        Ok(())
    }

    pub fn list_tasks_by_responsibility(&self, resp_id: &str) -> Result<Vec<AgentTask>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, responsibility_id, title, status, priority, created_at, updated_at
             FROM agent_tasks WHERE responsibility_id = ?1 ORDER BY created_at ASC",
        )?;
        let rows = stmt.query_map(params![resp_id], |row| {
            let st: String = row.get(3)?;
            let pr: String = row.get(4)?;
            Ok(AgentTask {
                id: row.get(0)?,
                responsibility_id: row.get(1)?,
                title: row.get(2)?,
                status: TaskStatus::from_str(&st).unwrap_or(TaskStatus::Pending),
                priority: TaskPriority::from_str(&pr).unwrap_or(TaskPriority::Medium),
                created_at: row.get::<_, i64>(5)? as u64,
                updated_at: row.get::<_, i64>(6)? as u64,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn save_checkpoint(&self, cp: &TaskCheckpoint) -> Result<(), StorageError> {
        self.conn.execute(
            "INSERT INTO task_checkpoints (task_id, step_index, state_json, updated_at)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(task_id) DO UPDATE SET
               step_index = excluded.step_index,
               state_json = excluded.state_json,
               updated_at = excluded.updated_at",
            params![cp.task_id, cp.step_index as i64, cp.state_json, cp.updated_at as i64],
        )?;
        Ok(())
    }

    pub fn get_checkpoint(&self, task_id: &str) -> Result<Option<TaskCheckpoint>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT task_id, step_index, state_json, updated_at FROM task_checkpoints WHERE task_id = ?1",
        )?;
        let mut rows = stmt.query(params![task_id])?;
        if let Some(row) = rows.next()? {
            Ok(Some(TaskCheckpoint {
                task_id: row.get(0)?,
                step_index: row.get::<_, i64>(1)? as u32,
                state_json: row.get(2)?,
                updated_at: row.get::<_, i64>(3)? as u64,
            }))
        } else {
            Ok(None)
        }
    }

    // --- Task Schedules & Occurrences (M7.7) ---
    pub fn upsert_schedule(&self, s: &TaskSchedule) -> Result<(), StorageError> {
        buddy_agent::validate_schedule(s)
            .map_err(|e| StorageError::Validation(e.to_string()))?;
        self.conn.execute(
            "INSERT INTO task_schedules (id, responsibility_id, title, schedule_type, interval_seconds, timezone, next_run_at, misfire_policy, status, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT(id) DO UPDATE SET
               title = excluded.title,
               schedule_type = excluded.schedule_type,
               interval_seconds = excluded.interval_seconds,
               timezone = excluded.timezone,
               next_run_at = excluded.next_run_at,
               misfire_policy = excluded.misfire_policy,
               status = excluded.status,
               updated_at = excluded.updated_at",
            params![
                s.id,
                s.responsibility_id,
                s.title,
                s.schedule_type.as_str(),
                s.interval_seconds as i64,
                s.timezone,
                s.next_run_at as i64,
                s.misfire_policy.as_str(),
                s.status.as_str(),
                s.created_at as i64,
                s.updated_at as i64,
            ],
        )?;
        Ok(())
    }

    pub fn list_due_schedules(&self, now_utc: u64) -> Result<Vec<TaskSchedule>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, responsibility_id, title, schedule_type, interval_seconds, timezone, next_run_at, misfire_policy, status, created_at, updated_at
             FROM task_schedules
             WHERE status = 'active' AND next_run_at <= ?1
             ORDER BY next_run_at ASC",
        )?;
        let rows = stmt.query_map(params![now_utc as i64], |row| {
            let st_s: String = row.get(3)?;
            let mp_s: String = row.get(7)?;
            let status_s: String = row.get(8)?;
            Ok(TaskSchedule {
                id: row.get(0)?,
                responsibility_id: row.get(1)?,
                title: row.get(2)?,
                schedule_type: ScheduleType::from_str(&st_s).unwrap_or(ScheduleType::Once),
                interval_seconds: row.get::<_, i64>(4)? as u64,
                timezone: row.get(5)?,
                next_run_at: row.get::<_, i64>(6)? as u64,
                misfire_policy: MisfirePolicy::from_str(&mp_s).unwrap_or(MisfirePolicy::RunOnce),
                status: ScheduleStatus::from_str(&status_s).unwrap_or(ScheduleStatus::Active),
                created_at: row.get::<_, i64>(9)? as u64,
                updated_at: row.get::<_, i64>(10)? as u64,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn record_occurrence_and_advance(
        &mut self,
        occ: &ScheduleOccurrence,
        next_run_at: Option<u64>,
        new_status: ScheduleStatus,
    ) -> Result<(), StorageError> {
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO schedule_occurrences (id, schedule_id, scheduled_for, created_task_id, status, attempt_count)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                occ.id,
                occ.schedule_id,
                occ.scheduled_for as i64,
                occ.created_task_id,
                occ.status,
                occ.attempt_count as i64,
            ],
        )?;
        let affected = tx.execute(
            "UPDATE task_schedules SET next_run_at = ?2, status = ?3, updated_at = ?4
             WHERE id = ?1 AND status = 'active' AND next_run_at = ?5",
            params![
                occ.schedule_id,
                next_run_at.unwrap_or(occ.scheduled_for) as i64,
                new_status.as_str(),
                occ.scheduled_for as i64,
                occ.scheduled_for as i64,
            ],
        )?;
        if affected != 1 {
            return Err(StorageError::Validation(
                "Schedule advancement failed: concurrent modification or inactive schedule".into(),
            ));
        }
        tx.commit()?;
        Ok(())
    }

    /// M7.7.5: Recovers pending occurrences and dispatches due schedules into BackgroundWorker.
    pub fn run_scheduler_tick(
        &mut self,
        now_utc: u64,
        worker: &BackgroundWorker,
    ) -> Result<usize, StorageError> {
        let mut enqueued = 0usize;

        for occ in self.list_pending_occurrences()? {
            let task_id = occ
                .created_task_id
                .clone()
                .unwrap_or_else(|| format!("task-{}", occ.id));
            let req = UnifiedPipelineRequest {
                task_id: task_id.clone(),
                role: AgentRole::Research,
                parent_read_only: true,
                query: "scheduled".into(),
                project_id: None,
                tool_name: "get_current_time".into(),
                tool_args: serde_json::json!({}),
                approval_id: None,
                session_approvals: vec![],
            };
            if self.mark_occurrence_enqueued(&occ.id, &task_id)? {
                if worker.enqueue(req).is_ok() {
                    enqueued += 1;
                }
            }
        }

        for sched in self.list_due_schedules(now_utc)? {
            let (should_fire, next_run) = apply_misfire_policy(&sched, now_utc);
            let new_status = if sched.schedule_type == ScheduleType::Once {
                ScheduleStatus::Completed
            } else {
                ScheduleStatus::Active
            };
            let occ_id = format!("occ-{}-{}", sched.id, sched.next_run_at);
            let task_id = format!("task-{}-{}", sched.id, sched.next_run_at);
            let occ = ScheduleOccurrence {
                id: occ_id.clone(),
                schedule_id: sched.id.clone(),
                scheduled_for: sched.next_run_at,
                created_task_id: Some(task_id.clone()),
                status: if should_fire { "pending" } else { "skipped" }.into(),
                attempt_count: 0,
            };
            let task = AgentTask {
                id: task_id.clone(),
                responsibility_id: sched.responsibility_id.clone(),
                title: sched.title.clone(),
                status: TaskStatus::Pending,
                priority: TaskPriority::Medium,
                created_at: now_utc,
                updated_at: now_utc,
            };
            self.record_occurrence_with_task_and_advance(&occ, &task, next_run, new_status)?;
            if should_fire {
                let req = UnifiedPipelineRequest {
                    task_id: task_id.clone(),
                    role: AgentRole::Research,
                    parent_read_only: true,
                    query: sched.title.clone(),
                    project_id: None,
                    tool_name: "get_current_time".into(),
                    tool_args: serde_json::json!({}),
                    approval_id: None,
                    session_approvals: vec![],
                };
                if self.mark_occurrence_enqueued(&occ_id, &task_id)? {
                    if worker.enqueue(req).is_ok() {
                        enqueued += 1;
                    }
                }
            }
        }

        Ok(enqueued)
    }

    /// M7.7.3 / M7.7.7: Recovers `pending` and undispatched `enqueued` occurrences after a crash/restart.
    pub fn list_pending_occurrences(&self) -> Result<Vec<ScheduleOccurrence>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, schedule_id, scheduled_for, created_task_id, status, attempt_count
             FROM schedule_occurrences WHERE status IN ('pending', 'enqueued') ORDER BY scheduled_for ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(ScheduleOccurrence {
                id: row.get(0)?,
                schedule_id: row.get(1)?,
                scheduled_for: row.get::<_, i64>(2)? as u64,
                created_task_id: row.get(3)?,
                status: row.get(4)?,
                attempt_count: row.get::<_, i64>(5)? as u32,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    /// M7.7.3: Idempotently transitions a `pending` occurrence to `enqueued` with its task ID.
    pub fn mark_occurrence_enqueued(&self, occ_id: &str, task_id: &str) -> Result<bool, StorageError> {
        let affected = self.conn.execute(
            "UPDATE schedule_occurrences
             SET status = 'enqueued', created_task_id = ?2
             WHERE id = ?1 AND status = 'pending'",
            params![occ_id, task_id],
        )?;
        Ok(affected > 0)
    }

    /// M7.7.4: Atomically creates the AgentTask, records the ScheduleOccurrence, and advances the schedule.
    pub fn record_occurrence_with_task_and_advance(
        &mut self,
        occ: &ScheduleOccurrence,
        task: &AgentTask,
        next_run_at: Option<u64>,
        new_status: ScheduleStatus,
    ) -> Result<(), StorageError> {
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO agent_tasks (id, responsibility_id, title, status, priority, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                task.id,
                task.responsibility_id,
                task.title,
                task.status.as_str(),
                task.priority.as_str(),
                task.created_at as i64,
                task.updated_at as i64,
            ],
        )?;
        tx.execute(
            "INSERT INTO schedule_occurrences (id, schedule_id, scheduled_for, created_task_id, status, attempt_count)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                occ.id,
                occ.schedule_id,
                occ.scheduled_for as i64,
                Some(task.id.clone()),
                occ.status,
                occ.attempt_count as i64,
            ],
        )?;
        let affected = tx.execute(
            "UPDATE task_schedules SET next_run_at = ?2, status = ?3, updated_at = ?4
             WHERE id = ?1 AND status = 'active' AND next_run_at = ?5",
            params![
                occ.schedule_id,
                next_run_at.unwrap_or(occ.scheduled_for) as i64,
                new_status.as_str(),
                occ.scheduled_for as i64,
                occ.scheduled_for as i64,
            ],
        )?;
        if affected != 1 {
            return Err(StorageError::Validation(
                "Schedule advancement failed: concurrent modification or inactive schedule".into(),
            ));
        }
        tx.commit()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_db_initializes_and_is_idempotent() {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        Storage::run_migrations(&mut conn).unwrap();
        let v1: i32 = conn.query_row("PRAGMA user_version;", [], |r| r.get(0)).unwrap();
        assert_eq!(v1, 4);
        Storage::run_migrations(&mut conn).unwrap();
        let v2: i32 = conn.query_row("PRAGMA user_version;", [], |r| r.get(0)).unwrap();
        assert_eq!(v2, 4);
    }

    #[test]
    fn memory_crud_round_trip_and_foreign_key_enforcement() {
        let storage = Storage::open_in_memory().unwrap();
        let mem = Memory {
            id: "mem-1".into(),
            memory_type: MemoryType::Personal,
            status: MemoryStatus::Approved,
            content: "User prefers local-only mode".into(),
            source_id: None,
            metadata: MemoryMetadata {
                confidence: 0.95,
                project_id: None,
                task_id: None,
            },
            created_at: 1000,
            updated_at: 1000,
        };
        storage.insert_memory(&mem).unwrap();
        let loaded = storage.get_memory("mem-1").unwrap().unwrap();
        assert_eq!(loaded.content, "User prefers local-only mode");

        let bad_mem = Memory {
            id: "mem-bad".into(),
            source_id: Some("nonexistent-src".into()),
            ..mem
        };
        assert!(storage.insert_memory(&bad_mem).is_err());

        assert!(storage.delete_memory("mem-1").unwrap());
        assert!(storage.get_memory("mem-1").unwrap().is_none());
    }

    #[test]
    fn query_isolates_candidates_and_supports_tags_and_sources() {
        let storage = Storage::open_in_memory().unwrap();
        storage
            .insert_source(&MemorySource {
                id: "src-1".into(),
                source_type: "chat".into(),
                reference: "session-main".into(),
                created_at: 1000,
            })
            .unwrap();

        storage
            .insert_memory(&Memory {
                id: "m-approved".into(),
                memory_type: MemoryType::Project,
                status: MemoryStatus::Approved,
                content: "Buddy uses Tauri 2".into(),
                source_id: Some("src-1".into()),
                metadata: MemoryMetadata {
                    confidence: 1.0,
                    project_id: Some("buddy".into()),
                    task_id: None,
                },
                created_at: 1000,
                updated_at: 1001,
            })
            .unwrap();

        storage
            .insert_memory(&Memory {
                id: "m-cand".into(),
                memory_type: MemoryType::Project,
                status: MemoryStatus::Candidate,
                content: "Unapproved candidate".into(),
                source_id: None,
                metadata: MemoryMetadata {
                    confidence: 0.5,
                    project_id: Some("buddy".into()),
                    task_id: None,
                },
                created_at: 1000,
                updated_at: 1002,
            })
            .unwrap();

        let approved = storage.query_memories(&MemoryFilter::default()).unwrap();
        assert_eq!(approved.len(), 1);
        assert_eq!(approved[0].id, "m-approved");

        storage.create_tag("tag-1", "architecture").unwrap();
        storage.assign_tag("m-approved", "tag-1").unwrap();
        storage.assign_tag("m-approved", "tag-1").unwrap(); // idempotent
        assert_eq!(storage.get_tags_for_memory("m-approved").unwrap(), vec!["architecture"]);
        assert!(storage.remove_tag("m-approved", "tag-1").unwrap());
        assert!(storage.get_tags_for_memory("m-approved").unwrap().is_empty());
    }

    #[test]
    fn candidate_extraction_and_approval_lifecycle() {
        let storage = Storage::open_in_memory().unwrap();
        let candidates = buddy_memory::extract_memory_candidates(
            "I prefer local AI models.\nI prefer local AI models.\nJust a normal chat line.",
            None,
            None,
            2000,
        );
        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].status, MemoryStatus::Candidate);

        storage.insert_memory(&candidates[0]).unwrap();
        // Not returned by default approved query
        assert!(storage.query_memories(&MemoryFilter::default()).unwrap().is_empty());

        // Approve with edit
        assert!(storage
            .approve_candidate(&candidates[0].id, Some("User prefers local Ollama models"), 2001)
            .unwrap());

        let approved = storage.query_memories(&MemoryFilter::default()).unwrap();
        assert_eq!(approved.len(), 1);
        assert_eq!(approved[0].content, "User prefers local Ollama models");
    }

    #[test]
    fn cannot_reapprove_or_reject_non_candidate() {
        let storage = Storage::open_in_memory().unwrap();
        let cand = buddy_memory::extract_memory_candidates("I prefer Rust", None, None, 100);
        storage.insert_memory(&cand[0]).unwrap();
        assert!(storage.approve_candidate(&cand[0].id, None, 101).unwrap());
        // Replay approve or reject on already-approved record must return false
        assert!(!storage.approve_candidate(&cand[0].id, None, 102).unwrap());
        assert!(!storage.reject_candidate(&cand[0].id, 103).unwrap());
    }

    #[test]
    fn end_to_end_memory_privacy_and_restart_persistence() {
        let db_path = std::env::temp_dir().join(format!("buddy_m58_test_{}.db", std::process::id()));
        let _ = std::fs::remove_file(&db_path);

        {
            let storage = Storage::open(&db_path).unwrap();
            let cands = buddy_memory::extract_memory_candidates(
                "My project uses Tauri 2",
                Some("buddy"),
                None,
                500,
            );
            storage.insert_memory(&cands[0]).unwrap();
            assert!(storage.query_memories(&MemoryFilter::default()).unwrap().is_empty());
            assert!(storage.approve_candidate(&cands[0].id, None, 501).unwrap());
        }

        // Reopen DB to simulate app restart
        {
            let storage = Storage::open(&db_path).unwrap();
            let approved = storage.query_memories(&MemoryFilter::default()).unwrap();
            assert_eq!(approved.len(), 1);
            assert!(storage.delete_memory(&approved[0].id).unwrap());
            assert!(storage.query_memories(&MemoryFilter::default()).unwrap().is_empty());
        }

        let _ = std::fs::remove_file(&db_path);
    }

    #[test]
    fn identity_and_behavior_rules_persist() {
        let storage = Storage::open_in_memory().unwrap();
        assert_eq!(storage.user_version().unwrap(), 4);

        let mut id = BuddyIdentity::default();
        id.communication_style = "technical".into();
        id.updated_at = 999;
        storage.upsert_identity(&id).unwrap();
        assert_eq!(storage.get_identity().unwrap().communication_style, "technical");

        storage
            .upsert_behavior_rule(&BehaviorRule {
                id: "br-1".into(),
                instruction: "Always use local AI first".into(),
                enabled: true,
                created_at: 1000,
            })
            .unwrap();
        let rules = storage.list_behavior_rules().unwrap();
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].instruction, "Always use local AI first");
    }

    #[test]
    fn responsibility_task_and_checkpoint_persist() {
        let storage = Storage::open_in_memory().unwrap();
        assert_eq!(storage.user_version().unwrap(), 4);

        storage
            .upsert_responsibility(&Responsibility {
                id: "resp-1".into(),
                title: "Maintain Buddy".into(),
                objective: "Keep workspace green".into(),
                project_id: Some("buddy".into()),
                priority: TaskPriority::High,
                status: TaskStatus::Active,
                created_at: 100,
                updated_at: 100,
            })
            .unwrap();

        storage
            .upsert_task(&AgentTask {
                id: "task-1".into(),
                responsibility_id: Some("resp-1".into()),
                title: "Run cargo test".into(),
                status: TaskStatus::Active,
                priority: TaskPriority::High,
                created_at: 101,
                updated_at: 101,
            })
            .unwrap();

        storage
            .save_checkpoint(&TaskCheckpoint {
                task_id: "task-1".into(),
                step_index: 2,
                state_json: "{\"step\":\"verified\"}".into(),
                updated_at: 102,
            })
            .unwrap();

        let tasks = storage.list_tasks_by_responsibility("resp-1").unwrap();
        assert_eq!(tasks.len(), 1);
        let cp = storage.get_checkpoint("task-1").unwrap().unwrap();
        assert_eq!(cp.step_index, 2);
    }

    #[test]
    fn schedule_and_unique_occurrence_persist() {
        let mut storage = Storage::open_in_memory().unwrap();
        assert_eq!(storage.user_version().unwrap(), 4);

        let sched = TaskSchedule {
            id: "sch-1".into(),
            responsibility_id: None,
            title: "Daily summary".into(),
            schedule_type: ScheduleType::Daily,
            interval_seconds: 86400,
            timezone: "Asia/Kolkata".into(),
            next_run_at: 1000,
            misfire_policy: MisfirePolicy::RunOnce,
            status: ScheduleStatus::Active,
            created_at: 900,
            updated_at: 900,
        };
        storage.upsert_schedule(&sched).unwrap();
        assert_eq!(storage.list_due_schedules(1000).unwrap().len(), 1);

        let occ = ScheduleOccurrence {
            id: "occ-1".into(),
            schedule_id: "sch-1".into(),
            scheduled_for: 1000,
            created_task_id: Some("task-sch-1".into()),
            status: "pending".into(),
            attempt_count: 0,
        };
        storage
            .record_occurrence_and_advance(&occ, Some(87400), ScheduleStatus::Active)
            .unwrap();

        // Duplicate (schedule_id, scheduled_for) must fail
        let dup_occ = ScheduleOccurrence { id: "occ-dup".into(), ..occ };
        assert!(storage
            .record_occurrence_and_advance(&dup_occ, Some(87400), ScheduleStatus::Active)
            .is_err());

        // No longer due at 1000
        assert!(storage.list_due_schedules(1000).unwrap().is_empty());
    }

    #[test]
    fn pending_occurrence_recovers_and_marks_enqueued() {
        let mut storage = Storage::open_in_memory().unwrap();
        storage
            .upsert_schedule(&TaskSchedule {
                id: "sch-rec".into(),
                responsibility_id: None,
                title: "Recoverable".into(),
                schedule_type: ScheduleType::Once,
                interval_seconds: 0,
                timezone: "UTC".into(),
                next_run_at: 500,
                misfire_policy: MisfirePolicy::RunOnce,
                status: ScheduleStatus::Active,
                created_at: 400,
                updated_at: 400,
            })
            .unwrap();

        let occ = ScheduleOccurrence {
            id: "occ-rec".into(),
            schedule_id: "sch-rec".into(),
            scheduled_for: 500,
            created_task_id: None,
            status: "pending".into(),
            attempt_count: 0,
        };
        storage
            .record_occurrence_and_advance(&occ, None, ScheduleStatus::Completed)
            .unwrap();

        let pending = storage.list_pending_occurrences().unwrap();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].id, "occ-rec");

        // Idempotent transition: succeeds once, second call returns false
        assert!(storage.mark_occurrence_enqueued("occ-rec", "task-rec-1").unwrap());
        assert!(!storage.mark_occurrence_enqueued("occ-rec", "task-rec-2").unwrap());
        // Still recoverable until completed/running
        assert_eq!(storage.list_pending_occurrences().unwrap().len(), 1);
    }

    #[test]
    fn atomic_occurrence_and_task_creation_prevents_duplicates() {
        let mut storage = Storage::open_in_memory().unwrap();
        storage
            .upsert_schedule(&TaskSchedule {
                id: "sch-atom".into(),
                responsibility_id: None,
                title: "Atomic".into(),
                schedule_type: ScheduleType::Interval,
                interval_seconds: 60,
                timezone: "UTC".into(),
                next_run_at: 100,
                misfire_policy: MisfirePolicy::RunOnce,
                status: ScheduleStatus::Active,
                created_at: 50,
                updated_at: 50,
            })
            .unwrap();

        let occ = ScheduleOccurrence {
            id: "occ-atom-1".into(),
            schedule_id: "sch-atom".into(),
            scheduled_for: 100,
            created_task_id: Some("task-atom-1".into()),
            status: "pending".into(),
            attempt_count: 0,
        };
        let task = AgentTask {
            id: "task-atom-1".into(),
            responsibility_id: None,
            title: "Atomic task".into(),
            status: TaskStatus::Pending,
            priority: TaskPriority::Medium,
            created_at: 100,
            updated_at: 100,
        };

        storage
            .record_occurrence_with_task_and_advance(&occ, &task, Some(160), ScheduleStatus::Active)
            .unwrap();

        // Duplicate attempt must fail atomically
        let occ2 = ScheduleOccurrence { id: "occ-atom-2".into(), ..occ };
        let task2 = AgentTask { id: "task-atom-2".into(), ..task };
        assert!(storage
            .record_occurrence_with_task_and_advance(&occ2, &task2, Some(160), ScheduleStatus::Active)
            .is_err());
    }

    #[test]
    fn scheduler_tick_recovers_and_enqueues_through_unified_pipeline() {
        let mut storage = Storage::open_in_memory().unwrap();
        let worker = BackgroundWorker::new(16);
        let rt = buddy_agent::AgentRuntime::new();
        let orch = buddy_agent::AgentOrchestrator::default();
        let perms = buddy_security::PermissionManager::new();
        let store = buddy_security::ApprovalStore::new();

        storage
            .upsert_schedule(&TaskSchedule {
                id: "sch-tick".into(),
                responsibility_id: None,
                title: "Tick test".into(),
                schedule_type: ScheduleType::Once,
                interval_seconds: 0,
                timezone: "UTC".into(),
                next_run_at: 100,
                misfire_policy: MisfirePolicy::RunOnce,
                status: ScheduleStatus::Active,
                created_at: 50,
                updated_at: 50,
            })
            .unwrap();

        let count = storage.run_scheduler_tick(150, &worker).unwrap();
        assert_eq!(count, 1);
        assert_eq!(worker.pending_count(), 1);

        let outcome = worker.process_next(&rt, &orch, &perms, &store, vec![]).unwrap().unwrap();
        assert_eq!(outcome.tool_result.status, "completed");
    }

    #[test]
    fn file_backed_scheduler_restart_recovery_and_no_duplicates() {
        let db_path = std::env::temp_dir().join(format!("buddy_m776_test_{}.db", std::process::id()));
        let _ = std::fs::remove_file(&db_path);

        // Process 1: schedule becomes due and occurrence is persisted as `pending`, then crashes
        {
            let mut storage = Storage::open(&db_path).unwrap();
            storage
                .upsert_schedule(&TaskSchedule {
                    id: "sch-crash".into(),
                    responsibility_id: None,
                    title: "Crash recovery".into(),
                    schedule_type: ScheduleType::Once,
                    interval_seconds: 0,
                    timezone: "UTC".into(),
                    next_run_at: 100,
                    misfire_policy: MisfirePolicy::RunOnce,
                    status: ScheduleStatus::Active,
                    created_at: 50,
                    updated_at: 50,
                })
                .unwrap();

            let occ = ScheduleOccurrence {
                id: "occ-crash-1".into(),
                schedule_id: "sch-crash".into(),
                scheduled_for: 100,
                created_task_id: Some("task-crash-1".into()),
                status: "pending".into(),
                attempt_count: 0,
            };
            let task = AgentTask {
                id: "task-crash-1".into(),
                responsibility_id: None,
                title: "Crash recovery".into(),
                status: TaskStatus::Pending,
                priority: TaskPriority::Medium,
                created_at: 100,
                updated_at: 100,
            };
            storage
                .record_occurrence_with_task_and_advance(&occ, &task, None, ScheduleStatus::Completed)
                .unwrap();
        }

        // Process 2: reopen DB, recover pending occurrence, execute once, and verify no duplicate
        {
            let mut storage = Storage::open(&db_path).unwrap();
            let worker = BackgroundWorker::new(16);
            let rt = buddy_agent::AgentRuntime::new();
            let orch = buddy_agent::AgentOrchestrator::default();
            let perms = buddy_security::PermissionManager::new();
            let store = buddy_security::ApprovalStore::new();

            assert_eq!(storage.run_scheduler_tick(200, &worker).unwrap(), 1);
            assert_eq!(storage.run_scheduler_tick(201, &worker).unwrap(), 0);

            let outcome = worker.process_next(&rt, &orch, &perms, &store, vec![]).unwrap().unwrap();
            assert_eq!(outcome.task_id, "task-crash-1");
            assert_eq!(outcome.tool_result.status, "completed");
        }

        let _ = std::fs::remove_file(&db_path);
    }
}
