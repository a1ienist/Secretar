use crate::idle::IdleDetector;
use crate::ingest::BurstBuffer;
use crate::msg_links::MessageCardMap;
use crate::telegram::{card_actions_with_books_keyboard, card_list_keyboard, is_book_shelf};
use secretar_core::{
    AppLanguage, BookCandidate, BookCatalog, CardIndexEntry, ItemOutcome, QueueStore, RuntimeMode,
    SavedCard, SecretarConfig, SecretarPipeline, VaultAnswer, VaultManager,
};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use teloxide::payloads::SendMessageSetters;
use teloxide::prelude::*;
use tokio::sync::{Mutex, Notify, RwLock};
use tracing::{info, warn};
use uuid::Uuid;

/// Pending 1-tap book download action mapped from a short Telegram callback ID.
#[derive(Clone)]
pub struct PendingBookDownload {
    pub card_id: String,
    pub candidate: BookCandidate,
}

/// Shared runtime state passed into both the scheduler task and Telegram handlers.
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<SecretarConfig>,
    pub mode: Arc<RwLock<RuntimeMode>>,
    pub processing: Arc<AtomicBool>,
    pub manual_requested: Arc<AtomicBool>,
    pub notify: Arc<Notify>,
    pub llm_mutex: Arc<Mutex<()>>,
    pub msg_links: Arc<MessageCardMap>,
    pub burst_buffer: Arc<BurstBuffer>,
    pub pending_questions: Arc<Mutex<HashMap<String, String>>>,
    pub pending_book_downloads: Arc<Mutex<HashMap<String, PendingBookDownload>>>,
    pub book_catalog: Arc<dyn BookCatalog>,
    pub pipeline: Arc<SecretarPipeline>,
    pub queue: Arc<QueueStore>,
    pub vault: Arc<VaultManager>,
    pub idle_detector: Arc<dyn IdleDetector>,
    pub bot: Bot,
}

impl AppState {
    pub fn is_user_allowed(&self, user_id: u64) -> bool {
        self.config.telegram.allowed_user_ids.contains(&user_id)
    }

    pub async fn current_mode(&self) -> RuntimeMode {
        *self.mode.read().await
    }

    pub async fn set_mode(&self, new_mode: RuntimeMode) {
        *self.mode.write().await = new_mode;
        if new_mode == RuntimeMode::Instant {
            self.notify.notify_one();
        }
    }

    pub async fn current_lang(&self) -> AppLanguage {
        self.pipeline.current_language().await
    }

    pub fn request_manual_process(&self) {
        self.manual_requested.store(true, Ordering::SeqCst);
        self.notify.notify_one();
    }

    pub fn notify_new_item(&self) {
        self.notify.notify_one();
    }
}

/// Spawn the background scheduler loop enforcing zero-VRAM idle processing.
pub fn spawn_scheduler(state: AppState) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let poll_interval = Duration::from_secs(state.config.scheduler.poll_interval_secs.max(5));
        let idle_threshold = Duration::from_secs(state.config.scheduler.idle_minutes * 60);

        loop {
            tokio::select! {
                _ = tokio::time::sleep(poll_interval) => {}
                _ = state.notify.notified() => {}
            }

            ingest_vault_inbox(&state).await;

            let pending = match state.queue.pending_count().await {
                Ok(n) => n,
                Err(err) => {
                    warn!(error = %err, "failed to read queue count");
                    continue;
                }
            };
            if pending == 0 {
                state.manual_requested.store(false, Ordering::SeqCst);
                continue;
            }

            let manual = state.manual_requested.swap(false, Ordering::SeqCst);
            let mode = state.current_mode().await;

            let should_run = if manual {
                true
            } else {
                match mode {
                    RuntimeMode::Instant => true,
                    RuntimeMode::Manual => false,
                    RuntimeMode::Idle => {
                        let idle = state.idle_detector.idle_duration();
                        let blocker = state
                            .idle_detector
                            .blocking_process_running(&state.config.scheduler.excluded_processes);
                        idle >= idle_threshold && blocker.is_none()
                    }
                }
            };

            if !should_run {
                continue;
            }

            if state
                .processing
                .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
                .is_err()
            {
                if manual {
                    state.manual_requested.store(true, Ordering::SeqCst);
                }
                continue;
            }

            let lang = state.current_lang().await;
            info!(pending, mode = %mode, lang = %lang, manual, "running scheduled batch processing");
            let result = {
                let _llm_guard = state.llm_mutex.lock().await;
                state.pipeline.process_batch().await
            };
            state.processing.store(false, Ordering::SeqCst);

            match result {
                Ok(outcomes) => notify_outcomes(&state, outcomes, lang).await,
                Err(err) => {
                    warn!(error = %err, "batch processing failed");
                }
            }
        }
    })
}

