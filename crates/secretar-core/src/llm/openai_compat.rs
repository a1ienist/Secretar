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

    async fn send_chat_request(
        &self,
        messages: &[ChatMessage<'_>],
        temperature: f32,
        context_label: &str,
    ) -> CoreResult<String> {
        let url = chat_completions_url(&self.base_url);
        let mut try_json_mode = true;

        loop {
            let body = ChatRequest {
                model: &self.model,
                messages: messages
                    .iter()
                    .map(|m| ChatMessage {
                        role: m.role,
                        content: m.content,
                    })
                    .collect(),
                temperature,
                response_format: try_json_mode.then_some(ResponseFormat {
                    kind: "json_object",
                }),
            };

            let mut req = self.client.post(&url).json(&body);
            if let Some(key) = &self.api_key {
                if !key.trim().is_empty() {
                    req = req.bearer_auth(key);
                }
            }

            let resp = req.send().await?;
            let status = resp.status();
            if status == reqwest::StatusCode::BAD_REQUEST && try_json_mode {
                let err_text = resp.text().await.unwrap_or_default();
                debug!(
                    model = %self.model,
                    url = %url,
                    status = %status,
                    body = %err_text,
                    "server rejected json_object response_format; retrying without it"
                );
                try_json_mode = false;
                continue;
            }
            if !status.is_success() {
                let text = resp.text().await.unwrap_or_default();
                return Err(CoreError::Llm(format!(
                    "OpenAI-compatible {context_label} returned HTTP {status}: {text}"
                )));
            }

            let parsed: ChatResponse = resp.json().await?;
            return parsed
                .choices
                .into_iter()
                .next()
                .map(|c| c.message.content)
                .ok_or_else(|| CoreError::Llm("LLM response contained no choices".to_string()));
        }
    }
}

/// Build the full chat completions endpoint URL for both local servers and cloud OpenAI-compatible APIs.
pub fn chat_completions_url(base_url: &str) -> String {
    let trimmed = base_url.trim().trim_end_matches('/');
    let lower = trimmed.to_lowercase();
    if lower.ends_with("/chat/completions") {
        trimmed.to_string()
    } else if lower.ends_with("/v1")
        || lower.ends_with("/v1beta/openai")
        || lower.ends_with("/openai")
        || lower.ends_with("/api/v1")
    {
        format!("{trimmed}/chat/completions")
    } else {
        format!("{trimmed}/v1/chat/completions")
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

        let system_prompt = build_system_prompt(shelves, existing_cards, lang);
        debug!(model = %self.model, base_url = %self.base_url, "sending extraction request to OpenAI-compat LLM");
        let messages = [
            ChatMessage {
                role: "system",
                content: &system_prompt,
            },
            ChatMessage {
                role: "user",
                content: raw_text,
            },
        ];
        let content = self
            .send_chat_request(&messages, 0.1, "server")
            .await?;
        parse_extraction_batch(&content, raw_text, lang)
    }

    async fn summarize_article(
        &self,
        topic: &str,
        article_title: &str,
        article_text: &str,
        lang: AppLanguage,
    ) -> CoreResult<ArticleDigest> {
        self.ensure_managed_server().await?;

        let (system_prompt, user_prompt) =
            build_article_summary_prompt(topic, article_title, article_text, lang);
        debug!(model = %self.model, title = %article_title, "summarizing article via OpenAI-compat LLM");
        let messages = [
            ChatMessage {
                role: "system",
                content: &system_prompt,
            },
            ChatMessage {
                role: "user",
                content: &user_prompt,
            },
        ];
        let content = self
            .send_chat_request(&messages, 0.2, "article summary")
            .await?;
        parse_article_digest(&content)
    }

    async fn answer_question(
        &self,
        question: &str,
        vault_context: &str,
        lang: AppLanguage,
    ) -> CoreResult<VaultQaLlmResponse> {
        self.ensure_managed_server().await?;

        let (system_prompt, user_prompt) = build_qa_prompt(question, vault_context, lang);
        debug!(model = %self.model, "answering vault question via OpenAI-compat LLM");
        let messages = [
            ChatMessage {
                role: "system",
                content: &system_prompt,
            },
            ChatMessage {
                role: "user",
                content: &user_prompt,
            },
        ];
        let content = self
            .send_chat_request(&messages, 0.2, "Q&A")
            .await?;
        parse_qa_response(&content)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_local_and_cloud_chat_completions_urls() {
        assert_eq!(
            chat_completions_url("http://127.0.0.1:8080"),
            "http://127.0.0.1:8080/v1/chat/completions"
        );
        assert_eq!(
            chat_completions_url("https://api.openai.com/v1"),
            "https://api.openai.com/v1/chat/completions"
        );
        assert_eq!(
            chat_completions_url("https://openrouter.ai/api/v1/"),
            "https://openrouter.ai/api/v1/chat/completions"
        );
        assert_eq!(
            chat_completions_url("https://generativelanguage.googleapis.com/v1beta/openai"),
            "https://generativelanguage.googleapis.com/v1beta/openai/chat/completions"
        );
        assert_eq!(
            chat_completions_url("https://api.groq.com/openai/v1"),
            "https://api.groq.com/openai/v1/chat/completions"
        );
        assert_eq!(
            chat_completions_url("https://api.deepseek.com"),
            "https://api.deepseek.com/v1/chat/completions"
        );
        assert_eq!(
            chat_completions_url("https://example.com/custom/chat/completions"),
            "https://example.com/custom/chat/completions"
        );
    }
}
