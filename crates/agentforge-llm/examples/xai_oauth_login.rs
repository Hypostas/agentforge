//! Example: Full xAI Grok OAuth login + encrypted storage flow
//!
//! Run with:
//!   cargo run --example xai_oauth_login --features "oauth oauth-storage"
//!
//! This demonstrates the complete Phase 0 experience:
//! - First run: full browser-based OAuth login (Hermes-compatible)
//! - Passphrase-protected encrypted storage of tokens
//! - Subsequent runs: automatic load + refresh + ready-to-use GrokClient

use agentforge_llm::{
    auth::{
        load_and_refresh_xai_oauth_credentials_if_needed,
        save_xai_oauth_credentials_encrypted,
        XaiOAuthCredentials,
    },
    start_xai_oauth_login, GrokClient, LlmClient,
};
use secrecy::SecretString;
use std::io::{self, Write};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("=== AgentForge — xAI Grok OAuth + Encrypted Storage Example ===\n");

    // Check if we already have credentials
    let creds_path = agentforge_llm::auth::xai_oauth_credentials_path();
    let has_creds = creds_path.exists();

    let passphrase = prompt_passphrase()?;

    let client = if has_creds {
        println!("Found existing encrypted xAI OAuth credentials at {:?}", creds_path);
        println!("Attempting to load + auto-refresh if needed...\n");

        // This is the recommended high-level helper
        match agentforge_llm::load_grok_client_from_xai_oauth_storage(&passphrase, 120).await {
            Ok(c) => {
                println!("✓ Successfully loaded (and refreshed if needed) Grok client from storage.\n");
                c
            }
            Err(e) => {
                eprintln!("Failed to load/refresh credentials: {}", e);
                eprintln!("Falling back to fresh login...\n");
                do_fresh_login(&passphrase).await?
            }
        }
    } else {
        println!("No existing credentials found. Starting fresh OAuth login...\n");
        do_fresh_login(&passphrase).await?
    };

    // Make a real call to prove everything works
    println!("Making a test call to Grok API...\n");

    use agentforge_llm::{LlmRequest, LlmResponse};
    use agentforge_types::{AgentMessage, MessageRole};

    let req = LlmRequest {
        system: Some("You are a helpful assistant.".to_string()),
        messages: vec![AgentMessage {
            role: MessageRole::User,
            content: "Say hello and confirm you are Grok via the xAI API.".to_string(),
            timestamp: chrono::Utc::now(),
        }],
        model_preference: Some("grok".to_string()),
        tools: vec![],
    };

    match client.complete(req).await? {
        LlmResponse::Message { content, model_used, .. } => {
            println!("Grok ({}) responded:\n{}\n", model_used, content);
        }
        _ => println!("Got a tool call response (unexpected in this simple test)."),
    }

    println!("✅ Success! Your Grok OAuth tokens are stored encrypted and ready for use.");
    println!("Next time you run this (with the same passphrase), it will load instantly.");

    Ok(())
}

async fn do_fresh_login(passphrase: &SecretString) -> anyhow::Result<GrokClient> {
    println!("Starting xAI Grok OAuth login flow (this matches the Hermes implementation).");
    println!("A browser window should open. Complete the login in your browser.\n");

    let login_result = start_xai_oauth_login().await?;

    let creds = XaiOAuthCredentials {
        access_token: login_result.tokens.access_token.clone(),
        refresh_token: login_result.tokens.refresh_token.clone(),
        expires_at: login_result.tokens.expires_in.map(|e| {
            chrono::Utc::now() + chrono::Duration::seconds(e as i64)
        }),
        token_endpoint: login_result.token_endpoint.clone(),
        redirect_uri: login_result.redirect_uri.clone(),
        last_refreshed: chrono::Utc::now(),
    };

    // Save encrypted
    save_xai_oauth_credentials_encrypted(&creds, passphrase)?;
    println!("✓ Credentials encrypted and saved successfully.\n");

    Ok(GrokClient::new_with_oauth_token(login_result.tokens.access_token))
}

fn prompt_passphrase() -> anyhow::Result<SecretString> {
    print!("Enter passphrase for encrypted xAI OAuth storage: ");
    io::stdout().flush()?;

    // Use rpassword for hidden input when available
    let passphrase = rpassword::prompt_password("")?;
    if passphrase.trim().is_empty() {
        return Err(anyhow::anyhow!("Passphrase cannot be empty"));
    }

    Ok(SecretString::new(passphrase.into()))
}