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
use std::process::Stdio;
use std::time::{Duration, Instant};
use tokio::process::{Child, Command};
use tokio::sync::Mutex;
use tracing::{debug, info, warn};

/// OpenAI-compatible HTTP provider (works with `llama-server` Vulkan and LM Studio).
/// Optionally manages a local child process: spawns lazily on demand and kills it in `unload()`.
pub struct OpenAiCompatProvider {
    client: Client,
    base_url: String,
    model: String,
    api_key: Option<String>,
    managed_command: Option<String>,
    managed_args: Vec<String>,
    health_url: Option<String>,
    startup_timeout: Duration,
    child: Mutex<Option<Child>>,
}

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: Vec<ChatMessage<'a>>,
    temperature: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    response_format: Option<ResponseFormat<'a>>,
}

#[derive(Serialize)]
struct ChatMessage<'a> {
    role: &'a str,
    content: &'a str,
}

#[derive(Serialize)]
struct ResponseFormat<'a> {
    #[serde(rename = "type")]
    kind: &'a str,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Deserialize)]
struct ChatChoice {
    message: ChatChoiceMessage,
}

#[derive(Deserialize)]
struct ChatChoiceMessage {
    content: String,
}

impl OpenAiCompatProvider {
    pub fn new(cfg: LlmConfig) -> CoreResult<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(cfg.timeout_secs.max(10)))
            .build()?;
        let base_url = cfg.base_url.trim_end_matches('/').to_string();
        Ok(Self {
            client,
            base_url,
            model: cfg.model,
            api_key: cfg.api_key,
            managed_command: cfg.managed_command.filter(|s| !s.trim().is_empty()),
            managed_args: cfg.managed_args,
            health_url: cfg.health_url.filter(|s| !s.trim().is_empty()),
            startup_timeout: Duration::from_secs(cfg.startup_timeout_secs.max(5)),
            child: Mutex::new(None),
        })
    }

    async fn ensure_managed_server(&self) -> CoreResult<()> {
        let Some(cmd) = &self.managed_command else {
            return Ok(());
        };

        let mut guard = self.child.lock().await;
        if let Some(existing) = guard.as_mut() {
            if let Ok(None) = existing.try_wait() {
                return Ok(());
            }
            *guard = None;
        }

        info!(command = %cmd, "starting managed LLM server process");
        let child = Command::new(cmd)
            .args(&self.managed_args)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|err| CoreError::Llm(format!("failed to start '{cmd}': {err}")))?;
        *guard = Some(child);
        drop(guard);

        let health_url = self
            .health_url
            .clone()
            .unwrap_or_else(|| format!("{}/health", self.base_url));
        let deadline = Instant::now() + self.startup_timeout;
        while Instant::now() < deadline {
            if let Ok(resp) = self.client.get(&health_url).send().await {
                if resp.status().is_success() {
                    info!(url = %health_url, "managed LLM server is ready");
                    return Ok(());
                }
            }
            tokio::time::sleep(Duration::from_millis(500)).await;
        }

        let _ = self.unload().await;
        Err(CoreError::Llm(format!(
            "managed LLM server did not become healthy at {health_url} within {:?}",
            self.startup_timeout
        )))
    }
}

#[async_trait]
impl LlmProvider for OpenAiCompatProvider {
    fn name(&self) -> &str {
        if self.managed_command.is_some() {
            "openai_compat (managed)"
        } else {
            "openai_compat"
        }
    }

    async fn extract_items(
        &self,
        raw_text: &str,
        shelves: &[ShelfInfo],
        existing_cards: &[CardIndexEntry],
        lang: AppLanguage,
    ) -> CoreResult<ExtractionBatch> {
        self.ensure_managed_server().await?;

        let url = format!("{}/v1/chat/completions", self.base_url);
        let system_prompt = build_system_prompt(shelves, existing_cards, lang);
        let body = ChatRequest {
            model: &self.model,
            messages: vec![
                ChatMessage {
                    role: "system",
                    content: &system_prompt,
                },
                ChatMessage {
                    role: "user",
                    content: raw_text,
                },
            ],
            temperature: 0.1,
            response_format: Some(ResponseFormat {
                kind: "json_object",
            }),
        };

        debug!(model = %self.model, url = %url, "sending extraction request to OpenAI-compat LLM");
        let mut req = self.client.post(&url).json(&body);
        if let Some(key) = &self.api_key {
            if !key.trim().is_empty() {
                req = req.bearer_auth(key);
            }
        }

        let resp = req.send().await?;
        let status = resp.status();
        if !status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            return Err(CoreError::Llm(format!(
                "OpenAI-compatible server returned HTTP {status}: {text}"
            )));
        }