async fn notify_outcomes(state: &AppState, outcomes: Vec<ItemOutcome>, lang: AppLanguage) {
    let mut errors_by_chat: HashMap<i64, Vec<String>> = HashMap::new();

    for outcome in outcomes {
        if let Some(err) = outcome.error {
            if outcome.saved_cards.is_empty() && outcome.qa_answer.is_none() {
                errors_by_chat
                    .entry(outcome.chat_id)
                    .or_default()
                    .push(err);
            }
        }

        if let Some(ans) = outcome.qa_answer {
            let text = format_qa_message(&ans, lang);
            let mut req = state.bot.send_message(ChatId(outcome.chat_id), text);
            if !ans.cited_cards.is_empty() {
                req = req.reply_markup(card_list_keyboard(&ans.cited_cards));
            }
            if let Err(err) = req.await {
                warn!(chat_id = outcome.chat_id, error = %err, "failed to send Q&A answer");
            }
        }

        for card in outcome.saved_cards {
            let text = format_saved_card_message(&card, outcome.used_fallback, lang);
            let has_attachment = card.attachment_rel_path.is_some();
            let mut quick_downloads: Vec<(String, BookCandidate)> = Vec::new();

            if is_book_shelf(&card.shelf) && !has_attachment {
                let query = state
                    .vault
                    .card_book_search_query(&card.id)
                    .await
                    .unwrap_or_else(|| card.title.clone());
                let found = state.book_catalog.search(&query, 3).await;
                if !found.is_empty() {
                    let mut guard = state.pending_book_downloads.lock().await;
                    if guard.len() > 64 {
                        guard.clear();
                    }
                    for cand in found {
                        let dl_id = Uuid::new_v4().simple().to_string()[..8].to_string();
                        guard.insert(
                            dl_id.clone(),
                            PendingBookDownload {
                                card_id: card.id.clone(),
                                candidate: cand.clone(),
                            },
                        );
                        quick_downloads.push((dl_id, cand));
                    }
                }
            }

            let quick_refs: Vec<(String, &BookCandidate)> = quick_downloads
                .iter()
                .map(|(id, c)| (id.clone(), c))
                .collect();
            let keyboard = card_actions_with_books_keyboard(
                &card.id,
                &card.status,
                &card.shelf,
                has_attachment,
                lang,
                &quick_refs,
            );
            match state
                .bot
                .send_message(ChatId(outcome.chat_id), text)
                .reply_markup(keyboard)
                .await
            {
                Ok(sent) => {
                    state
                        .msg_links
                        .record(outcome.chat_id, sent.id.0, &card.id)
                        .await;
                }
                Err(err) => {
                    warn!(chat_id = outcome.chat_id, error = %err, "failed to send summary message");
                }
            }
        }
    }

    for (chat_id, errs) in errors_by_chat {
        let joined = errs.join("\n• ");
        let msg = match lang {
            AppLanguage::Ru => format!("⚠️ Не удалось обработать часть сообщений:\n• {joined}"),
            AppLanguage::En => format!("⚠️ Failed to process some messages:\n• {joined}"),
        };
        let _ = state.bot.send_message(ChatId(chat_id), msg).await;
    }
}

