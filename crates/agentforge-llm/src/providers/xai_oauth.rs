//! xAI / Grok OAuth 2.0 integration (supports any Grok subscription via SuperGrok / paid accounts).
//!
//! This mirrors the working implementation from Hermes (the one that actually lets
//! normal Grok subscribers connect without a separate console API key).
//!
//! Key learnings from the Hermes Grok OAuth flow:
//! - Uses official OIDC discovery at https://auth.x.ai/.well-known/openid-configuration
//! - Hardcoded public client_id used by the official Grok CLI
//! - Important query param `plan=generic` to unlock the generic OAuth plan tier
//!   (this is what makes "any Grok subscription" work instead of only allow-listed dev accounts)
//! - Full PKCE (S256)
//! - Scopes include both `grok-cli:access` and `api:access` so the resulting token works on https://api.x.ai/v1
//! - Loopback redirect for desktop / CLI flows

use serde::{Deserialize, Serialize};

#[cfg(feature = "oauth")]
use uuid;

pub const XAI_OAUTH_ISSUER: &str = "https://auth.x.ai";
pub const XAI_OAUTH_DISCOVERY_URL: &str = "https://auth.x.ai/.well-known/openid-configuration";
pub const XAI_OAUTH_CLIENT_ID: &str = "b1a00492-073a-47ea-816f-4c329264a828";
pub const XAI_OAUTH_SCOPE: &str = "openid profile email offline_access grok-cli:access api:access";

pub const XAI_OAUTH_REDIRECT_HOST: &str = "127.0.0.1";
pub const XAI_OAUTH_REDIRECT_PORT: u16 = 56121;
pub const XAI_OAUTH_REDIRECT_PATH: &str = "/callback";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XaiOAuthConfig {
    pub client_id: String,
    pub redirect_uri: String,
    pub authorization_endpoint: Option<String>,
    pub token_endpoint: Option<String>,
}

impl Default for XaiOAuthConfig {
    fn default() -> Self {
        Self {
            client_id: XAI_OAUTH_CLIENT_ID.to_string(),
            redirect_uri: format!(
                "http://{}:{}{}",
                XAI_OAUTH_REDIRECT_HOST, XAI_OAUTH_REDIRECT_PORT, XAI_OAUTH_REDIRECT_PATH
            ),
            authorization_endpoint: None,
            token_endpoint: None,
        }
    }
}

/// Performs OIDC discovery against auth.x.ai to get the real current endpoints.
/// This is what Hermes does and is the correct way to stay resilient.
pub async fn discover_xai_endpoints() -> anyhow::Result<(String, String)> {
    let client = reqwest::Client::new();
    let resp = client
        .get(XAI_OAUTH_DISCOVERY_URL)
        .header("Accept", "application/json")
        .send()
        .await?
        .error_for_status()?
        .json::<serde_json::Value>()
        .await?;

    let auth_ep = resp["authorization_endpoint"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("missing authorization_endpoint in discovery"))?
        .to_string();

    let token_ep = resp["token_endpoint"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("missing token_endpoint in discovery"))?
        .to_string();

    Ok((auth_ep, token_ep))
}

/// Builds the full authorization URL with PKCE + the critical `plan=generic` param
/// that Hermes discovered is required to support regular Grok subscriptions.
pub fn build_authorize_url(
    authorization_endpoint: &str,
    redirect_uri: &str,
    code_challenge: &str,
    state: &str,
    nonce: &str,
) -> String {
    let params = [
        ("response_type", "code"),
        ("client_id", XAI_OAUTH_CLIENT_ID),
        ("redirect_uri", redirect_uri),
        ("scope", XAI_OAUTH_SCOPE),
        ("code_challenge", code_challenge),
        ("code_challenge_method", "S256"),
        ("state", state),
        ("nonce", nonce),
        ("plan", "generic"),           // <-- this is the magic for any Grok sub
        ("referrer", "agentforge"),    // attribution, like hermes-agent
    ];

    let query = params
        .iter()
        .map(|(k, v)| format!("{}={}", k, urlencoding::encode(v)))
        .collect::<Vec<_>>()
        .join("&");

    format!("{}?{}", authorization_endpoint, query)
}

// =============================================================================
// PKCE helpers (RFC 7636) - exactly as used by the working Hermes implementation
// =============================================================================

