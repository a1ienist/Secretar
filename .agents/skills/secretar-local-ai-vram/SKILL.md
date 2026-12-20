---
name: secretar-local-ai-vram
description: Use when editing LLM prompts, JSON extraction parsers, Ollama/llama-server backends, Whisper transcription, or the Windows idle/VRAM scheduler in Secretar.
---

# Secretar Local AI & Zero-VRAM Rules

Target desktop hardware: **Intel i5-8400, 16 GB DDR4, AMD RX 5700 XT (8 GB VRAM)** on Windows using **Vulkan**.

## Zero-VRAM-at-Idle Contract

1. **Ollama backend (`OllamaProvider`):**
   - Pass `keep_alive` from config (default `"0"`) on `/api/chat`.
   - In `unload()`, explicitly send a request with `keep_alive: 0` so VRAM drops back to 0 MB immediately after the batch.
2. **OpenAI-compatible backend (`OpenAiCompatProvider`):**
   - Works with `llama-server` (Vulkan) or LM Studio.
   - When `managed_command` is configured, spawn the child process lazily on the first `extract_items()` call, wait for `health_url` readiness, and **terminate the process cleanly** inside `unload()`.
3. **Whisper STT (`WhisperCliTranscriber`):**
   - Convert non-`.wav` audio via `ffmpeg -y -i <in> -ar 16000 -ac 1 -c:a pcm_s16le <out.wav>`.
   - Run `whisper-cli` as a one-shot subprocess (`-nt -otxt -of <prefix>`), read `<prefix>.txt`, and delete temp files even on error.
4. **Pipeline guarantee:**
   - `SecretarPipeline::process_batch()` MUST execute `llm.unload().await` unconditionally after draining the batch (even when items fail).

## Small Qwen Prompt & Parser Contract

Designed for 3B–8B quantized local models (including uncensored/abliterated **Qwen2.5** and **Qwen3**):

- Always pass both `shelves` AND recent `existing_cards` (up to 80 cards: `id`, `shelf`, `title`, `aliases`, `status`, `rating`).
- Require strict JSON output matching `{"items": [ ... ]}` with fields: `action` (`"create"|"update"`), `target_card_id`, `title`, `shelf`, `create_new_shelf`, `item_type`, `status`, `rating` (`1..=10`), `summary`, `body_markdown`, `user_notes`, `tags`, `source_url`, `author_or_creator`, `year`, `is_diary`.
- For updates/ratings on existing cards: keep the card's existing shelf (never move a movie review to `Статьи`), promote wishlist status to `просмотрено`/`прочитано` when rated, and put user impressions in `user_notes`.
- Anti-hallucination rules: never invent URLs (`parser.rs` strips any `source_url` not present in the user's input), never emit raw Markdown tables, and leave unknown years/directors `null` so free Wikipedia enrichment fills verified facts & posters.
- In `parser.rs`, BEFORE calling `serde_json::from_str`:
  1. Strip `<think>...</think>` blocks and markdown code fences.
  2. Extract the outermost `{ ... }` JSON object.
  3. Validate `rating` (`0..=10`), auto-promote wishlist status when rated, and filter hallucinated `source_url`s.
  4. On unrecoverable parse failure, return `fallback_diary_item(raw_text)` so user input is NEVER lost.

## Windows Idle Scheduler Rules

- `idle` (default): process queue only when `idle_duration() >= idle_minutes` (via Win32 `GetLastInputInfo`) AND `blocking_process_running(&excluded_processes)` returns `None`.
- `instant`: wake and process immediately when a new item arrives; still unload VRAM after batch completion.
- `manual`: only process on explicit `/process` command.
- Guard batch execution with an `AtomicBool` so overlapping triggers never run two models concurrently on an 8 GB GPU.
