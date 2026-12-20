use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tokio::sync::Mutex;

const MAX_ENTRIES: usize = 1000;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct MsgCardRecord {
    chat_id: i64,
    message_id: i32,
    card_id: String,
}

/// Persistent mapping from Telegram `(chat_id, message_id)` to Secretar `card_id`
/// so users can Reply directly to any card message to update it with 100% accuracy.
pub struct MessageCardMap {
    path: PathBuf,
    entries: Mutex<Vec<MsgCardRecord>>,
}

impl MessageCardMap {
    pub fn new(data_dir: &Path) -> Self {
        let _ = std::fs::create_dir_all(data_dir);
        let path = data_dir.join("telegram_msg_cards.json");
        let loaded: Vec<MsgCardRecord> = std::fs::read_to_string(&path)
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default();
        Self {
            path,
            entries: Mutex::new(loaded),
        }
    }

    pub async fn record(&self, chat_id: i64, message_id: i32, card_id: &str) {
        let mut guard = self.entries.lock().await;
        if let Some(existing) = guard
            .iter_mut()
            .find(|e| e.chat_id == chat_id && e.message_id == message_id)
        {
            existing.card_id = card_id.to_string();
        } else {
            guard.push(MsgCardRecord {
                chat_id,
                message_id,
                card_id: card_id.to_string(),
            });
            if guard.len() > MAX_ENTRIES {
                let overflow = guard.len() - MAX_ENTRIES;
                guard.drain(0..overflow);
            }
        }
        if let Ok(json) = serde_json::to_string_pretty(&*guard) {
            let tmp = self.path.with_extension("json.tmp");
            if std::fs::write(&tmp, json).is_ok() {
                let _ = std::fs::rename(&tmp, &self.path);
            }
        }
    }

    pub async fn get(&self, chat_id: i64, message_id: i32) -> Option<String> {
        let guard = self.entries.lock().await;
        guard
            .iter()
            .rev()
            .find(|e| e.chat_id == chat_id && e.message_id == message_id)
            .map(|e| e.card_id.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[tokio::test]
    async fn persists_and_bounds_message_card_links() {
        let dir = std::env::temp_dir().join(format!("secretar-mtest-{}", Uuid::new_v4().simple()));
        let map = MessageCardMap::new(&dir);
        map.record(100, 42, "abcd1234").await;
        assert_eq!(map.get(100, 42).await.as_deref(), Some("abcd1234"));
        assert!(map.get(100, 99).await.is_none());

        // Reload from disk to verify persistence.
        let reloaded = MessageCardMap::new(&dir);
        assert_eq!(reloaded.get(100, 42).await.as_deref(), Some("abcd1234"));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
