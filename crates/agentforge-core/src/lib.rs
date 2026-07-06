//! AgentForge Core
//!
//! Core types and orchestration engine for reliable multi-agent systems.

pub mod orchestration;
pub mod memory;
pub mod tools;
pub mod state;

// Re-export commonly used types from the types crate
pub use agentforge_types::{
    AgentMessage, AgentOutput, MessageRole, RunId, RunState, RunStatus, ToolCall, ToolResult,
};

// Pull dedicated crates
pub use agentforge_llm::{LlmClient, LlmRequest, LlmResponse, ModelRouter, ToolDefinition};
pub use agentforge_observability::{init_tracing, record_run_event, LlmCallSpan};

pub use orchestration::{Orchestrator, InMemoryOrchestrator};
pub use memory::{Memory, InMemoryMemory};
pub use tools::{Tool, ToolRegistry, EchoTool, RecordFindingTool};
pub use orchestration::{CurrentTimeTool, WebSearchTool};
