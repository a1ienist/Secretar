use crate::ingest::{FlushedBurst, IncomingPart, BURST_WINDOW};
use crate::scheduler::{
    format_card_entry_message, format_qa_message, format_saved_card_message, AppState,
    PendingBookDownload,
};
use secretar_core::vault::markdown::is_completed_status;
use secretar_core::vault::search::looks_like_vault_question;
use secretar_core::{
    AppLanguage, BookCandidate, CardIndexEntry, InputKind, NewQueueItem, RuntimeMode,
};
use std::error::Error;
use std::str::FromStr;
use std::sync::atomic::Ordering;
use teloxide::net::Download;
use teloxide::payloads::{
    EditMessageReplyMarkupSetters, EditMessageTextSetters, SendMessageSetters,
};
use teloxide::prelude::*;
use teloxide::types::{InlineKeyboardButton, InlineKeyboardMarkup, Me, MessageId};
use teloxide::utils::command::BotCommands;
use tokio::fs::File;
use tracing::{info, warn};
use uuid::Uuid;

type HandlerResult = Result<(), Box<dyn Error + Send + Sync>>;

#[allow(unreachable_code)]
mod commands {
    use teloxide::utils::command::BotCommands;

    #[derive(BotCommands, Clone)]
    #[command(rename_rule = "lowercase", description = "Secretar commands / Команды:")]
    pub enum Command {
        #[command(description = "start / начать работу")]
        Start,
        #[command(description = "show commands / список команд")]
        Help,
        #[command(description = "status / статус очереди и простоя ПК")]
        Status,
        #[command(description = "process queue now / обработать очередь")]
        Process,
        #[command(description = "ask your vault / вопрос к базе знаний")]
        Ask(String),
        #[command(description = "refresh cards missing covers / дообогатить старые карточки")]
        Refresh,
        #[command(description = "rebuild [[wikilinks]] / перестроить связи между карточками")]
        Relink,
        #[command(description = "mode: idle | instant | manual")]
        Mode(String),
        #[command(description = "language / язык: ru | en")]
        Lang(String),
        #[command(description = "shelves and counts / список полок")]
        Shelves,
        #[command(description = "recent cards / последние карточки [shelf]")]
        List(String),
        #[command(description = "search / поиск по заголовкам, тегам и тексту")]
        Find(String),
    }
}

pub use commands::Command;

pub fn build_handler(
) -> teloxide::dispatching::UpdateHandler<Box<dyn Error + Send + Sync + 'static>> {
    dptree::entry()
        .branch(Update::filter_message().endpoint(message_handler))
        .branch(Update::filter_callback_query().endpoint(callback_handler))
}

/// Returns true when the shelf stores books eligible for catalog search/download buttons.
pub fn is_book_shelf(shelf: &str) -> bool {
    let sl = shelf.to_lowercase();
    sl.contains("книг") || sl.contains("book")
}

fn format_book_button_label(cand: &BookCandidate) -> String {
    let fmt = cand.format.to_uppercase();
    let title: String = cand.title.chars().take(24).collect();
    let suffix = if cand.title.chars().count() > 24 { "…" } else { "" };
    format!("📥 [{fmt}] {title}{suffix} ({})", cand.source_name)
}

/// Full interactive control panel rendered beneath every saved/opened card message.
pub fn card_actions_keyboard(
    card_id: &str,
    status: &str,
    shelf: &str,
    has_attachment: bool,
    lang: AppLanguage,
) -> InlineKeyboardMarkup {
    card_actions_with_books_keyboard(card_id, status, shelf, has_attachment, lang, &[])
}

/// Interactive control panel with optional direct 1-tap book download buttons.
pub fn card_actions_with_books_keyboard(
    card_id: &str,
    status: &str,
    shelf: &str,
    has_attachment: bool,
    lang: AppLanguage,
    quick_downloads: &[(String, &BookCandidate)],
) -> InlineKeyboardMarkup {
    let completed = is_completed_status(status);
    let sl = shelf.to_lowercase();
    let toggle_label = match (completed, lang) {
        (true, AppLanguage::Ru) => "↩️ В отложенные",
        (true, AppLanguage::En) => "↩️ Move to backlog",
        (false, AppLanguage::Ru) if sl.contains("фильм") || sl.contains("видео") => {
            "✅ Просмотрено"
        }
        (false, AppLanguage::En) if sl.contains("фильм") || sl.contains("movie") || sl.contains("видео") || sl.contains("video") => {
            "✅ Watched"
        }
        (false, AppLanguage::Ru) if sl.contains("книг") || sl.contains("стат") => "✅ Прочитано",
        (false, AppLanguage::En) if sl.contains("книг") || sl.contains("book") || sl.contains("стат") || sl.contains("article") => {
            "✅ Read"
        }
        (false, AppLanguage::Ru) => "✅ Готово",
        (false, AppLanguage::En) => "✅ Done",
    };

    let (rate_label, refresh_label, mv_label, del_label) = match lang {
        AppLanguage::Ru => ("⭐️ Оценить", "🔄 Обновить", "📂 Полка", "🗑 Удалить"),
        AppLanguage::En => ("⭐️ Rate", "🔄 Refresh", "📂 Shelf", "🗑 Delete"),
    };

    let mut rows = Vec::new();
    if is_book_shelf(shelf) && !has_attachment {
        if !quick_downloads.is_empty() {
            for (dl_id, cand) in quick_downloads.iter().take(3) {
                rows.push(vec![InlineKeyboardButton::callback(
                    format_book_button_label(cand),
                    format!("bkdl:{dl_id}"),
                )]);
            }
        } else {
            let find_book_label = match lang {
                AppLanguage::Ru => "📥 Найти / скачать книгу",
                AppLanguage::En => "📥 Find / download book",
            };
            rows.push(vec![InlineKeyboardButton::callback(
                find_book_label,
                format!("bk:{card_id}"),
            )]);
        }
    }

    rows.push(vec![
        InlineKeyboardButton::callback(toggle_label, format!("tg:{card_id}")),
        InlineKeyboardButton::callback(rate_label, format!("rt:{card_id}")),
    ]);
    rows.push(vec![
        InlineKeyboardButton::callback(refresh_label, format!("rf:{card_id}")),
        InlineKeyboardButton::callback(mv_label, format!("mv:{card_id}")),
        InlineKeyboardButton::callback(del_label, format!("del:{card_id}")),
    ]);

    InlineKeyboardMarkup::new(rows)
}

pub fn rating_picker_keyboard(card_id: &str, lang: AppLanguage) -> InlineKeyboardMarkup {
    let row1: Vec<InlineKeyboardButton> = (1..=5)
        .map(|n| InlineKeyboardButton::callback(n.to_string(), format!("rts:{card_id}:{n}")))
        .collect();
    let row2: Vec<InlineKeyboardButton> = (6..=10)
        .map(|n| InlineKeyboardButton::callback(n.to_string(), format!("rts:{card_id}:{n}")))
        .collect();
    let cancel_label = match lang {
        AppLanguage::Ru => "↩️ Отмена",
        AppLanguage::En => "↩️ Cancel",
    };
    InlineKeyboardMarkup::new(vec![
        row1,
        row2,
        vec![InlineKeyboardButton::callback(
            cancel_label,
            format!("cancel:{card_id}"),
        )],
    ])
}

