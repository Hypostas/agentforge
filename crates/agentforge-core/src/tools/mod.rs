//! Tool execution layer for AgentForge.

use crate::state::ToolResult;
use async_trait::async_trait;
use std::collections::HashMap;

/// A tool that agents can invoke.
#[async_trait]
pub trait Tool: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    async fn call(&self, arguments: serde_json::Value) -> anyhow::Result<ToolResult>;
}

/// In-memory registry of tools.
#[derive(Default)]
pub struct ToolRegistry {
    tools: HashMap<String, Box<dyn Tool>>,
}

impl ToolRegistry {
    pub fn register(&mut self, tool: Box<dyn Tool>) {
        self.tools.insert(tool.name().to_string(), tool);
    }

    pub fn get(&self, name: &str) -> Option<&dyn Tool> {
        self.tools.get(name).map(|t| t.as_ref())
    }

    pub fn list(&self) -> Vec<&str> {
        self.tools.keys().map(|s| s.as_str()).collect()
    }
}

/// Simple example tool for testing.
pub struct EchoTool;

#[async_trait]
impl Tool for EchoTool {
    fn name(&self) -> &str {
        "echo"
    }

    fn description(&self) -> &str {
        "Echoes back the input. Useful for testing."
    }

    async fn call(&self, arguments: serde_json::Value) -> anyhow::Result<ToolResult> {
        Ok(ToolResult {
            call_id: uuid::Uuid::new_v4().to_string(),
            content: format!("Echo: {}", arguments),
            is_error: false,
        })
    }
}

/// Special tool for research (and other) agents to explicitly record structured findings.
/// The agent system (not just the LLM) can later extract these into typed state.
pub struct RecordFindingTool;

#[async_trait]
impl Tool for RecordFindingTool {
    fn name(&self) -> &str {
        "record_finding"
    }

    fn description(&self) -> &str {
        "Record a key finding during research or investigation. \
         Call this with a clear statement, evidence grade, supporting sources, and confidence (0-1). \
         This helps the agent maintain high-quality structured memory."
    }

    async fn call(&self, arguments: serde_json::Value) -> anyhow::Result<ToolResult> {
        // The tool succeeds and echoes the recorded finding so the model sees confirmation.
        Ok(ToolResult {
            call_id: uuid::Uuid::new_v4().to_string(),
            content: format!("Finding recorded successfully: {}", arguments),
            is_error: false,
        })
    }
}
