use crate::scheduler::AppState;
use secretar_core::{AppLanguage, InputKind, RuntimeMode};
use std::error::Error;
use std::str::FromStr;
use teloxide::net::Download;
use teloxide::payloads::EditMessageReplyMarkupSetters;
use teloxide::prelude::*;
use teloxide::sugar::bot::BotMessagesExt;
use teloxide::types::{InlineKeyboardButton, InlineKeyboardMarkup, Me};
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

pub fn card_actions_keyboard(card_id: &str, lang: AppLanguage) -> InlineKeyboardMarkup {
    let (mv_label, del_label) = match lang {
        AppLanguage::Ru => ("📂 Сменить полку", "🗑 Удалить"),
        AppLanguage::En => ("📂 Move shelf", "🗑 Delete"),
    };
    InlineKeyboardMarkup::new(vec![vec![
        InlineKeyboardButton::callback(mv_label, format!("mv:{card_id}")),
        InlineKeyboardButton::callback(del_label, format!("del:{card_id}")),
    ]])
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

    if let Some(voice) = msg.voice() {
        let path = download_telegram_media(&bot, &voice.file.id, "ogg", &state).await?;
        let item = state
            .queue
            .enqueue(
                msg.chat.id.0,
                user_id,
                InputKind::Voice,
                msg.caption().map(str::to_string),
                Some(path),
            )
            .await?;
        let mode = state.current_mode().await;
        let reply = match lang {
            AppLanguage::Ru => format!(
                "🎙 Голосовое в очереди (ID {}, режим: {mode}).{}",
                item.id,
                idle_hint(mode, lang)
            ),
            AppLanguage::En => format!(
                "🎙 Voice note queued (ID {}, mode: {mode}).{}",
                item.id,
                idle_hint(mode, lang)
            ),
        };
        bot.send_message(msg.chat.id, reply).await?;
        if mode == RuntimeMode::Instant {
            state.notify_new_item();
        }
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
        let item = state
            .queue
            .enqueue(
                msg.chat.id.0,
                user_id,
                InputKind::Audio,
                msg.caption().map(str::to_string),
                Some(path),
            )
            .await?;
        let mode = state.current_mode().await;
        let reply = match lang {
            AppLanguage::Ru => format!(
                "🎧 Аудио в очереди (ID {}, режим: {mode}).{}",
                item.id,
                idle_hint(mode, lang)
            ),
            AppLanguage::En => format!(
                "🎧 Audio queued (ID {}, mode: {mode}).{}",
                item.id,
                idle_hint(mode, lang)
            ),
        };
        bot.send_message(msg.chat.id, reply).await?;
        if mode == RuntimeMode::Instant {
            state.notify_new_item();
        }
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
        let item = state
            .queue
            .enqueue_with_filename(
                msg.chat.id.0,
                user_id,
                InputKind::Document,
                msg.caption().map(str::to_string),
                Some(path),
                Some(display_name.to_string()),
            )
            .await?;
        let mode = state.current_mode().await;
        let size_mb = file_size as f64 / (1024.0 * 1024.0);
        let reply = match lang {
            AppLanguage::Ru => format!(
                "📎 Файл «{display_name}» ({size_mb:.1} МБ) в очереди (ID {}, режим: {mode}).{}",
                item.id,
                idle_hint(mode, lang)
            ),
            AppLanguage::En => format!(
                "📎 File \"{display_name}\" ({size_mb:.1} MB) queued (ID {}, mode: {mode}).{}",
                item.id,
                idle_hint(mode, lang)
            ),
        };
        bot.send_message(msg.chat.id, reply).await?;
        if mode == RuntimeMode::Instant {
            state.notify_new_item();
        }
        return Ok(());
    }

    let (kind, body, media_path) = if let Some(text) = msg.text() {
        (InputKind::Text, Some(text.to_string()), None)
    } else if let Some(photos) = msg.photo() {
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
        (InputKind::PhotoCaption, caption, downloaded)
    } else {
        let reply = match lang {
            AppLanguage::Ru => {
                "Пока я понимаю текст, ссылки, голосовые, аудио, фото и файлы (.epub, .fb2, .pdf, .docx, .txt, .md, .html)."
            }
            AppLanguage::En => {
                "I currently support text, links, voice notes, audio, photos, and documents (.epub, .fb2, .pdf, .docx, .txt, .md, .html)."
            }
        };
        bot.send_message(msg.chat.id, reply).await?;
        return Ok(());
    };

    let item = state
        .queue
        .enqueue(msg.chat.id.0, user_id, kind, body, media_path)
        .await?;
    let mode = state.current_mode().await;
    let reply = match lang {
        AppLanguage::Ru => format!(
            "📥 Принял в очередь (ID {}, режим: {mode}).{}",
            item.id,
            idle_hint(mode, lang)
        ),
        AppLanguage::En => format!(
            "📥 Queued (ID {}, mode: {mode}).{}",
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

async fn handle_command(bot: Bot, msg: Message, cmd: Command, state: AppState) -> HandlerResult {
    let lang = state.current_lang().await;
    match cmd {
        Command::Start => {
            let text = match lang {
                AppLanguage::Ru => format!(
                    "Привет! Я Secretar — локальный секретарь для твоего Obsidian Vault.\n\n\
Отправляй голосовые, текст или ссылки: я сложу их в очередь и разберу локальной моделью, \
не занимая видеокарту, когда ты за ПК.\nДля английского режима: /lang en\n\n{}",
                    Command::descriptions()
                ),
                AppLanguage::En => format!(
                    "Hi! I'm Secretar — a local-first personal secretary for your Obsidian Vault.\n\n\
Send voice notes, text, or links: I queue them and process with local AI when you're idle (0 MB VRAM at rest).\n\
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
            let busy = state.processing.load(std::sync::atomic::Ordering::SeqCst);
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
                for c in cards {
                    lines.push(format!(
                        "• [{}] {} ({})",
                        c.shelf,
                        c.title,
                        c.created_at.format("%Y-%m-%d")
                    ));
                }
                bot.send_message(msg.chat.id, lines.join("\n")).await?;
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
                    for c in cards {
                        lines.push(format!("• [{}] {}", c.shelf, c.title));
                    }
                    bot.send_message(msg.chat.id, lines.join("\n")).await?;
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

    if let Some(card_id) = data.strip_prefix("mv:") {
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
        bot.edit_message_reply_markup(message.chat.id, message.id)
            .reply_markup(InlineKeyboardMarkup::new(rows))
            .await?;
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
                let text = match lang {
                    AppLanguage::Ru => {
                        format!("📂 Перенёс «{}» в полку «{}».", moved.title, moved.shelf)
                    }
                    AppLanguage::En => {
                        format!("📂 Moved \"{}\" to \"{}\".", moved.title, moved.shelf)
                    }
                };
                bot.edit_text(message, text).await?;
            }
            Err(err) => {
                let text = match lang {
                    AppLanguage::Ru => format!("⚠️ Не удалось перенести: {err}"),
                    AppLanguage::En => format!("⚠️ Failed to move card: {err}"),
                };
                bot.edit_text(message, text).await?;
            }
        }
    } else if let Some(card_id) = data.strip_prefix("del:") {
        match state.vault.delete_card(card_id).await {
            Ok(removed) => {
                let text = match lang {
                    AppLanguage::Ru => format!("🗑 Удалена карточка: {}", removed.title),
                    AppLanguage::En => format!("🗑 Deleted card: {}", removed.title),
                };
                bot.edit_text(message, text).await?;
            }
            Err(err) => {
                let text = match lang {
                    AppLanguage::Ru => format!("⚠️ Не удалось удалить: {err}"),
                    AppLanguage::En => format!("⚠️ Failed to delete card: {err}"),
                };
                bot.edit_text(message, text).await?;
            }
        }
    } else if let Some(card_id) = data.strip_prefix("cancel:") {
        bot.edit_message_reply_markup(message.chat.id, message.id)
            .reply_markup(card_actions_keyboard(card_id, lang))
            .await?;
    }

    Ok(())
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
