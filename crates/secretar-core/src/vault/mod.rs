pub mod bases;
pub mod index;
pub mod markdown;

use crate::config::{default_shelves, AppLanguage};
use crate::domain::{
    CardAction, CardIndexEntry, EnrichedMetadata, ExtractedItem, SavedCard, ShelfInfo,
};
use crate::error::{CoreError, CoreResult};
use crate::vault::bases::{render_home_markdown, render_shelf_base};
use crate::vault::index::CardIndex;
use crate::vault::markdown::{
    parse_existing_card_sections, pick_description, render_card_markdown, replace_frontmatter_shelf,
    sanitize_filename, CardRenderData,
};
use chrono::Utc;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tokio::sync::Mutex;
use uuid::Uuid;

/// Manages the local Obsidian Vault, `.base` shelf views, assets, and card index.
pub struct VaultManager {
    vault_path: PathBuf,
    assets_dir: PathBuf,
    files_dir: PathBuf,
    shelves_path: PathBuf,
    allow_auto_create_shelves: bool,
    index: CardIndex,
    lock: Mutex<()>,
}

impl VaultManager {
    pub fn new(
        vault_path: PathBuf,
        data_dir: &Path,
        allow_auto_create_shelves: bool,
    ) -> CoreResult<Self> {
        let assets_dir = vault_path.join("assets");
        let files_dir = vault_path.join("files");
        let shelves_path = data_dir.join("shelves.json");
        let index = CardIndex::new(data_dir)?;
        Ok(Self {
            vault_path,
            assets_dir,
            files_dir,
            shelves_path,
            allow_auto_create_shelves,
            index,
            lock: Mutex::new(()),
        })
    }

    pub fn vault_path(&self) -> &Path {
        &self.vault_path
    }

    pub fn assets_dir(&self) -> &Path {
        &self.assets_dir
    }

    pub fn files_dir(&self) -> &Path {
        &self.files_dir
    }

    /// Save an uploaded document into `<Vault>/files/`, returning its vault-relative path (`files/...`).
    pub fn store_attachment(&self, src: &Path, desired_name: &str) -> CoreResult<String> {
        std::fs::create_dir_all(&self.files_dir)?;
        let (raw_stem, ext) = split_filename_ext(desired_name);
        let stem = sanitize_filename(&raw_stem);
        let suffix = if ext.is_empty() {
            String::new()
        } else {
            format!(".{ext}")
        };
        let mut target = self.files_dir.join(format!("{stem}{suffix}"));
        let mut counter = 2usize;
        while target.exists() {
            target = self.files_dir.join(format!("{stem} ({counter}){suffix}"));
            counter += 1;
        }
        std::fs::copy(src, &target)?;
        let saved_name = target
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("attachment");
        Ok(format!("files/{saved_name}"))
    }

    /// Save raw cover image bytes into `<Vault>/assets/`, returning the bare filename.
    pub fn store_cover_bytes(&self, bytes: &[u8], stem: &str, ext: &str) -> CoreResult<String> {
        std::fs::create_dir_all(&self.assets_dir)?;
        let clean_stem = sanitize_filename(stem);
        let clean_ext = ext.trim().trim_start_matches('.').to_lowercase();
        let final_ext = if clean_ext.is_empty() { "jpg" } else { &clean_ext };
        let filename = format!("{clean_stem}.{final_ext}");
        let target = self.assets_dir.join(&filename);
        std::fs::write(&target, bytes)?;
        Ok(filename)
    }

    /// Initialize Vault folders, default `.base` views (upgrading legacy views lacking `note.rating`),
    /// and `Главная.md`.
    pub async fn ensure_initialized(&self) -> CoreResult<()> {
        let _guard = self.lock.lock().await;
        std::fs::create_dir_all(&self.vault_path)?;
        std::fs::create_dir_all(&self.assets_dir)?;
        std::fs::create_dir_all(&self.files_dir)?;

        let shelves = self.load_shelves_unlocked()?;
        self.save_shelves_unlocked(&shelves)?;

        for shelf in &shelves {
            self.ensure_shelf_files_unlocked(shelf)?;
        }

        let home_path = self.vault_path.join("Главная.md");
        if !home_path.exists() {
            std::fs::write(&home_path, render_home_markdown(&shelves))?;
        }
        Ok(())
    }

