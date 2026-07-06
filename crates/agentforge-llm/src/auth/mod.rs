//! Authentication and credential storage for AgentForge.
//!
//! Phase 0 focus: Encrypted storage for OAuth-based model providers (starting with xAI Grok).

pub mod xai_oauth_store;

pub use xai_oauth_store::{
    credentials_need_refresh,
    load_and_refresh_xai_oauth_credentials_if_needed,
    load_grok_client_from_xai_oauth_storage,
    load_xai_oauth_credentials_encrypted,
    save_xai_oauth_credentials_encrypted,
    xai_oauth_credentials_path,
    XaiOAuthCredentials,
};