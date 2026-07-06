use agentforge_types::AgentMessage;
use async_trait::async_trait;

use crate::skills::SkillRegistry;

/// Autonomous Coding Agent System
///
/// Reliable multi-turn code generation, testing, and iteration with sandboxing
/// and change review. One of the five core V1 agent systems.
///
/// Owns a dedicated `SkillRegistry` for coding-specific procedures
/// (e.g., "test_driven_iteration", "safe_refactoring", "dependency_analysis").
pub struct CodingAgent {
    pub skills: SkillRegistry,
}

impl CodingAgent {
    pub fn new() -> Self {
        let mut skills = SkillRegistry::new();

        // Placeholder coding skill for foundation
        let test_driven = crate::skills::SkillDefinition::new(
            "test_driven_iteration",
            "coding",
            "Iterates on code using tests as the source of truth.",
            "1.0.0",
        );

        skills.register(std::sync::Arc::new(crate::skills::simple_skill(
            test_driven,
            |_ctx, _input| Ok(serde_json::json!({"status": "placeholder"})),
        )));

        Self { skills }
    }
}

#[async_trait]
pub trait CodingCapable {
    async fn coding_step(&self, _input: Option<AgentMessage>) -> anyhow::Result<String> {
        Ok("Coding step placeholder".to_string())
    }
}

impl CodingCapable for CodingAgent {}
