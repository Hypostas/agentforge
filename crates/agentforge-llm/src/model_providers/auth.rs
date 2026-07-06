//! Credential abstraction and storage traits.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// A resolved set of credentials that can be used to create an LLM client.
#[derive(Debug, Clone)]
pub enum ResolvedCredential {
    ApiKey(String),
    OAuthToken {
        access_token: String,
        /// May be None for some providers
        refresh_token: Option<String>,
        expires_at: Option<DateTime<Utc>>,
    },
    None,
}

/// Represents stored credential material (before resolution/refresh).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Credential {
    ApiKey { key: String },
    OAuth {
        access_token: String,
        refresh_token: Option<String>,
        expires_at: Option<DateTime<Utc>>,
        /// Endpoint used for refreshing (provider-specific)
        token_endpoint: Option<String>,
    },
}

/// Trait for anything that can load, refresh, and persist credentials
/// for a given `ModelProviderProfile`.
///
/// This is the key extension point. Different implementations can:
/// - Read from encrypted local files
/// - Use OS keyring
/// - Talk to a remote secret store / database
/// - Prompt the user interactively
#[async_trait]
pub trait CredentialStore: Send + Sync {
    /// Load credentials for the given provider profile.
    ///
    /// Should perform refresh if the token is expired or about to expire.
    async fn get_credentials(
        &self,
        profile: &super::ModelProviderProfile,
    ) -> anyhow::Result<ResolvedCredential>;

    /// Save (or update) credentials for a provider.
    /// Used after a successful OAuth login or manual key entry.
    async fn save_credentials(
        &self,
        profile: &super::ModelProviderProfile,
        credential: &Credential,
    ) -> anyhow::Result<()>;
}
