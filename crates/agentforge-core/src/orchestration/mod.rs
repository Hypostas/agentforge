//! Core orchestration engine.

use crate::state::{AgentMessage, AgentOutput, MessageRole, RunId, RunState};
use crate::tools::ToolRegistry;
use agentforge_llm::{LlmRequest, LlmResponse, ModelRouter, ToolDefinition};
use agentforge_memory::{InMemoryMemory, Memory};
use async_trait::async_trait;
use chrono::Utc;

#[async_trait]
pub trait Orchestrator: Send + Sync {
    async fn start_run(&self, agent_system: &str, goal: Option<&str>) -> anyhow::Result<RunState>;

    async fn execute_step(&self, run_id: RunId, input: Option<AgentMessage>) 
        -> anyhow::Result<AgentOutput>;

    async fn cancel_run(&self, run_id: RunId) -> anyhow::Result<()>;
}

/// In-memory orchestrator for development and testing.
/// Wires together memory + model router + tool registry with bounded tool execution.
pub struct InMemoryOrchestrator {
    memory: InMemoryMemory,
    model_router: ModelRouter,
    tool_registry: ToolRegistry,
    /// Maximum number of internal model+tool turns before surfacing to the caller.
    max_internal_steps: usize,
}

impl InMemoryOrchestrator {
    pub fn new() -> Self {
        let mut registry = ToolRegistry::default();
        registry.register(Box::new(crate::tools::EchoTool));
        registry.register(Box::new(CurrentTimeTool));
        registry.register(Box::new(WebSearchTool));
        registry.register(Box::new(crate::tools::RecordFindingTool));

        Self {
            memory: InMemoryMemory::default(),
            model_router: ModelRouter::new(),
            tool_registry: registry,
            max_internal_steps: 6,
        }
    }

    /// Use a custom ModelRouter (e.g. one configured with real Grok/Claude clients).
    pub fn with_model_router(mut self, router: ModelRouter) -> Self {
        self.model_router = router;
        self
    }

    /// Allow external code (or agent systems) to register additional tools.
    pub fn register_tool(&mut self, tool: Box<dyn crate::tools::Tool>) {
        self.tool_registry.register(tool);
    }

    /// Expose memory for SkillContext construction during foundation phase.
    pub fn memory_mut(&mut self) -> &mut InMemoryMemory {
        &mut self.memory
    }

    /// Expose model router for skills.
    pub fn model_router(&self) -> &ModelRouter {
        &self.model_router
    }

    /// Expose tool registry for skills.
    pub fn tools(&self) -> &ToolRegistry {
        &self.tool_registry
    }
}

impl Default for InMemoryOrchestrator {
    fn default() -> Self {
        Self::new()
    }
}

/// Built-in starter tool: returns the current UTC time.
pub struct CurrentTimeTool;

#[async_trait]
impl crate::tools::Tool for CurrentTimeTool {
    fn name(&self) -> &str { "current_time" }
    fn description(&self) -> &str { "Returns the current UTC time as ISO8601 string. Use when the user asks for the current time or date." }

    async fn call(&self, _arguments: serde_json::Value) -> anyhow::Result<crate::state::ToolResult> {
        Ok(crate::state::ToolResult {
            call_id: uuid::Uuid::new_v4().to_string(),
            content: Utc::now().to_rfc3339(),
            is_error: false,
        })
    }
}

/// Built-in starter tool: simulated web search (placeholder for real provider).
pub struct WebSearchTool;

#[async_trait]
impl crate::tools::Tool for WebSearchTool {
    fn name(&self) -> &str { "web_search" }
    fn description(&self) -> &str { "Searches the web for recent information about a query. Returns top results with titles, urls, and snippets." }

    async fn call(&self, arguments: serde_json::Value) -> anyhow::Result<crate::state::ToolResult> {
        let query = arguments.get("query")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown query");

        // Placeholder realistic-looking results. Later we will wire a real search API here.
        let results = format!(
            "Simulated web search results for \"{}\":\n\
             1. Title: Example Result One — https://example.com/1 — Recent developments show...\n\
             2. Title: Example Result Two — https://example.com/2 — According to sources...",
            query
        );

        Ok(crate::state::ToolResult {
            call_id: uuid::Uuid::new_v4().to_string(),
            content: results,
            is_error: false,
        })
    }
}

