---
name: secretar-rust-architecture
description: Use when adding features, traits, backends, or tests to the Secretar Rust workspace (`secretar-core` or `secretar-bot`).
---

# Secretar Rust Architecture

## Workspace Layout

- `crates/secretar-core` — pure, portable core library (no `teloxide`, no `windows-sys`, no OS-specific daemon logic):
  - `config.rs` — `SecretarConfig`, `RuntimeMode`, backend enums, default shelves and aliases.
  - `domain.rs` — `InputKind`, `QueueStatus`, `QueuedItem`, `ShelfInfo`, `ExtractedItem`, `ExtractionBatch`, `EnrichedMetadata`, `SavedCard`, `CardIndexEntry`.
  - `error.rs` — `CoreError` (`thiserror::Error`) and `CoreResult<T>`.
  - `llm/` — `trait LlmProvider`, `prompt.rs`, `parser.rs`, `ollama.rs`, `openai_compat.rs`.
  - `stt/` — `trait Transcriber`, `whisper_cli.rs`.
  - `enrich/` — `trait Enricher`, `HybridEnricher`.
  - `vault/` — `VaultManager`, `bases.rs`, `markdown.rs`, `index.rs`.
  - `queue.rs` — persistent JSON queue + temp media storage.
  - `pipeline.rs` — `SecretarPipeline::process_batch()`.
- `crates/secretar-bot` — desktop daemon & Telegram entry point:
  - `idle.rs` — `trait IdleDetector`, `WindowsIdleDetector` (`GetLastInputInfo` + process exclusion check).
  - `scheduler.rs` — background queue loop supporting `Idle`, `Instant`, `Manual`, and immediate `/process` wakeups.
  - `telegram.rs` — `teloxide 0.17` commands, message ingestion, whitelist enforcement, and compact inline button callbacks.
  - `main.rs` — config loading, tracing setup, dependency wiring, graceful Ctrl-C shutdown.

## Core Trait Contracts

Always depend on these traits instead of concrete implementations:

- `LlmProvider`:
  - `fn name(&self) -> &str`
  - `async fn extract_items(&self, raw_text: &str, shelves: &[ShelfInfo]) -> CoreResult<ExtractionBatch>`
  - `async fn unload(&self) -> CoreResult<()>`
- `Transcriber`:
  - `fn name(&self) -> &str`
  - `async fn transcribe(&self, audio_path: &Path) -> CoreResult<String>`
- `Enricher`:
  - `async fn enrich(&self, item: &ExtractedItem) -> EnrichedMetadata` (infallible: log warnings and return partial/default metadata on failure)
  - `async fn download_cover(&self, url: &str, dest_dir: &Path, stem: &str) -> Option<String>`
- `IdleDetector`:
  - `fn idle_duration(&self) -> Duration`
  - `fn blocking_process_running(&self, excluded: &[String]) -> Option<String>`

## Error Handling & Dependencies

- In `secretar-core`, return `CoreResult<T>` backed by `thiserror`. Do not pull `anyhow` into core library public signatures.
- In `secretar-bot`, use `anyhow::Result` at the binary/scheduler boundary.
- Use `reqwest` with `default-features = false, features = ["json", "native-tls"]` (Windows SChannel) to avoid OpenSSL and `ring` C builds on `x86_64-pc-windows-gnu`.

## Telegram Callback Limit (64 bytes)

Always use the 8-character hex `card_id` stored in `cards_index.json`:
- `mv:<card_id>` — open shelf picker
- `mvs:<card_id>:<idx>` — move card to shelf at index `idx`
- `del:<card_id>` — delete card
- `cancel:<card_id>` — restore default `[📂 Сменить полку] [🗑 Удалить]` buttons

## Verification

Whenever Rust is installed, run after changes:
1. `cargo check --workspace`
2. `cargo test --workspace`
3. `cargo clippy --workspace -- -D warnings`
