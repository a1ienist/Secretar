use crate::config::AppLanguage;
use crate::domain::SavedCard;
use crate::enrich::Enricher;
use crate::error::CoreResult;
use crate::llm::parser::fallback_diary_item;
use crate::llm::LlmProvider;
use crate::queue::QueueStore;
use crate::stt::Transcriber;
use crate::vault::markdown::sanitize_filename;
use crate::vault::VaultManager;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, warn};

/// Processing result for a single queued item.
#[derive(Debug, Clone)]
pub struct ItemOutcome {
    pub queue_item_id: String,
    pub chat_id: i64,
    pub saved_cards: Vec<SavedCard>,
    pub used_fallback: bool,
    pub error: Option<String>,
}

/// Orchestrates queue draining: STT -> LLM -> Enrichment -> Digest -> Vault upsert -> guaranteed VRAM unload.
pub struct SecretarPipeline {
    llm: Arc<dyn LlmProvider>,
    transcriber: Arc<dyn Transcriber>,
    enricher: Arc<dyn Enricher>,
    vault: Arc<VaultManager>,
    queue: Arc<QueueStore>,
    language: Arc<RwLock<AppLanguage>>,
}

impl SecretarPipeline {
    pub fn new(
        llm: Arc<dyn LlmProvider>,
        transcriber: Arc<dyn Transcriber>,
        enricher: Arc<dyn Enricher>,
        vault: Arc<VaultManager>,
        queue: Arc<QueueStore>,
        initial_language: AppLanguage,
    ) -> Self {
        Self {
            llm,
            transcriber,
            enricher,
            vault,
            queue,
            language: Arc::new(RwLock::new(initial_language)),
        }
    }

    pub fn llm_name(&self) -> &str {
        self.llm.name()
    }

    pub fn stt_name(&self) -> &str {
        self.transcriber.name()
    }

    pub async fn current_language(&self) -> AppLanguage {
        *self.language.read().await
    }

    pub async fn set_language(&self, lang: AppLanguage) {
        *self.language.write().await = lang;
    }