pub fn generate_pkce_verifier() -> String {
    // 43-128 chars recommended. 64 bytes base64url is common and safe.
    use rand::Rng;
    let mut rng = rand::thread_rng();
    let bytes: Vec<u8> = (0..64).map(|_| rng.gen()).collect();
    base64::Engine::encode(&base64::engine::general_purpose::URL_SAFE_NO_PAD, &bytes)
}

pub fn generate_pkce_challenge(verifier: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(verifier.as_bytes());
    let hash = hasher.finalize();
    base64::Engine::encode(&base64::engine::general_purpose::URL_SAFE_NO_PAD, &hash)
}

// =============================================================================
// Token exchange (modeled on the battle-tested Hermes version)
// =============================================================================

#[derive(Debug, Clone, Deserialize)]
pub struct XaiTokenResponse {
    pub access_token: String,
    pub token_type: Option<String>,
    pub expires_in: Option<u64>,
    pub refresh_token: Option<String>,
    pub id_token: Option<String>,
    pub scope: Option<String>,
}

/// Exchange the authorization code + PKCE verifier for tokens.
/// This must send both code_verifier and the original code_challenge for robustness
/// (Hermes does this as defense-in-depth because some xAI paths re-validate the challenge).
pub async fn exchange_code_for_tokens(
    token_endpoint: &str,
    code: &str,
    redirect_uri: &str,
    code_verifier: &str,
    code_challenge: &str,
) -> anyhow::Result<XaiTokenResponse> {
    let client = reqwest::Client::new();

    let params = [
        ("grant_type", "authorization_code"),
        ("code", code),
        ("redirect_uri", redirect_uri),
        ("client_id", XAI_OAUTH_CLIENT_ID),
        ("code_verifier", code_verifier),
        // Echoing the challenge is what Hermes does to avoid "code challenge required" errors
        ("code_challenge", code_challenge),
        ("code_challenge_method", "S256"),
    ];

    let resp = client
        .post(token_endpoint)
        .header("Content-Type", "application/x-www-form-urlencoded")
        .form(&params)
        .send()
        .await?
        .error_for_status()?;

    let json: serde_json::Value = resp.json().await?;

    if let Some(err) = json.get("error") {
        anyhow::bail!("xAI token exchange error: {}", err);
    }

    let access_token = json["access_token"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("no access_token in response"))?
        .to_string();

    Ok(XaiTokenResponse {
        access_token,
        token_type: json["token_type"].as_str().map(|s| s.to_string()),
        expires_in: json["expires_in"].as_u64(),
        refresh_token: json["refresh_token"].as_str().map(|s| s.to_string()),
        id_token: json["id_token"].as_str().map(|s| s.to_string()),
        scope: json["scope"].as_str().map(|s| s.to_string()),
    })
}

// =============================================================================
// Refresh (ported from Hermes refresh_xai_oauth_pure)
// =============================================================================

/// Public so the encrypted storage layer can perform automatic token refresh.
#[cfg(feature = "oauth")]
pub async fn refresh_access_token(
    refresh_token: &str,
    token_endpoint: &str,
) -> anyhow::Result<XaiTokenResponse> {
    let client = reqwest::Client::new();

    let params = [
        ("grant_type", "refresh_token"),
        ("client_id", XAI_OAUTH_CLIENT_ID),
        ("refresh_token", refresh_token),
    ];

    let resp = client
        .post(token_endpoint)
        .header("Content-Type", "application/x-www-form-urlencoded")
        .form(&params)
        .send()
        .await?
        .error_for_status()?;

    let json: serde_json::Value = resp.json().await?;

    let access_token = json["access_token"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("refresh did not return access_token"))?
        .to_string();

    Ok(XaiTokenResponse {
        access_token,
        token_type: json["token_type"].as_str().map(|s| s.to_string()),
        expires_in: json["expires_in"].as_u64(),
        refresh_token: json["refresh_token"].as_str().map(|s| s.to_string()),
        id_token: json["id_token"].as_str().map(|s| s.to_string()),
        scope: json["scope"].as_str().map(|s| s.to_string()),
    })
}

// =============================================================================
// Full Login Flow with Local Loopback Server (Hermes-style)
// =============================================================================

#[cfg(feature = "oauth")]
pub use axum::{extract::Query, response::Html, routing::get, Router};
#[cfg(feature = "oauth")]
use std::net::SocketAddr;