/// Up to 5 clickable card quick-open buttons attached to `/list`, `/find`, and `/ask` replies.
pub fn card_list_keyboard(cards: &[CardIndexEntry]) -> InlineKeyboardMarkup {
    let rows: Vec<Vec<InlineKeyboardButton>> = cards
        .iter()
        .take(5)
        .map(|card| {
            let title: String = card.title.chars().take(36).collect();
            let label = if card.title.chars().count() > 36 {
                format!("📄 {title}…")
            } else {
                format!("📄 {title}")
            };
            vec![InlineKeyboardButton::callback(
                label,
                format!("show:{}", card.id),
            )]
        })
        .collect();
    InlineKeyboardMarkup::new(rows)
}

async fn message_handler(bot: Bot, msg: Message, me: Me, state: AppState) -> HandlerResult {
    let user_id = match msg.from.as_ref() {
        Some(user) => user.id.0,
        None => return Ok(()),
    };
    if !state.is_user_allowed(user_id) {
        warn!(user_id, "blocked unauthorized Telegram message");
        return Ok(());
    }

    if let Some(text) = msg.text() {
        if let Ok(cmd) = BotCommands::parse(text, me.username()) {
            return handle_command(bot, msg, cmd, state).await;
        }
    }

    let lang = state.current_lang().await;
    let chat_id = msg.chat.id.0;

    // Check if the user swiped Reply on a bot card message -> deterministic targeted update!
    let reply_target_card_id = if let Some(replied) = msg.reply_to_message() {
        state.msg_links.get(chat_id, replied.id.0).await
    } else {
        None
    };

    if let Some(target_card_id) = reply_target_card_id {
        return handle_reply_update(bot, msg, user_id, target_card_id, state, lang).await;
    }

    let media_group_id = msg.media_group_id().map(|id| id.0.clone());

    if let Some(voice) = msg.voice() {
        let path = download_telegram_media(&bot, &voice.file.id, "ogg", &state).await?;
        let blocker = state
            .idle_detector
            .blocking_process_running(&state.config.scheduler.excluded_processes);

        // When no game is running, transcribe immediately (one-shot CPU STT) so voice questions work live.
        if blocker.is_none() {
            match state.pipeline.transcribe_audio(&path).await {
                Ok(transcript) => {
                    let _ = std::fs::remove_file(&path);
                    let trimmed = transcript.trim();
                    if trimmed.is_empty() {
                        let reply = match lang {
                            AppLanguage::Ru => "Не удалось разобрать речь в голосовом.",
                            AppLanguage::En => "Could not detect speech in the voice note.",
                        };
                        bot.send_message(msg.chat.id, reply).await?;
                        return Ok(());
                    }
                    if looks_like_vault_question(trimmed) {
                        return handle_vault_question(
                            bot,
                            msg.chat.id,
                            trimmed.to_string(),
                            state,
                            false,
                        )
                        .await;
                    }
                    let combined = match msg.caption().map(str::trim).filter(|c| !c.is_empty()) {
                        Some(cap) => format!("{cap}\n\n{trimmed}"),
                        None => trimmed.to_string(),
                    };
                    submit_to_burst_buffer(
                        IncomingPart {
                            chat_id,
                            user_id,
                            kind: InputKind::Text,
                            text: Some(combined),
                            media_path: None,
                            original_filename: None,
                            media_group_id,
                            was_voice: true,
                        },
                        state,
                    )
                    .await?;
                    return Ok(());
                }
                Err(err) => {
                    warn!(error = %err, "live voice pre-transcription failed; queueing audio for batch");
                }
            }
        }

        submit_to_burst_buffer(
            IncomingPart {
                chat_id,
                user_id,
                kind: InputKind::Voice,
                text: msg.caption().map(str::to_string),
                media_path: Some(path),
                original_filename: None,
                media_group_id,
                was_voice: true,
            },
            state,
        )
        .await?;
        return Ok(());
    }

    if let Some(audio) = msg.audio() {
        let ext = audio
            .file_name
            .as_deref()
            .and_then(|n| n.rsplit('.').next())
            .filter(|e| !e.is_empty() && e.len() <= 5)
            .unwrap_or("mp3");
        let path = download_telegram_media(&bot, &audio.file.id, ext, &state).await?;
        submit_to_burst_buffer(
            IncomingPart {
                chat_id,
                user_id,
                kind: InputKind::Audio,
                text: msg.caption().map(str::to_string),
                media_path: Some(path),
                original_filename: audio.file_name.clone(),
                media_group_id,
                was_voice: true,
            },
            state,
        )
        .await?;
        return Ok(());
    }

    if let Some(doc) = msg.document() {
        let max_mb = state.config.vault.max_file_size_mb.max(1);
        let max_bytes = max_mb * 1024 * 1024;
        let file_size = u64::from(doc.file.size);
        let display_name = doc
            .file_name
            .as_deref()
            .filter(|n| !n.trim().is_empty())
            .unwrap_or("document");

        if file_size > max_bytes {
            let size_mb = file_size as f64 / (1024.0 * 1024.0);
            let reply = match lang {
                AppLanguage::Ru => format!(
                    "⚠️ Файл «{display_name}» слишком большой ({size_mb:.1} МБ). Лимит: {max_mb} МБ (можно изменить `max_file_size_mb` в конфиге)."
                ),
                AppLanguage::En => format!(
                    "⚠️ File \"{display_name}\" is too large ({size_mb:.1} MB). Limit: {max_mb} MB (adjust `max_file_size_mb` in config)."
                ),
            };
            bot.send_message(msg.chat.id, reply).await?;
            return Ok(());
        }

        let ext = file_extension(display_name);
        let path = download_telegram_media(&bot, &doc.file.id, &ext, &state).await?;
        submit_to_burst_buffer(
            IncomingPart {
                chat_id,
                user_id,
                kind: InputKind::Document,
                text: msg.caption().map(str::to_string),
                media_path: Some(path),
                original_filename: Some(display_name.to_string()),
                media_group_id,
                was_voice: false,
            },
            state,
        )
        .await?;
        return Ok(());
    }

    if let Some(text) = msg.text() {
        if looks_like_vault_question(text) {
            return handle_vault_question(bot, msg.chat.id, text.to_string(), state, false).await;
        }
        submit_to_burst_buffer(
            IncomingPart {
                chat_id,
                user_id,
                kind: InputKind::Text,
                text: Some(text.to_string()),
                media_path: None,
                original_filename: None,
                media_group_id,
                was_voice: false,
            },
            state,
        )
        .await?;
        return Ok(());
    }

    if let Some(photos) = msg.photo() {
        let downloaded = if let Some(best) = photos.last() {
            match download_telegram_media(&bot, &best.file.id, "jpg", &state).await {
                Ok(p) => Some(p),
                Err(err) => {
                    warn!(error = %err, "failed to download Telegram photo; continuing with caption");
                    None
                }
            }
        } else {
            None
        };
        let caption = msg
            .caption()
            .map(str::to_string)
            .filter(|c| !c.trim().is_empty());
        if caption.is_none() && downloaded.is_none() {
            let prompt = match lang {
                AppLanguage::Ru => {
                    "Добавь подпись к фото, чтобы я понял, на какую полку его сохранить."
                }
                AppLanguage::En => {
                    "Add a caption to the photo so I know which shelf to save it to."
                }
            };
            bot.send_message(msg.chat.id, prompt).await?;
            return Ok(());
        }
        submit_to_burst_buffer(
            IncomingPart {
                chat_id,
                user_id,
                kind: InputKind::PhotoCaption,
                text: caption,
                media_path: downloaded,
                original_filename: None,
                media_group_id,
                was_voice: false,
            },
            state,
        )
        .await?;
        return Ok(());
    }

    let reply = match lang {
        AppLanguage::Ru => {
            "Пока я понимаю текст, ссылки, голосовые, аудио, фото и файлы (.epub, .fb2, .pdf, .docx, .txt, .md, .html)."
        }
        AppLanguage::En => {
            "I currently support text, links, voice notes, audio, photos, and documents (.epub, .fb2, .pdf, .docx, .txt, .md, .html)."
        }
    };
    bot.send_message(msg.chat.id, reply).await?;
    Ok(())
}