    fn load_shelves_unlocked(&self) -> CoreResult<Vec<ShelfInfo>> {
        if !self.shelves_path.exists() {
            return Ok(default_shelves());
        }
        let raw = std::fs::read_to_string(&self.shelves_path)?;
        if raw.trim().is_empty() {
            return Ok(default_shelves());
        }
        Ok(serde_json::from_str(&raw)?)
    }

    fn save_shelves_unlocked(&self, shelves: &[ShelfInfo]) -> CoreResult<()> {
        if let Some(parent) = self.shelves_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(shelves)?;
        let tmp = self.shelves_path.with_extension("json.tmp");
        std::fs::write(&tmp, json)?;
        std::fs::rename(&tmp, &self.shelves_path)?;
        Ok(())
    }

    fn ensure_shelf_files_unlocked(&self, shelf: &ShelfInfo) -> CoreResult<()> {
        let folder_path = self.vault_path.join(&shelf.folder);
        std::fs::create_dir_all(&folder_path)?;
        let base_path = folder_path.join(format!("{}.base", shelf.name));
        let needs_write = if !base_path.exists() {
            true
        } else {
            // Upgrade older `.base` templates cleanly to include rating + bilingual status filters.
            std::fs::read_to_string(&base_path)
                .map(|text| !text.contains("note.rating") || !text.contains("\"watched\""))
                .unwrap_or(false)
        };
        if needs_write {
            let yaml = render_shelf_base(&shelf.name, &shelf.folder);
            std::fs::write(&base_path, yaml)?;
        }
        Ok(())
    }

    pub async fn list_shelves(&self) -> CoreResult<Vec<ShelfInfo>> {
        let _guard = self.lock.lock().await;
        self.load_shelves_unlocked()
    }

    /// Count cards per shelf name using the compact index.
    pub async fn shelf_counts(&self) -> CoreResult<HashMap<String, usize>> {
        let _guard = self.lock.lock().await;
        let mut counts = HashMap::new();
        for entry in self.index.load()? {
            *counts.entry(entry.shelf).or_insert(0) += 1;
        }
        Ok(counts)
    }

    /// Find an existing card matching by ID, exact normalized title/alias, or small typo distance.
    pub async fn find_matching_card(
        &self,
        target_id: Option<&str>,
        title: &str,
        aliases: &[String],
    ) -> CoreResult<Option<CardIndexEntry>> {
        let _guard = self.lock.lock().await;
        let entries = self.index.load()?;
        Ok(find_matching_card_in(&entries, target_id, title, aliases))
    }

    fn resolve_or_create_shelf_unlocked(
        &self,
        requested: &str,
        allow_create: bool,
    ) -> CoreResult<(ShelfInfo, bool)> {
        let mut shelves = self.load_shelves_unlocked()?;
        let norm = normalize_key(requested);

        if let Some(existing) = shelves.iter().find(|s| {
            normalize_key(&s.name) == norm
                || normalize_key(&s.folder) == norm
                || s.aliases.iter().any(|a| normalize_key(a) == norm)
        }) {
            return Ok((existing.clone(), false));
        }

        if allow_create && self.allow_auto_create_shelves && !requested.trim().is_empty() {
            let clean_name = sanitize_filename(requested.trim());
            let new_shelf = ShelfInfo {
                name: clean_name.clone(),
                folder: clean_name,
                description: "Полка, созданная автоматически Secretar.".to_string(),
                aliases: vec![requested.trim().to_lowercase()],
                default_status: "сохранено".to_string(),
            };
            self.ensure_shelf_files_unlocked(&new_shelf)?;
            shelves.push(new_shelf.clone());
            self.save_shelves_unlocked(&shelves)?;
            let _ = std::fs::write(
                self.vault_path.join("Главная.md"),
                render_home_markdown(&shelves),
            );
            return Ok((new_shelf, true));
        }

        let fallback = shelves
            .iter()
            .find(|s| normalize_key(&s.name) == "дневник")
            .or_else(|| shelves.first())
            .cloned()
            .ok_or_else(|| CoreError::Vault("no shelves configured".to_string()))?;
        Ok((fallback, false))
    }

