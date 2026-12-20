pub mod ollama;
pub mod openai_compat;
pub mod parser;
pub mod prompt;

use crate::config::{AppLanguage, LlmBackendKind, LlmConfig};
use crate::domain::{
    ArticleDigest, CardIndexEntry, ExtractionBatch, ShelfInfo, VaultQaLlmResponse,
};
use crate::error::CoreResult;
use async_trait::async_trait;
use std::sync::Arc;

/// Swappable local/remote LLM backend contract.
#[async_trait]
pub trait LlmProvider: Send + Sync {
    /// Human-readable backend name for logging and `/status`.
    fn name(&self) -> &str;

    /// Parse raw user text into one or more structured card items (create or update).
    async fn extract_items(
        &self,
        raw_text: &str,
        shelves: &[ShelfInfo],
        existing_cards: &[CardIndexEntry],
        lang: AppLanguage,
    ) -> CoreResult<ExtractionBatch>;

    /// Build a rich structured knowledge digest from fetched article text.
    async fn summarize_article(
        &self,
        topic: &str,
        article_title: &str,
        article_text: &str,
        lang: AppLanguage,
    ) -> CoreResult<ArticleDigest>;

    /// Answer a user's question strictly grounded in the provided Vault context.
    async fn answer_question(
        &self,
        question: &str,
        vault_context: &str,
        lang: AppLanguage,
    ) -> CoreResult<VaultQaLlmResponse>;

    /// Unload the model / stop any managed server process so VRAM returns to 0 MB.
    async fn unload(&self) -> CoreResult<()>;
}

/// Construct the configured `LlmProvider` implementation.
pub fn build_llm_provider(cfg: &LlmConfig) -> CoreResult<Arc<dyn LlmProvider>> {
    match cfg.backend {
        LlmBackendKind::Ollama => Ok(Arc::new(ollama::OllamaProvider::new(cfg.clone())?)),
        LlmBackendKind::OpenaiCompat => {
            Ok(Arc::new(openai_compat::OpenAiCompatProvider::new(cfg.clone())?))
        }
    }
}
