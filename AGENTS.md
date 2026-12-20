# Secretar — Правила проекта

**Secretar** — локальный персональный секретарь на Rust: Telegram-бот (`teloxide 0.17`) + очередь с обработкой в простое ПК (0 МБ VRAM в простое) + сменные AI-бэкенды (Ollama / `llama-server` Vulkan + `whisper-cli`) + хранилище **Obsidian Vault** (`.md`-карточки + полки `.base`).

## Обязательные инварианты

1. **Границы крейтов:**
   - `crates/secretar-core` ДОЛЖЕН оставаться полностью переносимым: без зависимостей от `teloxide`, `windows-sys` и логики демона/Telegram. Это обеспечивает переиспользование ядра в будущем мобильном приложении.
   - Все вызовы Telegram (`teloxide`), Windows API (`GetLastInputInfo`), фонового планировщика и проверки процессов живут строго в `crates/secretar-bot`.

2. **Сменные бэкенды:**
   - В пайплайне и бизнес-логике запрещено жёстко привязываться к Ollama, `llama-server` или `whisper-cli`.
   - Работайте только через трейты `LlmProvider`, `Transcriber`, `Enricher` и `IdleDetector`.

3. **0 МБ VRAM в простое:**
   - Каждый вызов `SecretarPipeline::process_batch()` ОБЯЗАН вызывать `llm.unload().await` по завершении пакета (включая сценарии с ошибками отдельных элементов).
   - Распознавание речи (`Transcriber`) выполняется как one-shot процесс (или гарантированно освобождает память сразу после расшифровки) и удаляет временные аудиофайлы.

4. **Устойчивость к оффлайну и ошибкам LLM:**
   - Ошибки внешнего обогащения (`Enricher`: YouTube, OpenLibrary, TMDB, HTML meta, скачивание обложек) логируются как `warn` и НИКОГДА не прерывают сохранение карточки.
   - Некорректный JSON от маленькой LLM не должен терять пользовательский ввод — используется fallback в полку `Дневник`.

5. **Безопасность:**
   - Никогда не коммитьте `secretar.toml`, токены, `.env`, `data/`, `vault/` и файлы моделей (`.gguf`, `.bin`).
   - Каждый входящий Telegram `Message` и `CallbackQuery` ОБЯЗАН сначала проходить проверку по `allowed_user_ids`.

6. **Документация и проверка:**
   - Перед добавлением или обновлением Rust-крейтов сверяйте актуальные API через Context7 MCP.
   - После изменений кода (когда установлен Rust) запускайте:
     - `cargo check --workspace`
     - `cargo test --workspace`
     - `cargo clippy --workspace -- -D warnings`

## Проектные скиллы

- `.agents/skills/secretar-rust-architecture/SKILL.md` — архитектура крейтов, трейты и правила обработки ошибок.
- `.agents/skills/secretar-obsidian-vault/SKILL.md` — схема YAML-свойств, правила `.base`, имена файлов и анти-дубликаты полок.
- `.agents/skills/secretar-local-ai-vram/SKILL.md` — промпты для маленьких Qwen, парсер JSON, выгрузка VRAM и idle-планировщик.
