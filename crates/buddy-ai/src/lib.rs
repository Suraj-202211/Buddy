//! buddy-ai: AI provider abstraction, Ollama streaming client, Gemini adapter, and Hybrid Router.

use serde::{Deserialize, Serialize};
use std::time::Duration;
use thiserror::Error;
use tokio::sync::watch;

#[derive(Debug, Error)]
pub enum AiError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("Provider returned error status {0}: {1}")]
    Api(u16, String),
    #[error("Cloud provider blocked: Local-Only Privacy Mode is enabled")]
    LocalOnlyBlocked,
    #[error("Gemini API key not configured (set GEMINI_API_KEY)")]
    MissingApiKey,
    #[error("Generation cancelled by user")]
    Cancelled,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AiMode {
    Local,
    Cloud,
    Auto,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OllamaStatus {
    pub connected: bool,
    pub base_url: String,
    pub models: Vec<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Deserialize)]
struct TagsResponse {
    models: Vec<TagModel>,
}

#[derive(Debug, Deserialize)]
struct TagModel {
    name: String,
}

#[derive(Debug, Serialize)]
struct OllamaChatRequest<'a> {
    model: &'a str,
    messages: &'a [ChatMessage],
    stream: bool,
    options: OllamaOptions,
}

#[derive(Debug, Serialize)]
struct OllamaOptions {
    num_ctx: u32,
}

#[derive(Debug, Deserialize)]
struct OllamaChatResponse {
    message: ChatMessage,
}

#[derive(Debug, Deserialize)]
struct OllamaStreamChunk {
    message: Option<ChatMessage>,
    done: Option<bool>,
}

pub struct OllamaClient {
    base_url: String,
    http: reqwest::Client,
}

impl OllamaClient {
    pub fn new(base_url: Option<String>) -> Self {
        let url = base_url
            .unwrap_or_else(|| "http://localhost:11434".to_string())
            .trim_end_matches('/')
            .to_string();
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(120))
            .connect_timeout(Duration::from_secs(3))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self { base_url: url, http }
    }

    pub async fn check_health(&self) -> OllamaStatus {
        let url = format!("{}/api/tags", self.base_url);
        match self.http.get(&url).send().await {
            Ok(resp) if resp.status().is_success() => match resp.json::<TagsResponse>().await {
                Ok(tags) => OllamaStatus {
                    connected: true,
                    base_url: self.base_url.clone(),
                    models: tags.models.into_iter().map(|m| m.name).collect(),
                    error: None,
                },
                Err(e) => OllamaStatus {
                    connected: false,
                    base_url: self.base_url.clone(),
                    models: vec![],
                    error: Some(format!("Invalid response from Ollama: {e}")),
                },
            },
            Ok(resp) => OllamaStatus {
                connected: false,
                base_url: self.base_url.clone(),
                models: vec![],
                error: Some(format!("HTTP {}", resp.status())),
            },
            Err(e) => OllamaStatus {
                connected: false,
                base_url: self.base_url.clone(),
                models: vec![],
                error: Some(e.to_string()),
            },
        }
    }

    pub async fn chat(&self, model: &str, messages: &[ChatMessage]) -> Result<String, AiError> {
        let url = format!("{}/api/chat", self.base_url);
        let req = OllamaChatRequest {
            model,
            messages,
            stream: false,
            options: OllamaOptions { num_ctx: 4096 },
        };
        let resp = self.http.post(&url).json(&req).send().await?;
        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(AiError::Api(status.as_u16(), body));
        }
        let parsed: OllamaChatResponse = resp.json().await?;
        Ok(parsed.message.content)
    }

    pub async fn chat_stream<F>(
        &self,
        model: &str,
        messages: &[ChatMessage],
        mut cancel_rx: watch::Receiver<bool>,
        mut on_chunk: F,
    ) -> Result<(), AiError>
    where
        F: FnMut(&str),
    {
        let url = format!("{}/api/chat", self.base_url);
        let req = OllamaChatRequest {
            model,
            messages,
            stream: true,
            options: OllamaOptions { num_ctx: 4096 },
        };
        let mut resp = self.http.post(&url).json(&req).send().await?;
        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(AiError::Api(status.as_u16(), body));
        }

        let mut buffer = String::new();

        loop {
            tokio::select! {
                _ = cancel_rx.changed() => {
                    if *cancel_rx.borrow() {
                        return Err(AiError::Cancelled);
                    }
                }
                next = resp.chunk() => {
                    match next {
                        Ok(Some(bytes)) => {
                            buffer.push_str(&String::from_utf8_lossy(&bytes));
                            while let Some(pos) = buffer.find('\n') {
                                let line = buffer[..pos].trim().to_string();
                                buffer = buffer[pos + 1..].to_string();
                                if line.is_empty() { continue; }
                                if let Ok(chunk) = serde_json::from_str::<OllamaStreamChunk>(&line) {
                                    if let Some(msg) = chunk.message {
                                        if !msg.content.is_empty() {
                                            on_chunk(&msg.content);
                                        }
                                    }
                                    if chunk.done.unwrap_or(false) {
                                        return Ok(());
                                    }
                                }
                            }
                        }
                        Err(e) => return Err(AiError::Http(e)),
                        Ok(None) => return Ok(()),
                    }
                }
            }
        }
    }
}

