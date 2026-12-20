use secretar_core::{InputKind, NewQueueItem};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;
use tokio::sync::Mutex;

pub const BURST_WINDOW: Duration = Duration::from_secs(4);

/// One incoming Telegram message waiting in the short smart-merge window.
#[derive(Debug, Clone)]
pub struct IncomingPart {
    pub chat_id: i64,
    pub user_id: u64,
    pub kind: InputKind,
    pub text: Option<String>,
    pub media_path: Option<PathBuf>,
    pub original_filename: Option<String>,
    pub media_group_id: Option<String>,
    pub was_voice: bool,
}

/// Merged queue item plus how many Telegram messages were combined into it.
#[derive(Debug, Clone)]
pub struct FlushedBurst {
    pub item: NewQueueItem,
    pub merged_count: usize,
}

#[derive(Debug)]
struct PendingBurst {
    generation: u64,
    media_group_id: Option<String>,
    item: NewQueueItem,
    merged_count: usize,
}

/// Pure smart-merge buffer combining Telegram photo albums (`media_group_id`)
/// and complementary "description text + file/photo/voice" pairs sent within ~4 seconds.
/// Separate plain-text posts are NOT merged together.
#[derive(Default)]
pub struct BurstBuffer {
    next_gen: Mutex<u64>,
    chats: Mutex<HashMap<i64, PendingBurst>>,
}

impl BurstBuffer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Push a new incoming message.
    /// Returns `(immediately_flushed_previous_if_incompatible, generation_token_for_this_burst)`.
    pub async fn push(&self, part: IncomingPart) -> (Option<FlushedBurst>, u64) {
        let mut gen_guard = self.next_gen.lock().await;
        *gen_guard += 1;
        let my_gen = *gen_guard;
        drop(gen_guard);

        let mut chats = self.chats.lock().await;
        let chat_id = part.chat_id;

        if let Some(existing) = chats.get_mut(&chat_id) {
            if can_merge(existing, &part) {
                merge_into(existing, part);
                existing.generation = my_gen;
                return (None, my_gen);
            }
            // Incompatible consecutive message (e.g. two separate text posts):
            // flush the previous burst immediately and start a fresh one.
            let prev = chats.remove(&chat_id).map(|b| FlushedBurst {
                item: b.item,
                merged_count: b.merged_count,
            });
            chats.insert(chat_id, new_burst(part, my_gen));
            return (prev, my_gen);
        }

        chats.insert(chat_id, new_burst(part, my_gen));
        (None, my_gen)
    }

    /// Flush the chat's pending burst only if its generation still matches `expected_gen`.
    pub async fn take_if_generation(&self, chat_id: i64, expected_gen: u64) -> Option<FlushedBurst> {
        let mut chats = self.chats.lock().await;
        let matches = chats
            .get(&chat_id)
            .map(|b| b.generation == expected_gen)
            .unwrap_or(false);
        if matches {
            chats.remove(&chat_id).map(|b| FlushedBurst {
                item: b.item,
                merged_count: b.merged_count,
            })
        } else {
            None
        }
    }
}

fn new_burst(part: IncomingPart, generation: u64) -> PendingBurst {
    PendingBurst {
        generation,
        media_group_id: part.media_group_id,
        item: NewQueueItem {
            chat_id: part.chat_id,
            user_id: part.user_id,
            kind: part.kind,
            text: part.text.filter(|t| !t.trim().is_empty()),
            media_path: part.media_path,
            original_filename: part.original_filename,
            reply_target_card_id: None,
            extra_media_paths: Vec::new(),
            was_voice: part.was_voice,
        },
        merged_count: 1,
    }
}

fn can_merge(existing: &PendingBurst, part: &IncomingPart) -> bool {
    // 1. Same Telegram album (`media_group_id`) ALWAYS merges.
    if let (Some(ref eg), Some(ref pg)) = (&existing.media_group_id, &part.media_group_id) {
        if eg == pg {
            return true;
        }
    }

    let existing_has_media = existing.item.media_path.is_some();
    let part_has_media = part.media_path.is_some();

    // 2. Complementary "text-only + attachment" in either order (e.g. Flibusta description + .epub).
    if !existing_has_media && part_has_media {
        return true;
    }
    if existing_has_media && !part_has_media && part.text.as_deref().is_some_and(|t| !t.trim().is_empty()) {
        // Don't merge an unrelated plain text onto a voice-note-only entry if existing already came from voice?
        // Actually text comment right after a photo/file/voice complements it nicely!
        return true;
    }

    // 3. Consecutive photos sent rapidly without explicit media_group_id merge into one gallery.
    if existing.item.kind == InputKind::PhotoCaption && part.kind == InputKind::PhotoCaption {
        return true;
    }

    // Two separate text-only posts, or two separate documents/voice notes -> keep separate!
    false
}

