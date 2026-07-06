//! Real LLM provider implementations for AgentForge.
//!
//! Currently supports:
//! - Grok (xAI) via OpenAI-compatible /chat/completions
//! - Claude (Anthropic) via native Messages API

mod grok;
mod claude;
pub mod xai_oauth;

pub use grok::GrokClient;
pub use claude::ClaudeClient;
pub use xai_oauth::{
    build_authorize_url, discover_xai_endpoints, exchange_code_for_tokens,
    generate_pkce_challenge, generate_pkce_verifier, XaiOAuthConfig, XaiTokenResponse,
};