        let parsed: ChatResponse = resp.json().await?;
        let content = parsed
            .choices
            .first()
            .map(|c| c.message.content.as_str())
            .ok_or_else(|| CoreError::Llm("LLM response contained no choices".to_string()))?;
        parse_extraction_batch(content, raw_text, lang)
    }

    async fn summarize_article(
        &self,
        topic: &str,
        article_title: &str,
        article_text: &str,
        lang: AppLanguage,
    ) -> CoreResult<ArticleDigest> {
        self.ensure_managed_server().await?;

        let url = format!("{}/v1/chat/completions", self.base_url);
        let (system_prompt, user_prompt) =
            build_article_summary_prompt(topic, article_title, article_text, lang);
        let body = ChatRequest {
            model: &self.model,
            messages: vec![
                ChatMessage {
                    role: "system",
                    content: &system_prompt,
                },
                ChatMessage {
                    role: "user",
                    content: &user_prompt,
                },
            ],
            temperature: 0.2,
            response_format: Some(ResponseFormat {
                kind: "json_object",
            }),
        };

        debug!(model = %self.model, title = %article_title, "summarizing article via OpenAI-compat LLM");
        let mut req = self.client.post(&url).json(&body);
        if let Some(key) = &self.api_key {
            if !key.trim().is_empty() {
                req = req.bearer_auth(key);
            }
        }

        let resp = req.send().await?;
        let status = resp.status();
        if !status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            return Err(CoreError::Llm(format!(
                "OpenAI-compatible article summary returned HTTP {status}: {text}"
            )));
        }

        let parsed: ChatResponse = resp.json().await?;
        let content = parsed
            .choices
            .first()
            .map(|c| c.message.content.as_str())
            .ok_or_else(|| CoreError::Llm("LLM response contained no choices".to_string()))?;
        parse_article_digest(content)
    }

    async fn answer_question(
        &self,
        question: &str,
        vault_context: &str,
        lang: AppLanguage,
    ) -> CoreResult<VaultQaLlmResponse> {
        self.ensure_managed_server().await?;

        let url = format!("{}/v1/chat/completions", self.base_url);
        let (system_prompt, user_prompt) = build_qa_prompt(question, vault_context, lang);
        let body = ChatRequest {
            model: &self.model,
            messages: vec![
                ChatMessage {
                    role: "system",
                    content: &system_prompt,
                },
                ChatMessage {
                    role: "user",
                    content: &user_prompt,
                },
            ],
            temperature: 0.2,
            response_format: Some(ResponseFormat {
                kind: "json_object",
            }),
        };

        debug!(model = %self.model, "answering vault question via OpenAI-compat LLM");
        let mut req = self.client.post(&url).json(&body);
        if let Some(key) = &self.api_key {
            if !key.trim().is_empty() {
                req = req.bearer_auth(key);
            }
        }

        let resp = req.send().await?;
        let status = resp.status();
        if !status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            return Err(CoreError::Llm(format!(
                "OpenAI-compatible Q&A returned HTTP {status}: {text}"
            )));
        }

        let parsed: ChatResponse = resp.json().await?;
        let content = parsed
            .choices
            .first()
            .map(|c| c.message.content.as_str())
            .ok_or_else(|| CoreError::Llm("LLM response contained no choices".to_string()))?;
        parse_qa_response(content)
    }

    async fn unload(&self) -> CoreResult<()> {
        let mut guard = self.child.lock().await;
        if let Some(mut child) = guard.take() {
            info!("stopping managed LLM server process to free VRAM");
            if let Err(err) = child.kill().await {
                warn!(error = %err, "failed to kill managed LLM server process");
            }
            let _ = child.wait().await;
        }
        Ok(())
    }
}