async fn handle_reply_update(
    bot: Bot,
    msg: Message,
    user_id: u64,
    target_card_id: String,
    state: AppState,
    lang: AppLanguage,
) -> HandlerResult {
    let target_title = state
        .vault
        .get_card(&target_card_id)
        .await
        .ok()
        .flatten()
        .map(|c| c.title)
        .unwrap_or_else(|| target_card_id.clone());

    let (kind, text, media_path, original_filename, was_voice) = if let Some(voice) = msg.voice() {
        let p = download_telegram_media(&bot, &voice.file.id, "ogg", &state).await?;
        (
            InputKind::Voice,
            msg.caption().map(str::to_string),
            Some(p),
            None,
            true,
        )
    } else if let Some(audio) = msg.audio() {
        let ext = audio
            .file_name
            .as_deref()
            .and_then(|n| n.rsplit('.').next())
            .filter(|e| !e.is_empty() && e.len() <= 5)
            .unwrap_or("mp3");
        let p = download_telegram_media(&bot, &audio.file.id, ext, &state).await?;
        (
            InputKind::Audio,
            msg.caption().map(str::to_string),
            Some(p),
            audio.file_name.clone(),
            true,
        )
    } else if let Some(doc) = msg.document() {
        let max_mb = state.config.vault.max_file_size_mb.max(1);
        if u64::from(doc.file.size) > max_mb * 1024 * 1024 {
            let reply = match lang {
                AppLanguage::Ru => format!("⚠️ Файл слишком большой (лимит: {max_mb} МБ)."),
                AppLanguage::En => format!("⚠️ File is too large (limit: {max_mb} MB)."),
            };
            bot.send_message(msg.chat.id, reply).await?;
            return Ok(());
        }
        let name = doc
            .file_name
            .as_deref()
            .filter(|n| !n.trim().is_empty())
            .unwrap_or("document");
        let ext = file_extension(name);
        let p = download_telegram_media(&bot, &doc.file.id, &ext, &state).await?;
        (
            InputKind::Document,
            msg.caption().map(str::to_string),
            Some(p),
            Some(name.to_string()),
            false,
        )
    } else if let Some(photos) = msg.photo() {
        let p = if let Some(best) = photos.last() {
            download_telegram_media(&bot, &best.file.id, "jpg", &state)
                .await
                .ok()
        } else {
            None
        };
        (
            InputKind::PhotoCaption,
            msg.caption().map(str::to_string),
            p,
            None,
            false,
        )
    } else if let Some(t) = msg.text() {
        (InputKind::Text, Some(t.to_string()), None, None, false)
    } else {
        return Ok(());
    };

    let item = state
        .queue
        .enqueue_full(NewQueueItem {
            chat_id: msg.chat.id.0,
            user_id,
            kind,
            text,
            media_path,
            original_filename,
            reply_target_card_id: Some(target_card_id),
            extra_media_paths: Vec::new(),
            was_voice,
        })
        .await?;

    let mode = state.current_mode().await;
    let reply = match lang {
        AppLanguage::Ru => format!(
            "💬 Обновление карточки «{target_title}» в очереди (ID {}, режим: {mode}).{}",
            item.id,
            idle_hint(mode, lang)
        ),
        AppLanguage::En => format!(
            "💬 Update for \"{target_title}\" queued (ID {}, mode: {mode}).{}",
            item.id,
            idle_hint(mode, lang)
        ),
    };
    bot.send_message(msg.chat.id, reply).await?;
    if mode == RuntimeMode::Instant {
        state.notify_new_item();
    }
    Ok(())
}

async fn submit_to_burst_buffer(part: IncomingPart, state: AppState) -> HandlerResult {
    let chat_id = part.chat_id;
    let (flushed_prev, generation) = state.burst_buffer.push(part).await;
    if let Some(prev) = flushed_prev {
        flush_burst_to_queue(prev, &state).await;
    }

    tokio::spawn(async move {
        tokio::time::sleep(BURST_WINDOW).await;
        if let Some(ready) = state.burst_buffer.take_if_generation(chat_id, generation).await {
            flush_burst_to_queue(ready, &state).await;
        }
    });
    Ok(())
}