#[async_trait]
impl Orchestrator for InMemoryOrchestrator {
    async fn start_run(&self, agent_system: &str, goal: Option<&str>) -> anyhow::Result<RunState> {
        let mut state = RunState::new(agent_system);
        if let Some(g) = goal {
            state = state.with_goal(g);
        }

        // Seed the conversation with system + goal if present
        if let Some(goal_text) = &state.goal {
            let system_msg = AgentMessage {
                role: MessageRole::System,
                content: format!(
                    "You are the {} agent system. Goal: {}",
                    agent_system, goal_text
                ),
                timestamp: Utc::now(),
            };
            self.memory.add_message(state.id, system_msg).await?;
        }

        Ok(state)
    }

    async fn execute_step(
        &self,
        run_id: RunId,
        input: Option<AgentMessage>,
    ) -> anyhow::Result<AgentOutput> {
        // If the caller gave us a new user message (or tool result), persist it first
        if let Some(msg) = input {
            self.memory.add_message(run_id, msg.clone()).await?;
        }

        let mut steps_taken = 0;

        loop {
            if steps_taken >= self.max_internal_steps {
                // Safety valve — surface what we have instead of looping forever
                let last = self.memory.get_recent(run_id, 1).await?;
                let content = last.last().map(|m| m.content.clone()).unwrap_or_else(|| "Max internal steps reached".to_string());
                return Ok(AgentOutput::FinalAnswer(content));
            }
            steps_taken += 1;

            // Load recent context
            let history = self.memory.get_recent(run_id, 16).await?;

            // Build the tool definitions the model is allowed to call this turn
            let available_tools: Vec<ToolDefinition> = self
                .tool_registry
                .list()
                .into_iter()
                .map(|name| ToolDefinition {
                    name: name.to_string(),
                    description: self.tool_registry
                        .get(name)
                        .map(|t| t.description().to_string())
                        .unwrap_or_default(),
                    parameters: serde_json::json!({
                        "type": "object",
                        "properties": {},
                        "additionalProperties": true
                    }),
                })
                .collect();

            let req = LlmRequest {
                system: None,
                messages: history,
                model_preference: None,
                tools: available_tools,
            };

            let llm_response = self.model_router.route_and_call(req).await?;

            match llm_response {
                LlmResponse::Message { content, model_used, tokens_used: _ } => {
                    let assistant_msg = AgentMessage {
                        role: MessageRole::Assistant,
                        content: content.clone(),
                        timestamp: Utc::now(),
                    };
                    self.memory.add_message(run_id, assistant_msg).await?;

                    // Log which model was used (observability hook later)
                    tracing::debug!(model = %model_used, "LLM produced final message");

                    return Ok(AgentOutput::FinalAnswer(content));
                }

                LlmResponse::ToolCalls { calls, model_used, tokens_used: _ } => {
                    // Record the model's decision to call tools (for audit trail in memory)
                    let assistant_content = format!(
                        "Tool calls: {}",
                        calls.iter()
                            .map(|c| format!("{}({})", c.name, serde_json::to_string(&c.arguments).unwrap_or_default()))
                            .collect::<Vec<_>>()
                            .join(", ")
                    );
                    let assistant_msg = AgentMessage {
                        role: MessageRole::Assistant,
                        content: assistant_content,
                        timestamp: Utc::now(),
                    };
                    self.memory.add_message(run_id, assistant_msg).await?;

                    let tool_count = calls.len();

                    // Execute every tool the model asked for, append results as Tool-role messages
                    for call in calls {
                        let result = match self.tool_registry.get(&call.name) {
                            Some(tool) => {
                                match tool.call(call.arguments.clone()).await {
                                    Ok(mut res) => {
                                        res.call_id = call.id.clone();
                                        res
                                    }
                                    Err(e) => crate::state::ToolResult {
                                        call_id: call.id.clone(),
                                        content: format!("Tool execution failed: {}", e),
                                        is_error: true,
                                    },
                                }
                            }
                            None => crate::state::ToolResult {
                                call_id: call.id.clone(),
                                content: format!("Unknown tool: {}", call.name),
                                is_error: true,
                            },
                        };

                        let tool_msg = AgentMessage {
                            role: MessageRole::Tool,
                            content: serde_json::to_string(&result).unwrap_or_default(),
                            timestamp: Utc::now(),
                        };
                        self.memory.add_message(run_id, tool_msg).await?;
                    }

                    tracing::debug!(model = %model_used, %tool_count, "Executed tool calls, feeding results back to model");
                    continue;
                }
            }
        }
    }

    async fn cancel_run(&self, _run_id: RunId) -> anyhow::Result<()> {
        Ok(())
    }
}