pub fn format_qa_message(ans: &VaultAnswer, lang: AppLanguage) -> String {
    let header = match (ans.used_llm, lang) {
        (true, AppLanguage::Ru) => "🧠 Ответ по твоей базе:\n",
        (true, AppLanguage::En) => "🧠 Answer from your Vault:\n",
        (false, AppLanguage::Ru) => "🔎 Поиск по твоей базе:\n",
        (false, AppLanguage::En) => "🔎 Search in your Vault:\n",
    };
    format!("{header}{}", ans.answer.trim())
}

pub fn format_card_entry_message(entry: &CardIndexEntry, lang: AppLanguage) -> String {
    let is_en = lang == AppLanguage::En;
    let mut lines = vec![format!("📄 {}", entry.title)];
    lines.push(if is_en {
        format!("📂 Shelf: {}", entry.shelf)
    } else {
        format!("📂 Полка: {}", entry.shelf)
    });
    if !entry.status.trim().is_empty() {
        let icon = secretar_core::vault::markdown::status_emoji(&entry.status);
        lines.push(if is_en {
            format!("{icon} Status: {}", entry.status)
        } else {
            format!("{icon} Статус: {}", entry.status)
        });
    }
    if let Some(rating) = entry.rating {
        let r = secretar_core::vault::markdown::format_rating(rating);
        lines.push(if is_en {
            format!("⭐️ Rating: {r}/10")
        } else {
            format!("⭐️ Оценка: {r}/10")
        });
    }
    if !entry.tags.is_empty() {
        let tags = entry
            .tags
            .iter()
            .map(|t| format!("#{}", t.replace('-', "_")))
            .collect::<Vec<_>>()
            .join(" ");
        lines.push(if is_en {
            format!("🏷 Tags: {tags}")
        } else {
            format!("🏷 Теги: {tags}")
        });
    }
    if !entry.summary.trim().is_empty() {
        lines.push(format!("📝 {}", entry.summary.trim()));
    }
    if entry.cover_rel_path.is_some() {
        lines.push(if is_en {
            "🖼 Cover saved locally.".to_string()
        } else {
            "🖼 Обложка сохранена локально.".to_string()
        });
    }
    if entry.attachment_rel_path.is_some() {
        lines.push(if is_en {
            "📎 File attached in Vault.".to_string()
        } else {
            "📎 Файл прикреплён в Vault.".to_string()
        });
    }
    lines.join("\n")
}

pub fn format_saved_card_message(card: &SavedCard, used_fallback: bool, lang: AppLanguage) -> String {
    let is_en = lang == AppLanguage::En;
    let mut lines = Vec::new();
    let shelf_note = if card.created_shelf {
        if is_en {
            format!("{} (new shelf)", card.shelf)
        } else {
            format!("{} (новая полка)", card.shelf)
        }
    } else {
        card.shelf.clone()
    };

    if card.updated_existing {
        lines.push(if is_en {
            format!("🔄 Updated: {}", card.title)
        } else {
            format!("🔄 Обновил: {}", card.title)
        });
    } else {
        lines.push(if is_en {
            format!("✅ Saved: {}", card.title)
        } else {
            format!("✅ Сохранил: {}", card.title)
        });
    }

    lines.push(if is_en {
        format!("📂 Shelf: {shelf_note}")
    } else {
        format!("📂 Полка: {shelf_note}")
    });

    if !card.status.trim().is_empty() {
        let icon = secretar_core::vault::markdown::status_emoji(&card.status);
        lines.push(if is_en {
            format!("{icon} Status: {}", card.status)
        } else {
            format!("{icon} Статус: {}", card.status)
        });
    }

    if let Some(rating) = card.rating {
        let r = secretar_core::vault::markdown::format_rating(rating);
        lines.push(if is_en {
            format!("⭐️ Rating: {r}/10")
        } else {
            format!("⭐️ Оценка: {r}/10")
        });
    }

    if !card.tags.is_empty() {
        let tags = card
            .tags
            .iter()
            .map(|t| format!("#{}", t.replace('-', "_")))
            .collect::<Vec<_>>()
            .join(" ");
        lines.push(if is_en {
            format!("🏷 Tags: {tags}")
        } else {
            format!("🏷 Теги: {tags}")
        });
    }

    if !card.summary.trim().is_empty() {
        lines.push(format!("📝 {}", card.summary.trim()));
    }

    if card.cover_rel_path.is_some() {
        lines.push(if is_en {
            "🖼 Cover saved locally.".to_string()
        } else {
            "🖼 Обложка сохранена локально.".to_string()
        });
    }

    if card.attachment_rel_path.is_some() {
        lines.push(if is_en {
            "📎 File attached in Vault.".to_string()
        } else {
            "📎 Файл прикреплён в Vault.".to_string()
        });
    }

    if used_fallback {
        lines.push(if is_en {
            "⚠️ LLM returned invalid JSON — saved as a raw note.".to_string()
        } else {
            "⚠️ LLM не вернула валидный JSON — сохранил как сырую заметку.".to_string()
        });
    }

    lines.join("\n")
}