async fn flush_burst_to_queue(flushed: FlushedBurst, state: &AppState) {
    let chat_id = flushed.item.chat_id;
    let kind = flushed.item.kind;
    let orig_name = flushed.item.original_filename.clone();
    let merged_count = flushed.merged_count;
    let lang = state.current_lang().await;

    let queued = match state.queue.enqueue_full(flushed.item).await {
        Ok(q) => q,
        Err(err) => {
            warn!(error = %err, "failed to enqueue flushed burst");
            return;
        }
    };

    let mode = state.current_mode().await;
    let hint = idle_hint(mode, lang);
    let reply = if merged_count >= 2 {
        match lang {
            AppLanguage::Ru => format!(
                "📦 Объединил {merged_count} сообщений в одну запись (ID {}, режим: {mode}).{hint}",
                queued.id
            ),
            AppLanguage::En => format!(
                "📦 Merged {merged_count} messages into one item (ID {}, mode: {mode}).{hint}",
                queued.id
            ),
        }
    } else {
        match (kind, lang) {
            (InputKind::Voice, AppLanguage::Ru) => {
                format!("🎙 Голосовое в очереди (ID {}, режим: {mode}).{hint}", queued.id)
            }
            (InputKind::Voice, AppLanguage::En) => {
                format!("🎙 Voice note queued (ID {}, mode: {mode}).{hint}", queued.id)
            }
            (InputKind::Audio, AppLanguage::Ru) => {
                format!("🎧 Аудио в очереди (ID {}, режим: {mode}).{hint}", queued.id)
            }
            (InputKind::Audio, AppLanguage::En) => {
                format!("🎧 Audio queued (ID {}, mode: {mode}).{hint}", queued.id)
            }
            (InputKind::Document, AppLanguage::Ru) => {
                let name = orig_name.as_deref().unwrap_or("файл");
                format!(
                    "📎 Файл «{name}» в очереди (ID {}, режим: {mode}).{hint}",
                    queued.id
                )
            }
            (InputKind::Document, AppLanguage::En) => {
                let name = orig_name.as_deref().unwrap_or("document");
                format!(
                    "📎 File \"{name}\" queued (ID {}, mode: {mode}).{hint}",
                    queued.id
                )
            }
            (_, AppLanguage::Ru) => {
                format!("📥 Принял в очередь (ID {}, режим: {mode}).{hint}", queued.id)
            }
            (_, AppLanguage::En) => {
                format!("📥 Queued (ID {}, mode: {mode}).{hint}", queued.id)
            }
        }
    };

    if let Err(err) = state.bot.send_message(ChatId(chat_id), reply).await {
        warn!(chat_id, error = %err, "failed to send enqueue confirmation");
    }
    if mode == RuntimeMode::Instant {
        state.notify_new_item();
    }
}

async fn handle_vault_question(
    bot: Bot,
    chat_id: ChatId,
    question: String,
    state: AppState,
    force_ai: bool,
) -> HandlerResult {
    let lang = state.current_lang().await;
    let mode = state.current_mode().await;

    // Respect game exclusions in idle mode unless the user explicitly clicked "Answer with AI now".
    if !force_ai && mode == RuntimeMode::Idle {
        if let Some(game) = state
            .idle_detector
            .blocking_process_running(&state.config.scheduler.excluded_processes)
        {
            let hits = state.pipeline.search_vault_offline(&question, 5).await?;
            let cards: Vec<CardIndexEntry> = hits.into_iter().map(|h| h.card).collect();
            let qid = Uuid::new_v4().simple().to_string()[..8].to_string();
            {
                let mut guard = state.pending_questions.lock().await;
                if guard.len() > 50 {
                    guard.clear();
                }
                guard.insert(qid.clone(), question);
            }

            let list_text = if cards.is_empty() {
                match lang {
                    AppLanguage::Ru => "По ключевым словам пока ничего не нашлось.".to_string(),
                    AppLanguage::En => "No keyword matches found yet.".to_string(),
                }
            } else {
                cards
                    .iter()
                    .map(|c| format!("• [{}] {}", c.shelf, c.title))
                    .collect::<Vec<_>>()
                    .join("\n")
            };

            let msg = match lang {
                AppLanguage::Ru => format!(
                    "🎮 Сейчас запущен {game} — не нагружаю видеокарту.\nБыстрый оффлайн-поиск:\n{list_text}"
                ),
                AppLanguage::En => format!(
                    "🎮 {game} is running — keeping GPU free.\nQuick offline matches:\n{list_text}"
                ),
            };
            let ai_btn = match lang {
                AppLanguage::Ru => "⚡ Ответить с AI сейчас",
                AppLanguage::En => "⚡ Answer with AI now",
            };
            let mut rows = vec![vec![InlineKeyboardButton::callback(
                ai_btn,
                format!("askai:{qid}"),
            )]];
            for card in cards.iter().take(4) {
                let t: String = card.title.chars().take(36).collect();
                rows.push(vec![InlineKeyboardButton::callback(
                    format!("📄 {t}"),
                    format!("show:{}", card.id),
                )]);
            }
            bot.send_message(chat_id, msg)
                .reply_markup(InlineKeyboardMarkup::new(rows))
                .await?;
            return Ok(());
        }
    }

    let thinking = match lang {
        AppLanguage::Ru => "🔍 Ищу по твоей базе знаний…",
        AppLanguage::En => "🔍 Searching your Vault…",
    };
    let status_msg = bot.send_message(chat_id, thinking).await.ok();

    let answer = {
        let _llm_guard = state.llm_mutex.lock().await;
        state.processing.store(true, Ordering::SeqCst);
        let res = state.pipeline.ask_vault(&question).await;
        state.processing.store(false, Ordering::SeqCst);
        res?
    };

    let text = format_qa_message(&answer, lang);
    let markup = if answer.cited_cards.is_empty() {
        None
    } else {
        Some(card_list_keyboard(&answer.cited_cards))
    };

    if let Some(sent) = status_msg {
        let mut req = bot.edit_message_text(chat_id, sent.id, text);
        if let Some(kb) = markup {
            req = req.reply_markup(kb);
        }
        let _ = req.await;
    } else {
        let mut req = bot.send_message(chat_id, text);
        if let Some(kb) = markup {
            req = req.reply_markup(kb);
        }
        req.await?;
    }

    Ok(())
}