    /// Create a new card OR update an existing matching card in place (preserving notes & transcripts).
    #[allow(clippy::too_many_arguments)]
    pub async fn upsert_card(
        &self,
        item: &ExtractedItem,
        enriched: &EnrichedMetadata,
        cover_filename: Option<&str>,
        attachment_rel_path: Option<&str>,
        raw_transcript: Option<&str>,
        include_transcript_callout: bool,
        lang: AppLanguage,
    ) -> CoreResult<SavedCard> {
        let _guard = self.lock.lock().await;
        let entries = self.index.load()?;

        let should_try_match = item.search_query.is_none()
            && (item.action == CardAction::Update
                || item.target_card_id.is_some()
                || item.rating.is_some()
                || !item.is_diary);

        let matched = if should_try_match {
            let mut candidate_aliases = enriched.aliases.clone();
            if let Some(ref t) = enriched.title {
                candidate_aliases.push(t.clone());
            }
            find_matching_card_in(
                &entries,
                item.target_card_id.as_deref(),
                &item.title,
                &candidate_aliases,
            )
        } else {
            None
        };

        if let Some(existing_entry) = matched {
            return self.update_existing_card_unlocked(
                existing_entry,
                item,
                enriched,
                cover_filename,
                attachment_rel_path,
                raw_transcript,
                include_transcript_callout,
                lang,
            );
        }

        self.create_new_card_unlocked(
            item,
            enriched,
            cover_filename,
            attachment_rel_path,
            raw_transcript,
            include_transcript_callout,
            lang,
        )
    }

    /// Backwards-compatible helper delegating to `upsert_card`.
    #[allow(clippy::too_many_arguments)]
    pub async fn save_card(
        &self,
        item: &ExtractedItem,
        enriched: &EnrichedMetadata,
        cover_filename: Option<&str>,
        raw_transcript: Option<&str>,
        include_transcript_callout: bool,
        lang: AppLanguage,
    ) -> CoreResult<SavedCard> {
        self.upsert_card(
            item,
            enriched,
            cover_filename,
            None,
            raw_transcript,
            include_transcript_callout,
            lang,
        )
        .await
    }

