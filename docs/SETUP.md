# Secretar — Руководство по установке и запуску (Windows + RX 5700 XT)

На этом ПК уже обнаружен `ffmpeg` по пути `C:\ffmpeg-master-latest-win64-gpl\bin\ffmpeg.exe`.
Остальные инструменты (`Rust`, `Git`, движок LLM и `whisper-cli`) нужно установить вручную один раз по шагам ниже.

---

## Шаг 1. Установка Rust (GNU), лёгкого MinGW (`w64devkit`) и Git

1. **Rust (компактный GNU-тулчейн без 6 ГБ Visual Studio, требуется `rustc >= 1.85` для `teloxide 0.17`):**
   - Скачайте и запустите `rustup-init.exe` с [https://rustup.rs](https://rustup.rs).
   - На первом экране выберите **`3`** (*Don't install the prerequisites (if you're targeting the GNU ABI)*).
   - Выберите **`2`** (*Customize installation*) и укажите host triple: `x86_64-pc-windows-gnu`.
   - Перезапустите терминал PowerShell и проверьте:
     ```powershell
     rustc --version
     cargo --version
     ```
2. **Портативный `w64devkit` (~75 МБ, полностью заменяет 6 ГБ Visual Studio):**
   - `reqwest` переключён на системный Windows `native-tls` (SChannel), поэтому `ring` и OpenSSL не нужны.
   - На таргете `x86_64-pc-windows-gnu` для линковки Windows-бинарников и тестов (`windows-sys`, `parking_lot_core`) и сборки маленького C/asm-файла в `teloxide-core` (`stacker`/`psm`) нужны утилиты `gcc.exe`, `dlltool.exe` и `as.exe`.
   - Скачайте портативный архив `w64devkit` с [https://github.com/skeeto/w64devkit/releases](https://github.com/skeeto/w64devkit/releases), распакуйте (например, в `C:\w64devkit\`) и добавьте `C:\w64devkit\bin` в переменную `PATH`.
   - Проверьте:
     ```powershell
     gcc --version
     dlltool --version
     ```
3. **Git for Windows и (опционально) GitHub CLI (`gh`):**
   - Git: скачайте с [https://git-scm.com/download/win](https://git-scm.com/download/win) и установите со стандартными параметрами (`git --version`).
   - GitHub CLI (если хотите публиковать и обновлять open-source репозиторий на GitHub прямо из терминала): скачайте с [https://cli.github.com](https://cli.github.com), затем один раз выполните `gh auth login`.

---

## Шаг 2. Локальная LLM с ускорением Vulkan (AMD RX 5700 XT 8 ГБ)

Выберите **один** из двух вариантов. Оба поддерживают бесцензурные (`abliterated` / `uncensored`) лёгкие модели Qwen2.5-3B / 7B или Qwen3-4B и освобождают видеопамять в простое.

### Вариант A: Ollama (проще всего)

1. Скачайте и установите Ollama для Windows с [https://ollama.com](https://ollama.com).
2. Для гарантированного использования **Vulkan** на RX 5700 XT задайте переменную окружения (при необходимости):
   ```powershell
   [System.Environment]::SetEnvironmentVariable("OLLAMA_VULKAN", "1", "User")
   ```
   и перезапустите Ollama.
3. Подтяните модель (пример — обычная или бесцензурная Qwen GGUF с Hugging Face):
   ```powershell
   # Быстрая базовая модель
   ollama pull qwen2.5:3b

   # Или свой бесцензурный GGUF через Modelfile:
   # создайте файл Modelfile со строкой:
   #   FROM C:\Games\Secretar\models\Qwen3-4B-abliterated-Q4_K_M.gguf
   ollama create qwen-uncensored -f Modelfile
   ```
4. В `secretar.toml` оставьте:
   ```toml
   [llm]
   backend = "ollama"
   base_url = "http://127.0.0.1:11434"
   model = "qwen-uncensored"
   keep_alive = "0"
   ```
   Параметр `keep_alive = "0"` и вызов `unload()` после каждого пакета гарантируют выгрузку модели из VRAM до **0 МБ**.

### Вариант B: `llama-server` с Vulkan (вообще без фонового демона)

1. Скачайте свежий Windows Vulkan-релиз из [https://github.com/ggml-org/llama.cpp/releases](https://github.com/ggml-org/llama.cpp/releases) (архив с `win-vulkan-x64`).
2. Распакуйте его, например, в `C:\Games\Secretar\tools\llama\`.
3. Положите нужный `.gguf`-файл (например, `Qwen2.5-3B-Instruct-abliterated-Q4_K_M.gguf` или `Qwen3-4B-abliterated-Q4_K_M.gguf` с Hugging Face) в `C:\Games\Secretar\models\`.
4. Настройте `[llm]` в `secretar.toml`:
   ```toml
   [llm]
   backend = "openai_compat"
   base_url = "http://127.0.0.1:8080"
   model = "qwen-local"
   keep_alive = "0"
   managed_command = "C:\\Games\\Secretar\\tools\\llama\\llama-server.exe"
   managed_args = ["-m", "C:\\Games\\Secretar\\models\\Qwen3-4B-abliterated-Q4_K_M.gguf", "--host", "127.0.0.1", "--port", "8080", "-ngl", "99", "-c", "4096"]
   health_url = "http://127.0.0.1:8080/health"
   ```
   При таком режиме `secretar-bot` сам запустит `llama-server.exe` перед разбором очереди и **закроет процесс** сразу после окончания.

---

## Шаг 3. Распознавание речи (`whisper-cli` + лёгкая модель)

1. Скачайте Windows Vulkan-сборку `whisper.cpp` (архив `whisper-bin-win-vulkan-x64.zip` или ближайший релиз) с [https://github.com/ggml-org/whisper.cpp/releases](https://github.com/ggml-org/whisper.cpp/releases).
2. Распакуйте `whisper-cli.exe` (и соседние DLL) в `C:\Games\Secretar\tools\whisper\`.
3. Скачайте одну из компактных моделей с поддержкой русского и английского языков с [https://huggingface.co/ggerganov/whisper.cpp/tree/main](https://huggingface.co/ggerganov/whisper.cpp/tree/main) в `C:\Games\Secretar\models\`:
   - `ggml-small-q5_1.bin` (~190 МБ) — быстрая и лёгкая, отличный выбор для старта.
   - `ggml-large-v3-turbo-q5_0.bin` (~570 МБ) — заметно выше точность для сложных терминов и названий фильмов/книг.
4. `ffmpeg` уже установлен на этом ПК: `C:\ffmpeg-master-latest-win64-gpl\bin\ffmpeg.exe`. Он прописан по умолчанию в `secretar.example.toml`.

---

## Шаг 4. Настройка Telegram-бота и конфига

1. Напишите [@BotFather](https://t.me/BotFather) → `/newbot` → получите токен бота.
2. Узнайте свой числовой Telegram `user_id` (например, через `@userinfobot`).
3. Скопируйте шаблон конфига:
   ```powershell
   Copy-Item C:\Games\Secretar\secretar.example.toml C:\Games\Secretar\secretar.toml
   ```
4. Отредактируйте `secretar.toml`:
   - укажите `bot_token` (или задайте переменную окружения `TELOXIDE_TOKEN`);
   - впишите свой ID в `allowed_user_ids = [123456789]`;
   - проверьте `vault_path`, `data_dir`, пути к `whisper-cli.exe` и модели Whisper;
   - при желании добавьте `tmdb_api_key` для постеров фильмов.

> **Важно:** файл `secretar.toml`, папка `data/`, `vault/` и `models/` уже добавлены в `.gitignore`, чтобы токены и личные заметки никогда не попали в репозиторий.

---

## Шаг 5. Проверка и первый запуск

```powershell
cd C:\Games\Secretar

# Проверка компиляции и тестов
cargo check --workspace
cargo test --workspace

# Проверка линтером
cargo clippy --workspace -- -D warnings

# Запуск бота
cargo run -p secretar-bot
```

После первого запуска бот автоматически создаст структуру Obsidian Vault (`vault_path`), базовые полки с файлами `.base`, папку `assets/` и `Главная.md`.

Откройте `vault_path` в **Obsidian** и убедитесь, что в разделе *Settings → Core plugins* включён встроенный плагин **Bases**.