fn merge_into(existing: &mut PendingBurst, part: IncomingPart) {
    existing.merged_count += 1;

    // Combine text/captions with newline separator.
    if let Some(new_text) = part.text.filter(|t| !t.trim().is_empty()) {
        existing.item.text = match existing.item.text.take() {
            Some(prev) if !prev.trim().is_empty() => Some(format!("{}\n\n{}", prev.trim(), new_text.trim())),
            _ => Some(new_text),
        };
    }

    if part.was_voice {
        existing.item.was_voice = true;
    }

    // Upgrade item kind/media when a file/audio/photo arrives after a text description.
    if let Some(new_media) = part.media_path {
        if existing.item.media_path.is_none() {
            existing.item.kind = part.kind;
            existing.item.media_path = Some(new_media);
            if existing.item.original_filename.is_none() {
                existing.item.original_filename = part.original_filename;
            }
        } else if part.kind == InputKind::Document && existing.item.kind != InputKind::Document {
            // Prefer Document as primary attachment while keeping previous photo in extra_media_paths.
            if let Some(prev_media) = existing.item.media_path.replace(new_media) {
                existing.item.extra_media_paths.push(prev_media);
            }
            existing.item.kind = InputKind::Document;
            existing.item.original_filename = part.original_filename;
        } else {
            existing.item.extra_media_paths.push(new_media);
        }
    }

    if existing.media_group_id.is_none() && part.media_group_id.is_some() {
        existing.media_group_id = part.media_group_id;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text_part(chat: i64, text: &str) -> IncomingPart {
        IncomingPart {
            chat_id: chat,
            user_id: 1,
            kind: InputKind::Text,
            text: Some(text.into()),
            media_path: None,
            original_filename: None,
            media_group_id: None,
            was_voice: false,
        }
    }

    fn doc_part(chat: i64, name: &str, caption: Option<&str>) -> IncomingPart {
        IncomingPart {
            chat_id: chat,
            user_id: 1,
            kind: InputKind::Document,
            text: caption.map(String::from),
            media_path: Some(PathBuf::from(format!("tmp/{name}"))),
            original_filename: Some(name.into()),
            media_group_id: None,
            was_voice: false,
        }
    }

    fn photo_part(chat: i64, name: &str, group: Option<&str>, caption: Option<&str>) -> IncomingPart {
        IncomingPart {
            chat_id: chat,
            user_id: 1,
            kind: InputKind::PhotoCaption,
            text: caption.map(String::from),
            media_path: Some(PathBuf::from(format!("tmp/{name}"))),
            original_filename: None,
            media_group_id: group.map(String::from),
            was_voice: false,
        }
    }

    #[tokio::test]
    async fn merges_text_and_epub_in_either_order() {
        let buf = BurstBuffer::new();

        // Description first, then .epub (classic Flibusta forward).
        let (f1, _) = buf.push(text_part(1, "История Древнего Рима — учебник")).await;
        assert!(f1.is_none());
        let (f2, g2) = buf.push(doc_part(1, "rome.epub", Some("Кузищин"))).await;
        assert!(f2.is_none());
        let flushed = buf.take_if_generation(1, g2).await.expect("merged");
        assert_eq!(flushed.merged_count, 2);
        assert_eq!(flushed.item.kind, InputKind::Document);
        assert_eq!(flushed.item.original_filename.as_deref(), Some("rome.epub"));
        assert!(flushed.item.text.unwrap().contains("История Древнего Рима"));

        // Reverse order: .epub first, then text comment.
        let (_, _) = buf.push(doc_part(2, "dune.epub", None)).await;
        let (f4, g4) = buf.push(text_part(2, "Фрэнк Герберт, классика")).await;
        assert!(f4.is_none());
        let flushed2 = buf.take_if_generation(2, g4).await.expect("merged reverse");
        assert_eq!(flushed2.merged_count, 2);
        assert_eq!(flushed2.item.kind, InputKind::Document);
        assert_eq!(flushed2.item.text.as_deref(), Some("Фрэнк Герберт, классика"));
    }

    #[tokio::test]
    async fn merges_photo_album_into_single_item() {
        let buf = BurstBuffer::new();
        let (_, _) = buf.push(photo_part(1, "p1.jpg", Some("grp1"), Some("Обложка"))).await;
        let (_, _) = buf.push(photo_part(1, "p2.jpg", Some("grp1"), None)).await;
        let (prev, g3) = buf.push(photo_part(1, "p3.jpg", Some("grp1"), None)).await;
        assert!(prev.is_none());
        let flushed = buf.take_if_generation(1, g3).await.unwrap();
        assert_eq!(flushed.merged_count, 3);
        assert_eq!(flushed.item.extra_media_paths.len(), 2);
    }

    #[tokio::test]
    async fn keeps_separate_plain_text_posts_distinct() {
        let buf = BurstBuffer::new();
        let (f1, _) = buf.push(text_part(1, "Мысль 1")).await;
        assert!(f1.is_none());
        let (f2, _) = buf.push(text_part(1, "Мысль 2")).await;
        assert_eq!(f2.unwrap().item.text.as_deref(), Some("Мысль 1"));
        let (f3, g3) = buf.push(text_part(1, "Мысль 3")).await;
        assert_eq!(f3.unwrap().item.text.as_deref(), Some("Мысль 2"));
        let last = buf.take_if_generation(1, g3).await.unwrap();
        assert_eq!(last.item.text.as_deref(), Some("Мысль 3"));
    }
}
