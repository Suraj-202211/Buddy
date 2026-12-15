//! buddy-memory: Memory models and types for Working, Personal, and Project memory.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MemoryType {
    Working,
    Personal,
    Project,
}

impl MemoryType {
    pub fn as_str(&self) -> &'static str {
        match self {
            MemoryType::Working => "working",
            MemoryType::Personal => "personal",
            MemoryType::Project => "project",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "working" => Some(MemoryType::Working),
            "personal" => Some(MemoryType::Personal),
            "project" => Some(MemoryType::Project),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MemoryStatus {
    Candidate,
    Approved,
    Disabled,
}

impl MemoryStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            MemoryStatus::Candidate => "candidate",
            MemoryStatus::Approved => "approved",
            MemoryStatus::Disabled => "disabled",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "candidate" => Some(MemoryStatus::Candidate),
            "approved" => Some(MemoryStatus::Approved),
            "disabled" => Some(MemoryStatus::Disabled),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemorySource {
    pub id: String,
    pub source_type: String,
    pub reference: String,
    pub created_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryMetadata {
    pub confidence: f64,
    pub project_id: Option<String>,
    #[serde(default)]
    pub task_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Memory {
    pub id: String,
    pub memory_type: MemoryType,
    pub status: MemoryStatus,
    pub content: String,
    pub source_id: Option<String>,
    pub metadata: MemoryMetadata,
    pub created_at: u64,
    pub updated_at: u64,
}

/// Deterministic candidate extractor: identifies potential memories from text
/// and always emits them as `MemoryStatus::Candidate` (never auto-approved).
pub fn extract_memory_candidates(
    text: &str,
    project_id: Option<&str>,
    source_id: Option<&str>,
    now: u64,
) -> Vec<Memory> {
    let prefixes = ["i prefer ", "my project ", "remember that ", "always ", "never "];
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();

    for (idx, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let lower = trimmed.to_lowercase();
        if prefixes.iter().any(|p| lower.starts_with(p)) {
            if seen.insert(lower) {
                out.push(Memory {
                    id: format!("cand-{now}-{idx}"),
                    memory_type: if project_id.is_some() {
                        MemoryType::Project
                    } else {
                        MemoryType::Personal
                    },
                    status: MemoryStatus::Candidate,
                    content: trimmed.to_string(),
                    source_id: source_id.map(|s| s.to_string()),
                    metadata: MemoryMetadata {
                        confidence: 0.75,
                        project_id: project_id.map(|s| s.to_string()),
                        task_id: None,
                    },
                    created_at: now,
                    updated_at: now,
                });
            }
        }
    }
    out
}

#[derive(Debug, Clone)]
pub struct MemoryQuery {
    pub query: String,
    pub project_id: Option<String>,
    pub task_id: Option<String>,
    pub max_items: usize,
    pub max_chars: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RankedMemory {
    pub memory: Memory,
    pub score: f64,
}

/// Deterministic keyword + metadata ranking with strict Approved-only privacy filtering
/// and character/item context budgeting.
pub fn rank_and_budget_memories(memories: Vec<Memory>, q: &MemoryQuery) -> Vec<RankedMemory> {
    let terms: Vec<String> = q
        .query
        .to_lowercase()
        .split_whitespace()
        .map(|s| s.to_string())
        .collect();

    let mut scored: Vec<RankedMemory> = memories
        .into_iter()
        .filter(|m| m.status == MemoryStatus::Approved)
        .filter(|m| {
            // Strict cross-project isolation: exclude memories from other projects
            match (&q.project_id, &m.metadata.project_id) {
                (Some(qp), Some(mp)) => qp == mp,
                _ => true,
            }
        })
        .map(|m| {
            let lower = m.content.to_lowercase();
            let keyword_hits = terms.iter().filter(|t| lower.contains(t.as_str())).count() as f64;
            let task_boost = match (&q.task_id, &m.metadata.task_id) {
                (Some(qt), Some(mt)) if qt == mt => 4.0,
                _ => 0.0,
            };
            let project_boost = match (&q.project_id, &m.metadata.project_id) {
                (Some(qp), Some(mp)) if qp == mp => 2.0,
                _ => 0.0,
            };
            let score = keyword_hits * 3.0 + task_boost + project_boost + m.metadata.confidence;
            RankedMemory { memory: m, score }
        })
        .collect();

    scored.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| b.memory.updated_at.cmp(&a.memory.updated_at))
    });

    let mut result = Vec::new();
    let mut used_chars = 0usize;
    for item in scored {
        if result.len() >= q.max_items {
            break;
        }
        let len = item.memory.content.chars().count();
        if used_chars + len > q.max_chars {
            continue;
        }
        used_chars += len;
        result.push(item);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranking_excludes_unapproved_and_respects_budget() {
        let m1 = Memory {
            id: "1".into(),
            memory_type: MemoryType::Project,
            status: MemoryStatus::Approved,
            content: "Buddy uses Rust and Tauri 2".into(),
            source_id: None,
            metadata: MemoryMetadata { confidence: 0.9, project_id: Some("buddy".into()), task_id: None },
            created_at: 100,
            updated_at: 100,
        };
        let m2 = Memory {
            id: "2".into(),
            memory_type: MemoryType::Personal,
            status: MemoryStatus::Candidate,
            content: "Secret unapproved Rust note".into(),
            source_id: None,
            metadata: MemoryMetadata { confidence: 1.0, project_id: None, task_id: None },
            created_at: 200,
            updated_at: 200,
        };
        let ranked = rank_and_budget_memories(
            vec![m1, m2],
            &MemoryQuery {
                query: "Rust".into(),
                project_id: Some("buddy".into()),
                task_id: None,
                max_items: 5,
                max_chars: 1000,
            },
        );
        assert_eq!(ranked.len(), 1);
        assert_eq!(ranked[0].memory.id, "1");
    }

    #[test]
    fn cross_project_isolation_and_task_precedence() {
        let other_proj = Memory {
            id: "other".into(),
            memory_type: MemoryType::Project,
            status: MemoryStatus::Approved,
            content: "Modula Mobile uses Flutter".into(),
            source_id: None,
            metadata: MemoryMetadata {
                confidence: 1.0,
                project_id: Some("modula".into()),
                task_id: None,
            },
            created_at: 100,
            updated_at: 100,
        };
        let task_mem = Memory {
            id: "task-1".into(),
            memory_type: MemoryType::Working,
            status: MemoryStatus::Approved,
            content: "Current task: fix Buddy build".into(),
            source_id: None,
            metadata: MemoryMetadata {
                confidence: 0.8,
                project_id: Some("buddy".into()),
                task_id: Some("t-42".into()),
            },
            created_at: 100,
            updated_at: 100,
        };
        let ranked = rank_and_budget_memories(
            vec![other_proj, task_mem],
            &MemoryQuery {
                query: "Buddy".into(),
                project_id: Some("buddy".into()),
                task_id: Some("t-42".into()),
                max_items: 5,
                max_chars: 1000,
            },
        );
        assert_eq!(ranked.len(), 1);
        assert_eq!(ranked[0].memory.id, "task-1");
    }

    #[test]
    fn consolidation_detects_duplicates_and_conflicts_within_scope() {
        let existing = Memory {
            id: "ex-1".into(),
            memory_type: MemoryType::Personal,
            status: MemoryStatus::Approved,
            content: "Prefers dark UI themes".into(),
            source_id: None,
            metadata: MemoryMetadata { confidence: 1.0, project_id: None, task_id: None },
            created_at: 100,
            updated_at: 100,
        };
        let dup = Memory {
            id: "cand-dup".into(),
            memory_type: MemoryType::Personal,
            status: MemoryStatus::Candidate,
            content: "  prefers dark ui themes ".into(),
            source_id: None,
            metadata: MemoryMetadata { confidence: 0.8, project_id: None, task_id: None },
            created_at: 200,
            updated_at: 200,
        };
        let conflict = Memory {
            id: "cand-conf".into(),
            memory_type: MemoryType::Personal,
            status: MemoryStatus::Candidate,
            content: "Prefers light UI themes".into(),
            source_id: None,
            metadata: MemoryMetadata { confidence: 0.8, project_id: None, task_id: None },
            created_at: 201,
            updated_at: 201,
        };

        let proposals = detect_consolidation_proposals(&[existing], &[dup, conflict]);
        assert_eq!(proposals.len(), 2);
        assert_eq!(proposals[0].kind, ConsolidationKind::Duplicate);
        assert_eq!(proposals[0].status, ProposalStatus::Pending);
        assert_eq!(proposals[1].kind, ConsolidationKind::Conflict);
        assert_eq!(proposals[1].status, ProposalStatus::Pending);
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ConsolidationKind {
    Duplicate,
    Conflict,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProposalStatus {
    Pending,
    Approved,
    Rejected,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsolidationProposal {
    pub id: String,
    pub existing_memory_id: String,
    pub candidate_memory_id: String,
    pub kind: ConsolidationKind,
    pub status: ProposalStatus,
    pub reason: String,
}

/// Deterministic duplicate & conflict detector.
/// Never auto-applies changes; all proposals start as `ProposalStatus::Pending`.
pub fn detect_consolidation_proposals(
    approved: &[Memory],
    candidates: &[Memory],
) -> Vec<ConsolidationProposal> {
    let conflict_pairs = [
        ("dark", "light"),
        ("enable", "disable"),
        ("always", "never"),
        ("local", "cloud"),
    ];
    let mut proposals = Vec::new();

    for cand in candidates {
        if cand.status != MemoryStatus::Candidate {
            continue;
        }
        let cand_norm = cand.content.trim().to_lowercase();
        for ex in approved {
            if ex.status != MemoryStatus::Approved
                || ex.memory_type != cand.memory_type
                || ex.metadata.project_id != cand.metadata.project_id
            {
                continue;
            }
            let ex_norm = ex.content.trim().to_lowercase();
            if ex_norm == cand_norm {
                proposals.push(ConsolidationProposal {
                    id: format!("prop-{}-{}", ex.id, cand.id),
                    existing_memory_id: ex.id.clone(),
                    candidate_memory_id: cand.id.clone(),
                    kind: ConsolidationKind::Duplicate,
                    status: ProposalStatus::Pending,
                    reason: "Exact normalized content match".into(),
                });
                continue;
            }
            for (a, b) in conflict_pairs {
                if (ex_norm.contains(a) && cand_norm.contains(b))
                    || (ex_norm.contains(b) && cand_norm.contains(a))
                {
                    proposals.push(ConsolidationProposal {
                        id: format!("prop-{}-{}", ex.id, cand.id),
                        existing_memory_id: ex.id.clone(),
                        candidate_memory_id: cand.id.clone(),
                        kind: ConsolidationKind::Conflict,
                        status: ProposalStatus::Pending,
                        reason: format!("Opposing terms detected: '{a}' vs '{b}'"),
                    });
                    break;
                }
            }
        }
    }
    proposals
}
