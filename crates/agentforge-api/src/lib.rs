//! agentforge-api
//!
//! Public HTTP/JSON contract for AgentForge.
//! This crate contains only serializable request/response types — no business logic.

use agentforge_types::{RunId, RunState, RunStatus};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Request to start a new agent run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateRunRequest {
    pub agent_system: String,
    pub goal: Option<String>,
    pub initial_message: Option<String>,
}

/// Response after creating a run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateRunResponse {
    pub run: RunState,
}

/// Request to advance an existing run (send the next user or tool message).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdvanceRunRequest {
    pub run_id: RunId,
    pub message: Option<String>,
}

/// Response containing the latest agent output + updated run state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdvanceRunResponse {
    pub run: RunState,
    pub output: Option<String>, // simplified for V1; richer AgentOutput later
}

/// Status of a run (lightweight polling response).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunStatusResponse {
    pub id: RunId,
    pub status: RunStatus,
    pub agent_system: String,
    pub updated_at: DateTime<Utc>,
}

impl From<RunState> for RunStatusResponse {
    fn from(state: RunState) -> Self {
        Self {
            id: state.id,
            status: state.status,
            agent_system: state.agent_system,
            updated_at: state.updated_at,
        }
    }
}