/// Watch `<vault_path>/Inbox/` for locally dropped books/documents and queue them automatically.
async fn ingest_vault_inbox(state: &AppState) {
    let inbox_dir = state.vault.vault_path().join("Inbox");
    let Ok(read_dir) = std::fs::read_dir(&inbox_dir) else {
        return;
    };
    let Some(&owner_id) = state.config.telegram.allowed_user_ids.first() else {
        return;
    };
    let max_bytes = state.config.vault.max_file_size_mb.max(1) * 1024 * 1024;
    let now = std::time::SystemTime::now();

    for entry in read_dir.flatten() {
        let path = entry.path();
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if !meta.is_file() || meta.len() == 0 || meta.len() > max_bytes {
            continue;
        }
        let Some(orig_name) = path.file_name().and_then(|n| n.to_str()).map(str::to_string) else {
            continue;
        };
        let lower = orig_name.to_lowercase();
        if orig_name.starts_with('.')
            || lower.ends_with(".tmp")
            || lower.ends_with(".part")
            || lower.ends_with(".crdownload")
        {
            continue;
        }
        // Wait until the file copy has settled (>= 2 seconds since last write).
        if let Ok(modified) = meta.modified() {
            if let Ok(age) = now.duration_since(modified) {
                if age < Duration::from_secs(2) {
                    continue;
                }
            }
        }

        let ext = if lower.ends_with(".fb2.zip") {
            "fb2.zip"
        } else {
            orig_name
                .rsplit('.')
                .next()
                .filter(|e| !e.is_empty() && e.len() <= 8 && orig_name.contains('.'))
                .unwrap_or("bin")
        };
        let dest = state
            .queue
            .media_dir()
            .join(format!("{}.{ext}", uuid::Uuid::new_v4().simple()));

        if let Err(err) = std::fs::copy(&path, &dest) {
            warn!(file = %orig_name, error = %err, "failed to copy file from vault Inbox");
            continue;
        }
        if let Err(err) = std::fs::remove_file(&path) {
            warn!(file = %orig_name, error = %err, "failed to remove processed file from vault Inbox");
        }

        match state
            .queue
            .enqueue_with_filename(
                owner_id as i64,
                owner_id,
                secretar_core::InputKind::Document,
                None,
                Some(dest),
                Some(orig_name.clone()),
            )
            .await
        {
            Ok(queued) => {
                info!(id = %queued.id, file = %orig_name, "queued document dropped into vault/Inbox");
                if state.current_mode().await == RuntimeMode::Instant {
                    state.notify_new_item();
                }
            }
            Err(err) => {
                warn!(file = %orig_name, error = %err, "failed to enqueue vault/Inbox document");
            }
        }
    }
}
