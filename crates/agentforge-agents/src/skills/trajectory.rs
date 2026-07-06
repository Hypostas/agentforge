use agentforge_types::AgentMessage;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// A captured run trajectory for later analysis and self-improvement.
///
/// This is the raw material that will allow agent systems to learn from
/// successful (and failed) executions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trajectory {
    pub run_id: String,
    pub owner_system: String, // "research", "coding", etc.
    pub goal: Option<String>,
    pub messages: Vec<AgentMessage>,
    pub final_output: Option<String>,
    pub success: bool,
    pub timestamp: DateTime<Utc>,
    /// Arbitrary metadata (duration, token usage, skills used, etc.)
    #[serde(default)]
    pub metadata: serde_json::Value,
}

impl Trajectory {
    pub fn new(run_id: impl Into<String>, owner_system: impl Into<String>) -> Self {
        Self {
            run_id: run_id.into(),
            owner_system: owner_system.into(),
            goal: None,
            messages: Vec::new(),
            final_output: None,
            success: false,
            timestamp: Utc::now(),
            metadata: serde_json::json!({}),
        }
    }

    pub fn with_goal(mut self, goal: impl Into<String>) -> Self {
        self.goal = Some(goal.into());
        self
    }

    pub fn with_success(mut self, success: bool) -> Self {
        self.success = success;
        self
    }
}