async fn handle_command(bot: Bot, msg: Message, cmd: Command, state: AppState) -> HandlerResult {
    let lang = state.current_lang().await;
    match cmd {
        Command::Start => {
            let text = match lang {
                AppLanguage::Ru => format!(
                    "Привет! Я Secretar — локальный секретарь для твоего Obsidian Vault.\n\n\
Отправляй голосовые, текст, ссылки, фото или файлы (.epub, .fb2, .pdf, .docx). \
Можно задавать вопросы базе через /ask или голосом, отвечать (Reply) на карточку для её обновления и управлять ею кнопками!\n\
Для английского режима: /lang en\n\n{}",
                    Command::descriptions()
                ),
                AppLanguage::En => format!(
                    "Hi! I'm Secretar — a local-first personal secretary for your Obsidian Vault.\n\n\
Send voice notes, text, links, photos, or files (.epub, .fb2, .pdf, .docx). \
Ask questions with /ask (or voice), Reply directly to any card to update it, and use quick action buttons!\n\
Switch back to Russian anytime with /lang ru\n\n{}",
                    Command::descriptions()
                ),
            };
            bot.send_message(msg.chat.id, text).await?;
        }
        Command::Help => {
            bot.send_message(msg.chat.id, Command::descriptions().to_string())
                .await?;
        }
        Command::Status => {
            let pending = state.queue.pending_count().await.unwrap_or(0);
            let mode = state.current_mode().await;
            let busy = state.processing.load(Ordering::SeqCst);
            let idle_secs = state.idle_detector.idle_duration().as_secs();
            let blocker = state
                .idle_detector
                .blocking_process_running(&state.config.scheduler.excluded_processes);
            let text = match lang {
                AppLanguage::Ru => {
                    let blocker_text = blocker.as_deref().unwrap_or("нет");
                    format!(
                        "📊 Статус Secretar\n\
• Язык: {lang}\n\
• Режим: {mode}\n\
• В очереди: {pending}\n\
• Сейчас обрабатывает: {}\n\
• Простой ПК: {} мин {} сек (порог: {} мин)\n\
• Блокирующий процесс: {blocker_text}\n\
• LLM: {} ({})\n\
• STT: {}",
                        if busy { "да" } else { "нет" },
                        idle_secs / 60,
                        idle_secs % 60,
                        state.config.scheduler.idle_minutes,
                        state.pipeline.llm_name(),
                        state.config.llm.model,
                        state.pipeline.stt_name(),
                    )
                }
                AppLanguage::En => {
                    let blocker_text = blocker.as_deref().unwrap_or("none");
                    format!(
                        "📊 Secretar Status\n\
• Language: {lang}\n\
• Mode: {mode}\n\
• Queued: {pending}\n\
• Processing: {}\n\
• PC idle: {}m {}s (threshold: {}m)\n\
• Blocking process: {blocker_text}\n\
• LLM: {} ({})\n\
• STT: {}",
                        if busy { "yes" } else { "no" },
                        idle_secs / 60,
                        idle_secs % 60,
                        state.config.scheduler.idle_minutes,
                        state.pipeline.llm_name(),
                        state.config.llm.model,
                        state.pipeline.stt_name(),
                    )
                }
            };
            bot.send_message(msg.chat.id, text).await?;
        }
        Command::Process => {
            let pending = state.queue.pending_count().await.unwrap_or(0);
            if pending == 0 {
                let text = match lang {
                    AppLanguage::Ru => "Очередь пуста — обрабатывать нечего.",
                    AppLanguage::En => "The queue is empty — nothing to process.",
                };
                bot.send_message(msg.chat.id, text).await?;
            } else {
                state.request_manual_process();
                let text = match lang {
                    AppLanguage::Ru => format!(
                        "⚙️ Запускаю обработку очереди ({pending} шт.). После завершения выгружу VRAM."
                    ),
                    AppLanguage::En => format!(
                        "⚙️ Processing queue ({pending} item(s)). VRAM will be unloaded right after."
                    ),
                };
                bot.send_message(msg.chat.id, text).await?;
            }
        }
        Command::Ask(question) => {
            let trimmed = question.trim();
            if trimmed.is_empty() {
                let text = match lang {
                    AppLanguage::Ru => {
                        "Использование: /ask <вопрос>\nНапример: /ask что из фильмов посмотреть вечером?"
                    }
                    AppLanguage::En => {
                        "Usage: /ask <question>\nExample: /ask what movie should I watch tonight?"
                    }
                };
                bot.send_message(msg.chat.id, text).await?;
            } else {
                handle_vault_question(bot, msg.chat.id, trimmed.to_string(), state, false).await?;
            }
        }
        Command::Refresh => {
            let start_msg = match lang {
                AppLanguage::Ru => "🔄 Проверяю карточки без обложек и источников (0 МБ VRAM)…",
                AppLanguage::En => "🔄 Checking cards missing covers or sources (0 MB VRAM)…",
            };
            let status_msg = bot.send_message(msg.chat.id, start_msg).await.ok();
            let (refreshed, total) = state.pipeline.refresh_incomplete_cards().await?;
            let done_msg = match lang {
                AppLanguage::Ru => {
                    if total == 0 {
                        "✨ Все карточки уже заполнены — обновлять нечего.".to_string()
                    } else {
                        format!("🔄 Дообогатил карточек: {refreshed} из {total}.")
                    }
                }
                AppLanguage::En => {
                    if total == 0 {
                        "✨ All cards are already enriched — nothing to refresh.".to_string()
                    } else {
                        format!("🔄 Refreshed {refreshed} of {total} incomplete card(s).")
                    }
                }
            };
            if let Some(sent) = status_msg {
                let _ = bot.edit_message_text(msg.chat.id, sent.id, done_msg).await;
            } else {
                bot.send_message(msg.chat.id, done_msg).await?;
            }
        }
        Command::Relink => {
            let stats = state.pipeline.relink_vault().await?;
            let text = match lang {
                AppLanguage::Ru => format!(
                    "🔗 Перестроил [[wikilinks]] без LLM (0 МБ VRAM):\n• Просканировано карточек: {}\n• Обновлено файлов: {}\n• Всего двусторонних связей: {}",
                    stats.cards_scanned, stats.cards_updated, stats.total_links
                ),
                AppLanguage::En => format!(
                    "🔗 Rebuilt [[wikilinks]] without LLM (0 MB VRAM):\n• Cards scanned: {}\n• Files updated: {}\n• Total bidirectional links: {}",
                    stats.cards_scanned, stats.cards_updated, stats.total_links
                ),
            };
            bot.send_message(msg.chat.id, text).await?;
        }
        Command::Mode(raw_mode) => {
            let trimmed = raw_mode.trim();
            if trimmed.is_empty() {
                let current = state.current_mode().await;
                let text = match lang {
                    AppLanguage::Ru => format!(
                        "Текущий режим: {current}\nДоступны: /mode idle, /mode instant, /mode manual"
                    ),
                    AppLanguage::En => format!(
                        "Current mode: {current}\nAvailable: /mode idle, /mode instant, /mode manual"
                    ),
                };
                bot.send_message(msg.chat.id, text).await?;
            } else {
                match RuntimeMode::from_str(trimmed) {
                    Ok(new_mode) => {
                        state.set_mode(new_mode).await;
                        info!(mode = %new_mode, "switched runtime mode via Telegram");
                        let text = match lang {
                            AppLanguage::Ru => format!("Режим переключён на: {new_mode}"),
                            AppLanguage::En => format!("Mode switched to: {new_mode}"),
                        };
                        bot.send_message(msg.chat.id, text).await?;
                    }
                    Err(_) => {
                        let text = match lang {
                            AppLanguage::Ru => {
                                "Неизвестный режим. Используй: /mode idle, /mode instant или /mode manual"
                            }
                            AppLanguage::En => {
                                "Unknown mode. Use: /mode idle, /mode instant, or /mode manual"
                            }
                        };
                        bot.send_message(msg.chat.id, text).await?;
                    }
                }
            }
        }
        Command::Lang(raw_lang) => {
            let trimmed = raw_lang.trim();
            if trimmed.is_empty() {
                let text = match lang {
                    AppLanguage::Ru => format!(
                        "Текущий язык: {lang}\nПереключение: /lang ru или /lang en\n\
(Меняет язык Whisper, LLM, карточек и источников поиска: КиберЛенинка / OpenAlex + DOAJ + Wikipedia)"
                    ),
                    AppLanguage::En => format!(
                        "Current language: {lang}\nSwitch with: /lang ru or /lang en\n\
(Changes Whisper, LLM, cards, and search sources: CyberLeninka / OpenAlex + DOAJ + Wikipedia)"
                    ),
                };
                bot.send_message(msg.chat.id, text).await?;
            } else {
                match AppLanguage::from_str(trimmed) {
                    Ok(new_lang) => {
                        state.pipeline.set_language(new_lang).await;
                        info!(lang = %new_lang, "switched language via Telegram");
                        let text = match new_lang {
                            AppLanguage::En => {
                                "🌐 Language switched to English!\n\
Whisper, LLM, Obsidian cards, and article/movie search now use English sources (OpenAlex, DOAJ, EN Wikipedia)."
                            }
                            AppLanguage::Ru => {
                                "🌐 Язык переключён на русский!\n\
Whisper, LLM, карточки Obsidian и поиск статей/фильмов теперь используют русские источники (КиберЛенинка, RU Wikipedia)."
                            }
                        };
                        bot.send_message(msg.chat.id, text).await?;
                    }
                    Err(_) => {
                        let text = match lang {
                            AppLanguage::Ru => "Используй: /lang ru или /lang en",
                            AppLanguage::En => "Use: /lang ru or /lang en",
                        };
                        bot.send_message(msg.chat.id, text).await?;
                    }
                }
            }
        }
        Command::Shelves => {
            let shelves = state.vault.list_shelves().await?;
            let counts = state.vault.shelf_counts().await?;
            let header = match lang {
                AppLanguage::Ru => "📚 Полки:".to_string(),
                AppLanguage::En => "📚 Shelves:".to_string(),
            };
            let mut lines = vec![header];
            for s in shelves {
                let n = counts.get(&s.name).copied().unwrap_or(0);
                let unit = if lang == AppLanguage::En {
                    "items"
                } else {
                    "шт."
                };
                lines.push(format!("• {} — {} {unit}", s.name, n));
            }
            bot.send_message(msg.chat.id, lines.join("\n")).await?;
        }
        Command::List(arg) => {
            let filter = if arg.trim().is_empty() {
                None
            } else {
                Some(arg.trim())
            };
            let cards = state.vault.list_cards(filter, 10).await?;
            if cards.is_empty() {
                let text = match lang {
                    AppLanguage::Ru => "Пока ничего не найдено.",
                    AppLanguage::En => "No cards found yet.",
                };
                bot.send_message(msg.chat.id, text).await?;
            } else {
                let header = match lang {
                    AppLanguage::Ru => "🗂 Последние карточки:".to_string(),
                    AppLanguage::En => "🗂 Recent cards:".to_string(),
                };
                let mut lines = vec![header];
                for c in &cards {
                    lines.push(format!(
                        "• [{}] {} ({})",
                        c.shelf,
                        c.title,
                        c.created_at.format("%Y-%m-%d")
                    ));
                }
                bot.send_message(msg.chat.id, lines.join("\n"))
                    .reply_markup(card_list_keyboard(&cards))
                    .await?;
            }
        }
        Command::Find(query) => {
            if query.trim().is_empty() {
                let text = match lang {
                    AppLanguage::Ru => "Использование: /find <слово или тег>",
                    AppLanguage::En => "Usage: /find <keyword or tag>",
                };
                bot.send_message(msg.chat.id, text).await?;
            } else {
                let cards = state.vault.search_cards(query.trim(), 10).await?;
                if cards.is_empty() {
                    let text = match lang {
                        AppLanguage::Ru => "По этому запросу ничего не найдено.",
                        AppLanguage::En => "No matches found.",
                    };
                    bot.send_message(msg.chat.id, text).await?;
                } else {
                    let header = match lang {
                        AppLanguage::Ru => format!("🔎 Результаты по «{}»:", query.trim()),
                        AppLanguage::En => format!("🔎 Results for \"{}\":", query.trim()),
                    };
                    let mut lines = vec![header];
                    for c in &cards {
                        lines.push(format!("• [{}] {}", c.shelf, c.title));
                    }
                    bot.send_message(msg.chat.id, lines.join("\n"))
                        .reply_markup(card_list_keyboard(&cards))
                        .await?;
                }
            }
        }
    }
    Ok(())
}

