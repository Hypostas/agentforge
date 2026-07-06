//! Declarative description of a model provider.

use serde::{Deserialize, Serialize};

/// Describes a model provider in a declarative way.
/// This is the "what" — not the "how to authenticate".
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelProviderProfile {
    /// Unique identifier (e.g. "xai-oauth", "openai-codex-oauth", "anthropic")
    pub id: String,

    /// Human-friendly name
    pub name: String,

    /// How authentication works for this provider
    pub auth_method: AuthMethod,

    /// Base URL for API calls
    pub base_url: String,

    /// Default model to use if none is specified
    pub default_model: Option<String>,

    /// Static capabilities of this provider
    pub capabilities: ProviderCapabilities,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderCapabilities {
    pub supports_tools: bool,
    pub supports_streaming: bool,
    pub supports_vision: bool,
    pub max_context_tokens: Option<u32>,
}

impl Default for ProviderCapabilities {
    fn default() -> Self {
        Self {
            supports_tools: true,
            supports_streaming: true,
            supports_vision: false,
            max_context_tokens: None,
        }
    }
}

/// How a provider expects to be authenticated.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AuthMethod {
    /// Simple API key (passed via Authorization header or specific header)
    ApiKey {
        /// Environment variable name to look for
        env_var: String,
        /// Header name to use (defaults to "Authorization: Bearer")
        header: Option<String>,
    },

    /// OAuth-based authentication (access + refresh tokens)
    OAuth {
        /// Logical name of the OAuth provider ("xai", "openai-codex", etc.)
        provider: String,
        /// Required scopes
        scopes: Vec<String>,
    },

    /// No authentication needed (local models, etc.)
    None,
}
