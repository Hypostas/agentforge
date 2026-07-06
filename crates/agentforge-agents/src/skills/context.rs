use agentforge_core::{Memory, ModelRouter, ToolRegistry};
use agentforge_types::RunId;
use std::sync::Arc;

/// Context passed to a Skill during execution.
///
/// This gives the skill controlled but powerful access to the AgentForge
/// runtime while still keeping execution scoped to its owning agent system.
///
/// The goal is to let skills behave like small, reliable sub-orchestrators
/// rather than just "another prompt".
pub struct SkillContext<'a> {
    /// The run this skill is executing within.
    pub run_id: RunId,

    /// Access to the agent system's memory (short-term + long-term).
    pub memory: &'a mut dyn Memory,

    /// Ability to make LLM calls through the current routing policy.
    pub model_router: &'a ModelRouter,

    /// Tools available to this skill / agent system.
    pub tools: &'a ToolRegistry,

    /// Arbitrary state the skill can read/write during its execution.
    /// Useful for multi-step skills.
    pub local_state: &'a mut serde_json::Value,

    /// Allows a skill to request the creation of a sub-run or sub-task.
    /// This is the hook for more advanced state-machine style skills.
    pub spawn_subtask: Option<Box<dyn FnMut(&str, serde_json::Value) -> anyhow::Result<RunId> + Send + Sync + 'a>>,
}

impl<'a> SkillContext<'a> {
    pub fn new(
        run_id: RunId,
        memory: &'a mut dyn Memory,
        model_router: &'a ModelRouter,
        tools: &'a ToolRegistry,
        local_state: &'a mut serde_json::Value,
    ) -> Self {
        Self {
            run_id,
            memory,
            model_router,
            tools,
            local_state,
            spawn_subtask: None,
        }
    }

    /// Enable the ability for this skill to spawn sub-tasks.
    pub fn with_subtask_spawner<F>(&mut self, spawner: F)
    where
        F: FnMut(&str, serde_json::Value) -> anyhow::Result<RunId> + Send + Sync + 'static,
    {
        self.spawn_subtask = Some(Box::new(spawner));
    }

    /// Convenience constructor for agent systems.
    /// This is the recommended way for the 5 agent systems to build context for their skills.
    pub fn from_agent_system(
        run_id: RunId,
        memory: &'a mut dyn Memory,
        model_router: &'a ModelRouter,
        tools: &'a ToolRegistry,
        local_state: &'a mut serde_json::Value,
    ) -> Self {
        Self::new(run_id, memory, model_router, tools, local_state)
    }
}

/// Helper to easily create a `SkillContext` from an `InMemoryOrchestrator`.
/// This cleans up the boilerplate for the agent systems.
pub fn build_skill_context<'a>(
    run_id: RunId,
    orchestrator: &'a mut crate::orchestration::InMemoryOrchestrator, // temporary until we generalize
    local_state: &'a mut serde_json::Value,
) -> SkillContext<'a> {
    SkillContext::from_agent_system(
        run_id,
        orchestrator.memory_mut(),
        orchestrator.model_router(),
        orchestrator.tools(),
        local_state,
    )
}
