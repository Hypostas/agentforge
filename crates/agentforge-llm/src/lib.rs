//! agentforge-llm
//!
//! Multi-model routing and LLM abstraction layer.
//! Supports Grok, Claude, local models, with intelligent preference routing.
//!
//! This crate is intentionally low-dependency and focused purely on the LLM contract.

use agentforge_types::{AgentMessage, ToolCall};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

/// Definition of a tool the model is allowed to call.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    /// JSON Schema for the arguments (as a serde_json Value for flexibility)
    pub parameters: serde_json::Value,
}

/// Request sent to an LLM.
#[derive(Debug, Clone, Default)]
pub struct LlmRequest {
    pub system: Option<String>,
    pub messages: Vec<AgentMessage>,
    pub model_preference: Option<String>,
    /// Tools the model is allowed to use in this turn.
    pub tools: Vec<ToolDefinition>,
}

/// What the model decided to do.
#[derive(Debug, Clone)]
pub enum LlmResponse {
    /// Normal text response.
    Message {
        content: String,
        model_used: String,
        tokens_used: Option<u32>,
    },
    /// The model wants to invoke one or more tools.
    ToolCalls {
        calls: Vec<ToolCall>,
        model_used: String,
        tokens_used: Option<u32>,
    },
}

/// Trait for any LLM provider (Grok, Claude, OpenAI-compatible, local MLX, etc.).
#[async_trait]
pub trait LlmClient: Send + Sync {
    async fn complete(&self, req: LlmRequest) -> anyhow::Result<LlmResponse>;
}

/// Routes requests to the most appropriate model based on task type,
/// cost, latency, capability, and user preference.
///
/// Can be configured with real providers (Grok, Claude) or fall back to simulation.
pub struct ModelRouter {
    grok: Option<Box<dyn LlmClient>>,
    claude: Option<Box<dyn LlmClient>>,
    prefer_real: bool,
}

impl ModelRouter {
    pub fn new() -> Self {
        Self {
            grok: None,
            claude: None,
            prefer_real: false,
        }
    }

    /// Attach a real Grok client.
    pub fn with_grok(mut self, client: impl LlmClient + 'static) -> Self {
        self.grok = Some(Box::new(client));
        self.prefer_real = true;
        self
    }

    /// Attach a real Claude client.
    pub fn with_claude(mut self, client: impl LlmClient + 'static) -> Self {
        self.claude = Some(Box::new(client));
        self.prefer_real = true;
        self
    }

    pub async fn route_and_call(&self, req: LlmRequest) -> anyhow::Result<LlmResponse> {
        let preference = req.model_preference.as_deref().unwrap_or("");

        // If we have real providers and the user wants them, use them.
        if self.prefer_real {
            if (preference.contains("grok") || preference.contains("xai")) && self.grok.is_some() {
                return self.grok.as_ref().unwrap().complete(req).await;
            }
            if (preference.contains("claude") || preference.contains("anthropic")) && self.claude.is_some() {
                return self.claude.as_ref().unwrap().complete(req).await;
            }

            // Default: try grok first if available, then claude, otherwise simulate
            if let Some(g) = &self.grok {
                return g.complete(req).await;
            }
            if let Some(c) = &self.claude {
                return c.complete(req).await;
            }
        }

        // === Simulation fallback (used when no real providers are configured) ===
        let last_message = req.messages.last().map(|m| m.content.as_str()).unwrap_or("");
        let lower = last_message.to_lowercase();

        if !req.tools.is_empty() && (lower.contains("search") || lower.contains("time") || lower.contains("current")) {
            let tool_name = if lower.contains("search") || lower.contains("look up") {
                "web_search"
            } else {
                "current_time"
            };

            let chosen = req.tools.iter().find(|t| t.name == tool_name || t.name == "echo")
                .map(|t| t.name.clone())
                .unwrap_or_else(|| req.tools[0].name.clone());

            let call = ToolCall {
                id: uuid::Uuid::new_v4().to_string(),
                name: chosen,
                arguments: serde_json::json!({ "query": last_message }),
            };

            return Ok(LlmResponse::ToolCalls {
                calls: vec![call],
                model_used: "simulated".to_string(),
                tokens_used: Some(42),
            });
        }

        let content = if lower.contains("research") {
            "After thorough research, here are the key findings on the topic... [detailed research summary would go here]".to_string()
        } else if last_message.len() > 150 {
            "This is a detailed, well-structured response based on the provided context.".to_string()
        } else {
            "Understood. How would you like me to proceed?".to_string()
        };

        Ok(LlmResponse::Message {
            content,
            model_used: "simulated".to_string(),
            tokens_used: Some(87),
        })
    }
}

// Re-export for convenience
pub use LlmRequest as Request;
pub use LlmResponse as Response;

// Real provider implementations (Grok, Claude)
pub mod providers;
pub use providers::{
    GrokClient, ClaudeClient,
    xai_oauth::{
        self, build_authorize_url, discover_xai_endpoints, exchange_code_for_tokens,
        generate_pkce_challenge, generate_pkce_verifier, XaiOAuthConfig, XaiTokenResponse,
    },
};

#[cfg(feature = "oauth")]
pub use providers::xai_oauth::start_xai_oauth_login;

#[cfg(feature = "oauth-storage")]
pub mod auth;
#[cfg(feature = "oauth-storage")]
pub use auth::{
    XaiOAuthCredentials,
    load_xai_oauth_credentials_encrypted,
    save_xai_oauth_credentials_encrypted,
    load_and_refresh_xai_oauth_credentials_if_needed,
    load_grok_client_from_xai_oauth_storage,
    credentials_need_refresh,
};

#[cfg(feature = "oauth")]
pub use providers::xai_oauth::refresh_access_token;

/// New provider abstraction layer (Phase 0+)
pub mod model_providers;
pub use model_providers::{
    ModelProviderProfile, AuthMethod, ProviderCapabilities,
    Credential, ResolvedCredential, CredentialStore,
    EncryptedFileCredentialStore,
    resolve_llm_client,
};