#[derive(Debug, Clone)]
pub struct XaiLoginResult {
    pub tokens: XaiTokenResponse,
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    pub redirect_uri: String,
}

/// Starts a complete xAI Grok OAuth login flow (matching Hermes behavior).
///
/// This will:
/// 1. Perform OIDC discovery
/// 2. Generate PKCE + state + nonce
/// 3. Start a temporary local server on 127.0.0.1:56121
/// 4. Build the authorize URL with `plan=generic`
/// 5. Open the browser (best effort)
/// 6. Wait for the callback
/// 7. Exchange the code for tokens
/// 8. Return everything needed to use the tokens with `GrokClient`
#[cfg(feature = "oauth")]
pub async fn start_xai_oauth_login() -> anyhow::Result<XaiLoginResult> {
    let (auth_ep, token_ep) = discover_xai_endpoints().await?;

    let redirect_uri = format!(
        "http://{}:{}{}",
        XAI_OAUTH_REDIRECT_HOST, XAI_OAUTH_REDIRECT_PORT, XAI_OAUTH_REDIRECT_PATH
    );

    // PKCE
    let code_verifier = generate_pkce_verifier();
    let code_challenge = generate_pkce_challenge(&code_verifier);

    let state = uuid::Uuid::new_v4().to_string();
    let nonce = uuid::Uuid::new_v4().to_string();

    let authorize_url = build_authorize_url(
        &auth_ep,
        &redirect_uri,
        &code_challenge,
        &state,
        &nonce,
    );

    println!("Opening browser for xAI Grok OAuth...");
    println!("If it doesn't open automatically, visit:\n{}\n", authorize_url);

    // Best-effort browser open
    if let Err(_) = webbrowser::open(&authorize_url) {
        println!("Could not open browser automatically. Please open the URL above.");
    }

    // Start local callback server and wait for code
    let (code_tx, mut code_rx) = tokio::sync::mpsc::channel::<(String, String)>(1);

    let app = Router::new().route(
        XAI_OAUTH_REDIRECT_PATH,
        get(move |Query(params): Query<std::collections::HashMap<String, String>>| {
            let code = params.get("code").cloned().unwrap_or_default();
            let returned_state = params.get("state").cloned().unwrap_or_default();
            let error = params.get("error").cloned();

            let tx = code_tx.clone();

            async move {
                if let Some(err) = error {
                    let _ = tx.send(("".to_string(), err)).await;
                    return Html("Authorization failed. You can close this window.".to_string());
                }

                let _ = tx.send((code, returned_state)).await;
                Html("Authorization successful! You can close this window and return to AgentForge.".to_string())
            }
        }),
    );

    let addr: SocketAddr = format!("{}:{}", XAI_OAUTH_REDIRECT_HOST, XAI_OAUTH_REDIRECT_PORT)
        .parse()
        .unwrap();

    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("Waiting for xAI callback on {} ...", redirect_uri);

    let server = axum::serve(listener, app);

    // Run server until we get the code or timeout
    let server_handle = tokio::spawn(async move {
        server.await
    });

    // Wait for the callback (with timeout)
    let (received_code, received_state) = tokio::time::timeout(
        std::time::Duration::from_secs(300), // 5 minutes
        code_rx.recv(),
    )
    .await
    .map_err(|_| anyhow::anyhow!("Timed out waiting for xAI OAuth callback"))?
    .ok_or_else(|| anyhow::anyhow!("OAuth callback channel closed"))?;

    // Shutdown the server (best effort)
    server_handle.abort();

    if received_code.is_empty() {
        anyhow::bail!("xAI returned an error during authorization: {}", received_state);
    }

    if received_state != state {
        anyhow::bail!("State mismatch in xAI OAuth callback (possible CSRF)");
    }

    // Exchange the code
    let tokens = exchange_code_for_tokens(
        &token_ep,
        &received_code,
        &redirect_uri,
        &code_verifier,
        &code_challenge,
    )
    .await?;

    if tokens.access_token.is_empty() {
        anyhow::bail!("xAI token exchange did not return an access_token");
    }

    println!("xAI Grok OAuth login successful!");

    Ok(XaiLoginResult {
        tokens,
        authorization_endpoint: auth_ep,
        token_endpoint: token_ep,
        redirect_uri,
    })
}