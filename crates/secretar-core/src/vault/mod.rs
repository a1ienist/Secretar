pub mod bases;
pub mod index;
pub mod links;
pub mod markdown;
pub mod reader_plugin;
pub mod search;
pub mod theme;

use crate::config::{default_shelves, AppLanguage};
use crate::domain::{
    CardAction, CardIndexEntry, EnrichedMetadata, ExtractedItem, RelinkStats, SavedCard,
    ShelfInfo, VaultSearchHit,
};
use crate::error::{CoreError, CoreResult};
use crate::vault::bases::{
    render_home_markdown, render_shelf_base, BASE_VERSION_MARKER, HOME_VERSION_MARKER,
};
use crate::vault::index::CardIndex;
use crate::vault::links::{card_wikilink, compute_symmetric_link_graph, wikilink_target};
use crate::vault::markdown::{
    is_completed_status, parse_existing_card_sections, pick_description, remove_wikilink_target,
    render_card_markdown, replace_frontmatter_shelf, replace_related_links_section,
    sanitize_filename, update_wikilink_target, CardRenderData,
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
        std::fs::create_dir_all(self.assets_dir.join("fonts"))?;
        std::fs::create_dir_all(&self.files_dir)?;
        std::fs::create_dir_all(self.vault_path.join("Inbox"))?;

        let mut shelves = self.load_shelves_unlocked()?;
        if !shelves
            .iter()
            .any(|s| normalize_key(&s.name) == "аниме" || normalize_key(&s.name) == "anime")
        {
            for shelf in &mut shelves {
                let nl = normalize_key(&shelf.name);
                if nl == "фильмы" || nl == "movies" {
                    shelf.aliases.retain(|a| {
                        let al = normalize_key(a);
                        al != "аниме" && al != "анимэ" && al != "anime"
                    });
                }
            }
            if let Some(anime_shelf) = default_shelves()
                .into_iter()
                .find(|s| normalize_key(&s.name) == "аниме")
            {
                let insert_pos = shelves
                    .iter()
                    .position(|s| {
                        let nl = normalize_key(&s.name);
                        nl == "фильмы" || nl == "movies"
                    })
                    .map(|idx| idx + 1)
                    .unwrap_or(shelves.len());
                shelves.insert(insert_pos, anime_shelf);
            }
        }
        self.save_shelves_unlocked(&shelves)?;

        for shelf in &shelves {
            self.ensure_shelf_files_unlocked(shelf)?;
        }

        theme::ensure_themes_and_appearance(&self.vault_path)?;
        reader_plugin::ensure_reader_plugin(&self.vault_path)?;

        let home_path = self.vault_path.join("Главная.md");
        let should_write_home = if !home_path.exists() {
            true
        } else {
            std::fs::read_to_string(&home_path)
                .map(|existing| {
                    !existing.contains(HOME_VERSION_MARKER)
                        && existing.contains("# Secretar — Мои полки")
                })
                .unwrap_or(false)
        };
        if should_write_home {
            let tmp = home_path.with_extension("md.tmp");
            std::fs::write(&tmp, render_home_markdown(&shelves))?;
            std::fs::rename(&tmp, &home_path)?;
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
            // Upgrade older `.base` templates cleanly to v2 poster showcase galleries.
            std::fs::read_to_string(&base_path)
                .map(|text| !text.contains(BASE_VERSION_MARKER))
                .unwrap_or(false)
        };
        if needs_write {
            let yaml = render_shelf_base(&shelf.name, &shelf.folder);
            let tmp = base_path.with_extension("base.tmp");
            std::fs::write(&tmp, yaml)?;
            std::fs::rename(&tmp, &base_path)?;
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
        if let Some(orig) = item
            .original_title
            .as_deref()
            .map(str::trim)
            .filter(|t| !t.is_empty())
        {
            if !orig.eq_ignore_ascii_case(&display_title) {
                push_unique_ci(&mut aliases, orig);
            }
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
                .or_else(|| {
                    let b = item.body_markdown.trim();
                    (!b.is_empty()).then_some(b)
                })
                .or_else(|| {
                    let s = item.summary.trim();
                    (!s.is_empty()).then_some(s)
                })
                .or_else(|| raw_transcript.map(str::trim).filter(|t| !t.is_empty()))
                .unwrap_or("")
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
        let author_or_creator = choose_preferred_author(
            item.author_or_creator.as_deref(),
            enriched.author_or_creator.as_deref(),
            None,
            false,
        );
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
            highlights_markdown: String::new(),
            related_links: Vec::new(),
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

        let _ = self.sync_links_for_card_unlocked(&card_id, lang);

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
        let prefer_new_title = should_prefer_new_title_on_update(&entry, item);
        let title = enriched
            .title
            .as_deref()
            .filter(|t| !t.trim().is_empty())
            .or_else(|| {
                prefer_new_title
                    .then_some(item.title.as_str())
                    .filter(|t| !t.trim().is_empty())
            })
            .or(old.title.as_deref())
            .unwrap_or(&entry.title)
            .to_string();

        let source_changed = enriched
            .source_url
            .as_deref()
            .filter(|u| !u.trim().is_empty())
            .map(|new_u| old.source_url.as_deref() != Some(new_u))
            .unwrap_or(false);
        let title_changed = normalize_key(&title) != normalize_key(&entry.title);
        let reset_stale = source_changed || title_changed;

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
                    || sl.contains("аниме")
                    || sl.contains("anime")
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
        let author_or_creator = choose_preferred_author(
            item.author_or_creator.as_deref(),
            enriched.author_or_creator.as_deref(),
            old.author_or_creator.as_deref(),
            reset_stale,
        );
        let year = if reset_stale {
            enriched.year.or(item.year)
        } else {
            enriched.year.or(old.year).or(item.year)
        };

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

        let mut aliases = if reset_stale {
            Vec::new()
        } else {
            entry.aliases.clone()
        };
        if !reset_stale {
            for a in old.aliases {
                push_unique_ci(&mut aliases, &a);
            }
        }
        for a in &enriched.aliases {
            push_unique_ci(&mut aliases, a);
        }
        if let Some(orig) = item
            .original_title
            .as_deref()
            .map(str::trim)
            .filter(|t| !t.is_empty())
        {
            if !orig.eq_ignore_ascii_case(&title) {
                push_unique_ci(&mut aliases, orig);
            }
        }
        if !reset_stale && !entry.title.eq_ignore_ascii_case(&title) {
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

        let created_at = if old.created_has_time {
            old.created.unwrap_or(entry.created_at)
        } else {
            entry.created_at
        };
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
            highlights_markdown: old.highlights_markdown,
            related_links: old.related_links,
            transcripts,
            is_diary: item.is_diary,
        };

        let md = render_card_markdown(&render_data);
        let old_target = wikilink_target(&entry).to_string();
        let current_stem = file_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("");
        let new_stem = sanitize_filename(&title);
        let target_path = if title_changed && current_stem != new_stem {
            let folder = file_path.parent().unwrap_or(&self.vault_path);
            unique_markdown_path(folder, &new_stem)
        } else {
            file_path.clone()
        };
        let tmp_path = target_path.with_extension("md.tmp");
        std::fs::write(&tmp_path, md)?;
        std::fs::rename(&tmp_path, &target_path)?;
        if target_path != file_path && file_path.exists() {
            let _ = std::fs::remove_file(&file_path);
        }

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

        if target_path != file_path {
            let new_name = target_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("card.md");
            let folder_rel = entry
                .rel_path
                .rsplit_once('/')
                .map(|(f, _)| f)
                .unwrap_or(&entry.shelf);
            entry.rel_path = format!("{folder_rel}/{new_name}");
        }
        entry.title = title.clone();
        entry.status = status.clone();
        entry.rating = rating;
        entry.aliases = aliases;
        entry.cover_rel_path = cover_opt.clone();
        entry.attachment_rel_path = attach_opt.clone();
        entry.tags = tags.clone();
        entry.summary = summary.clone();
        let new_target = wikilink_target(&entry).to_string();
        self.index.upsert(entry.clone())?;

        if old_target != new_target {
            if let Ok(all) = self.index.load() {
                for other in all {
                    if other.id == entry.id {
                        continue;
                    }
                    let path = self.vault_path.join(&other.rel_path);
                    if let Ok(content) = std::fs::read_to_string(&path) {
                        if let Some(updated_md) =
                            update_wikilink_target(&content, &old_target, &new_target, &entry.title)
                        {
                            let tmp = path.with_extension("md.tmp");
                            let _ = std::fs::write(&tmp, updated_md)
                                .and_then(|_| std::fs::rename(&tmp, &path));
                        }
                    }
                }
            }
        }

        let _ = self.sync_links_for_card_unlocked(&entry.id, lang);

        Ok(SavedCard {
            id: entry.id,
            title,
            shelf: shelf_name,
            status,
            rating,
            file_path: target_path,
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

        let old_target = wikilink_target(&entry).to_string();
        let new_name = new_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("card.md");
        entry.shelf = shelf.name;
        entry.rel_path = format!("{}/{}", shelf.folder, new_name);
        let new_target = wikilink_target(&entry).to_string();
        self.index.upsert(entry.clone())?;

        if old_target != new_target {
            if let Ok(all) = self.index.load() {
                for other in all {
                    if other.id == entry.id {
                        continue;
                    }
                    let path = self.vault_path.join(&other.rel_path);
                    if let Ok(content) = std::fs::read_to_string(&path) {
                        if let Some(updated_md) =
                            update_wikilink_target(&content, &old_target, &new_target, &entry.title)
                        {
                            let tmp = path.with_extension("md.tmp");
                            let _ = std::fs::write(&tmp, updated_md)
                                .and_then(|_| std::fs::rename(&tmp, &path));
                        }
                    }
                }
            }
        }
        Ok(entry)
    }

    /// Delete a card file from the Vault, remove it from the index, and clean incoming wikilinks.
    pub async fn delete_card(&self, card_id: &str) -> CoreResult<CardIndexEntry> {
        let _guard = self.lock.lock().await;
        let entry = self
            .index
            .remove(card_id)?
            .ok_or_else(|| CoreError::NotFound(format!("card '{card_id}' not found")))?;
        let old_target = wikilink_target(&entry).to_string();
        let path = self.vault_path.join(&entry.rel_path);
        if path.exists() {
            std::fs::remove_file(&path)?;
        }

        if let Ok(all) = self.index.load() {
            for other in all {
                let other_path = self.vault_path.join(&other.rel_path);
                if let Ok(content) = std::fs::read_to_string(&other_path) {
                    if let Some(cleaned) = remove_wikilink_target(&content, &old_target) {
                        let tmp = other_path.with_extension("md.tmp");
                        let _ = std::fs::write(&tmp, cleaned)
                            .and_then(|_| std::fs::rename(&tmp, &other_path));
                    }
                }
            }
        }
        Ok(entry)
    }

    /// Toggle a card between its backlog and completed status (e.g. "хочу посмотреть" ↔ "просмотрено").
    pub async fn toggle_card_status(
        &self,
        card_id: &str,
        lang: AppLanguage,
    ) -> CoreResult<SavedCard> {
        let _guard = self.lock.lock().await;
        let mut entry = self
            .index
            .get(card_id)?
            .ok_or_else(|| CoreError::NotFound(format!("card '{card_id}' not found")))?;
        let file_path = self.vault_path.join(&entry.rel_path);
        if !file_path.exists() {
            return Err(CoreError::NotFound(format!(
                "card file '{}' no longer exists",
                file_path.display()
            )));
        }

        let existing_md = std::fs::read_to_string(&file_path)?;
        let old = parse_existing_card_sections(&existing_md);
        let current_status = old.status.as_deref().unwrap_or(&entry.status);
        let new_status = if is_completed_status(current_status) {
            backlog_status_for_shelf(&entry.shelf, lang)
        } else {
            completed_status_for_shelf(&entry.shelf, lang)
        };

        let current_rating = entry.rating;
        self.write_quick_card_update_unlocked(&mut entry, old, new_status, current_rating, lang)
    }

    /// Set a 1..=10 rating on a card and automatically promote backlog status to completed.
    pub async fn set_card_rating(
        &self,
        card_id: &str,
        rating: f32,
        lang: AppLanguage,
    ) -> CoreResult<SavedCard> {
        let clamped = rating.clamp(1.0, 10.0);
        let rounded = (clamped * 10.0).round() / 10.0;
        let _guard = self.lock.lock().await;
        let mut entry = self
            .index
            .get(card_id)?
            .ok_or_else(|| CoreError::NotFound(format!("card '{card_id}' not found")))?;
        let file_path = self.vault_path.join(&entry.rel_path);
        if !file_path.exists() {
            return Err(CoreError::NotFound(format!(
                "card file '{}' no longer exists",
                file_path.display()
            )));
        }

        let existing_md = std::fs::read_to_string(&file_path)?;
        let old = parse_existing_card_sections(&existing_md);
        let current_status = old.status.clone().unwrap_or_else(|| entry.status.clone());
        let new_status = if is_completed_status(&current_status) {
            current_status
        } else {
            completed_status_for_shelf(&entry.shelf, lang)
        };

        self.write_quick_card_update_unlocked(&mut entry, old, new_status, Some(rounded), lang)
    }

    /// Apply freshly fetched online metadata & cover without overwriting user notes, rating, status, or links.
    pub async fn apply_enrichment_refresh(
        &self,
        card_id: &str,
        enriched: &EnrichedMetadata,
        cover_filename: Option<&str>,
        lang: AppLanguage,
    ) -> CoreResult<SavedCard> {
        let _guard = self.lock.lock().await;
        let mut entry = self
            .index
            .get(card_id)?
            .ok_or_else(|| CoreError::NotFound(format!("card '{card_id}' not found")))?;
        let file_path = self.vault_path.join(&entry.rel_path);
        if !file_path.exists() {
            return Err(CoreError::NotFound(format!(
                "card file '{}' no longer exists",
                file_path.display()
            )));
        }

        let existing_md = std::fs::read_to_string(&file_path)?;
        let old = parse_existing_card_sections(&existing_md);
        let is_diary = {
            let sl = entry.shelf.to_lowercase();
            sl.contains("дневник") || sl.contains("diary")
        };

        let source_changed = enriched
            .source_url
            .as_deref()
            .filter(|u| !u.trim().is_empty())
            .map(|new_u| old.source_url.as_deref() != Some(new_u))
            .unwrap_or(false);
        let title = if source_changed {
            enriched
                .title
                .as_deref()
                .filter(|t| !t.trim().is_empty())
                .or(old.title.as_deref())
                .unwrap_or(&entry.title)
                .to_string()
        } else {
            old.title.clone().unwrap_or_else(|| entry.title.clone())
        };
        let title_changed = normalize_key(&title) != normalize_key(&entry.title);
        let reset_stale = source_changed || title_changed;
        let status = old.status.clone().unwrap_or_else(|| entry.status.clone());
        let rating = old.rating.or(entry.rating);
        let item_type = old
            .item_type
            .clone()
            .unwrap_or_else(|| guess_item_type(&entry.shelf));

        // Prefer newly verified enrichment metadata over stale/unverified legacy values.
        let source_url = enriched
            .source_url
            .clone()
            .or(old.source_url)
            .unwrap_or_default();
        let author_or_creator = choose_preferred_author(
            None,
            enriched.author_or_creator.as_deref(),
            old.author_or_creator.as_deref(),
            reset_stale,
        );
        let year = if reset_stale {
            enriched.year
        } else {
            enriched.year.or(old.year)
        };

        let cover_rel_path = cover_filename
            .map(|name| format!("assets/{name}"))
            .or_else(|| {
                (!reset_stale)
                    .then_some(old.cover_rel_path)
                    .flatten()
                    .filter(|p| self.vault_path.join(p).exists())
            })
            .or_else(|| {
                (!reset_stale)
                    .then_some(entry.cover_rel_path.clone())
                    .flatten()
                    .filter(|p| self.vault_path.join(p).exists())
            })
            .unwrap_or_default();

        let attach_rel = old
            .attachment_rel_path
            .or(entry.attachment_rel_path.clone())
            .unwrap_or_default();

        let short_description = enriched.short_description.clone().unwrap_or_default();
        let summary = if !short_description.is_empty() {
            short_description.clone()
        } else if let Some(desc) = enriched.description.as_deref().filter(|s| !s.trim().is_empty())
        {
            desc.trim().to_string()
        } else {
            old.summary
                .clone()
                .unwrap_or_else(|| entry.summary.clone())
        };

        let description_body = if is_diary {
            String::new()
        } else {
            pick_description(enriched, &summary, "", &old.description_body)
        };

        let mut aliases = entry.aliases.clone();
        for a in old.aliases {
            push_unique_ci(&mut aliases, &a);
        }
        for a in &enriched.aliases {
            push_unique_ci(&mut aliases, a);
        }
        if let Some(ref et) = enriched.title {
            if !et.trim().eq_ignore_ascii_case(&title) {
                push_unique_ci(&mut aliases, et.trim());
            }
        }

        let created_at = if old.created_has_time {
            old.created.unwrap_or(entry.created_at)
        } else {
            entry.created_at
        };
        let render_data = CardRenderData {
            lang,
            id: entry.id.clone(),
            title: title.clone(),
            shelf: entry.shelf.clone(),
            item_type,
            status: status.clone(),
            rating,
            created: created_at,
            updated: Some(Utc::now()),
            source_url,
            cover_rel_path: cover_rel_path.clone(),
            attachment_rel_path: attach_rel.clone(),
            author_or_creator,
            year,
            summary: summary.clone(),
            short_description,
            description_body,
            user_notes: old.user_notes,
            tags: if old.tags.is_empty() {
                entry.tags.clone()
            } else {
                old.tags
            },
            aliases: aliases.clone(),
            highlights_markdown: old.highlights_markdown,
            related_links: old.related_links,
            transcripts: old.transcripts,
            is_diary,
        };

        let md = render_card_markdown(&render_data);
        let old_target = wikilink_target(&entry).to_string();
        let current_stem = file_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("");
        let new_stem = sanitize_filename(&title);
        let target_path = if title_changed && current_stem != new_stem {
            let folder = file_path.parent().unwrap_or(&self.vault_path);
            unique_markdown_path(folder, &new_stem)
        } else {
            file_path.clone()
        };
        let tmp_path = target_path.with_extension("md.tmp");
        std::fs::write(&tmp_path, md)?;
        std::fs::rename(&tmp_path, &target_path)?;
        if target_path != file_path && file_path.exists() {
            let _ = std::fs::remove_file(&file_path);
        }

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

        if target_path != file_path {
            let new_name = target_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("card.md");
            let folder_rel = entry
                .rel_path
                .rsplit_once('/')
                .map(|(f, _)| f)
                .unwrap_or(&entry.shelf);
            entry.rel_path = format!("{folder_rel}/{new_name}");
        }
        entry.title = title.clone();
        entry.aliases = aliases;
        entry.cover_rel_path = cover_opt.clone();
        entry.attachment_rel_path = attach_opt.clone();
        entry.summary = summary.clone();
        entry.tags = render_data.tags.clone();
        let new_target = wikilink_target(&entry).to_string();
        self.index.upsert(entry.clone())?;

        if old_target != new_target {
            if let Ok(all) = self.index.load() {
                for other in all {
                    if other.id == entry.id {
                        continue;
                    }
                    let path = self.vault_path.join(&other.rel_path);
                    if let Ok(content) = std::fs::read_to_string(&path) {
                        if let Some(updated_md) =
                            update_wikilink_target(&content, &old_target, &new_target, &entry.title)
                        {
                            let tmp = path.with_extension("md.tmp");
                            let _ = std::fs::write(&tmp, updated_md)
                                .and_then(|_| std::fs::rename(&tmp, &path));
                        }
                    }
                }
            }
        }

        let _ = self.sync_links_for_card_unlocked(&entry.id, lang);

        Ok(SavedCard {
            id: entry.id,
            title,
            shelf: entry.shelf,
            status,
            rating,
            file_path: target_path,
            cover_rel_path: cover_opt,
            attachment_rel_path: attach_opt,
            tags: render_data.tags,
            summary,
            created_shelf: false,
            updated_existing: true,
        })
    }

    fn write_quick_card_update_unlocked(
        &self,
        entry: &mut CardIndexEntry,
        old: crate::vault::markdown::ExistingCardData,
        new_status: String,
        new_rating: Option<f32>,
        lang: AppLanguage,
    ) -> CoreResult<SavedCard> {
        let file_path = self.vault_path.join(&entry.rel_path);
        let is_diary = {
            let sl = entry.shelf.to_lowercase();
            sl.contains("дневник") || sl.contains("diary")
        };
        let title = old.title.clone().unwrap_or_else(|| entry.title.clone());
        let item_type = old
            .item_type
            .clone()
            .unwrap_or_else(|| guess_item_type(&entry.shelf));
        let cover_rel_path = old
            .cover_rel_path
            .or_else(|| entry.cover_rel_path.clone())
            .unwrap_or_default();
        let attach_rel = old
            .attachment_rel_path
            .or_else(|| entry.attachment_rel_path.clone())
            .unwrap_or_default();
        let summary = old
            .summary
            .clone()
            .unwrap_or_else(|| entry.summary.clone());
        let tags = if old.tags.is_empty() {
            entry.tags.clone()
        } else {
            old.tags
        };
        let aliases = if old.aliases.is_empty() {
            entry.aliases.clone()
        } else {
            old.aliases
        };

        let created_at = if old.created_has_time {
            old.created.unwrap_or(entry.created_at)
        } else {
            entry.created_at
        };
        let render_data = CardRenderData {
            lang,
            id: entry.id.clone(),
            title: title.clone(),
            shelf: entry.shelf.clone(),
            item_type,
            status: new_status.clone(),
            rating: new_rating,
            created: created_at,
            updated: Some(Utc::now()),
            source_url: old.source_url.unwrap_or_default(),
            cover_rel_path: cover_rel_path.clone(),
            attachment_rel_path: attach_rel.clone(),
            author_or_creator: old.author_or_creator.unwrap_or_default(),
            year: old.year,
            summary: summary.clone(),
            short_description: summary.clone(),
            description_body: old.description_body,
            user_notes: old.user_notes,
            tags: tags.clone(),
            aliases: aliases.clone(),
            highlights_markdown: old.highlights_markdown,
            related_links: old.related_links,
            transcripts: old.transcripts,
            is_diary,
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

        entry.status = new_status.clone();
        entry.rating = new_rating;
        self.index.upsert(entry.clone())?;

        Ok(SavedCard {
            id: entry.id.clone(),
            title,
            shelf: entry.shelf.clone(),
            status: new_status,
            rating: new_rating,
            file_path,
            cover_rel_path: cover_opt,
            attachment_rel_path: attach_opt,
            tags,
            summary,
            created_shelf: false,
            updated_existing: true,
        })
    }

    /// Return non-diary on-disk cards missing a valid cover, missing `source_url`, or using legacy formatting.
    pub async fn cards_needing_refresh(&self) -> CoreResult<Vec<CardIndexEntry>> {
        let _guard = self.lock.lock().await;
        let entries = self.index.load()?;
        let mut need = Vec::new();
        for entry in entries {
            let sl = entry.shelf.to_lowercase();
            if sl.contains("дневник") || sl.contains("diary") {
                continue;
            }
            let path = self.vault_path.join(&entry.rel_path);
            if !path.exists() {
                continue;
            }
            let cover_ok = entry
                .cover_rel_path
                .as_deref()
                .filter(|p| !p.trim().is_empty())
                .map(|p| self.vault_path.join(p).exists())
                .unwrap_or(false);
            let md = std::fs::read_to_string(&path).unwrap_or_default();
            let old = parse_existing_card_sections(&md);
            let has_source = old
                .source_url
                .as_deref()
                .map(|u| !u.trim().is_empty())
                .unwrap_or(false);
            let is_legacy = !md.contains("> [!info]");
            if !cover_ok || !has_source || is_legacy {
                need.push(entry);
            }
        }
        Ok(need)
    }

    /// Remove ghost records from `cards_index.json` whose `.md` file was deleted on disk.
    pub async fn prune_missing_entries(&self) -> CoreResult<usize> {
        let _guard = self.lock.lock().await;
        let entries = self.index.load()?;
        let before = entries.len();
        let kept: Vec<CardIndexEntry> = entries
            .into_iter()
            .filter(|e| self.vault_path.join(&e.rel_path).exists())
            .collect();
        let removed = before - kept.len();
        if removed > 0 {
            self.index.save(&kept)?;
        }
        Ok(removed)
    }

    /// Return all index entries whose `.md` files exist on disk, sorted newest first.
    pub async fn all_existing_cards(&self) -> CoreResult<Vec<CardIndexEntry>> {
        let _guard = self.lock.lock().await;
        let mut entries: Vec<CardIndexEntry> = self
            .index
            .load()?
            .into_iter()
            .filter(|e| self.vault_path.join(&e.rel_path).exists())
            .collect();
        entries.sort_by_key(|a| std::cmp::Reverse(a.created_at));
        Ok(entries)
    }

    /// Rank on-disk cards for a natural-language question using pure-Rust scoring.
    pub async fn search_ranked(
        &self,
        query: &str,
        top_k: usize,
    ) -> CoreResult<Vec<VaultSearchHit>> {
        let _guard = self.lock.lock().await;
        let entries = self.index.load()?;
        Ok(search::rank_cards_for_query(
            &self.vault_path,
            &entries,
            query,
            top_k,
        ))
    }

    /// Rebuild bidirectional `[[wikilinks]]` across the entire Vault (zero LLM, zero VRAM).
    pub async fn relink_all(&self, lang: AppLanguage) -> CoreResult<RelinkStats> {
        let _guard = self.lock.lock().await;
        let raw_entries = self.index.load()?;
        let entries: Vec<CardIndexEntry> = raw_entries
            .into_iter()
            .filter(|e| self.vault_path.join(&e.rel_path).exists())
            .collect();
        let graph = compute_symmetric_link_graph(&self.vault_path, &entries);

        let mut cards_updated = 0usize;
        let mut total_links = 0usize;

        for entry in &entries {
            let neighbors = graph.get(&entry.id).cloned().unwrap_or_default();
            total_links += neighbors.len();
            let wikilinks: Vec<String> = neighbors.iter().map(card_wikilink).collect();

            let path = self.vault_path.join(&entry.rel_path);
            let Ok(original) = std::fs::read_to_string(&path) else {
                continue;
            };
            let normalized = original.replace("\r\n", "\n");
            let updated = replace_related_links_section(&normalized, &wikilinks, lang);
            if updated != normalized {
                let tmp = path.with_extension("md.tmp");
                std::fs::write(&tmp, updated)?;
                std::fs::rename(&tmp, &path)?;
                cards_updated += 1;
            }
        }

        Ok(RelinkStats {
            cards_scanned: entries.len(),
            cards_updated,
            total_links,
        })
    }

    fn sync_links_for_card_unlocked(&self, card_id: &str, lang: AppLanguage) -> CoreResult<()> {
        let entries: Vec<CardIndexEntry> = self
            .index
            .load()?
            .into_iter()
            .filter(|e| self.vault_path.join(&e.rel_path).exists())
            .collect();
        let graph = compute_symmetric_link_graph(&self.vault_path, &entries);

        let target_neighbors = graph.get(card_id).cloned().unwrap_or_default();
        let mut ids_to_sync: Vec<String> = vec![card_id.to_string()];
        for n in &target_neighbors {
            if !ids_to_sync.contains(&n.id) {
                ids_to_sync.push(n.id.clone());
            }
        }

        for id in ids_to_sync {
            let Some(entry) = entries.iter().find(|e| e.id == id) else {
                continue;
            };
            let wikilinks: Vec<String> = graph
                .get(&id)
                .map(|list| list.iter().map(card_wikilink).collect())
                .unwrap_or_default();
            let path = self.vault_path.join(&entry.rel_path);
            if let Ok(original) = std::fs::read_to_string(&path) {
                let normalized = original.replace("\r\n", "\n");
                let updated = replace_related_links_section(&normalized, &wikilinks, lang);
                if updated != normalized {
                    let tmp = path.with_extension("md.tmp");
                    let _ = std::fs::write(&tmp, updated)
                        .and_then(|_| std::fs::rename(&tmp, &path));
                }
            }
        }

        Ok(())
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

        let mut entries: Vec<CardIndexEntry> = self
            .index
            .load()?
            .into_iter()
            .filter(|e| self.vault_path.join(&e.rel_path).exists())
            .collect();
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

        let mut entries: Vec<CardIndexEntry> = self
            .index
            .load()?
            .into_iter()
            .filter(|e| self.vault_path.join(&e.rel_path).exists())
            .collect();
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

fn guess_item_type(shelf: &str) -> String {
    let sl = shelf.to_lowercase();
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
    } else if sl.contains("дневник") || sl.contains("diary") {
        "diary".to_string()
    } else {
        "note".to_string()
    }
}

fn completed_status_for_shelf(shelf: &str, lang: AppLanguage) -> String {
    let sl = shelf.to_lowercase();
    if sl.contains("фильм")
        || sl.contains("аниме")
        || sl.contains("anime")
        || sl.contains("видео")
        || sl.contains("movie")
        || sl.contains("video")
    {
        match lang {
            AppLanguage::Ru => "просмотрено",
            AppLanguage::En => "watched",
        }
    } else if sl.contains("книг") || sl.contains("стат") || sl.contains("book") || sl.contains("article")
    {
        match lang {
            AppLanguage::Ru => "прочитано",
            AppLanguage::En => "read",
        }
    } else {
        match lang {
            AppLanguage::Ru => "готово",
            AppLanguage::En => "done",
        }
    }
    .to_string()
}

fn backlog_status_for_shelf(shelf: &str, lang: AppLanguage) -> String {
    let sl = shelf.to_lowercase();
    if sl.contains("фильм")
        || sl.contains("аниме")
        || sl.contains("anime")
        || sl.contains("movie")
    {
        match lang {
            AppLanguage::Ru => "хочу посмотреть",
            AppLanguage::En => "to watch",
        }
    } else if sl.contains("видео") || sl.contains("video") {
        match lang {
            AppLanguage::Ru => "посмотреть позже",
            AppLanguage::En => "watch later",
        }
    } else if sl.contains("книг") || sl.contains("стат") || sl.contains("book") || sl.contains("article")
    {
        match lang {
            AppLanguage::Ru => "хочу прочитать",
            AppLanguage::En => "to read",
        }
    } else {
        match lang {
            AppLanguage::Ru => "записано",
            AppLanguage::En => "recorded",
        }
    }
    .to_string()
}

fn default_status_for_lang(shelf: &ShelfInfo, lang: AppLanguage) -> String {
    if lang == AppLanguage::Ru {
        return shelf.default_status.clone();
    }
    let sl = shelf.name.to_lowercase();
    if sl.contains("фильм")
        || sl.contains("аниме")
        || sl.contains("anime")
        || sl.contains("movie")
    {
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

/// Returns true when an update carries a genuinely corrected work title (e.g. replacing
/// a wrong author biography title like "Куприн, Александр Иванович" with "Яма").
pub fn should_prefer_new_title_on_update(
    existing: &CardIndexEntry,
    item: &ExtractedItem,
) -> bool {
    if item.is_diary || item.title.trim().is_empty() {
        return false;
    }
    let old_key = normalize_key(&existing.title);
    let new_key = normalize_key(&item.title);
    if new_key.is_empty() || new_key == old_key {
        return false;
    }
    let generic = [
        "обновить", "статья", "карточка", "книга", "фильм", "update", "article", "card", "book",
        "movie",
    ];
    if generic.contains(&new_key.as_str()) {
        return false;
    }
    if let Some(author) = item
        .author_or_creator
        .as_deref()
        .filter(|a| !a.trim().is_empty())
    {
        let author_key = normalize_key(author);
        if !old_key.is_empty()
            && (old_key == author_key
                || author_key.contains(&old_key)
                || old_key.contains(&author_key))
        {
            return true;
        }
    }
    if existing.title.contains(", ") && !item.title.contains(", ") {
        return true;
    }
    item.action == CardAction::Update
        && item.rating.is_none()
        && levenshtein(&old_key, &new_key) > 2
        && !old_key.contains(&new_key)
        && !new_key.contains(&old_key)
}

fn choose_preferred_author(
    item_author: Option<&str>,
    enriched_author: Option<&str>,
    old_author: Option<&str>,
    reset_stale: bool,
) -> String {
    fn clean(o: Option<&str>) -> Option<&str> {
        o.map(str::trim).filter(|s| !s.is_empty())
    }
    if let Some(ia) = clean(item_author) {
        if ia.split_whitespace().count() >= 2 {
            return ia.to_string();
        }
    }
    if let Some(ea) = clean(enriched_author) {
        return ea.to_string();
    }
    if let Some(ia) = clean(item_author) {
        return ia.to_string();
    }
    if !reset_stale {
        if let Some(oa) = clean(old_author) {
            return oa.to_string();
        }
    }
    String::new()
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
        assert!(base_text.contains("🎬 Витрина"));
        assert!(base_text.contains("Хочу посмотреть"));
        assert!(base_text.contains("Просмотрено"));
        assert!(vault_dir
            .join(".obsidian/themes/Secretar Midnight Glass/theme.css")
            .exists());
        assert!(vault_dir.join(".obsidian/appearance.json").exists());
        assert!(vault_dir.join(".obsidian/app.json").exists());
        assert!(vault_dir
            .join(".obsidian/plugins/secretar-reader/main.js")
            .exists());
        assert!(vault_dir.join(".obsidian/community-plugins.json").exists());
        assert!(vault_dir.join("Inbox").is_dir());

        // Create movie card via alias "Кино".
        let item = ExtractedItem {
            action: CardAction::Create,
            target_card_id: None,
            title: "LA Confidential".into(),
            original_title: None,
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
            original_title: None,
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

    #[tokio::test]
    async fn toggle_rating_refresh_and_bidirectional_links() {
        let root = std::env::temp_dir().join(format!("secretar-v2test-{}", Uuid::new_v4().simple()));
        let vault_dir = root.join("vault");
        let data_dir = root.join("data");
        let mgr = VaultManager::new(vault_dir.clone(), &data_dir, false).expect("vault mgr");
        mgr.ensure_initialized().await.expect("init");

        let movie = ExtractedItem {
            action: CardAction::Create,
            target_card_id: None,
            title: "Заводной апельсин".into(),
            original_title: None,
            shelf: "Фильмы".into(),
            create_new_shelf: false,
            item_type: "movie".into(),
            status: "хочу посмотреть".into(),
            rating: None,
            summary: "Фильм Кубрика.".into(),
            body_markdown: String::new(),
            user_notes: None,
            tags: vec!["антиутопия".into(), "классика".into()],
            source_url: None,
            search_query: None,
            author_or_creator: None,
            year: None,
            is_diary: false,
        };
        let saved_movie = mgr
            .save_card(&movie, &EnrichedMetadata::default(), None, None, false, AppLanguage::Ru)
            .await
            .unwrap();

        // Toggle backlog -> completed -> backlog.
        let toggled = mgr.toggle_card_status(&saved_movie.id, AppLanguage::Ru).await.unwrap();
        assert_eq!(toggled.status, "просмотрено");
        let toggled_back = mgr.toggle_card_status(&saved_movie.id, AppLanguage::Ru).await.unwrap();
        assert_eq!(toggled_back.status, "хочу посмотреть");

        // Set rating promotes status automatically.
        let rated = mgr.set_card_rating(&saved_movie.id, 9.0, AppLanguage::Ru).await.unwrap();
        assert_eq!(rated.rating, Some(9.0));
        assert_eq!(rated.status, "просмотрено");

        // Refresh enriches metadata while keeping rating & status.
        let refreshed = mgr
            .apply_enrichment_refresh(
                &saved_movie.id,
                &EnrichedMetadata {
                    short_description: Some("культовый фильм Стэнли Кубрика".into()),
                    year: Some(1971),
                    author_or_creator: Some("Стэнли Кубрик".into()),
                    source_url: Some("https://ru.wikipedia.org/wiki/clockwork".into()),
                    ..Default::default()
                },
                None,
                AppLanguage::Ru,
            )
            .await
            .unwrap();
        assert_eq!(refreshed.rating, Some(9.0));
        assert_eq!(refreshed.status, "просмотрено");
        assert_eq!(mgr.cards_needing_refresh().await.unwrap().len(), 1); // still missing cover

        // Save a diary card mentioning the movie -> auto bidirectional links!
        let diary = ExtractedItem {
            action: CardAction::Create,
            target_card_id: None,
            title: "Мысли о свободе воли".into(),
            original_title: None,
            shelf: "Дневник".into(),
            create_new_shelf: false,
            item_type: "diary".into(),
            status: "записано".into(),
            rating: None,
            summary: "Размышления после просмотра.".into(),
            body_markdown: "Пересмотрел Заводной апельсин — сильное кино.".into(),
            user_notes: Some("Пересмотрел Заводной апельсин — сильное кино.".into()),
            tags: vec!["философия".into()],
            source_url: None,
            search_query: None,
            author_or_creator: None,
            year: None,
            is_diary: true,
        };
        let saved_diary = mgr
            .save_card(&diary, &EnrichedMetadata::default(), None, None, false, AppLanguage::Ru)
            .await
            .unwrap();

        let movie_md = std::fs::read_to_string(&saved_movie.file_path).unwrap();
        let diary_md = std::fs::read_to_string(&saved_diary.file_path).unwrap();
        assert!(movie_md.contains("[[Дневник/Мысли о свободе воли|Мысли о свободе воли]]"));
        assert!(diary_md.contains("[[Фильмы/Заводной апельсин|Заводной апельсин]]"));

        // Relink stats reflect both sides.
        let stats = mgr.relink_all(AppLanguage::Ru).await.unwrap();
        assert_eq!(stats.cards_scanned, 2);
        assert_eq!(stats.total_links, 2);

        // Moving diary updates link inside movie.
        mgr.move_card(&saved_diary.id, "Статьи").await.unwrap();
        let movie_after_move = std::fs::read_to_string(&saved_movie.file_path).unwrap();
        assert!(movie_after_move.contains("[[Статьи/Мысли о свободе воли|Мысли о свободе воли]]"));

        // Deleting diary removes dead link inside movie.
        mgr.delete_card(&saved_diary.id).await.unwrap();
        let movie_after_del = std::fs::read_to_string(&saved_movie.file_path).unwrap();
        assert!(!movie_after_del.contains("Мысли о свободе воли"));
        assert!(!movie_after_del.contains("## Связанные заметки"));

        let _ = std::fs::remove_dir_all(&root);
    }

    #[tokio::test]
    async fn updates_broken_author_title_renames_file_and_cleans_stale_metadata() {
        let root = std::env::temp_dir().join(format!("secretar-rename-{}", Uuid::new_v4().simple()));
        let vault_path = root.join("vault");
        let data_dir = root.join("data");
        let mgr = VaultManager::new(vault_path.clone(), &data_dir, true).unwrap();
        mgr.ensure_initialized().await.unwrap();

        let broken_item = ExtractedItem {
            action: CardAction::Create,
            target_card_id: None,
            title: "Куприн, Александр Иванович".into(),
            original_title: None,
            shelf: "Книги".into(),
            create_new_shelf: false,
            item_type: "book".into(),
            status: "хочу прочитать".into(),
            rating: None,
            summary: "русский писатель (1870—1938)".into(),
            body_markdown: String::new(),
            user_notes: None,
            tags: vec!["книга".into()],
            source_url: Some("https://ru.wikipedia.org/wiki/kuprin".into()),
            search_query: None,
            author_or_creator: Some("Володарский Всеволод Матвееви".into()),
            year: Some(1938),
            is_diary: false,
        };
        let created = mgr
            .save_card(
                &broken_item,
                &EnrichedMetadata {
                    aliases: vec!["Куприн (телесериал)".into()],
                    ..Default::default()
                },
                Some("old-tv-cover.jpg"),
                Some("Хочу прочитать книгу Куприна Яма."),
                true,
                AppLanguage::Ru,
            )
            .await
            .unwrap();
        let original_entry = mgr.get_card(&created.id).await.unwrap().unwrap();
        let original_ts = original_entry.created_at;

        // Simulate legacy 00:00 frontmatter timestamp on disk.
        let legacy_md = std::fs::read_to_string(&created.file_path)
            .unwrap()
            .replace(
                &format!(
                    "created_time: \"{}\"",
                    original_ts
                        .with_timezone(&chrono::Local)
                        .format("%H:%M")
                ),
                "created_time: \"00:00\"",
            );
        std::fs::write(&created.file_path, legacy_md).unwrap();

        let fix_item = ExtractedItem {
            action: CardAction::Update,
            target_card_id: Some(created.id.clone()),
            title: "Яма".into(),
            original_title: None,
            shelf: "Книги".into(),
            create_new_shelf: false,
            item_type: "book".into(),
            status: "хочу прочитать".into(),
            rating: None,
            summary: String::new(),
            body_markdown: String::new(),
            user_notes: None,
            tags: vec!["классика".into()],
            source_url: None,
            search_query: None,
            author_or_creator: Some("Александр Куприн".into()),
            year: None,
            is_diary: false,
        };
        let fixed_enriched = EnrichedMetadata {
            title: Some("Яма".into()),
            short_description: Some("повесть (роман) Александра Куприна".into()),
            extract: Some("«Яма» — повесть Александра Куприна (1909).".into()),
            author_or_creator: Some("Александра Куприна".into()),
            year: Some(1909),
            source_url: Some("https://ru.wikipedia.org/wiki/yama".into()),
            aliases: vec!["Яма (повесть)".into()],
            ..Default::default()
        };

        let updated = mgr
            .upsert_card(
                &fix_item,
                &fixed_enriched,
                Some("yama-cover.jpg"),
                None,
                None,
                false,
                AppLanguage::Ru,
            )
            .await
            .unwrap();

        assert_eq!(updated.title, "Яма");
        assert!(updated.file_path.ends_with("Яма.md"));
        assert!(!created.file_path.exists());
        assert_eq!(
            updated.cover_rel_path.as_deref(),
            Some("assets/yama-cover.jpg")
        );

        let md = std::fs::read_to_string(&updated.file_path).unwrap();
        assert!(md.contains("author_or_creator: \"Александр Куприн\""));
        assert!(md.contains("year: 1909"));
        assert!(!md.contains("Володарский"));
        assert!(!md.contains("Куприн (телесериал)"));
        assert!(md.contains("Хочу прочитать книгу Куприна Яма."));

        let idx_entry = mgr.get_card(&created.id).await.unwrap().unwrap();
        assert_eq!(idx_entry.created_at, original_ts);

        let _ = std::fs::remove_dir_all(&root);
    }
}
