use agentforge_types::AgentMessage;
use async_trait::async_trait;

use crate::skills::SkillRegistry;

/// Multi-Step Workflow Agent System
///
/// Structured planning, step decomposition, state machine execution, and
/// reliable resumption. One of the five core V1 agent systems.
///
/// Owns its own `SkillRegistry` for workflow and planning procedures.
pub struct MultiStepWorkflowAgent {
    pub skills: SkillRegistry,
}

impl MultiStepWorkflowAgent {
    pub fn new() -> Self {
        let mut skills = SkillRegistry::new();

        let decomposition = crate::skills::SkillDefinition::new(
            "goal_decomposition",
            "workflow",
            "Breaks complex goals into reliable, verifiable sub-steps.",
            "1.0.0",
        );

        skills.register(std::sync::Arc::new(crate::skills::simple_skill(
            decomposition,
            |_ctx, _input| Ok(serde_json::json!({"status": "placeholder"})),
        )));

        Self { skills }
    }
}

#[async_trait]
pub trait WorkflowCapable {
    async fn workflow_step(&self, _input: Option<AgentMessage>) -> anyhow::Result<String> {
        Ok("Workflow step placeholder".to_string())
    }
}

impl WorkflowCapable for MultiStepWorkflowAgent {}