    #[allow(clippy::too_many_arguments)]
    fn create_new_card_unlocked(
        &self,
        item: &ExtractedItem,
        enriched: &EnrichedMetadata,
        cover_filename: Option<&str>,
        attachment_rel_path: Option<&str>,
        raw_transcript: Option<&str>,
        include_transcript_callout: bool,
        lang: AppLanguage,
    ) -> CoreResult<SavedCard> {
        let (shelf, created_shelf) =
            self.resolve_or_create_shelf_unlocked(&item.shelf, item.create_new_shelf)?;
        self.ensure_shelf_files_unlocked(&shelf)?;

        let status = if item.status.trim().is_empty() {
            default_status_for_lang(&shelf, lang)
        } else {
            item.status.trim().to_string()
        };

        let display_title = enriched
            .title
            .as_deref()
            .filter(|t| !t.trim().is_empty())
            .unwrap_or(&item.title)
            .to_string();

        let mut aliases = enriched.aliases.clone();
        if !item.title.trim().eq_ignore_ascii_case(&display_title) {
            push_unique_ci(&mut aliases, item.title.trim());
        }

        let summary = if !item.summary.trim().is_empty() && item.rating.is_none() {
            item.summary.trim().to_string()
        } else if let Some(sd) = enriched
            .short_description
            .as_deref()
            .filter(|s| !s.trim().is_empty())
        {
            sd.trim().to_string()
        } else {
            enriched
                .description
                .as_deref()
                .unwrap_or(&item.summary)
                .trim()
                .to_string()
        };

        let description_body = if item.is_diary {
            String::new()
        } else {
            pick_description(enriched, &item.summary, &item.body_markdown, "")
        };

        let user_notes = if item.is_diary {
            item.user_notes
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(&item.body_markdown)
                .trim()
                .to_string()
        } else {
            item.user_notes.clone().unwrap_or_default()
        };

        let stem = sanitize_filename(&display_title);
        let folder_path = self.vault_path.join(&shelf.folder);
        let file_path = unique_markdown_path(&folder_path, &stem);
        let card_id = Uuid::new_v4().simple().to_string()[..8].to_string();
        let cover_rel_path = cover_filename
            .map(|name| format!("assets/{name}"))
            .unwrap_or_default();
        let attach_rel = attachment_rel_path.unwrap_or("").to_string();
        let created_at = Utc::now();

        let source_url = enriched
            .source_url
            .as_deref()
            .or(item.source_url.as_deref())
            .unwrap_or("")
            .to_string();
        let author_or_creator = enriched
            .author_or_creator
            .as_deref()
            .or(item.author_or_creator.as_deref())
            .unwrap_or("")
            .to_string();
        let year = enriched.year.or(item.year);

        let transcripts = if include_transcript_callout {
            raw_transcript
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .map(|t| vec![t.to_string()])
                .unwrap_or_default()
        } else {
            Vec::new()
        };

        let render_data = CardRenderData {
            lang,
            id: card_id.clone(),
            title: display_title.clone(),
            shelf: shelf.name.clone(),
            item_type: item.item_type.clone(),
            status: status.clone(),
            rating: item.rating,
            created: created_at,
            updated: None,
            source_url,
            cover_rel_path: cover_rel_path.clone(),
            attachment_rel_path: attach_rel.clone(),
            author_or_creator,
            year,
            summary: summary.clone(),
            short_description: enriched.short_description.clone().unwrap_or_default(),
            description_body,
            user_notes,
            tags: item.tags.clone(),
            aliases: aliases.clone(),
            transcripts,
            is_diary: item.is_diary,
        };

        let md = render_card_markdown(&render_data);
        let tmp_path = file_path.with_extension("md.tmp");
        std::fs::write(&tmp_path, md)?;
        std::fs::rename(&tmp_path, &file_path)?;

        let filename = file_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("card.md");
        let rel_path = format!("{}/{}", shelf.folder, filename);
        let cover_opt = if cover_rel_path.is_empty() {
            None
        } else {
            Some(cover_rel_path)
        };
        let attach_opt = if attach_rel.is_empty() {
            None
        } else {
            Some(attach_rel)
        };

        self.index.upsert(CardIndexEntry {
            id: card_id.clone(),
            title: display_title.clone(),
            shelf: shelf.name.clone(),
            status: status.clone(),
            rating: item.rating,
            aliases,
            rel_path,
            cover_rel_path: cover_opt.clone(),
            attachment_rel_path: attach_opt.clone(),
            tags: item.tags.clone(),
            summary: summary.clone(),
            created_at,
        })?;

        Ok(SavedCard {
            id: card_id,
            title: display_title,
            shelf: shelf.name,
            status,
            rating: item.rating,
            file_path,
            cover_rel_path: cover_opt,
            attachment_rel_path: attach_opt,
            tags: item.tags.clone(),
            summary,
            created_shelf,
            updated_existing: false,
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn update_existing_card_unlocked(
        &self,
        mut entry: CardIndexEntry,
        item: &ExtractedItem,
        enriched: &EnrichedMetadata,
        cover_filename: Option<&str>,
        attachment_rel_path: Option<&str>,
        raw_transcript: Option<&str>,
        include_transcript_callout: bool,
        lang: AppLanguage,
    ) -> CoreResult<SavedCard> {
        let file_path = self.vault_path.join(&entry.rel_path);
        let existing_md = std::fs::read_to_string(&file_path).unwrap_or_default();
        let old = parse_existing_card_sections(&existing_md);

        // Keep canonical existing shelf so movie reviews never drift into `Статьи`.
        let shelf_name = entry.shelf.clone();
        let item_type = old
            .item_type
            .clone()
            .unwrap_or_else(|| item.item_type.clone());
        let title = enriched
            .title
            .as_deref()
            .filter(|t| !t.trim().is_empty())
            .or(old.title.as_deref())
            .unwrap_or(&entry.title)
            .to_string();

        let rating = item.rating.or(old.rating).or(entry.rating);
        let mut status = if !item.status.trim().is_empty() {
            item.status.trim().to_string()
        } else {
            old.status
                .clone()
                .unwrap_or_else(|| entry.status.clone())
        };
        if rating.is_some() {
            let st_lower = status.to_lowercase();
            if st_lower.is_empty()
                || st_lower.contains("хочу")
                || st_lower.contains("позже")
                || st_lower.contains("to watch")
                || st_lower.contains("watch later")
                || st_lower.contains("to read")
                || st_lower.contains("read later")
            {
                let sl = shelf_name.to_lowercase();
                status = if sl.contains("фильм")
                    || sl.contains("видео")
                    || sl.contains("movie")
                    || sl.contains("video")
                {
                    match lang {
                        AppLanguage::Ru => "просмотрено",
                        AppLanguage::En => "watched",
                    }
                    .to_string()
                } else {
                    match lang {
                        AppLanguage::Ru => "прочитано",
                        AppLanguage::En => "read",
                    }
                    .to_string()
                };
            }
        }

        let cover_rel_path = cover_filename
            .map(|name| format!("assets/{name}"))
            .or(old.cover_rel_path)
            .or(entry.cover_rel_path.clone())
            .unwrap_or_default();

        let attach_rel = attachment_rel_path
            .map(str::to_string)
            .or(old.attachment_rel_path)
            .or(entry.attachment_rel_path.clone())
            .unwrap_or_default();

        // Prefer verified enrichment metadata over possibly hallucinated old LLM fields.
        let source_url = enriched
            .source_url
            .clone()
            .or(item.source_url.clone())
            .or(old.source_url)
            .unwrap_or_default();
        let author_or_creator = enriched
            .author_or_creator
            .clone()
            .or(old.author_or_creator)
            .or(item.author_or_creator.clone())
            .unwrap_or_default();
        let year = enriched.year.or(old.year).or(item.year);

        let short_description = enriched.short_description.clone().unwrap_or_default();
        let summary = if !short_description.is_empty() {
            short_description.clone()
        } else if !old.summary.as_deref().unwrap_or("").is_empty() {
            old.summary.unwrap_or_default()
        } else {
            item.summary.clone()
        };

        let description_body = if item.is_diary {
            String::new()
        } else {
            pick_description(enriched, &item.summary, &item.body_markdown, &old.description_body)
        };

        let mut user_notes = old.user_notes;
        if let Some(new_note) = item.user_notes.as_deref().filter(|n| !n.trim().is_empty()) {
            let trimmed = new_note.trim();
            if user_notes.trim().is_empty() {
                user_notes = trimmed.to_string();
            } else if !user_notes.contains(trimmed) {
                user_notes = format!("{}\n\n- {trimmed}", user_notes.trim());
            }
        }

        let mut tags = old.tags;
        for tag in &item.tags {
            push_unique_ci(&mut tags, tag);
        }

        let mut aliases = entry.aliases.clone();
        for a in old.aliases {
            push_unique_ci(&mut aliases, &a);
        }
        for a in &enriched.aliases {
            push_unique_ci(&mut aliases, a);
        }
        if !entry.title.eq_ignore_ascii_case(&title) {
            push_unique_ci(&mut aliases, &entry.title);
        }
        if !item.title.trim().eq_ignore_ascii_case(&title) {
            push_unique_ci(&mut aliases, item.title.trim());
        }

        let mut transcripts = old.transcripts;
        if include_transcript_callout {
            if let Some(raw) = raw_transcript.map(str::trim).filter(|t| !t.is_empty()) {
                if !transcripts.iter().any(|t| t.trim() == raw) {
                    transcripts.push(raw.to_string());
                }
            }
        }

        let created_at = old.created.unwrap_or(entry.created_at);
        let now = Utc::now();

        let render_data = CardRenderData {
            lang,
            id: entry.id.clone(),
            title: title.clone(),
            shelf: shelf_name.clone(),
            item_type,
            status: status.clone(),
            rating,
            created: created_at,
            updated: Some(now),
            source_url,
            cover_rel_path: cover_rel_path.clone(),
            attachment_rel_path: attach_rel.clone(),
            author_or_creator,
            year,
            summary: summary.clone(),
            short_description,
            description_body,
            user_notes,
            tags: tags.clone(),
            aliases: aliases.clone(),
            transcripts,
            is_diary: item.is_diary,
        };

        let md = render_card_markdown(&render_data);
        let tmp_path = file_path.with_extension("md.tmp");
        std::fs::write(&tmp_path, md)?;
        std::fs::rename(&tmp_path, &file_path)?;

        let cover_opt = if cover_rel_path.is_empty() {
            None
        } else {
            Some(cover_rel_path)
        };
        let attach_opt = if attach_rel.is_empty() {
            None
        } else {
            Some(attach_rel)
        };

        entry.title = title.clone();
        entry.status = status.clone();
        entry.rating = rating;
        entry.aliases = aliases;
        entry.cover_rel_path = cover_opt.clone();
        entry.attachment_rel_path = attach_opt.clone();
        entry.tags = tags.clone();
        entry.summary = summary.clone();
        self.index.upsert(entry.clone())?;

        Ok(SavedCard {
            id: entry.id,
            title,
            shelf: shelf_name,
            status,
            rating,
            file_path,
            cover_rel_path: cover_opt,
            attachment_rel_path: attach_opt,
            tags,
            summary,
            created_shelf: false,
            updated_existing: true,
        })
    }

    /// Move an existing card to another shelf, updating frontmatter and index.
    pub async fn move_card(&self, card_id: &str, target_shelf: &str) -> CoreResult<CardIndexEntry> {
        let _guard = self.lock.lock().await;
        let mut entry = self
            .index
            .get(card_id)?
            .ok_or_else(|| CoreError::NotFound(format!("card '{card_id}' not found")))?;
        let (shelf, _) = self.resolve_or_create_shelf_unlocked(target_shelf, false)?;
        self.ensure_shelf_files_unlocked(&shelf)?;

        let old_path = self.vault_path.join(&entry.rel_path);
        if !old_path.exists() {
            return Err(CoreError::NotFound(format!(
                "card file '{}' no longer exists",
                old_path.display()
            )));
        }

        let stem = old_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("card");
        let new_folder = self.vault_path.join(&shelf.folder);
        let new_path = if old_path.parent() == Some(new_folder.as_path()) {
            old_path.clone()
        } else {
            unique_markdown_path(&new_folder, stem)
        };

        let content = std::fs::read_to_string(&old_path)?;
        let updated = replace_frontmatter_shelf(&content, &shelf.name);
        let tmp = new_path.with_extension("md.tmp");
        std::fs::write(&tmp, updated)?;
        std::fs::rename(&tmp, &new_path)?;
        if new_path != old_path {
            let _ = std::fs::remove_file(&old_path);
        }

        let new_name = new_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("card.md");
        entry.shelf = shelf.name;
        entry.rel_path = format!("{}/{}", shelf.folder, new_name);
        self.index.upsert(entry.clone())?;
        Ok(entry)
    }

    /// Delete a card file from the Vault and remove it from the index.
    pub async fn delete_card(&self, card_id: &str) -> CoreResult<CardIndexEntry> {
        let _guard = self.lock.lock().await;
        let entry = self
            .index
            .remove(card_id)?
            .ok_or_else(|| CoreError::NotFound(format!("card '{card_id}' not found")))?;
        let path = self.vault_path.join(&entry.rel_path);
        if path.exists() {
            std::fs::remove_file(&path)?;
        }
        Ok(entry)
    }

    pub async fn get_card(&self, card_id: &str) -> CoreResult<Option<CardIndexEntry>> {
        let _guard = self.lock.lock().await;
        self.index.get(card_id)
    }

    /// List most recent cards, optionally filtered by shelf name or alias.
    pub async fn list_cards(
        &self,
        shelf_filter: Option<&str>,
        limit: usize,
    ) -> CoreResult<Vec<CardIndexEntry>> {
        let _guard = self.lock.lock().await;
        let filter_key = shelf_filter
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|requested| {
                self.resolve_or_create_shelf_unlocked(requested, false)
                    .map(|(shelf, _)| normalize_key(&shelf.name))
                    .unwrap_or_else(|_| normalize_key(requested))
            });

        let mut entries = self.index.load()?;
        entries.sort_by_key(|a| std::cmp::Reverse(a.created_at));
        if let Some(key) = filter_key {
            entries.retain(|e| normalize_key(&e.shelf) == key);
        }
        entries.truncate(limit);
        Ok(entries)
    }

    /// Case-insensitive search over title, aliases, tags, summary, and full card body.
    pub async fn search_cards(&self, query: &str, limit: usize) -> CoreResult<Vec<CardIndexEntry>> {
        let _guard = self.lock.lock().await;
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return Ok(Vec::new());
        }

        let mut entries = self.index.load()?;
        entries.sort_by_key(|a| std::cmp::Reverse(a.created_at));

        let mut matches = Vec::new();
        for entry in entries {
            let meta_hit = entry.title.to_lowercase().contains(&q)
                || entry.summary.to_lowercase().contains(&q)
                || entry.shelf.to_lowercase().contains(&q)
                || entry.aliases.iter().any(|a| a.to_lowercase().contains(&q))
                || entry.tags.iter().any(|t| t.to_lowercase().contains(&q));
            let body_hit = if meta_hit {
                true
            } else {
                let path = self.vault_path.join(&entry.rel_path);
                std::fs::read_to_string(path)
                    .map(|text| text.to_lowercase().contains(&q))
                    .unwrap_or(false)
            };
            if body_hit {
                matches.push(entry);
                if matches.len() >= limit {
                    break;
                }
            }
        }
        Ok(matches)
    }
}

fn split_filename_ext(name: &str) -> (String, String) {
    let lower = name.to_lowercase();
    if lower.ends_with(".fb2.zip") {
        return (name[..name.len() - 8].to_string(), "fb2.zip".to_string());
    }
    if let Some(pos) = name.rfind('.') {
        if pos > 0 && pos + 1 < name.len() {
            return (
                name[..pos].to_string(),
                name[pos + 1..].to_lowercase(),
            );
        }
    }
    (name.to_string(), String::new())
}

fn default_status_for_lang(shelf: &ShelfInfo, lang: AppLanguage) -> String {
    if lang == AppLanguage::Ru {
        return shelf.default_status.clone();
    }
    let sl = shelf.name.to_lowercase();
    if sl.contains("фильм") || sl.contains("movie") {
        "to watch".to_string()
    } else if sl.contains("книг") || sl.contains("book") || sl.contains("стат") || sl.contains("article") {
        "to read".to_string()
    } else if sl.contains("видео") || sl.contains("video") {
        "watch later".to_string()
    } else if sl.contains("дневник") || sl.contains("diary") {
        "recorded".to_string()
    } else {
        "saved".to_string()
    }
}

pub fn normalize_key(name: &str) -> String {
    name.trim()
        .to_lowercase()
        .replace('ё', "е")
        .replace(['.', ',', ':', '!', '?', '"', '\'', '«', '»'], "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn push_unique_ci(list: &mut Vec<String>, value: &str) {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return;
    }
    if !list.iter().any(|v| v.eq_ignore_ascii_case(trimmed)) {
        list.push(trimmed.to_string());
    }
}

fn find_matching_card_in(
    entries: &[CardIndexEntry],
    target_id: Option<&str>,
    title: &str,
    aliases: &[String],
) -> Option<CardIndexEntry> {
    if let Some(id) = target_id.map(str::trim).filter(|s| !s.is_empty()) {
        if let Some(found) = entries.iter().find(|e| e.id == id) {
            return Some(found.clone());
        }
    }

    let mut needles = vec![normalize_key(title)];
    for alias in aliases {
        let key = normalize_key(alias);
        if !key.is_empty() && !needles.contains(&key) {
            needles.push(key);
        }
    }
    needles.retain(|n| !n.is_empty());

    // Exact normalized match on title or aliases.
    for needle in &needles {
        if let Some(found) = entries.iter().find(|e| {
            normalize_key(&e.title) == *needle
                || e.aliases.iter().any(|a| normalize_key(a) == *needle)
        }) {
            return Some(found.clone());
        }
    }

    // Small fuzzy match (Levenshtein <= 2) for typos like "LA Confidental" vs "LA Confidential".
    for needle in &needles {
        if needle.chars().count() < 6 {
            continue;
        }
        let best = entries
            .iter()
            .filter_map(|e| {
                let mut d = levenshtein(&normalize_key(&e.title), needle);
                for a in &e.aliases {
                    d = d.min(levenshtein(&normalize_key(a), needle));
                }
                if d <= 2 {
                    Some((d, e))
                } else {
                    None
                }
            })
            .min_by_key(|(d, _)| *d);
        if let Some((_, entry)) = best {
            return Some(entry.clone());
        }
    }

    None
}

fn levenshtein(a: &str, b: &str) -> usize {
    let ac: Vec<char> = a.chars().collect();
    let bc: Vec<char> = b.chars().collect();
    if ac.is_empty() {
        return bc.len();
    }
    if bc.is_empty() {
        return ac.len();
    }
    let mut prev: Vec<usize> = (0..=bc.len()).collect();
    let mut curr = vec![0usize; bc.len() + 1];
    for (i, ch_a) in ac.iter().enumerate() {
        curr[0] = i + 1;
        for (j, ch_b) in bc.iter().enumerate() {
            let cost = usize::from(ch_a != ch_b);
            curr[j + 1] = (prev[j + 1] + 1).min(curr[j] + 1).min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[bc.len()]
}

fn unique_markdown_path(folder: &Path, stem: &str) -> PathBuf {
    let candidate = folder.join(format!("{stem}.md"));
    if !candidate.exists() {
        return candidate;
    }
    let mut counter = 2usize;
    loop {
        let next = folder.join(format!("{stem} ({counter}).md"));
        if !next.exists() {
            return next;
        }
        counter += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn init_save_fuzzy_update_move_search_delete_card() {
        let root = std::env::temp_dir().join(format!("secretar-vtest-{}", Uuid::new_v4().simple()));
        let vault_dir = root.join("vault");
        let data_dir = root.join("data");
        let mgr = VaultManager::new(vault_dir.clone(), &data_dir, true).expect("vault mgr");
        mgr.ensure_initialized().await.expect("init");

        let base_text = std::fs::read_to_string(vault_dir.join("Фильмы/Фильмы.base")).unwrap();
        assert!(base_text.contains("Хочу посмотреть"));
        assert!(base_text.contains("Просмотрено"));

        // Create movie card via alias "Кино".
        let item = ExtractedItem {
            action: CardAction::Create,
            target_card_id: None,
            title: "LA Confidential".into(),
            shelf: "Кино".into(),
            create_new_shelf: true,
            item_type: "movie".into(),
            status: String::new(),
            rating: None,
            summary: "Криминальная драма.".into(),
            body_markdown: String::new(),
            user_notes: None,
            tags: vec!["sci-fi".into()],
            source_url: None,
            search_query: None,
            author_or_creator: None,
            year: None,
            is_diary: false,
        };
        let saved = mgr
            .save_card(
                &item,
                &EnrichedMetadata::default(),
                None,
                Some("Хочу посмотреть LA Confidental"),
                true,
                AppLanguage::Ru,
            )
            .await
            .expect("save");
        assert_eq!(saved.shelf, "Фильмы");
        assert!(!saved.updated_existing);

        // Fuzzy update with typo ("LA Confidental") & wrong shelf ("Статьи") must UPDATE in place!
        let update_item = ExtractedItem {
            action: CardAction::Update,
            target_card_id: None,
            title: "LA Confidental".into(),
            shelf: "Статьи".into(),
            create_new_shelf: false,
            item_type: "movie".into(),
            status: "просмотрено".into(),
            rating: Some(10.0),
            summary: String::new(),
            body_markdown: String::new(),
            user_notes: Some("Неплохой нуарчик.".into()),
            tags: vec!["нуар".into()],
            source_url: None,
            search_query: None,
            author_or_creator: None,
            year: None,
            is_diary: false,
        };
        let enriched = EnrichedMetadata {
            title: Some("Секреты Лос-Анджелеса".into()),
            short_description: Some("фильм 1997 года режиссёра Кёртиса Хэнсона".into()),
            extract: Some("«Секреты Лос-Анджелеса» — фильм 1997 года.".into()),
            year: Some(1997),
            author_or_creator: Some("Кёртиса Хэнсона".into()),
            source_url: Some("https://ru.wikipedia.org/wiki/test".into()),
            aliases: vec!["LA Confidential".into()],
            ..Default::default()
        };
        let updated = mgr
            .upsert_card(
                &update_item,
                &enriched,
                Some("la.jpg"),
                Some("files/test.epub"),
                Some("Поставь 10"),
                true,
                AppLanguage::Ru,
            )
            .await
            .expect("update");
        assert!(updated.updated_existing);
        assert_eq!(updated.id, saved.id);
        assert_eq!(updated.shelf, "Фильмы");
        assert_eq!(updated.status, "просмотрено");
        assert_eq!(updated.rating, Some(10.0));
        assert_eq!(updated.attachment_rel_path.as_deref(), Some("files/test.epub"));
        assert_eq!(mgr.list_cards(None, 20).await.unwrap().len(), 1);

        let content = std::fs::read_to_string(&updated.file_path).unwrap();
        assert!(content.contains("rating: 10"));
        assert!(content.contains("file: \"files/test.epub\""));
        assert!(content.contains("[[files/test.epub]]"));
        assert!(content.contains("Неплохой нуарчик."));
        assert!(content.contains("![[assets/la.jpg|280]]"));
        assert!(content.contains("Хочу посмотреть LA Confidental"));
        assert!(content.contains("Поставь 10"));

        // Move & delete still work.
        let moved = mgr.move_card(&saved.id, "Книги").await.expect("move");
        assert_eq!(moved.shelf, "Книги");
        mgr.delete_card(&saved.id).await.expect("delete");
        assert!(mgr.get_card(&saved.id).await.unwrap().is_none());

        let _ = std::fs::remove_dir_all(&root);
    }
}
