//! Multi-model routing and LLM abstraction layer.

use async_trait::async_trait;
use crate::state::AgentMessage;

/// Request sent to an LLM.
#[derive(Debug, Clone)]
pub struct LlmRequest {
    pub system: Option<String>,
    pub messages: Vec<AgentMessage>,
    pub model_preference: Option<String>,
}

/// Response from an LLM.
#[derive(Debug, Clone)]
pub struct LlmResponse {
    pub content: String,
    pub model_used: String,
    pub tokens_used: Option<u32>,
}

/// Trait for any LLM provider.
#[async_trait]
pub trait LlmClient: Send + Sync {
    async fn complete(&self, req: LlmRequest) -> anyhow::Result<LlmResponse>;
}

/// Routes requests to the most appropriate model.
pub struct ModelRouter {
    // In a real implementation this would contain multiple LlmClient instances
    // and intelligent routing logic.
}

impl ModelRouter {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn route_and_call(&self, req: LlmRequest) -> anyhow::Result<LlmResponse> {
        // Smart-ish placeholder routing for development.
        let last_message = req.messages.last().map(|m| m.content.as_str()).unwrap_or("");

        let content = if last_message.to_lowercase().contains("research") {
            "After thorough research, here are the key findings on the topic... [detailed research summary would go here]".to_string()
        } else if last_message.len() > 150 {
            "This is a detailed, well-structured response based on the provided context.".to_string()
        } else {
            "Understood. How would you like me to proceed?".to_string()
        };

        Ok(LlmResponse {
            content,
            model_used: req.model_preference.unwrap_or_else(|| "auto-selected".to_string()),
            tokens_used: Some(87),
        })
    }
}
