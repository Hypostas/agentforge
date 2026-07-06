use crate::{LlmClient, LlmRequest, LlmResponse, ToolCall};
use async_trait::async_trait;

/// Grok client (xAI).
///
/// Supports two auth modes:
/// - API Key (from console.x.ai)
/// - OAuth access token (preferred for user-owned accounts via "Sign in with X")
///
/// Both use the same `Authorization: Bearer ...` header.
pub struct GrokClient {
    bearer_token: String,
    model: String,
    client: reqwest::Client,
    base_url: String,
}

impl GrokClient {
    /// Create client using a traditional xAI API key.
    pub fn new_with_api_key(api_key: impl Into<String>) -> Self {
        Self {
            bearer_token: api_key.into(),
            model: "grok-3".to_string(),
            client: reqwest::Client::new(),
            base_url: "https://api.x.ai/v1".to_string(),
        }
    }

    /// Create client using an OAuth access token obtained via xAI / X OAuth flow.
    /// This is the recommended path for AgentForge users who want to connect their personal Grok account.
    pub fn new_with_oauth_token(access_token: impl Into<String>) -> Self {
        Self {
            bearer_token: access_token.into(),
            model: "grok-3".to_string(),
            client: reqwest::Client::new(),
            base_url: "https://api.x.ai/v1".to_string(),
        }
    }

    pub fn with_model(mut self, model: impl Into<String>) -> Self {
        self.model = model.into();
        self
    }
}

#[async_trait]
impl LlmClient for GrokClient {
    async fn complete(&self, req: LlmRequest) -> anyhow::Result<LlmResponse> {
        let messages: Vec<serde_json::Value> = req
            .messages
            .into_iter()
            .map(|m| {
                serde_json::json!({
                    "role": match m.role {
                        agentforge_types::MessageRole::System => "system",
                        agentforge_types::MessageRole::User => "user",
                        agentforge_types::MessageRole::Assistant => "assistant",
                        agentforge_types::MessageRole::Tool => "tool",
                    },
                    "content": m.content
                })
            })
            .collect();

        let mut body = serde_json::json!({
            "model": self.model,
            "messages": messages,
            "temperature": 0.7,
        });

        if !req.tools.is_empty() {
            body["tools"] = serde_json::to_value(
                req.tools.iter().map(|t| {
                    serde_json::json!({
                        "type": "function",
                        "function": {
                            "name": t.name,
                            "description": t.description,
                            "parameters": t.parameters
                        }
                    })
                }).collect::<Vec<_>>()
            ).unwrap();
        }

        let resp = self
            .client
            .post(format!("{}/chat/completions", self.base_url))
            .header("Authorization", format!("Bearer {}", self.bearer_token))
            .json(&body)
            .send()
            .await?
            .error_for_status()?
            .json::<serde_json::Value>()
            .await?;

        // Parse the first choice
        let choice = &resp["choices"][0]["message"];

        if let Some(tool_calls) = choice.get("tool_calls").and_then(|v| v.as_array()) {
            let calls: Vec<ToolCall> = tool_calls
                .iter()
                .filter_map(|tc| {
                    let func = &tc["function"];
                    Some(ToolCall {
                        id: tc["id"].as_str()?.to_string(),
                        name: func["name"].as_str()?.to_string(),
                        arguments: serde_json::from_str(func["arguments"].as_str()?).ok()?,
                    })
                })
                .collect();

            return Ok(LlmResponse::ToolCalls {
                calls,
                model_used: self.model.clone(),
                tokens_used: resp["usage"]["total_tokens"].as_u64().map(|x| x as u32),
            });
        }

        let content = choice["content"].as_str().unwrap_or("").to_string();

        Ok(LlmResponse::Message {
            content,
            model_used: self.model.clone(),
            tokens_used: resp["usage"]["total_tokens"].as_u64().map(|x| x as u32),
        })
    }
}