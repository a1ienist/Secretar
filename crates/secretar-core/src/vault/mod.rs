pub mod bases;
pub mod index;
pub mod markdown;

use crate::config::default_shelves;
use crate::domain::{CardIndexEntry, EnrichedMetadata, ExtractedItem, SavedCard, ShelfInfo};
use crate::error::{CoreError, CoreResult};
use crate::vault::bases::{render_home_markdown, render_shelf_base};
use crate::vault::index::CardIndex;
use crate::vault::markdown::{
    render_card_markdown, replace_frontmatter_shelf, sanitize_filename,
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
        let shelves_path = data_dir.join("shelves.json");
        let index = CardIndex::new(data_dir)?;
        Ok(Self {
            vault_path,
            assets_dir,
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

    /// Initialize Vault folders, default `.base` views (without overwriting user edits), and `Главная.md`.
    pub async fn ensure_initialized(&self) -> CoreResult<()> {
        let _guard = self.lock.lock().await;
        std::fs::create_dir_all(&self.vault_path)?;
        std::fs::create_dir_all(&self.assets_dir)?;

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
        if !base_path.exists() {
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

    fn resolve_or_create_shelf_unlocked(
        &self,
        requested: &str,
        allow_create: bool,
    ) -> CoreResult<(ShelfInfo, bool)> {
        let mut shelves = self.load_shelves_unlocked()?;
        let norm = normalize_shelf_key(requested);

        if let Some(existing) = shelves.iter().find(|s| {
            normalize_shelf_key(&s.name) == norm
                || normalize_shelf_key(&s.folder) == norm
                || s.aliases.iter().any(|a| normalize_shelf_key(a) == norm)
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
            // Refresh dashboard only when a new shelf is created.
            let _ = std::fs::write(
                self.vault_path.join("Главная.md"),
                render_home_markdown(&shelves),
            );
            return Ok((new_shelf, true));
        }

        // Fallback to Дневник (or first shelf).
        let fallback = shelves
            .iter()
            .find(|s| normalize_shelf_key(&s.name) == "дневник")
            .or_else(|| shelves.first())
            .cloned()
            .ok_or_else(|| CoreError::Vault("no shelves configured".to_string()))?;
        Ok((fallback, false))
    }

    /// Save a new card into the Obsidian Vault and register it in `cards_index.json`.
    pub async fn save_card(
        &self,
        item: &ExtractedItem,
        enriched: &EnrichedMetadata,
        cover_filename: Option<&str>,
        raw_transcript: Option<&str>,
        include_transcript_callout: bool,
    ) -> CoreResult<SavedCard> {
        let _guard = self.lock.lock().await;
        let (shelf, created_shelf) =
            self.resolve_or_create_shelf_unlocked(&item.shelf, item.create_new_shelf)?;
        self.ensure_shelf_files_unlocked(&shelf)?;

        let mut final_item = item.clone();
        if final_item.status.trim().is_empty() {
            final_item.status = shelf.default_status.clone();
        }
        let display_title = enriched
            .title
            .as_deref()
            .filter(|t| !t.trim().is_empty())
            .unwrap_or(&final_item.title)
            .to_string();

        let stem = sanitize_filename(&display_title);
        let folder_path = self.vault_path.join(&shelf.folder);
        let file_path = unique_markdown_path(&folder_path, &stem);
        let card_id = Uuid::new_v4().simple().to_string()[..8].to_string();
        let cover_rel_path = cover_filename.map(|name| format!("assets/{name}"));
        let created_at = Utc::now();

        let md = render_card_markdown(
            &card_id,
            &shelf.name,
            &final_item,
            enriched,
            cover_rel_path.as_deref(),
            raw_transcript,
            include_transcript_callout,
            created_at,
        );

        let tmp_path = file_path.with_extension("md.tmp");
        std::fs::write(&tmp_path, md)?;
        std::fs::rename(&tmp_path, &file_path)?;

        let filename = file_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("card.md");
        let rel_path = format!("{}/{}", shelf.folder, filename);
        let summary = if !final_item.summary.trim().is_empty() {
            final_item.summary.clone()
        } else {
            enriched.description.clone().unwrap_or_default()
        };

        self.index.upsert(CardIndexEntry {
            id: card_id.clone(),
            title: display_title.clone(),
            shelf: shelf.name.clone(),
            rel_path,
            cover_rel_path: cover_rel_path.clone(),
            tags: final_item.tags.clone(),
            summary: summary.clone(),
            created_at,
        })?;

        Ok(SavedCard {
            id: card_id,
            title: display_title,
            shelf: shelf.name,
            file_path,
            cover_rel_path,
            tags: final_item.tags,
            summary,
            created_shelf,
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
                    .map(|(shelf, _)| normalize_shelf_key(&shelf.name))
                    .unwrap_or_else(|_| normalize_shelf_key(requested))
            });

        let mut entries = self.index.load()?;
        entries.sort_by_key(|a| std::cmp::Reverse(a.created_at));
        if let Some(key) = filter_key {
            entries.retain(|e| normalize_shelf_key(&e.shelf) == key);
        }
        entries.truncate(limit);
        Ok(entries)
    }

    /// Case-insensitive search over title, tags, summary, and full card body.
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

pub fn normalize_shelf_key(name: &str) -> String {
    name.trim().to_lowercase().replace('ё', "е")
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
    async fn init_save_move_search_delete_card() {
        let root = std::env::temp_dir().join(format!("secretar-vtest-{}", Uuid::new_v4().simple()));
        let vault_dir = root.join("vault");
        let data_dir = root.join("data");
        let mgr = VaultManager::new(vault_dir.clone(), &data_dir, true).expect("vault mgr");
        mgr.ensure_initialized().await.expect("init");

        assert!(vault_dir.join("Фильмы/Фильмы.base").exists());
        assert!(vault_dir.join("Главная.md").exists());

        // Alias "Кино" must resolve to canonical shelf "Фильмы" without duplicate.
        let item = ExtractedItem {
            title: "Дюна".into(),
            shelf: "Кино".into(),
            create_new_shelf: true,
            item_type: "movie".into(),
            status: String::new(),
            summary: "Эпическая фантастика.".into(),
            body_markdown: "Посмотреть в 4K.".into(),
            tags: vec!["sci-fi".into()],
            source_url: None,
            author_or_creator: Some("Дени Вильнёв".into()),
            year: Some(2021),
            is_diary: false,
        };
        let saved = mgr
            .save_card(&item, &EnrichedMetadata::default(), None, None, false)
            .await
            .expect("save");
        assert_eq!(saved.shelf, "Фильмы");
        assert!(!saved.created_shelf);
        assert!(saved.file_path.exists());

        // Search finds it by tag.
        let found = mgr.search_cards("sci-fi", 10).await.expect("search");
        assert_eq!(found.len(), 1);

        // Move to Книги.
        let moved = mgr.move_card(&saved.id, "Книги").await.expect("move");
        assert_eq!(moved.shelf, "Книги");
        assert!(vault_dir.join(&moved.rel_path).exists());

        // Delete removes file and index entry.
        mgr.delete_card(&saved.id).await.expect("delete");
        assert!(!vault_dir.join(&moved.rel_path).exists());
        assert!(mgr.get_card(&saved.id).await.unwrap().is_none());

        let _ = std::fs::remove_dir_all(&root);
    }
}
