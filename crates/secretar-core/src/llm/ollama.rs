use crate::config::{AppLanguage, LlmConfig};
use crate::domain::{
    ArticleDigest, CardIndexEntry, ExtractionBatch, ShelfInfo, VaultQaLlmResponse,
};
use crate::error::{CoreError, CoreResult};
use crate::llm::parser::{parse_article_digest, parse_extraction_batch, parse_qa_response};
use crate::llm::prompt::{build_article_summary_prompt, build_qa_prompt, build_system_prompt};
use crate::llm::LlmProvider;
use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::Duration;
use tracing::{debug, info, warn};

/// Local Ollama HTTP provider with explicit VRAM eviction (`keep_alive: 0`).
pub struct OllamaProvider {
    client: Client,
    base_url: String,
    model: String,
    keep_alive: Value,
}

#[derive(Serialize)]
struct OllamaChatRequest<'a> {
    model: &'a str,
    messages: Vec<OllamaMessage<'a>>,
    stream: bool,
    format: &'a str,
    keep_alive: &'a Value,
    options: OllamaOptions,
}

#[derive(Serialize)]
struct OllamaMessage<'a> {
    role: &'a str,
    content: &'a str,
}

#[derive(Serialize)]
struct OllamaOptions {
    temperature: f32,
}

#[derive(Deserialize)]
struct OllamaChatResponse {
    message: OllamaResponseMessage,
}

#[derive(Deserialize)]
struct OllamaResponseMessage {
    content: String,
}

#[derive(Serialize)]
struct OllamaUnloadRequest<'a> {
    model: &'a str,
    prompt: &'a str,
    keep_alive: u64,
    stream: bool,
}

impl OllamaProvider {
    pub fn new(cfg: LlmConfig) -> CoreResult<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(cfg.timeout_secs.max(10)))
            .build()?;
        let base_url = cfg.base_url.trim_end_matches('/').to_string();
        let keep_alive = parse_keep_alive(&cfg.keep_alive);
        Ok(Self {
            client,
            base_url,
            model: cfg.model,
            keep_alive,
        })
    }
}

fn parse_keep_alive(raw: &str) -> Value {
    let trimmed = raw.trim();
    if let Ok(num) = trimmed.parse::<i64>() {
        Value::from(num)
    } else if trimmed.is_empty() {
        Value::from(0)
    } else {
        Value::from(trimmed)
    }
}

#[async_trait]
impl LlmProvider for OllamaProvider {
    fn name(&self) -> &str {
        "ollama"
    }

    async fn extract_items(
        &self,
        raw_text: &str,
        shelves: &[ShelfInfo],
        existing_cards: &[CardIndexEntry],
        lang: AppLanguage,
    ) -> CoreResult<ExtractionBatch> {
        let url = format!("{}/api/chat", self.base_url);
        let system_prompt = build_system_prompt(shelves, existing_cards, lang);
        let body = OllamaChatRequest {
            model: &self.model,
            messages: vec![
                OllamaMessage {
                    role: "system",
                    content: &system_prompt,
                },
                OllamaMessage {
                    role: "user",
                    content: raw_text,
                },
            ],
            stream: false,
            format: "json",
            keep_alive: &self.keep_alive,
            options: OllamaOptions { temperature: 0.1 },
        };

        debug!(model = %self.model, url = %url, "sending extraction request to Ollama");
        let resp = self.client.post(&url).json(&body).send().await?;
        let status = resp.status();
        if !status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            return Err(CoreError::Llm(format!(
                "Ollama returned HTTP {status}: {text}"
            )));
        }

        let parsed: OllamaChatResponse = resp.json().await?;
        parse_extraction_batch(&parsed.message.content, raw_text, lang)
    }

    async fn summarize_article(
        &self,
        topic: &str,
        article_title: &str,
        article_text: &str,
        lang: AppLanguage,
    ) -> CoreResult<ArticleDigest> {
        let url = format!("{}/api/chat", self.base_url);
        let (system_prompt, user_prompt) =
            build_article_summary_prompt(topic, article_title, article_text, lang);
        let body = OllamaChatRequest {
            model: &self.model,
            messages: vec![
                OllamaMessage {
                    role: "system",
                    content: &system_prompt,
                },
                OllamaMessage {
                    role: "user",
                    content: &user_prompt,
                },
            ],
            stream: false,
            format: "json",
            keep_alive: &self.keep_alive,
            options: OllamaOptions { temperature: 0.2 },
        };

        debug!(model = %self.model, title = %article_title, "summarizing article via Ollama");
        let resp = self.client.post(&url).json(&body).send().await?;
        let status = resp.status();
        if !status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            return Err(CoreError::Llm(format!(
                "Ollama article summary returned HTTP {status}: {text}"
            )));
        }

        let parsed: OllamaChatResponse = resp.json().await?;
        parse_article_digest(&parsed.message.content)
    }

    async fn answer_question(
        &self,
        question: &str,
        vault_context: &str,
        lang: AppLanguage,
    ) -> CoreResult<VaultQaLlmResponse> {
        let url = format!("{}/api/chat", self.base_url);
        let (system_prompt, user_prompt) = build_qa_prompt(question, vault_context, lang);
        let body = OllamaChatRequest {
            model: &self.model,
            messages: vec![
                OllamaMessage {
                    role: "system",
                    content: &system_prompt,
                },
                OllamaMessage {
                    role: "user",
                    content: &user_prompt,
                },
            ],
            stream: false,
            format: "json",
            keep_alive: &self.keep_alive,
            options: OllamaOptions { temperature: 0.2 },
        };

        debug!(model = %self.model, "answering vault question via Ollama");
        let resp = self.client.post(&url).json(&body).send().await?;
        let status = resp.status();
        if !status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            return Err(CoreError::Llm(format!(
                "Ollama Q&A returned HTTP {status}: {text}"
            )));
        }

        let parsed: OllamaChatResponse = resp.json().await?;
        parse_qa_response(&parsed.message.content)
    }

    async fn unload(&self) -> CoreResult<()> {
        let url = format!("{}/api/generate", self.base_url);
        let body = OllamaUnloadRequest {
            model: &self.model,
            prompt: "",
            keep_alive: 0,
            stream: false,
        };
        match self.client.post(&url).json(&body).send().await {
            Ok(resp) => {
                if resp.status().is_success() {
                    info!(model = %self.model, "unloaded Ollama model from VRAM");
                } else {
                    warn!(
                        model = %self.model,
                        status = %resp.status(),
                        "Ollama unload returned non-success status"
                    );
                }
            }
            Err(err) => {
                warn!(model = %self.model, error = %err, "failed to reach Ollama for unload");
            }
        }
        Ok(())
    }
}