async fn callback_handler(bot: Bot, q: CallbackQuery, state: AppState) -> HandlerResult {
    let user_id = q.from.id.0;
    if !state.is_user_allowed(user_id) {
        warn!(user_id, "blocked unauthorized Telegram callback");
        return Ok(());
    }

    bot.answer_callback_query(q.id.clone()).await?;
    let Some(data) = q.data.as_deref() else {
        return Ok(());
    };
    let Some(message) = q.regular_message() else {
        return Ok(());
    };

    let lang = state.current_lang().await;
    let chat_id = message.chat.id;
    let msg_id = message.id;

    if let Some(card_id) = data.strip_prefix("tg:") {
        match state.vault.toggle_card_status(card_id, lang).await {
            Ok(updated) => {
                let text = format_saved_card_message(&updated, false, lang);
                let kb = card_actions_keyboard(
                    &updated.id,
                    &updated.status,
                    &updated.shelf,
                    updated.attachment_rel_path.is_some(),
                    lang,
                );
                edit_message_safe(&bot, chat_id, msg_id, text, Some(kb)).await;
                state.msg_links.record(chat_id.0, msg_id.0, &updated.id).await;
            }
            Err(err) => {
                let text = match lang {
                    AppLanguage::Ru => format!("⚠️ Не удалось сменить статус: {err}"),
                    AppLanguage::En => format!("⚠️ Failed to toggle status: {err}"),
                };
                edit_message_safe(&bot, chat_id, msg_id, text, None).await;
            }
        }
    } else if let Some(card_id) = data.strip_prefix("bk:") {
        let Some(entry) = state.vault.get_card(card_id).await? else {
            let text = match lang {
                AppLanguage::Ru => "Карточка уже удалена.",
                AppLanguage::En => "This card no longer exists.",
            };
            bot.send_message(chat_id, text).await?;
            return Ok(());
        };

        let query = state
            .vault
            .card_book_search_query(&entry.id)
            .await
            .unwrap_or_else(|| entry.title.clone());
        let found = state.book_catalog.search(&query, 5).await;
        if found.is_empty() {
            let text = match lang {
                AppLanguage::Ru => format!(
                    "🔎 По запросу «{}» файлы не найдены.\nПодключи свой OPDS/JSON-сервер в `[[books.sources]]` в `secretar.toml` (или в Obsidian: Настройки → Secretar Reader).",
                    entry.title
                ),
                AppLanguage::En => format!(
                    "🔎 No downloadable files found for \"{}\".\nConfigure your own OPDS/JSON server via `[[books.sources]]` in `secretar.toml` (or Obsidian: Settings → Secretar Reader).",
                    entry.title
                ),
            };
            bot.send_message(chat_id, text).await?;
            return Ok(());
        }

        let mut rows = Vec::new();
        {
            let mut guard = state.pending_book_downloads.lock().await;
            if guard.len() > 64 {
                guard.clear();
            }
            for cand in found {
                let dl_id = Uuid::new_v4().simple().to_string()[..8].to_string();
                let label = format_book_button_label(&cand);
                guard.insert(
                    dl_id.clone(),
                    PendingBookDownload {
                        card_id: entry.id.clone(),
                        candidate: cand,
                    },
                );
                rows.push(vec![InlineKeyboardButton::callback(
                    label,
                    format!("bkdl:{dl_id}"),
                )]);
            }
        }
        let cancel_label = match lang {
            AppLanguage::Ru => "↩️ Отмена",
            AppLanguage::En => "↩️ Cancel",
        };
        rows.push(vec![InlineKeyboardButton::callback(
            cancel_label,
            format!("cancel:{card_id}"),
        )]);
        let _ = bot
            .edit_message_reply_markup(chat_id, msg_id)
            .reply_markup(InlineKeyboardMarkup::new(rows))
            .await;
    } else if let Some(dl_id) = data.strip_prefix("bkdl:") {
        let pending = { state.pending_book_downloads.lock().await.remove(dl_id) };
        let Some(pending) = pending else {
            let text = match lang {
                AppLanguage::Ru => "Ссылка на скачивание устарела — нажми «Найти / скачать книгу» ещё раз.",
                AppLanguage::En => "Download button expired — tap \"Find / download book\" again.",
            };
            bot.send_message(chat_id, text).await?;
            return Ok(());
        };

        let loading = match lang {
            AppLanguage::Ru => format!("⏳ Скачиваю «{}» ({})…", pending.candidate.title, pending.candidate.source_name),
            AppLanguage::En => format!("⏳ Downloading \"{}\" ({})…", pending.candidate.title, pending.candidate.source_name),
        };
        edit_message_safe(&bot, chat_id, msg_id, loading, None).await;

        let dl_result = state.book_catalog.download(&pending.candidate).await;
        match dl_result {
            Ok(downloaded) => {
                let desired_name = format!("{}.{}", pending.candidate.title, downloaded.ext);
                let rel_file = state
                    .vault
                    .store_attachment_bytes(&downloaded.bytes, &desired_name);
                let cover_name = downloaded.cover_bytes.as_deref().and_then(|bytes| {
                    state
                        .vault
                        .store_cover_bytes(bytes, &pending.candidate.title, &downloaded.cover_ext)
                        .ok()
                });
                match rel_file {
                    Ok(rel_path) => {
                        match state
                            .vault
                            .attach_file_to_card(
                                &pending.card_id,
                                &rel_path,
                                cover_name.as_deref(),
                                Some(&pending.candidate.download_url),
                                lang,
                            )
                            .await
                        {
                            Ok(updated) => {
                                let text = format_saved_card_message(&updated, false, lang);
                                let kb = card_actions_keyboard(
                                    &updated.id,
                                    &updated.status,
                                    &updated.shelf,
                                    true,
                                    lang,
                                );
                                edit_message_safe(&bot, chat_id, msg_id, text, Some(kb)).await;
                                state.msg_links.record(chat_id.0, msg_id.0, &updated.id).await;
                            }
                            Err(err) => {
                                let text = match lang {
                                    AppLanguage::Ru => format!("⚠️ Файл скачан, но не прикреплён к карточке: {err}"),
                                    AppLanguage::En => format!("⚠️ Downloaded, but failed to attach to card: {err}"),
                                };
                                edit_message_safe(&bot, chat_id, msg_id, text, None).await;
                            }
                        }
                    }
                    Err(err) => {
                        let text = match lang {
                            AppLanguage::Ru => format!("⚠️ Не удалось сохранить файл: {err}"),
                            AppLanguage::En => format!("⚠️ Failed to save file: {err}"),
                        };
                        edit_message_safe(&bot, chat_id, msg_id, text, None).await;
                    }
                }
            }
            Err(err) => {
                if let Ok(Some(entry)) = state.vault.get_card(&pending.card_id).await {
                    let base = format_card_entry_message(&entry, lang);
                    let text = match lang {
                        AppLanguage::Ru => format!("{base}\n\n⚠️ Не удалось скачать: {err}"),
                        AppLanguage::En => format!("{base}\n\n⚠️ Download failed: {err}"),
                    };
                    let kb = card_actions_keyboard(
                        &entry.id,
                        &entry.status,
                        &entry.shelf,
                        entry.attachment_rel_path.is_some(),
                        lang,
                    );
                    edit_message_safe(&bot, chat_id, msg_id, text, Some(kb)).await;
                } else {
                    let text = match lang {
                        AppLanguage::Ru => format!("⚠️ Не удалось скачать: {err}"),
                        AppLanguage::En => format!("⚠️ Download failed: {err}"),
                    };
                    edit_message_safe(&bot, chat_id, msg_id, text, None).await;
                }
            }
        }
    } else if let Some(card_id) = data.strip_prefix("rt:") {
        let _ = bot
            .edit_message_reply_markup(chat_id, msg_id)
            .reply_markup(rating_picker_keyboard(card_id, lang))
            .await;
    } else if let Some(rest) = data.strip_prefix("rts:") {
        let mut parts = rest.splitn(2, ':');
        let (Some(card_id), Some(val_str)) = (parts.next(), parts.next()) else {
            return Ok(());
        };
        let Ok(val) = val_str.parse::<f32>() else {
            return Ok(());
        };
        match state.vault.set_card_rating(card_id, val, lang).await {
            Ok(updated) => {
                let text = format_saved_card_message(&updated, false, lang);
                let kb = card_actions_keyboard(
                    &updated.id,
                    &updated.status,
                    &updated.shelf,
                    updated.attachment_rel_path.is_some(),
                    lang,
                );
                edit_message_safe(&bot, chat_id, msg_id, text, Some(kb)).await;
                state.msg_links.record(chat_id.0, msg_id.0, &updated.id).await;
            }
            Err(err) => {
                let text = match lang {
                    AppLanguage::Ru => format!("⚠️ Не удалось сохранить оценку: {err}"),
                    AppLanguage::En => format!("⚠️ Failed to save rating: {err}"),
                };
                edit_message_safe(&bot, chat_id, msg_id, text, None).await;
            }
        }
    } else if let Some(card_id) = data.strip_prefix("rf:") {
        match state.pipeline.refresh_card(card_id).await {
            Ok(updated) => {
                let text = format_saved_card_message(&updated, false, lang);
                let kb = card_actions_keyboard(
                    &updated.id,
                    &updated.status,
                    &updated.shelf,
                    updated.attachment_rel_path.is_some(),
                    lang,
                );
                edit_message_safe(&bot, chat_id, msg_id, text, Some(kb)).await;
                state.msg_links.record(chat_id.0, msg_id.0, &updated.id).await;
            }
            Err(err) => {
                let text = match lang {
                    AppLanguage::Ru => format!("⚠️ Не удалось обновить инфо: {err}"),
                    AppLanguage::En => format!("⚠️ Failed to refresh card: {err}"),
                };
                edit_message_safe(&bot, chat_id, msg_id, text, None).await;
            }
        }
    } else if let Some(card_id) = data.strip_prefix("show:") {
        match state.vault.get_card(card_id).await? {
            Some(entry) => {
                let text = format_card_entry_message(&entry, lang);
                let kb = card_actions_keyboard(
                    &entry.id,
                    &entry.status,
                    &entry.shelf,
                    entry.attachment_rel_path.is_some(),
                    lang,
                );
                if let Ok(sent) = bot.send_message(chat_id, text).reply_markup(kb).await {
                    state.msg_links.record(chat_id.0, sent.id.0, &entry.id).await;
                }
            }
            None => {
                let text = match lang {
                    AppLanguage::Ru => "Карточка уже удалена.",
                    AppLanguage::En => "This card no longer exists.",
                };
                bot.send_message(chat_id, text).await?;
            }
        }
    } else if let Some(qid) = data.strip_prefix("askai:") {
        let maybe_q = { state.pending_questions.lock().await.remove(qid) };
        if let Some(question) = maybe_q {
            handle_vault_question(bot, chat_id, question, state, true).await?;
        }
    } else if let Some(card_id) = data.strip_prefix("mv:") {
        let shelves = state.vault.list_shelves().await?;
        let mut rows: Vec<Vec<InlineKeyboardButton>> = Vec::new();
        for chunk in shelves.iter().enumerate().collect::<Vec<_>>().chunks(2) {
            let row = chunk
                .iter()
                .map(|(idx, shelf)| {
                    InlineKeyboardButton::callback(
                        shelf.name.clone(),
                        format!("mvs:{card_id}:{idx}"),
                    )
                })
                .collect();
            rows.push(row);
        }
        let cancel_label = match lang {
            AppLanguage::Ru => "↩️ Отмена",
            AppLanguage::En => "↩️ Cancel",
        };
        rows.push(vec![InlineKeyboardButton::callback(
            cancel_label,
            format!("cancel:{card_id}"),
        )]);
        let _ = bot
            .edit_message_reply_markup(chat_id, msg_id)
            .reply_markup(InlineKeyboardMarkup::new(rows))
            .await;
    } else if let Some(rest) = data.strip_prefix("mvs:") {
        let mut parts = rest.splitn(2, ':');
        let (Some(card_id), Some(idx_str)) = (parts.next(), parts.next()) else {
            return Ok(());
        };
        let Ok(idx) = idx_str.parse::<usize>() else {
            return Ok(());
        };
        let shelves = state.vault.list_shelves().await?;
        let Some(target) = shelves.get(idx) else {
            return Ok(());
        };
        match state.vault.move_card(card_id, &target.name).await {
            Ok(moved) => {
                let text = format_card_entry_message(&moved, lang);
                let kb = card_actions_keyboard(
                    &moved.id,
                    &moved.status,
                    &moved.shelf,
                    moved.attachment_rel_path.is_some(),
                    lang,
                );
                edit_message_safe(&bot, chat_id, msg_id, text, Some(kb)).await;
                state.msg_links.record(chat_id.0, msg_id.0, &moved.id).await;
            }
            Err(err) => {
                let text = match lang {
                    AppLanguage::Ru => format!("⚠️ Не удалось перенести: {err}"),
                    AppLanguage::En => format!("⚠️ Failed to move card: {err}"),
                };
                edit_message_safe(&bot, chat_id, msg_id, text, None).await;
            }
        }
    } else if let Some(card_id) = data.strip_prefix("del:") {
        match state.vault.delete_card(card_id).await {
            Ok(removed) => {
                let text = match lang {
                    AppLanguage::Ru => format!("🗑 Удалена карточка: {}", removed.title),
                    AppLanguage::En => format!("🗑 Deleted card: {}", removed.title),
                };
                edit_message_safe(&bot, chat_id, msg_id, text, None).await;
            }
            Err(err) => {
                let text = match lang {
                    AppLanguage::Ru => format!("⚠️ Не удалось удалить: {err}"),
                    AppLanguage::En => format!("⚠️ Failed to delete card: {err}"),
                };
                edit_message_safe(&bot, chat_id, msg_id, text, None).await;
            }
        }
    } else if let Some(card_id) = data.strip_prefix("cancel:") {
        let (status, shelf, has_attachment) = state
            .vault
            .get_card(card_id)
            .await
            .ok()
            .flatten()
            .map(|c| (c.status, c.shelf, c.attachment_rel_path.is_some()))
            .unwrap_or_default();
        let _ = bot
            .edit_message_reply_markup(chat_id, msg_id)
            .reply_markup(card_actions_keyboard(card_id, &status, &shelf, has_attachment, lang))
            .await;
    }

    Ok(())
}

