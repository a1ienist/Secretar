use crate::domain::CardIndexEntry;
use crate::error::CoreResult;
use std::path::{Path, PathBuf};

/// Compact persistent JSON index mapping 8-char `card_id` to vault files.
pub struct CardIndex {
    path: PathBuf,
}

impl CardIndex {
    pub fn new(data_dir: &Path) -> CoreResult<Self> {
        std::fs::create_dir_all(data_dir)?;
        Ok(Self {
            path: data_dir.join("cards_index.json"),
        })
    }

    pub fn load(&self) -> CoreResult<Vec<CardIndexEntry>> {
        if !self.path.exists() {
            return Ok(Vec::new());
        }
        let raw = std::fs::read_to_string(&self.path)?;
        if raw.trim().is_empty() {
            return Ok(Vec::new());
        }
        Ok(serde_json::from_str(&raw)?)
    }

    pub fn save(&self, entries: &[CardIndexEntry]) -> CoreResult<()> {
        let json = serde_json::to_string_pretty(entries)?;
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, json)?;
        std::fs::rename(&tmp, &self.path)?;
        Ok(())
    }

    pub fn upsert(&self, entry: CardIndexEntry) -> CoreResult<()> {
        let mut entries = self.load()?;
        if let Some(pos) = entries.iter().position(|e| e.id == entry.id) {
            entries[pos] = entry;
        } else {
            entries.push(entry);
        }
        self.save(&entries)
    }

    pub fn remove(&self, card_id: &str) -> CoreResult<Option<CardIndexEntry>> {
        let mut entries = self.load()?;
        let Some(pos) = entries.iter().position(|e| e.id == card_id) else {
            return Ok(None);
        };
        let removed = entries.remove(pos);
        self.save(&entries)?;
        Ok(Some(removed))
    }

    pub fn get(&self, card_id: &str) -> CoreResult<Option<CardIndexEntry>> {
        let entries = self.load()?;
        Ok(entries.into_iter().find(|e| e.id == card_id))
    }
}
