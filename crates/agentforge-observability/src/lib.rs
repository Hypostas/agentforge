//! agentforge-observability
//!
//! Production-grade observability for AgentForge.
//!
//! Goals for V1:
//! - Structured tracing with run_id correlation
//! - OpenTelemetry export (future)
//! - Run event recording + replay for debugging
//! - Cost and latency metrics per model call

use agentforge_types::RunId;
use tracing::{info, instrument};

/// Initialize the default tracing subscriber (good for local dev + hosted).
/// In production we will swap this for OTEL + structured JSON.
pub fn init_tracing() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "agentforge=info,info".into()),
        )
        .json()
        .init();
}

/// Record a significant event during a run (used by the orchestrator and agent systems).
#[instrument(skip_all)]
pub fn record_run_event(run_id: RunId, event: &str, detail: Option<&str>) {
    info!(
        run_id = %run_id.0,
        event = event,
        detail = detail,
        "agentforge run event"
    );
}

/// Future: structured span for LLM calls that captures model, tokens, latency, cost.
pub struct LlmCallSpan {
    pub model: String,
    pub tokens: Option<u32>,
    // will grow with cost, latency, etc.
}

impl LlmCallSpan {
    pub fn new(model: impl Into<String>) -> Self {
        Self {
            model: model.into(),
            tokens: None,
        }
    }
}
