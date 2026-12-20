use crate::domain::{InputKind, QueueStatus, QueuedItem};
use crate::error::{CoreError, CoreResult};
use chrono::Utc;
use std::path::{Path, PathBuf};
use tokio::sync::Mutex;
use uuid::Uuid;

/// Builder input for enqueueing an item with optional reply target and album attachments.
#[derive(Debug, Clone)]
pub struct NewQueueItem {
    pub chat_id: i64,
    pub user_id: u64,
    pub kind: InputKind,
    pub text: Option<String>,
    pub media_path: Option<PathBuf>,
    pub original_filename: Option<String>,
    pub reply_target_card_id: Option<String>,
    pub extra_media_paths: Vec<PathBuf>,
    pub was_voice: bool,
}

/// Persistent local queue backed by `<data_dir>/queue/items.json` and `media/`.
pub struct QueueStore {
    items_path: PathBuf,
    media_dir: PathBuf,
    max_attempts: u32,
    lock: Mutex<()>,
}

impl QueueStore {
    pub fn new(data_dir: &Path, max_attempts: u32) -> CoreResult<Self> {
        let queue_dir = data_dir.join("queue");
        let media_dir = queue_dir.join("media");
        std::fs::create_dir_all(&media_dir)?;
        let items_path = queue_dir.join("items.json");
        Ok(Self {
            items_path,
            media_dir,
            max_attempts: max_attempts.max(1),
            lock: Mutex::new(()),
        })
    }

    pub fn media_dir(&self) -> &Path {
        &self.media_dir
    }

    fn read_unlocked(&self) -> CoreResult<Vec<QueuedItem>> {
        if !self.items_path.exists() {
            return Ok(Vec::new());
        }
        let raw = std::fs::read_to_string(&self.items_path)?;
        if raw.trim().is_empty() {
            return Ok(Vec::new());
        }
        Ok(serde_json::from_str(&raw)?)
    }

    fn write_unlocked(&self, items: &[QueuedItem]) -> CoreResult<()> {
        let json = serde_json::to_string_pretty(items)?;
        let tmp = self.items_path.with_extension("json.tmp");
        std::fs::write(&tmp, json)?;
        std::fs::rename(&tmp, &self.items_path)?;
        Ok(())
    }

    pub async fn enqueue(
        &self,
        chat_id: i64,
        user_id: u64,
        kind: InputKind,
        text: Option<String>,
        media_path: Option<PathBuf>,
    ) -> CoreResult<QueuedItem> {
        self.enqueue_with_filename(chat_id, user_id, kind, text, media_path, None)
            .await
    }

    pub async fn enqueue_with_filename(
        &self,
        chat_id: i64,
        user_id: u64,
        kind: InputKind,
        text: Option<String>,
        media_path: Option<PathBuf>,
        original_filename: Option<String>,
    ) -> CoreResult<QueuedItem> {
        self.enqueue_full(NewQueueItem {
            chat_id,
            user_id,
            kind,
            text,
            media_path,
            original_filename,
            reply_target_card_id: None,
            extra_media_paths: Vec::new(),
            was_voice: false,
        })
        .await
    }

    pub async fn enqueue_full(&self, req: NewQueueItem) -> CoreResult<QueuedItem> {
        let _guard = self.lock.lock().await;
        let mut items = self.read_unlocked()?;
        let item = QueuedItem {
            id: Uuid::new_v4().simple().to_string()[..8].to_string(),
            chat_id: req.chat_id,
            user_id: req.user_id,
            kind: req.kind,
            text: req.text,
            media_path: req.media_path,
            original_filename: req.original_filename,
            reply_target_card_id: req.reply_target_card_id,
            extra_media_paths: req.extra_media_paths,
            was_voice: req.was_voice,
            created_at: Utc::now(),
            status: QueueStatus::Pending,
            attempts: 0,
            last_error: None,
        };
        items.push(item.clone());
        self.write_unlocked(&items)?;
        Ok(item)
    }

    pub async fn list_pending(&self) -> CoreResult<Vec<QueuedItem>> {
        let _guard = self.lock.lock().await;
        let items = self.read_unlocked()?;
        Ok(items
            .into_iter()
            .filter(|i| i.status == QueueStatus::Pending)
            .collect())
    }

    pub async fn pending_count(&self) -> CoreResult<usize> {
        Ok(self.list_pending().await?.len())
    }

    pub async fn mark_done(&self, id: &str) -> CoreResult<()> {
        let _guard = self.lock.lock().await;
        let mut items = self.read_unlocked()?;
        let item = items
            .iter_mut()
            .find(|i| i.id == id)
            .ok_or_else(|| CoreError::Queue(format!("queue item '{id}' not found")))?;
        item.status = QueueStatus::Done;
        item.last_error = None;
        let media = item.media_path.take();
        let extra = std::mem::take(&mut item.extra_media_paths);
        self.write_unlocked(&items)?;
        if let Some(path) = media {
            let _ = std::fs::remove_file(path);
        }
        for path in extra {
            let _ = std::fs::remove_file(path);
        }
        Ok(())
    }

    pub async fn mark_failed(&self, id: &str, error: &str) -> CoreResult<QueueStatus> {
        let _guard = self.lock.lock().await;
        let mut items = self.read_unlocked()?;
        let item = items
            .iter_mut()
            .find(|i| i.id == id)
            .ok_or_else(|| CoreError::Queue(format!("queue item '{id}' not found")))?;
        item.attempts += 1;
        item.last_error = Some(error.to_string());
        if item.attempts >= self.max_attempts {
            item.status = QueueStatus::Failed;
        }
        let new_status = item.status;
        let (cleanup_media, cleanup_extra) = if new_status == QueueStatus::Failed {
            (
                item.media_path.take(),
                std::mem::take(&mut item.extra_media_paths),
            )
        } else {
            (None, Vec::new())
        };
        self.write_unlocked(&items)?;
        if let Some(path) = cleanup_media {
            let _ = std::fs::remove_file(path);
        }
        for path in cleanup_extra {
            let _ = std::fs::remove_file(path);
        }
        Ok(new_status)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn enqueue_and_complete_cycle() {
        let dir = std::env::temp_dir().join(format!("secretar-qtest-{}", Uuid::new_v4().simple()));
        let store = QueueStore::new(&dir, 2).expect("queue init");

        let item = store
            .enqueue(1, 42, InputKind::Text, Some("Hello".into()), None)
            .await
            .expect("enqueue");
        assert_eq!(store.pending_count().await.unwrap(), 1);

        let st = store.mark_failed(&item.id, "temp err").await.unwrap();
        assert_eq!(st, QueueStatus::Pending);

        store.mark_done(&item.id).await.unwrap();
        assert_eq!(store.pending_count().await.unwrap(), 0);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
