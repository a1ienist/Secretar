# Secretar — Setup Guide (Windows + Vulkan GPU)

[Русская версия](SETUP.md)

This guide covers a compact Windows setup using the GNU Rust toolchain (no 6 GB Visual Studio required), Vulkan GPU acceleration (tested on **AMD RX 5700 XT 8 GB**), and **0 MB VRAM at idle**.

---

## Step 1. Install Rust (GNU), `w64devkit`, and Git

1. **Rust (`rustc >= 1.85` for `teloxide 0.17`):**
   - Download and run `rustup-init.exe` from [https://rustup.rs](https://rustup.rs).
   - Select **`3`** (*Don't install the prerequisites (if you're targeting the GNU ABI)*).
   - Select **`2`** (*Customize installation*) and set default host triple to `x86_64-pc-windows-gnu`.
   - Restart PowerShell and verify:
     ```powershell
     rustc --version
     cargo --version
     ```
2. **Portable `w64devkit` (~66 MB, replaces 6 GB Visual Studio Build Tools):**
   - `reqwest` uses Windows `native-tls` (SChannel), so no OpenSSL or `ring` build is needed.
   - `w64devkit` provides `gcc.exe`, `dlltool.exe`, and `as.exe` for linking Windows binaries/tests and compiling `teloxide`'s `stacker`/`psm`.
   - Download `w64devkit-x64-*.7z.exe` from [https://github.com/skeeto/w64devkit/releases](https://github.com/skeeto/w64devkit/releases), extract to `C:\w64devkit\`, and add `C:\w64devkit\bin` to your User `PATH`.
   - *(Tip for GCC 16 static builds: if the linker complains `cannot find -lgcc_eh`, run `ar rcs C:\w64devkit\lib\gcc\x86_64-w64-mingw32\16.2.0\libgcc_eh.a` — EH symbols are already inside `libgcc.a`.)*
3. **Git for Windows:**
   - Install from [https://git-scm.com/download/win](https://git-scm.com/download/win).

---

## Step 2. Local LLM Engine (Vulkan)

Pick **one** option. Both support quantized Qwen2.5/Qwen3 models (including abliterated/uncensored GGUF models) and unload VRAM back to **0 MB** when idle.

### Option A: Managed `llama-server` (Vulkan, zero background daemon)

1. Download the latest `win-vulkan-x64` release from [https://github.com/ggml-org/llama.cpp/releases](https://github.com/ggml-org/llama.cpp/releases) and extract into `C:\Games\Secretar\tools\llama\`.
2. Download a compact GGUF model (e.g. `Huihui-Qwen3-4B-Instruct-2507-abliterated.Q4_K_M.gguf`, ~2.3 GB) into `C:\Games\Secretar\models\`.
3. Configure `[llm]` in `secretar.toml`:
   ```toml
   [llm]
   backend = "openai_compat"
   base_url = "http://127.0.0.1:8080"
   model = "qwen3-4b-abliterated"
   keep_alive = "0"
   managed_command = "C:\\Games\\Secretar\\tools\\llama\\llama-server.exe"
   managed_args = ["-m", "C:\\Games\\Secretar\\models\\Huihui-Qwen3-4B-Instruct-2507-abliterated.Q4_K_M.gguf", "--host", "127.0.0.1", "--port", "8080", "-ngl", "99", "-c", "8192"]
   health_url = "http://127.0.0.1:8080/health"
   startup_timeout_secs = 90
   ```
   `secretar-bot` spawns `llama-server.exe` only when draining a queue batch and kills it immediately afterwards.

### Option B: Ollama

1. Install Ollama from [https://ollama.com](https://ollama.com) (set `OLLAMA_VULKAN=1` if using an AMD GPU).
2. Pull a model (e.g. `ollama pull qwen2.5:3b`) or create one from your local `.gguf` via `Modelfile`.
3. Keep `backend = "ollama"` and `keep_alive = "0"` in `secretar.toml`.

---

## Step 3. Speech-to-Text (`whisper-cli` + `ffmpeg`)

1. Download `whisper-blas-bin-x64.zip` from [https://github.com/ggml-org/whisper.cpp/releases](https://github.com/ggml-org/whisper.cpp/releases) and extract to `C:\Games\Secretar\tools\whisper\`.
2. Download a compact multilingual GGML model from [https://huggingface.co/ggerganov/whisper.cpp/tree/main](https://huggingface.co/ggerganov/whisper.cpp/tree/main) into `C:\Games\Secretar\models\`:
   - `ggml-small-q5_1.bin` (~181 MB) — fast, great Russian & English accuracy.
   - `ggml-large-v3-turbo-q5_0.bin` (~547 MB) — highest accuracy.
3. Ensure `ffmpeg` is installed and set `ffmpeg_path` in `secretar.toml`.

---

## Step 4. Telegram Bot & Language Configuration

1. Create a bot with [@BotFather](https://t.me/BotFather) (`/newbot`) and copy its token.
2. Find your numeric Telegram `user_id` (e.g. via `@userinfobot`).
3. Copy the config template:
   ```powershell
   Copy-Item secretar.example.toml secretar.toml
   ```
4. Set `language = "en"` (or `"ru"` — switchable live anytime with `/lang en` or `/lang ru`), `bot_token` (or `TELOXIDE_TOKEN` env var), `allowed_user_ids`, `vault_path`, `data_dir`, and tool paths.

> **Security:** `secretar.toml`, `data/`, `vault/`, `tools/`, and `models/` are gitignored and must never be committed.

---

## Step 5. Verify & Run

```powershell
cargo check --workspace
cargo test --workspace
cargo clippy --workspace -- -D warnings
cargo run -p secretar-bot
```

Open `vault_path` in **Obsidian** and make sure the core **Bases** plugin is enabled (*Settings → Core plugins → Bases*).
