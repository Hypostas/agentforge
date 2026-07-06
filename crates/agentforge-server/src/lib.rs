//! agentforge-server
//!
//! The production HTTP server for AgentForge.
//! Built on Axum + the core orchestration engine.

use agentforge_api::{
    AdvanceRunRequest, AdvanceRunResponse, CreateRunRequest, CreateRunResponse, RunStatusResponse,
};
use agentforge_core::{InMemoryOrchestrator, Orchestrator};
use agentforge_types::RunId;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::info;

/// Shared application state
#[derive(Clone)]
pub struct AppState {
    pub orchestrator: Arc<Mutex<InMemoryOrchestrator>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            orchestrator: Arc::new(Mutex::new(InMemoryOrchestrator::new())),
        }
    }
}

/// POST /v1/runs — start a new agent run
async fn create_run(
    State(state): State<AppState>,
    Json(req): Json<CreateRunRequest>,
) -> Result<Json<CreateRunResponse>, StatusCode> {
    let orch = state.orchestrator.lock().await;

    let run_state = orch
        .start_run(&req.agent_system, req.goal.as_deref())
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    info!(run_id = %run_state.id.0, agent = %req.agent_system, "run created");

    Ok(Json(CreateRunResponse { run: run_state }))
}

/// POST /v1/runs/:id/advance — send the next input and get the next output
async fn advance_run(
    Path(run_id): Path<String>,
    State(state): State<AppState>,
    Json(req): Json<AdvanceRunRequest>,
) -> Result<Json<AdvanceRunResponse>, StatusCode> {
    // In a real impl we would parse the run_id from path and validate it matches req.run_id
    let _ = run_id;

    let orch = state.orchestrator.lock().await;

    // For now we fabricate an input message from the request
    let input = req.message.map(|content| agentforge_types::AgentMessage {
        role: agentforge_types::MessageRole::User,
        content,
        timestamp: chrono::Utc::now(),
    });

    let output = orch
        .execute_step(req.run_id, input)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // In a real system we would fetch the updated RunState
    // For Phase 0 we return a minimal response
    let response = AdvanceRunResponse {
        run: agentforge_types::RunState::new("placeholder"),
        output: match output {
            agentforge_types::AgentOutput::FinalAnswer(s) => Some(s),
            _ => Some("step executed".to_string()),
        },
    };

    Ok(Json(response))
}

/// GET /v1/runs/:id — lightweight status poll
async fn get_run_status(
    Path(run_id): Path<String>,
    State(_state): State<AppState>,
) -> Result<Json<RunStatusResponse>, StatusCode> {
    // TODO: actually look up the run
    let _rid = RunId::new(); // placeholder
    let fake_state = agentforge_types::RunState::new("research");
    let mut resp: RunStatusResponse = fake_state.into();
    // try to parse the incoming id for realism
    if let Ok(parsed) = uuid::Uuid::parse_str(&run_id) {
        resp.id = RunId(parsed);
    }
    Ok(Json(resp))
}

/// Health check
async fn health() -> &'static str {
    "agentforge ok"
}

/// Build the router (used by binary and tests)
pub fn app() -> Router {
    let state = AppState::new();

    Router::new()
        .route("/health", get(health))
        .route("/v1/runs", post(create_run))
        .route("/v1/runs/:id", get(get_run_status))
        .route("/v1/runs/:id/advance", post(advance_run))
        .with_state(state)
}
