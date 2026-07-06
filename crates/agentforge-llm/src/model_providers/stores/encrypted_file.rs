//! Encrypted file-based `CredentialStore` (Phase 0).
//!
//! Currently uses the existing xAI-specific encrypted storage under the hood.
//! As we generalize, this will become a generic encrypted JSON store keyed by provider id.

use async_trait::async_trait;
use secrecy::SecretString;

use crate::auth as legacy_auth;
use crate::model_providers::{AuthMethod, Credential, CredentialStore, ModelProviderProfile, ResolvedCredential};

pub struct EncryptedFileCredentialStore {
    passphrase: SecretString,
}

impl EncryptedFileCredentialStore {
    pub fn new(passphrase: SecretString) -> Self {
        Self { passphrase }
    }
}

#[async_trait::async_trait]
impl CredentialStore for EncryptedFileCredentialStore {
    async fn get_credentials(
        &self,
        profile: &ModelProviderProfile,
    ) -> anyhow::Result<ResolvedCredential> {
        match &profile.auth_method {
            AuthMethod::OAuth { provider, .. } if provider == "xai" || provider == "xai-oauth" || provider == "grok" => {
                // Delegate to the existing (working) xAI encrypted storage
                let creds = legacy_auth::load_and_refresh_xai_oauth_credentials_if_needed(
                    &self.passphrase,
                    120,
                ).await?;

                match creds {
                    Some(c) => Ok(ResolvedCredential::OAuthToken {
                        access_token: c.access_token,
                        refresh_token: c.refresh_token,
                        expires_at: c.expires_at,
                    }),
                    None => Err(anyhow::anyhow!(
                        "No xAI OAuth credentials found. Please run the login flow first."
                    )),
                }
            }

            AuthMethod::ApiKey { env_var, .. } => {
                // Fallback: try environment variable for API key providers
                match std::env::var(env_var) {
                    Ok(key) => Ok(ResolvedCredential::ApiKey(key)),
                    Err(_) => Err(anyhow::anyhow!(
                        "API key not found in environment variable {}",
                        env_var
                    )),
                }
            }

            _ => Err(anyhow::anyhow!(
                "EncryptedFileCredentialStore does not yet support auth method for provider '{}'",
                profile.id
            )),
        }
    }

    async fn save_credentials(
        &self,
        profile: &ModelProviderProfile,
        credential: &Credential,
    ) -> anyhow::Result<()> {
        match (&profile.auth_method, credential) {
            (AuthMethod::OAuth { .. }, Credential::OAuth { .. }) => {
                // For now we only support saving xAI OAuth via the legacy path.
                if let Credential::OAuth { access_token, refresh_token, expires_at, token_endpoint, .. } = credential {
                    let legacy_creds = legacy_auth::XaiOAuthCredentials {
                        access_token: access_token.clone(),
                        refresh_token: refresh_token.clone(),
                        expires_at: *expires_at,
                        token_endpoint: token_endpoint.clone().unwrap_or_default(),
                        redirect_uri: "".to_string(),
                        last_refreshed: chrono::Utc::now(),
                    };

                    legacy_auth::save_xai_oauth_credentials_encrypted(&legacy_creds, &self.passphrase)?;
                    Ok(())
                } else {
                    Err(anyhow::anyhow!("Unexpected credential shape for OAuth save"))
                }
            }

            _ => Err(anyhow::anyhow!(
                "EncryptedFileCredentialStore cannot yet save credentials for provider '{}'",
                profile.id
            )),
        }
    }
}
