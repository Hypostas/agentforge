use crate::{LlmClient, LlmRequest, LlmResponse, ToolCall};
use async_trait::async_trait;

/// Claude client via Anthropic Messages API.
pub struct ClaudeClient {
    api_key: String,
    model: String,
    client: reqwest::Client,
    base_url: String,
}

impl ClaudeClient {
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            model: "claude-3-5-sonnet-20241022".to_string(),
            client: reqwest::Client::new(),
            base_url: "https://api.anthropic.com/v1/messages".to_string(),
        }
    }

    pub fn with_model(mut self, model: impl Into<String>) -> Self {
        self.model = model.into();
        self
    }
}

#[async_trait]
impl LlmClient for ClaudeClient {
    async fn complete(&self, req: LlmRequest) -> anyhow::Result<LlmResponse> {
        // Convert our messages to Anthropic format (a bit different)
        let mut messages = Vec::new();
        let mut system = None;

        for m in req.messages {
            match m.role {
                agentforge_types::MessageRole::System => {
                    system = Some(m.content);
                }
                _ => {
                    messages.push(serde_json::json!({
                        "role": if m.role == agentforge_types::MessageRole::User { "user" } else { "assistant" },
                        "content": m.content
                    }));
                }
            }
        }

        let mut body = serde_json::json!({
            "model": self.model,
            "max_tokens": 4096,
            "messages": messages,
        });

        if let Some(sys) = system {
            body["system"] = serde_json::Value::String(sys);
        }

        if !req.tools.is_empty() {
            body["tools"] = serde_json::to_value(
                req.tools.iter().map(|t| {
                    serde_json::json!({
                        "name": t.name,
                        "description": t.description,
                        "input_schema": t.parameters
                    })
                }).collect::<Vec<_>>()
            ).unwrap();
        }

        let resp = self
            .client
            .post(&self.base_url)
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .header("content-type", "application/json")
            .json(&body)
            .send()
            .await?
            .error_for_status()?
            .json::<serde_json::Value>()
            .await?;

        // Anthropic returns content as an array of blocks
        if let Some(content_blocks) = resp["content"].as_array() {
            for block in content_blocks {
                if block["type"] == "tool_use" {
                    let calls = vec![ToolCall {
                        id: block["id"].as_str().unwrap_or("").to_string(),
                        name: block["name"].as_str().unwrap_or("").to_string(),
                        arguments: block["input"].clone(),
                    }];

                    return Ok(LlmResponse::ToolCalls {
                        calls,
                        model_used: self.model.clone(),
                        tokens_used: resp["usage"]["output_tokens"].as_u64().map(|x| x as u32),
                    });
                }
            }

            // Regular text
            let text = content_blocks
                .iter()
                .filter_map(|b| b["text"].as_str())
                .collect::<Vec<_>>()
                .join("\n");

            return Ok(LlmResponse::Message {
                content: text,
                model_used: self.model.clone(),
                tokens_used: resp["usage"]["output_tokens"].as_u64().map(|x| x as u32),
            });
        }

        Ok(LlmResponse::Message {
            content: "No content returned from Claude".to_string(),
            model_used: self.model.clone(),
            tokens_used: None,
        })
    }
}