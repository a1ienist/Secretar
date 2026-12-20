use crate::idle::IdleDetector;
use crate::telegram::card_actions_keyboard;
use secretar_core::{
    AppLanguage, ItemOutcome, QueueStore, RuntimeMode, SavedCard, SecretarConfig, SecretarPipeline,
    VaultManager,
};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use teloxide::payloads::SendMessageSetters;
use teloxide::prelude::*;
use tokio::sync::{Notify, RwLock};
use tracing::{info, warn};

/// Shared runtime state passed into both the scheduler task and Telegram handlers.
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<SecretarConfig>,
    pub mode: Arc<RwLock<RuntimeMode>>,
    pub processing: Arc<AtomicBool>,
    pub manual_requested: Arc<AtomicBool>,
    pub notify: Arc<Notify>,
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
            let result = state.pipeline.process_batch().await;
            state.processing.store(false, Ordering::SeqCst);

            match result {
                Ok(outcomes) => notify_outcomes(&state.bot, outcomes, lang).await,
                Err(err) => {
                    warn!(error = %err, "batch processing failed");
                }
            }
        }
    })
}

async fn notify_outcomes(bot: &Bot, outcomes: Vec<ItemOutcome>, lang: AppLanguage) {
    let mut errors_by_chat: HashMap<i64, Vec<String>> = HashMap::new();

    for outcome in outcomes {
        if let Some(err) = outcome.error {
            if outcome.saved_cards.is_empty() {
                errors_by_chat
                    .entry(outcome.chat_id)
                    .or_default()
                    .push(err);
            }
        }

        for card in outcome.saved_cards {
            let text = format_saved_card_message(&card, outcome.used_fallback, lang);
            let keyboard = card_actions_keyboard(&card.id, lang);
            if let Err(err) = bot
                .send_message(ChatId(outcome.chat_id), text)
                .reply_markup(keyboard)
                .await
            {
                warn!(chat_id = outcome.chat_id, error = %err, "failed to send summary message");
            }
        }
    }

    for (chat_id, errs) in errors_by_chat {
        let joined = errs.join("\n• ");
        let msg = match lang {
            AppLanguage::Ru => format!("⚠️ Не удалось обработать часть сообщений:\n• {joined}"),
            AppLanguage::En => format!("⚠️ Failed to process some messages:\n• {joined}"),
        };
        let _ = bot.send_message(ChatId(chat_id), msg).await;
    }
}

fn format_saved_card_message(card: &SavedCard, used_fallback: bool, lang: AppLanguage) -> String {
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
