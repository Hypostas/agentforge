//! Encrypted storage for xAI Grok OAuth credentials (Phase 0).
//!
//! Uses Argon2id + XChaCha20-Poly1305. Simple, modern, and reliable.

use argon2::{Argon2, PasswordHasher, password_hash::SaltString};
use chacha20poly1305::{
    aead::{Aead, KeyInit},
    XChaCha20Poly1305,
};
use chrono::{DateTime, Utc};
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const AGENTFORGE_HOME_ENV: &str = "AGENTFORGE_HOME";
const DEFAULT_AUTH_DIR: &str = "auth";
const XAI_OAUTH_FILE: &str = "xai-oauth.enc";
const SALT_LEN: usize = 32;
const NONCE_LEN: usize = 24;
const KEY_LEN: usize = 32;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XaiOAuthCredentials {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_at: Option<DateTime<Utc>>,
    pub token_endpoint: String,
    pub redirect_uri: String,
    pub last_refreshed: DateTime<Utc>,
}

pub fn xai_oauth_credentials_path() -> PathBuf {
    let base = std::env::var(AGENTFORGE_HOME_ENV)
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            dirs::home_dir().expect("home dir").join(".agentforge")
        });

    base.join(DEFAULT_AUTH_DIR).join(XAI_OAUTH_FILE)
}

fn derive_key(passphrase: &str, salt: &[u8]) -> anyhow::Result<[u8; KEY_LEN]> {
    let salt = SaltString::encode_b64(salt).map_err(|e| anyhow::anyhow!("salt error: {}", e))?;
    let hash = Argon2::default()
        .hash_password(passphrase.as_bytes(), &salt)
        .map_err(|e| anyhow::anyhow!("argon2: {}", e))?;

    let mut key = [0u8; KEY_LEN];
    key.copy_from_slice(&hash.hash.unwrap().as_bytes()[..KEY_LEN]);
    Ok(key)
}

pub fn save_xai_oauth_credentials_encrypted(
    creds: &XaiOAuthCredentials,
    passphrase: &SecretString,
) -> anyhow::Result<()> {
    let path = xai_oauth_credentials_path();
    if let Some(p) = path.parent() {
        std::fs::create_dir_all(p)?;
    }

    let plaintext = serde_json::to_vec(creds)?;

    let mut salt = [0u8; SALT_LEN];
    let mut nonce = [0u8; NONCE_LEN];
    use rand::RngCore;
    rand::thread_rng().fill_bytes(&mut salt);
    rand::thread_rng().fill_bytes(&mut nonce);

    let key = derive_key(passphrase.expose_secret(), &salt)?;

    let cipher = XChaCha20Poly1305::new(&key.into());
    let ciphertext = cipher
        .encrypt(&nonce.into(), plaintext.as_ref())
        .map_err(|e| anyhow::anyhow!("encrypt: {}", e))?;

    let mut blob = Vec::with_capacity(SALT_LEN + NONCE_LEN + ciphertext.len());
    blob.extend_from_slice(&salt);
    blob.extend_from_slice(&nonce);
    blob.extend_from_slice(&ciphertext);

    std::fs::write(&path, blob)?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = std::fs::metadata(&path)?.permissions();
        perms.set_mode(0o600);
        std::fs::set_permissions(&path, perms)?;
    }

    Ok(())
}

pub fn load_xai_oauth_credentials_encrypted(
    passphrase: &SecretString,
) -> anyhow::Result<Option<XaiOAuthCredentials>> {
    let path = xai_oauth_credentials_path();
    if !path.exists() {
        return Ok(None);
    }

    let blob = std::fs::read(&path)?;
    if blob.len() < SALT_LEN + NONCE_LEN {
        return Err(anyhow::anyhow!("corrupted xAI OAuth file"));
    }

    let salt = &blob[..SALT_LEN];
    let nonce = &blob[SALT_LEN..SALT_LEN+NONCE_LEN];
    let ct = &blob[SALT_LEN+NONCE_LEN..];

    let key = derive_key(passphrase.expose_secret(), salt)?;

    let cipher = XChaCha20Poly1305::new(&key.into());
    let pt = cipher
        .decrypt(nonce.into(), ct)
        .map_err(|_| anyhow::anyhow!("wrong passphrase or corrupted file"))?;

    let creds: XaiOAuthCredentials = serde_json::from_slice(&pt)?;
    Ok(Some(creds))
}

pub fn credentials_need_refresh(creds: &XaiOAuthCredentials, skew_seconds: i64) -> bool {
    match creds.expires_at {
        Some(exp) => Utc::now() + chrono::Duration::seconds(skew_seconds) >= exp,
        None => true,
    }
}

/// High-level helper: load (and auto-refresh if needed) xAI OAuth credentials,
/// then return a ready-to-use `GrokClient`.
///
/// This is the one-liner most users of the storage layer will want.
#[cfg(feature = "oauth")]
pub async fn load_grok_client_from_xai_oauth_storage(
    passphrase: &SecretString,
    skew_seconds: i64,
) -> anyhow::Result<crate::GrokClient> {
    let creds = load_and_refresh_xai_oauth_credentials_if_needed(passphrase, skew_seconds)
        .await?
        .ok_or_else(|| {
            anyhow::anyhow!(
                "No xAI OAuth credentials found. Run the login flow first (start_xai_oauth_login)."
            )
        })?;

    Ok(crate::GrokClient::new_with_oauth_token(creds.access_token))
}

/// Loads credentials from encrypted storage.
///
/// If the access token is close to expiring (within `skew_seconds`), it will
/// automatically perform a refresh using the stored refresh_token, save the
/// new tokens back to disk (still encrypted), and return the fresh credentials.
///
/// This is the recommended way to get usable Grok OAuth credentials.
pub async fn load_and_refresh_xai_oauth_credentials_if_needed(
    passphrase: &SecretString,
    skew_seconds: i64,
) -> anyhow::Result<Option<XaiOAuthCredentials>> {
    let mut creds = match load_xai_oauth_credentials_encrypted(passphrase)? {
        Some(c) => c,
        None => return Ok(None),
    };

    if credentials_need_refresh(&creds, skew_seconds) {
        if let Some(refresh_token) = &creds.refresh_token {
            // We need to call the refresh function from the oauth module.
            // For now we re-export it via the crate root when the feature is enabled.
            let refreshed = crate::providers::xai_oauth::refresh_access_token(
                refresh_token,
                &creds.token_endpoint,
            )
            .await?;

            // Update the struct
            creds.access_token = refreshed.access_token;
            if let Some(new_rt) = refreshed.refresh_token {
                creds.refresh_token = Some(new_rt);
            }
            if let Some(exp) = refreshed.expires_in {
                creds.expires_at = Some(Utc::now() + chrono::Duration::seconds(exp as i64));
            }
            creds.last_refreshed = Utc::now();

            // Persist the refreshed tokens (still encrypted with the same passphrase)
            save_xai_oauth_credentials_encrypted(&creds, passphrase)?;
        } else {
            // No refresh token — user will have to re-login eventually
            return Err(anyhow::anyhow!(
                "xAI OAuth credentials are expired and no refresh_token is available. Please re-authenticate."
            ));
        }
    }

    Ok(Some(creds))
}