    /// Process all pending queue items and ALWAYS unload the LLM afterwards (0 MB VRAM at idle).
    pub async fn process_batch(&self) -> CoreResult<Vec<ItemOutcome>> {
        let pending = self.queue.list_pending().await?;
        if pending.is_empty() {
            return Ok(Vec::new());
        }

        let lang = self.current_language().await;
        info!(count = pending.len(), lang = %lang, "starting Secretar batch processing");
        let mut outcomes = Vec::with_capacity(pending.len());
        let mut used_llm = false;

        for queued in pending {
            let mut raw_text = queued.text.clone().unwrap_or_default();
            let is_audio = queued.kind.is_audio();

            if is_audio {
                let Some(ref media_path) = queued.media_path else {
                    let msg = "missing audio file for queued voice/audio item".to_string();
                    let _ = self.queue.mark_failed(&queued.id, &msg).await;
                    outcomes.push(ItemOutcome {
                        queue_item_id: queued.id,
                        chat_id: queued.chat_id,
                        saved_cards: Vec::new(),
                        used_fallback: false,
                        error: Some(msg),
                    });
                    continue;
                };

                match self.transcriber.transcribe(media_path, lang).await {
                    Ok(transcript) => {
                        if !transcript.trim().is_empty() {
                            if raw_text.trim().is_empty() {
                                raw_text = transcript;
                            } else {
                                raw_text = format!("{raw_text}\n\n{transcript}");
                            }
                        }
                    }
                    Err(err) => {
                        let msg = err.to_string();
                        warn!(id = %queued.id, error = %msg, "STT transcription failed");
                        let _ = self.queue.mark_failed(&queued.id, &msg).await;
                        outcomes.push(ItemOutcome {
                            queue_item_id: queued.id,
                            chat_id: queued.chat_id,
                            saved_cards: Vec::new(),
                            used_fallback: false,
                            error: Some(msg),
                        });
                        continue;
                    }
                }
            }

            if raw_text.trim().is_empty() {
                let msg = "empty text after transcription".to_string();
                let _ = self.queue.mark_done(&queued.id).await;
                outcomes.push(ItemOutcome {
                    queue_item_id: queued.id,
                    chat_id: queued.chat_id,
                    saved_cards: Vec::new(),
                    used_fallback: false,
                    error: Some(msg),
                });
                continue;
            }

            let shelves = self.vault.list_shelves().await?;
            let existing_cards = self.vault.list_cards(None, 80).await?;
            used_llm = true;
            let (items, used_fallback) = match self
                .llm
                .extract_items(&raw_text, &shelves, &existing_cards, lang)
                .await
            {
                Ok(batch) => (batch.items, false),
                Err(err) => {
                    warn!(
                        id = %queued.id,
                        error = %err,
                        "LLM extraction failed; saving fallback diary card so input is never lost"
                    );
                    (vec![fallback_diary_item(&raw_text, lang)], true)
                }
            };

            let mut saved_cards = Vec::new();
            let mut item_error = None;
            for mut item in items {
                let existing_match = if item.search_query.is_none() {
                    self.vault
                        .find_matching_card(item.target_card_id.as_deref(), &item.title, &[])
                        .await
                        .ok()
                        .flatten()
                } else {
                    None
                };

                let mut enrich_query_item = item.clone();
                if let Some(ref existing) = existing_match {
                    enrich_query_item.shelf = existing.shelf.clone();
                    enrich_query_item.title = existing.title.clone();
                    enrich_query_item.is_diary =
                        existing.shelf.to_lowercase().contains("дневник")
                            || existing.shelf.to_lowercase().contains("diary");
                }

                let mut enriched = self.enricher.enrich(&enrich_query_item, lang).await;

                if let Some(full_text) = enriched.full_text.clone() {
                    if full_text.chars().count() >= 250 {
                        let article_title = enriched
                            .title
                            .as_deref()
                            .unwrap_or(&enrich_query_item.title);
                        match self
                            .llm
                            .summarize_article(
                                &enrich_query_item.title,
                                article_title,
                                &full_text,
                                lang,
                            )
                            .await
                        {
                            Ok(digest) => {
                                let mut sections = Vec::new();
                                if !digest.summary.is_empty() {
                                    sections.push(digest.summary.clone());
                                }
                                if !digest.key_points.is_empty() {
                                    let bullets = digest
                                        .key_points
                                        .iter()
                                        .map(|p| format!("- {p}"))
                                        .collect::<Vec<_>>()
                                        .join("\n");
                                    let heading = match lang {
                                        AppLanguage::Ru => "### Ключевые тезисы",
                                        AppLanguage::En => "### Key Takeaways",
                                    };
                                    sections.push(format!("{heading}\n\n{bullets}"));
                                }
                                if !digest.structured_markdown.is_empty() {
                                    sections.push(digest.structured_markdown);
                                }
                                if !sections.is_empty() {
                                    enriched.extract = Some(sections.join("\n\n"));
                                }
                                if enriched.short_description.is_none() && !digest.summary.is_empty()
                                {
                                    enriched.short_description = Some(digest.summary);
                                }
                                for tag in digest.tags {
                                    if !item.tags.iter().any(|t| t.eq_ignore_ascii_case(&tag)) {
                                        item.tags.push(tag);
                                    }
                                }
                            }
                            Err(err) => {
                                warn!(
                                    title = %article_title,
                                    error = %err,
                                    "article digest generation failed; keeping raw fetched extract"
                                );
                                if enriched.extract.as_deref().unwrap_or("").trim().is_empty() {
                                    enriched.extract =
                                        Some(full_text.chars().take(2000).collect::<String>());
                                }
                            }
                        }
                    }
                }

                if item.search_query.is_some() && enriched.source_url.is_some() {
                    item.user_notes = None;
                }

                let need_cover = existing_match
                    .as_ref()
                    .and_then(|e| e.cover_rel_path.as_ref())
                    .is_none();

                let cover_filename = if need_cover {
                    if let Some(ref cover_url) = enriched.cover_url {
                        let cover_stem = format!(
                            "{}-{}",
                            sanitize_filename(
                                enriched.title.as_deref().unwrap_or(&enrich_query_item.title)
                            ),
                            &uuid::Uuid::new_v4().simple().to_string()[..6]
                        );
                        self.enricher
                            .download_cover(cover_url, self.vault.assets_dir(), &cover_stem)
                            .await
                    } else {
                        None
                    }
                } else {
                    None
                };

                let include_raw = is_audio || item.is_diary;
                match self
                    .vault
                    .upsert_card(
                        &item,
                        &enriched,
                        cover_filename.as_deref(),
                        Some(&raw_text),
                        include_raw,
                        lang,
                    )
                    .await
                {
                    Ok(card) => saved_cards.push(card),
                    Err(err) => {
                        let msg = err.to_string();
                        warn!(id = %queued.id, error = %msg, "failed to save card to vault");
                        item_error = Some(msg);
                    }
                }
            }

            if saved_cards.is_empty() {
                if let Some(ref msg) = item_error {
                    let _ = self.queue.mark_failed(&queued.id, msg).await;
                }
            } else {
                let _ = self.queue.mark_done(&queued.id).await;
            }

            outcomes.push(ItemOutcome {
                queue_item_id: queued.id,
                chat_id: queued.chat_id,
                saved_cards,
                used_fallback,
                error: item_error,
            });
        }

        // Guaranteed zero-VRAM cleanup after every batch that touched the LLM.
        if used_llm {
            if let Err(err) = self.llm.unload().await {
                warn!(error = %err, "failed to unload LLM after batch");
            }
        }

        Ok(outcomes)
    }
}
