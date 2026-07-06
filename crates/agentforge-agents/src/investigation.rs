use agentforge_types::AgentMessage;
use async_trait::async_trait;

use crate::skills::SkillRegistry;

/// Investigation / Root-Cause Agent System
///
/// Deep diagnostic and forensic analysis with hypothesis tracking and evidence
/// chains. One of the five core V1 agent systems.
///
/// Owns its own `SkillRegistry` for investigation procedures.
pub struct InvestigationAgent {
    pub skills: SkillRegistry,
}

impl InvestigationAgent {
    pub fn new() -> Self {
        let mut skills = SkillRegistry::new();

        let hypothesis = crate::skills::SkillDefinition::new(
            "hypothesis_tracking",
            "investigation",
            "Tracks and validates hypotheses during root cause analysis.",
            "1.0.0",
        );

        skills.register(std::sync::Arc::new(crate::skills::simple_skill(
            hypothesis,
            |_ctx, _input| Ok(serde_json::json!({"status": "placeholder"})),
        )));

        Self { skills }
    }
}

#[async_trait]
pub trait InvestigationCapable {
    async fn investigate_step(&self, _input: Option<AgentMessage>) -> anyhow::Result<String> {
        Ok("Investigation step placeholder".to_string())
    }
}

impl InvestigationCapable for InvestigationAgent {}
