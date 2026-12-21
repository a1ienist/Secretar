use crate::config::AppLanguage;
use crate::domain::{
    CardAction, CardIndexEntry, ExtractedItem, InputKind, RelinkStats, SavedCard, VaultAnswer,
    VaultSearchHit,
};
use crate::enrich::Enricher;
use crate::error::CoreResult;
use crate::files::{parse_document, ParsedDocument};
use crate::llm::parser::fallback_diary_item;
use crate::llm::LlmProvider;
use crate::queue::QueueStore;
use crate::stt::Transcriber;
use crate::vault::markdown::sanitize_filename;
use crate::vault::search::{build_qa_context, looks_like_vault_question};
use crate::vault::VaultManager;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, warn};

/// Processing result for a single queued item.
#[derive(Debug, Clone)]
pub struct ItemOutcome {
    pub queue_item_id: String,
    pub chat_id: i64,
    pub saved_cards: Vec<SavedCard>,
    pub qa_answer: Option<VaultAnswer>,
    pub used_fallback: bool,
    pub error: Option<String>,
}

/// Orchestrates queue draining: STT/Document -> LLM -> Enrichment -> Digest -> Vault upsert -> guaranteed VRAM unload.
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

    /// One-shot audio transcription via the configured `Transcriber` (frees memory immediately).
    pub async fn transcribe_audio(&self, audio_path: &Path) -> CoreResult<String> {
        let lang = self.current_language().await;
        self.transcriber.transcribe(audio_path, lang).await
    }

    /// Pure-Rust offline ranked search over the Vault (zero LLM, zero VRAM).
    pub async fn search_vault_offline(
        &self,
        question: &str,
        top_k: usize,
    ) -> CoreResult<Vec<VaultSearchHit>> {
        self.vault.search_ranked(question, top_k).await
    }

    /// Answer a question grounded strictly in the Obsidian Vault.
    /// Guarantees `llm.unload().await` whenever the LLM is invoked (0 MB VRAM at idle).
    pub async fn ask_vault(&self, question: &str) -> CoreResult<VaultAnswer> {
        let lang = self.current_language().await;
        let all_cards = self.vault.all_existing_cards().await?;
        if all_cards.is_empty() {
            let msg = match lang {
                AppLanguage::Ru => {
                    "Твоя база знаний пока пуста — сначала отправь пару фильмов, книг, статей или мыслей!"
                }
                AppLanguage::En => {
                    "Your Vault is still empty — send a few movies, books, articles, or thoughts first!"
                }
            };
            return Ok(VaultAnswer {
                answer: msg.to_string(),
                cited_cards: Vec::new(),
                used_llm: false,
            });
        }

        let result = self.ask_vault_inner(question, &all_cards, lang).await;
        if let Err(err) = self.llm.unload().await {
            warn!(error = %err, "failed to unload LLM after /ask");
        }
        result
    }

    async fn ask_vault_inner(
        &self,
        question: &str,
        all_cards: &[CardIndexEntry],
        lang: AppLanguage,
    ) -> CoreResult<VaultAnswer> {
        let hits = self.vault.search_ranked(question, 6).await?;
        let context = build_qa_context(self.vault.vault_path(), all_cards, &hits, lang);
        match self.llm.answer_question(question, &context, lang).await {
            Ok(resp) => {
                let mut cited = Vec::new();
                for cid in resp.cited_card_ids {
                    if let Some(found) = all_cards.iter().find(|c| c.id == cid) {
                        cited.push(found.clone());
                    }
                }
                if cited.is_empty() {
                    cited = hits.into_iter().take(4).map(|h| h.card).collect();
                } else {
                    cited.truncate(5);
                }
                Ok(VaultAnswer {
                    answer: resp.answer,
                    cited_cards: cited,
                    used_llm: true,
                })
            }
            Err(err) => {
                warn!(error = %err, "LLM Q&A failed; falling back to offline ranked matches");
                let cited: Vec<CardIndexEntry> = hits.into_iter().take(5).map(|h| h.card).collect();
                let answer = if cited.is_empty() {
                    match lang {
                        AppLanguage::Ru => {
                            "Локальная модель не смогла ответить, а по ключевым словам ничего не нашлось."
                                .to_string()
                        }
                        AppLanguage::En => {
                            "The local LLM failed to answer and no keyword matches were found."
                                .to_string()
                        }
                    }
                } else {
                    let list = cited
                        .iter()
                        .map(|c| format!("• [{}] {}", c.shelf, c.title))
                        .collect::<Vec<_>>()
                        .join("\n");
                    match lang {
                        AppLanguage::Ru => {
                            format!("AI временно недоступна, вот лучшие совпадения по базе:\n{list}")
                        }
                        AppLanguage::En => {
                            format!("AI is temporarily unavailable — here are the best Vault matches:\n{list}")
                        }
                    }
                };
                Ok(VaultAnswer {
                    answer,
                    cited_cards: cited,
                    used_llm: false,
                })
            }
        }
    }

    /// Re-enrich a single existing card using online metadata (0 MB VRAM, no LLM call).
    pub async fn refresh_card(&self, card_id: &str) -> CoreResult<SavedCard> {
        let lang = self.current_language().await;
        let entry = self
            .vault
            .get_card(card_id)
            .await?
            .ok_or_else(|| crate::error::CoreError::NotFound(format!("card '{card_id}' not found")))?;

        let md_path = self.vault.vault_path().join(&entry.rel_path);
        let existing_md = std::fs::read_to_string(&md_path).unwrap_or_default();
        let old = crate::vault::markdown::parse_existing_card_sections(&existing_md);

        let sl = entry.shelf.to_lowercase();
        let is_diary = sl.contains("дневник") || sl.contains("diary");
        let item_type = old.item_type.clone().unwrap_or_else(|| {
            if sl.contains("аниме") || sl.contains("anime") {
                "anime".to_string()
            } else if sl.contains("фильм") || sl.contains("movie") {
                "movie".to_string()
            } else if sl.contains("книг") || sl.contains("book") {
                "book".to_string()
            } else if sl.contains("видео") || sl.contains("video") {
                "video".to_string()
            } else if sl.contains("стат") || sl.contains("article") {
                "article".to_string()
            } else {
                "note".to_string()
            }
        });

        let query_item = ExtractedItem {
            action: CardAction::Update,
            target_card_id: Some(entry.id.clone()),
            title: entry.title.clone(),
            original_title: None,
            shelf: entry.shelf.clone(),
            create_new_shelf: false,
            item_type,
            status: entry.status.clone(),
            rating: entry.rating,
            summary: entry.summary.clone(),
            body_markdown: String::new(),
            user_notes: None,
            tags: entry.tags.clone(),
            source_url: old.source_url.clone(),
            search_query: None,
            author_or_creator: old.author_or_creator.clone(),
            year: old.year,
            is_diary,
        };

        let enriched = self.enricher.enrich(&query_item, lang).await;
        let source_changed = enriched
            .source_url
            .as_deref()
            .filter(|u| !u.trim().is_empty())
            .map(|new_u| old.source_url.as_deref() != Some(new_u))
            .unwrap_or(false);
        let title_changed = enriched
            .title
            .as_deref()
            .filter(|t| !t.trim().is_empty())
            .map(|new_t| {
                crate::vault::normalize_key(new_t) != crate::vault::normalize_key(&entry.title)
            })
            .unwrap_or(false);
        let has_valid_cover = entry
            .cover_rel_path
            .as_deref()
            .filter(|p| !p.trim().is_empty())
            .map(|p| self.vault.vault_path().join(p).exists())
            .unwrap_or(false);

        let cover_filename = if !has_valid_cover || source_changed || title_changed {
            if let Some(ref cover_url) = enriched.cover_url {
                let cover_stem = format!(
                    "{}-{}",
                    sanitize_filename(enriched.title.as_deref().unwrap_or(&entry.title)),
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

        self.vault
            .apply_enrichment_refresh(&entry.id, &enriched, cover_filename.as_deref(), lang)
            .await
    }

    /// Re-enrich all incomplete non-diary cards missing covers/sources or using legacy format (0 MB VRAM).
    pub async fn refresh_incomplete_cards(&self) -> CoreResult<(usize, usize)> {
        let _ = self.vault.prune_missing_entries().await?;
        let candidates = self.vault.cards_needing_refresh().await?;
        let total = candidates.len();
        let mut refreshed = 0usize;
        for card in candidates {
            match self.refresh_card(&card.id).await {
                Ok(_) => refreshed += 1,
                Err(err) => warn!(id = %card.id, error = %err, "failed to refresh card"),
            }
        }
        Ok((refreshed, total))
    }

    /// Rebuild bidirectional `[[wikilinks]]` across the entire Vault (0 MB VRAM).
    pub async fn relink_vault(&self) -> CoreResult<RelinkStats> {
        let lang = self.current_language().await;
        let _ = self.vault.prune_missing_entries().await?;
        self.vault.relink_all(lang).await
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
            let is_voice_origin = is_audio || queued.was_voice;
            let is_document = queued.kind == InputKind::Document;
            let is_photo = queued.kind == InputKind::PhotoCaption;
            let reply_target_id = queued.reply_target_card_id.clone();

            let mut parsed_doc: Option<ParsedDocument> = None;
            let mut attachment_rel_path: Option<String> = None;
            let mut local_cover_filename: Option<String> = None;
            let mut extra_cover_filenames: Vec<String> = Vec::new();

            if is_audio {
                let Some(ref media_path) = queued.media_path else {
                    let msg = "missing audio file for queued voice/audio item".to_string();
                    let _ = self.queue.mark_failed(&queued.id, &msg).await;
                    outcomes.push(ItemOutcome {
                        queue_item_id: queued.id,
                        chat_id: queued.chat_id,
                        saved_cards: Vec::new(),
                        qa_answer: None,
                        used_fallback: false,
                        error: Some(msg),
                    });
                    continue;
                };

                match self.transcriber.transcribe(media_path, lang).await {
                    Ok(transcript) => {
                        if !transcript.trim().is_empty() {
                            // Persist any extra photos from a merged Telegram album into `vault/assets/`.
            for extra_path in &queued.extra_media_paths {
                if let Ok(bytes) = std::fs::read(extra_path) {
                    if !bytes.is_empty() {
                        let stem = format!(
                            "photo-{}",
                            &uuid::Uuid::new_v4().simple().to_string()[..8]
                        );
                        let ext = extra_path
                            .extension()
                            .and_then(|e| e.to_str())
                            .unwrap_or("jpg");
                        match self.vault.store_cover_bytes(&bytes, &stem, ext) {
                            Ok(fname) => {
                                if local_cover_filename.is_none() {
                                    local_cover_filename = Some(fname);
                                } else {
                                    extra_cover_filenames.push(fname);
                                }
                            }
                            Err(err) => warn!(error = %err, "failed to save extra album photo"),
                        }
                    }
                }
            }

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
                            qa_answer: None,
                            used_fallback: false,
                            error: Some(msg),
                        });
                        continue;
                    }
                }
            } else if is_document {
                let Some(ref media_path) = queued.media_path else {
                    let msg = "missing document file for queued item".to_string();
                    let _ = self.queue.mark_failed(&queued.id, &msg).await;
                    outcomes.push(ItemOutcome {
                        queue_item_id: queued.id,
                        chat_id: queued.chat_id,
                        saved_cards: Vec::new(),
                        qa_answer: None,
                        used_fallback: false,
                        error: Some(msg),
                    });
                    continue;
                };

                let orig_name = queued
                    .original_filename
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .or_else(|| media_path.file_name().and_then(|n| n.to_str()))
                    .unwrap_or("document");

                let doc = parse_document(media_path, orig_name);

                // Keep a readable attachment filename (prefer parsed title + original extension).
                let attach_name = build_attachment_name(&doc, orig_name);
                match self.vault.store_attachment(media_path, &attach_name) {
                    Ok(rel) => attachment_rel_path = Some(rel),
                    Err(err) => warn!(error = %err, "failed to store document attachment in vault"),
                }

                // Store embedded EPUB/FB2 cover locally when present.
                if let (Some(bytes), Some(ext)) = (&doc.cover_bytes, &doc.cover_ext) {
                    let stem = format!(
                        "{}-{}",
                        sanitize_filename(doc.title.as_deref().unwrap_or(orig_name)),
                        &uuid::Uuid::new_v4().simple().to_string()[..6]
                    );
                    match self.vault.store_cover_bytes(bytes, &stem, ext) {
                        Ok(fname) => local_cover_filename = Some(fname),
                        Err(err) => warn!(error = %err, "failed to save embedded document cover"),
                    }
                }

                let llm_context = build_document_llm_input(&raw_text, orig_name, &doc);
                raw_text = llm_context;
                parsed_doc = Some(doc);
            } else if is_photo {
                if let Some(ref media_path) = queued.media_path {
                    if let Ok(bytes) = std::fs::read(media_path) {
                        if !bytes.is_empty() {
                            let stem = format!(
                                "photo-{}",
                                &uuid::Uuid::new_v4().simple().to_string()[..8]
                            );
                            let ext = media_path
                                .extension()
                                .and_then(|e| e.to_str())
                                .unwrap_or("jpg");
                            match self.vault.store_cover_bytes(&bytes, &stem, ext) {
                                Ok(fname) => local_cover_filename = Some(fname),
                                Err(err) => warn!(error = %err, "failed to save Telegram photo cover"),
                            }
                        }
                    }
                }
            }

            // Persist any extra photos from a merged Telegram album into `vault/assets/`.
            for extra_path in &queued.extra_media_paths {
                if let Ok(bytes) = std::fs::read(extra_path) {
                    if !bytes.is_empty() {
                        let stem = format!(
                            "photo-{}",
                            &uuid::Uuid::new_v4().simple().to_string()[..8]
                        );
                        let ext = extra_path
                            .extension()
                            .and_then(|e| e.to_str())
                            .unwrap_or("jpg");
                        match self.vault.store_cover_bytes(&bytes, &stem, ext) {
                            Ok(fname) => {
                                if local_cover_filename.is_none() {
                                    local_cover_filename = Some(fname);
                                } else {
                                    extra_cover_filenames.push(fname);
                                }
                            }
                            Err(err) => warn!(error = %err, "failed to save extra album photo"),
                        }
                    }
                }
            }

            if raw_text.trim().is_empty() {
                if local_cover_filename.is_some() {
                    raw_text = match lang {
                        AppLanguage::Ru => "Сохранить фото".to_string(),
                        AppLanguage::En => "Saved photo".to_string(),
                    };
                } else {
                    let msg = "empty text after processing".to_string();
                    let _ = self.queue.mark_done(&queued.id).await;
                    outcomes.push(ItemOutcome {
                        queue_item_id: queued.id,
                        chat_id: queued.chat_id,
                        saved_cards: Vec::new(),
                        qa_answer: None,
                        used_fallback: false,
                        error: Some(msg),
                    });
                    continue;
                }
            }

            // Auto-detected Vault Q&A inside queued voice/text (skip on replies, files, photos).
            if reply_target_id.is_none()
                && !is_document
                && !is_photo
                && looks_like_vault_question(&raw_text)
            {
                let all_cards = self.vault.all_existing_cards().await?;
                used_llm = true;
                match self.ask_vault_inner(&raw_text, &all_cards, lang).await {
                    Ok(answer) => {
                        let _ = self.queue.mark_done(&queued.id).await;
                        outcomes.push(ItemOutcome {
                            queue_item_id: queued.id,
                            chat_id: queued.chat_id,
                            saved_cards: Vec::new(),
                            qa_answer: Some(answer),
                            used_fallback: false,
                            error: None,
                        });
                        continue;
                    }
                    Err(err) => {
                        warn!(error = %err, "Q&A inside batch failed; proceeding as regular note");
                    }
                }
            }

            let reply_target_card = if let Some(ref tid) = reply_target_id {
                self.vault.get_card(tid).await.ok().flatten()
            } else {
                None
            };

            let llm_prompt_input = if let Some(ref target) = reply_target_card {
                match lang {
                    AppLanguage::Ru => format!(
                        "[ОБНОВЛЕНИЕ КАРТОЧКИ id=\"{}\" название=\"{}\" полка=\"{}\"]\n{raw_text}",
                        target.id, target.title, target.shelf
                    ),
                    AppLanguage::En => format!(
                        "[UPDATE CARD id=\"{}\" title=\"{}\" shelf=\"{}\"]\n{raw_text}",
                        target.id, target.title, target.shelf
                    ),
                }
            } else {
                raw_text.clone()
            };

            let is_long_post = !is_voice_origin
                && !is_document
                && raw_text.chars().count() >= 450;

            let shelves = self.vault.list_shelves().await?;
            let existing_cards = self.vault.list_cards(None, 80).await?;
            used_llm = true;
            let (items, used_fallback) = match self
                .llm
                .extract_items(&llm_prompt_input, &shelves, &existing_cards, lang)
                .await
            {
                Ok(batch) => (batch.items, false),
                Err(err) => {
                    warn!(
                        id = %queued.id,
                        error = %err,
                        "LLM extraction failed; saving fallback card so input is never lost"
                    );
                    (vec![fallback_diary_item(&raw_text, lang)], true)
                }
            };

            let mut saved_cards = Vec::new();
            let mut item_error = None;
            for (item_idx, mut item) in items.into_iter().enumerate() {
                // Deterministic binding on Telegram Reply-to-card so a small LLM never creates duplicates.
                if let Some(ref target) = reply_target_card {
                    if item_idx == 0 {
                        let prefer_new_title =
                            crate::vault::should_prefer_new_title_on_update(target, &item);
                        item.action = CardAction::Update;
                        item.target_card_id = Some(target.id.clone());
                        item.shelf = target.shelf.clone();
                        if !prefer_new_title {
                            item.title = target.title.clone();
                        }
                        item.create_new_shelf = false;
                        item.is_diary = target.shelf.to_lowercase().contains("дневник")
                            || target.shelf.to_lowercase().contains("diary");
                        if item.user_notes.as_deref().unwrap_or("").trim().is_empty()
                            && item.rating.is_none()
                        {
                            item.user_notes = Some(raw_text.trim().to_string());
                        }
                    }
                }

                // Append extra album photo embeds into user notes so all album images are preserved.
                if item_idx == 0 && !extra_cover_filenames.is_empty() {
                    let embeds = extra_cover_filenames
                        .iter()
                        .map(|f| format!("![[assets/{f}|280]]"))
                        .collect::<Vec<_>>()
                        .join("\n");
                    let next_notes = match item.user_notes.take() {
                        Some(existing) if !existing.trim().is_empty() => {
                            format!("{}\n\n{embeds}", existing.trim())
                        }
                        _ => embeds,
                    };
                    item.user_notes = Some(next_notes);
                }
                // Seed verified metadata from parsed document (EPUB/FB2/PDF/DOCX/HTML).
                if let Some(ref doc) = parsed_doc {
                    if let Some(ref shelf) = doc.suggested_shelf {
                        if item.shelf.trim().is_empty() {
                            item.shelf = shelf.clone();
                        }
                    }
                    if let Some(ref itype) = doc.item_type {
                        if item.item_type.trim().is_empty() || item.item_type == "note" {
                            item.item_type = itype.clone();
                        }
                    }
                    if item.author_or_creator.is_none() {
                        item.author_or_creator = doc.author.clone();
                    }
                    if item.year.is_none() {
                        item.year = doc.year;
                    }
                    if item.summary.trim().is_empty() {
                        if let Some(ref desc) = doc.description {
                            item.summary = desc.chars().take(280).collect();
                        }
                    }
                }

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
                    let prefer_new_title =
                        crate::vault::should_prefer_new_title_on_update(existing, &item);
                    enrich_query_item.shelf = existing.shelf.clone();
                    if !prefer_new_title {
                        enrich_query_item.title = existing.title.clone();
                    }
                    enrich_query_item.is_diary =
                        existing.shelf.to_lowercase().contains("дневник")
                            || existing.shelf.to_lowercase().contains("diary");
                }

                let skip_enrich_for_reply = if let Some(ref target) = reply_target_card {
                    if item.search_query.is_none() {
                        let has_cover = target
                            .cover_rel_path
                            .as_deref()
                            .map(|p| self.vault.vault_path().join(p).exists())
                            .unwrap_or(false);
                        let has_source = std::fs::read_to_string(
                            self.vault.vault_path().join(&target.rel_path),
                        )
                        .ok()
                        .and_then(|md| {
                            crate::vault::markdown::parse_existing_card_sections(&md).source_url
                        })
                        .map(|u| !u.trim().is_empty())
                        .unwrap_or(false);
                        has_cover && has_source
                    } else {
                        false
                    }
                } else {
                    false
                };

                let mut enriched = if skip_enrich_for_reply {
                    crate::domain::EnrichedMetadata::default()
                } else if is_long_post
                    && item.search_query.is_none()
                    && item.source_url.is_none()
                    && !item.is_diary
                {
                    crate::domain::EnrichedMetadata {
                        full_text: Some(raw_text.clone()),
                        ..Default::default()
                    }
                } else {
                    self.enricher.enrich(&enrich_query_item, lang).await
                };

                // Automatically route Shikimori-verified anime onto the dedicated `Аниме` shelf.
                if item.action == CardAction::Create
                    && enriched
                        .source_url
                        .as_deref()
                        .map(|u| u.contains("shikimori.one"))
                        .unwrap_or(false)
                {
                    let sl = item.shelf.to_lowercase();
                    if sl.contains("фильм") || sl.contains("movie") {
                        item.shelf = "Аниме".to_string();
                        item.item_type = "anime".to_string();
                    }
                }

                // Ensure document metadata and extracted text feed into the card & digest.
                if let Some(ref doc) = parsed_doc {
                    if enriched.title.is_none() {
                        enriched.title = doc.title.clone();
                    }
                    if enriched.author_or_creator.is_none() {
                        enriched.author_or_creator = doc.author.clone();
                    }
                    if enriched.year.is_none() {
                        enriched.year = doc.year;
                    }
                    if enriched.extract.is_none() {
                        enriched.extract = doc.description.clone();
                    }
                    if enriched.full_text.is_none() && doc.extracted_text.chars().count() >= 300 {
                        enriched.full_text = Some(doc.extracted_text.clone());
                    }
                }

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

                let existing_has_cover = existing_match
                    .as_ref()
                    .and_then(|e| e.cover_rel_path.as_ref())
                    .is_some();
                let old_source_url = existing_match.as_ref().and_then(|e| {
                    std::fs::read_to_string(self.vault.vault_path().join(&e.rel_path))
                        .ok()
                        .and_then(|md| {
                            crate::vault::markdown::parse_existing_card_sections(&md).source_url
                        })
                });
                let source_changed = enriched
                    .source_url
                    .as_deref()
                    .filter(|u| !u.trim().is_empty())
                    .map(|new_u| old_source_url.as_deref() != Some(new_u))
                    .unwrap_or(false);
                let title_changed = existing_match
                    .as_ref()
                    .zip(enriched.title.as_deref().filter(|t| !t.trim().is_empty()))
                    .map(|(e, new_t)| {
                        crate::vault::normalize_key(new_t)
                            != crate::vault::normalize_key(&e.title)
                    })
                    .unwrap_or(false);

                let cover_filename = if let Some(ref local) = local_cover_filename {
                    Some(local.clone())
                } else if !existing_has_cover || source_changed || title_changed {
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

                let include_raw = is_voice_origin || item.is_diary || is_long_post;
                match self
                    .vault
                    .upsert_card(
                        &item,
                        &enriched,
                        cover_filename.as_deref(),
                        attachment_rel_path.as_deref(),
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
                qa_answer: None,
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

fn build_attachment_name(doc: &ParsedDocument, orig_name: &str) -> String {
    let lower = orig_name.to_lowercase();
    let ext = if lower.ends_with(".fb2.zip") {
        "fb2.zip"
    } else if let Some(dot) = orig_name.rfind('.') {
        &orig_name[dot + 1..]
    } else {
        ""
    };
    if let Some(ref title) = doc.title {
        if !title.trim().is_empty() && !ext.is_empty() {
            return format!("{}.{ext}", sanitize_filename(title));
        }
    }
    orig_name.to_string()
}

fn build_document_llm_input(caption: &str, orig_name: &str, doc: &ParsedDocument) -> String {
    let mut parts = Vec::new();
    if !caption.trim().is_empty() {
        parts.push(format!("Подпись пользователя: {}", caption.trim()));
    }
    parts.push(format!("Файл: {orig_name}"));
    if let Some(ref t) = doc.title {
        parts.push(format!("Название из файла: {t}"));
    }
    if let Some(ref a) = doc.author {
        parts.push(format!("Автор: {a}"));
    }
    if let Some(y) = doc.year {
        parts.push(format!("Год: {y}"));
    }
    if let Some(p) = doc.page_count {
        parts.push(format!("Страниц: {p}"));
    }
    if let Some(ref d) = doc.description {
        parts.push(format!("Аннотация: {}", d.chars().take(1200).collect::<String>()));
    } else if !doc.extracted_text.trim().is_empty() {
        parts.push(format!(
            "Фрагмент текста: {}",
            doc.extracted_text.chars().take(1200).collect::<String>()
        ));
    }
    parts.join("\n")
}
