//! Factory for turning a `ModelProviderProfile` + credentials into a live `LlmClient`.

use crate::{GrokClient, LlmClient};

use super::{AuthMethod, ModelProviderProfile, ResolvedCredential};

/// Given a provider profile and resolved credentials, produce a ready-to-use LLM client.
///
/// This is intentionally a simple `match` today. As we add more providers
/// (Claude, OpenAI Codex OAuth, etc.), we can evolve this into a registry
/// of factories if needed.
pub fn resolve_llm_client(
    profile: &ModelProviderProfile,
    credential: ResolvedCredential,
) -> anyhow::Result<Box<dyn LlmClient>> {
    match (&profile.auth_method, credential) {
        (AuthMethod::OAuth { provider, .. }, ResolvedCredential::OAuthToken { access_token, .. }) => {
            match provider.as_str() {
                "xai" | "grok" | "xai-oauth" => {
                    let client = GrokClient::new_with_oauth_token(access_token);
                    Ok(Box::new(client))
                }
                other => {
                    Err(anyhow::anyhow!(
                        "OAuth provider '{}' is not yet supported in resolve_llm_client",
                        other
                    ))
                }
            }
        }

        (AuthMethod::ApiKey { .. }, ResolvedCredential::ApiKey(key)) => {
            // For now we only have a Grok key path via the same client.
            // When we have more clients we’ll expand this.
            let client = GrokClient::new_with_api_key(key);
            Ok(Box::new(client))
        }

        (AuthMethod::None, ResolvedCredential::None) => {
            Err(anyhow::anyhow!(
                "Provider '{}' requires a local model client which is not yet implemented",
                profile.id
            ))
        }

        _ => Err(anyhow::anyhow!(
            "Mismatch between AuthMethod and ResolvedCredential for provider '{}'",
            profile.id
        )),
    }
}
