//! buddy-core: Persistent Buddy identity, behavior rules, and shared runtime types.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BuddyIdentity {
    pub id: String,
    pub name: String,
    pub description: String,
    pub communication_style: String,
    pub default_language: String,
    pub preferred_model: String,
    pub local_only_default: bool,
    pub updated_at: u64,
}

impl Default for BuddyIdentity {
    fn default() -> Self {
        Self {
            id: "primary".into(),
            name: "BUDDY".into(),
            description: "Your Personal AI. Your Digital Companion.".into(),
            communication_style: "concise".into(),
            default_language: "en".into(),
            preferred_model: "qwen3.5:2b".into(),
            local_only_default: true,
            updated_at: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BehaviorRule {
    pub id: String,
    pub instruction: String,
    pub enabled: bool,
    pub created_at: u64,
}

pub fn crate_name() -> &'static str {
    "buddy-core"
}