/// Gemini Cloud Adapter (reads GEMINI_API_KEY from environment; never hardcodes keys).
pub struct GeminiClient {
    http: reqwest::Client,
}

impl GeminiClient {
    pub fn new() -> Self {
        Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(60))
                .build()
                .unwrap_or_else(|_| reqwest::Client::new()),
        }
    }

    pub fn is_configured() -> bool {
        std::env::var("GEMINI_API_KEY")
            .map(|k| !k.trim().is_empty())
            .unwrap_or(false)
    }

    pub async fn chat(&self, model: &str, messages: &[ChatMessage]) -> Result<String, AiError> {
        let api_key = std::env::var("GEMINI_API_KEY").map_err(|_| AiError::MissingApiKey)?;
        if api_key.trim().is_empty() {
            return Err(AiError::MissingApiKey);
        }

        let prompt = messages
            .iter()
            .map(|m| format!("{}: {}", m.role, m.content))
            .collect::<Vec<_>>()
            .join("\n");

        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            model, api_key
        );

        let body = serde_json::json!({
            "contents": [{ "parts": [{ "text": prompt }] }]
        });

        let resp = self.http.post(&url).json(&body).send().await?;
        let status = resp.status();
        if !status.is_success() {
            let err_text = resp.text().await.unwrap_or_default();
            return Err(AiError::Api(status.as_u16(), err_text));
        }

        let json: serde_json::Value = resp.json().await?;
        let text = json["candidates"][0]["content"]["parts"][0]["text"]
            .as_str()
            .unwrap_or("")
            .to_string();
        Ok(text)
    }
}

/// Hybrid AI Router: enforces Local-Only mode in Rust before dispatching to any cloud provider.
pub async fn route_chat(
    mode: AiMode,
    local_only: bool,
    local_model: &str,
    cloud_model: &str,
    messages: &[ChatMessage],
) -> Result<String, AiError> {
    if local_only && mode == AiMode::Cloud {
        return Err(AiError::LocalOnlyBlocked);
    }

    match mode {
        AiMode::Local => OllamaClient::new(None).chat(local_model, messages).await,
        AiMode::Cloud => GeminiClient::new().chat(cloud_model, messages).await,
        AiMode::Auto => {
            let ollama = OllamaClient::new(None);
            if ollama.check_health().await.connected {
                ollama.chat(local_model, messages).await
            } else if !local_only && GeminiClient::is_configured() {
                GeminiClient::new().chat(cloud_model, messages).await
            } else {
                Err(AiError::LocalOnlyBlocked)
            }
        }
    }
}