async fn edit_message_safe(
    bot: &Bot,
    chat_id: ChatId,
    msg_id: MessageId,
    text: String,
    markup: Option<InlineKeyboardMarkup>,
) {
    let mut req = bot.edit_message_text(chat_id, msg_id, text);
    if let Some(kb) = markup {
        req = req.reply_markup(kb);
    }
    if let Err(err) = req.await {
        let msg = err.to_string().to_lowercase();
        if !msg.contains("message is not modified") {
            warn!(error = %err, "failed to edit Telegram message");
        }
    }
}

async fn download_telegram_media(
    bot: &Bot,
    file_id: &teloxide::types::FileId,
    ext: &str,
    state: &AppState,
) -> Result<std::path::PathBuf, Box<dyn Error + Send + Sync>> {
    let file = bot.get_file(file_id.clone()).await?;
    let filename = format!("{}.{}", Uuid::new_v4().simple(), ext);
    let dest_path = state.queue.media_dir().join(filename);
    let mut dst = File::create(&dest_path).await?;
    bot.download_file(&file.path, &mut dst).await?;
    Ok(dest_path)
}

fn file_extension(name: &str) -> String {
    let lower = name.to_lowercase();
    if lower.ends_with(".fb2.zip") {
        return "fb2.zip".to_string();
    }
    name.rsplit('.')
        .next()
        .filter(|ext| !ext.is_empty() && ext.len() <= 8 && name.contains('.'))
        .map(|ext| ext.to_lowercase())
        .unwrap_or_else(|| "bin".to_string())
}

fn idle_hint(mode: RuntimeMode, lang: AppLanguage) -> &'static str {
    match (mode, lang) {
        (RuntimeMode::Idle, AppLanguage::Ru) => {
            " Разберу, когда отойдёшь от ПК (или нажми /process)."
        }
        (RuntimeMode::Idle, AppLanguage::En) => {
            " Will process when you're idle (or send /process)."
        }
        (RuntimeMode::Instant, AppLanguage::Ru) => " Запускаю обработку.",
        (RuntimeMode::Instant, AppLanguage::En) => " Starting processing now.",
        (RuntimeMode::Manual, AppLanguage::Ru) => " Нажми /process, когда будешь готов.",
        (RuntimeMode::Manual, AppLanguage::En) => " Send /process when you're ready.",
    }
}
