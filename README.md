# Secretar

**English** | [Русский](README.ru.md)

> Local-first personal secretary in Rust: Telegram bot + 0 MB VRAM idle AI pipeline + Obsidian Vault (`.md` & `.base`).

**Secretar** is a self-hosted personal assistant written in **Rust**. Send voice notes, text, links, or captioned photos to your private Telegram bot. Secretar queues them locally, processes the batch with local AI models while your PC is idle (then immediately unloads them back to **0 MB VRAM**), enriches items from free online sources (with graceful offline fallback), and saves clean Wikipedia-style cards into an **Obsidian Vault** with **Obsidian Bases (`.base`)** shelf galleries.

## Features

- **0 MB VRAM at idle:** Incoming items are stored in a persistent local queue. In default `idle` mode, Secretar waits until Windows input has been idle (`GetLastInputInfo`) and no excluded apps/games are running, starts your local model (Vulkan GPU), drains the batch, and unloads the model immediately. Switch modes anytime via `/mode idle`, `/mode instant`, `/mode manual`, or trigger `/process`.
- **Bilingual RU / EN mode (`/lang ru` | `/lang en`):** One command switches **Whisper STT**, **LLM prompts**, **card headings**, **Telegram UI**, and **article/movie search sources** between Russian and English.
- **In-place card updates & ratings:** Say *"I watched L.A. Confidential, rate it 10, great noir"* — fuzzy matching updates the existing card on its original shelf instead of creating duplicates, flips its status from wishlist (`to watch` / `хочу посмотреть`) to completed (`watched` / `просмотрено`), adds your rating and personal notes, and keeps all original voice transcripts collapsed.
- **Keyless enrichment & real article digests:**
  - **English (`en`):** **OpenAlex**, **DOAJ**, **English Wikipedia** (posters, facts, and analytical sections), **OpenLibrary**, **YouTube oEmbed**, optional **TMDB**, and a built-in HTML article reader.
  - **Russian (`ru`):** **CyberLeninka**, **Russian Wikipedia**, **OpenLibrary**, **YouTube oEmbed**, optional **TMDB**, and the HTML reader.
  - When a real article is fetched or found, the local LLM turns it into a structured knowledge digest (summary, key takeaways, and readable `###` subsections).
  - Offline or network failure? Errors are logged as warnings and cards still save cleanly from local LLM data.
- **Built-in Book & Text Reader (`Secretar Reader`) + Custom Library APIs + `vault/Inbox/`:** On startup, Secretar installs a zero-dependency Obsidian plugin into `.obsidian/plugins/secretar-reader/` that opens **`.epub`**, **`.fb2`**, **`.fb2.zip`/`.zip`**, **`.mobi`/`.azw`/`.prc`**, **`.cbz`**, **`.docx`** (with images & tables), **`.odt`**, **`.rtf`**, **`.html`**, and text/data files (**`.txt`**, **`.csv`**, **`.tsv`**, **`.json`**, **`.xml`**, **`.yaml`**, **`.toml`**, **`.log`**, **`.srt`**, **`.vtt`**, **`.tex`**) natively inside Obsidian. Select any passage to **highlight or attach a note** — it syncs automatically into a dedicated `## Highlights & Notes` section at the bottom of the book's main `.md` card. The 3-tab Import modal (**From Disk** | **Books (API)** | **Video (API)**) combines drag-and-drop, built-in legal open-access catalogs (**Wikisource RU/EN EPUB**, **Internet Archive**, **Project Gutenberg**, **OpenLibrary**, and **arXiv PDF**), and **user-configured library APIs** in **Settings → Secretar Reader** (tokens stay strictly local in `data.json`): **OPDS 1.2/2.0** (with a 1-click **Calibre-Web / Kavita / Komga** preset) or **Custom JSON** for books, and **Jellyfin / Emby**, **Plex**, or **Custom JSON** for videos. You can also drop any file into `vault/Inbox/`.
- **Liquid Glass Obsidian UI & 5 built-in themes:** On startup, Secretar installs 5 switchable Glassmorphism themes into `.obsidian/themes/` (**Secretar Midnight Glass**, **Secretar Aurora Emerald**, **Secretar Cinema Amber**, **Secretar Cyber Violet**, and **Secretar Frost Light**), activates `Secretar Midnight Glass` by default (never overwriting your later choice), hides the bulky Properties block at the top of notes by default (`app.json`), turns `Главная.md` into a frosted-glass dashboard hub with embedded *What to watch* / *What to read* showcases, and upgrades shelf `.base` files to Apple TV+ style poster galleries (`2:3` for movies/books, `16:9` for videos) opening on an all-items showcase tab with colored watched/unwatched glass pills, year, and star rating.
- **Wikipedia-style Obsidian cards & `.base` shelves:** Each record gets a clean frontmatter schema, local cover in `assets/`, infobox callout (`> [!info] Card`), separated description vs personal notes, and collapsed original transcripts. Media shelves automatically split showcase, wishlist, completed, and sortable `table` views.
- **Conversational Vault Q&A (`/ask` + voice/text auto-detect):** Ask *"What movie should I watch tonight?"* or *"Summarize my diary notes"* by command or naturally via voice/text. Pure-Rust keyword/intent search feeds grounded Vault context to the local LLM and unloads VRAM right back to **0 MB**. If a game from `excluded_processes` is running in `idle` mode, Secretar answers instantly offline with a one-tap `⚡ Answer with AI now` button.
- **Interactive card controls, 1-tap book downloads & Telegram Reply updates:** Every card message comes with quick buttons (`✅ Watched/Read/Done`, `⭐️ Rate 1–10`, `🔄 Refresh`, `📂 Shelf`, `🗑 Delete`), and swiping **Reply** on any card message in Telegram deterministically updates that exact `.md` file. Book cards automatically search via the swappable `BookCatalog` trait (**Project Gutenberg**, **OpenLibrary / Internet Archive**, plus user-configured **`[[books.sources]]`** **OPDS 1.2/2.0** or **Custom JSON** APIs in `secretar.toml`) and show **1-tap `📥` download buttons** that save the ebook straight into `vault/files/` and attach it to the card. Use `/refresh` to re-enrich legacy/offline cards missing covers or sources (0 MB VRAM).
- **Smart burst & album merging (~4s window):** Consecutive Telegram photo albums (`media_group_id`) and complementary description + file/photo/voice pairs (e.g. a forwarded book description followed by its `.epub`) automatically merge into a single record without fusing unrelated plain-text posts.
- **Bidirectional Obsidian `[[wikilinks]]` (`/relink`):** Cards automatically cross-link in `## Related Notes` / `## Связанные заметки` by direct/inflected title & alias mentions and shared rare tags (2+, up to 5 links per card). Moving or deleting a card keeps links clean across the whole Vault. Run `/relink` anytime with 0 MB VRAM.
- **Multi-topic voice splitting:** One voice note mentioning both a movie and a diary thought splits into separate cards automatically.
- **Document & photo ingestion (up to 20 MB):** Forward `.epub`, `.fb2`, `.fb2.zip`, `.pdf`, `.docx`, `.txt`, `.md`, `.html`, or photos — Secretar extracts metadata, embedded book covers, and opening text, stores the attachment in `files/`, links it inside the Infobox, summarizes documents and forwarded long posts into structured Obsidian articles, and merges files with matching existing cards without duplicates.
- **Swappable AI backends:** Pipeline logic depends only on traits (`LlmProvider`, `Transcriber`, `Enricher`, `IdleDetector`), currently supporting **Ollama**, **OpenAI-compatible / managed `llama-server` (Vulkan)**, and one-shot **`whisper-cli`**.
- **Strict security:** Every incoming Telegram `Message` and `CallbackQuery` is checked against `allowed_user_ids`. Config secrets, Vault data, queue files, and models are gitignored.

## Workspace Structure

- **`crates/secretar-core`** — Portable core library with zero Telegram or Windows API dependencies (ready for future mobile apps): config, domain types, swappable AI traits & backends, anti-hallucination JSON parser (strips `<think>...</think>` blocks and fabricated URLs, falls back to diary on parse failure), hybrid enricher, Obsidian Vault manager, queue, and batch pipeline.
- **`crates/secretar-bot`** — Windows desktop daemon: `teloxide 0.17` Telegram bot, Win32 idle & process-exclusion detector (`windows-sys`), background scheduler, and compact inline-button callbacks.

## Telegram Commands

| Command | Description |
|---|---|
| `/start` | Welcome message and overview |
| `/help` | Show available commands |
| `/status` | Language, mode, queue size, PC idle time, blocking process, backends |
| `/process` | Process queued items right now (and unload VRAM afterwards) |
| `/ask <question>` | Ask your Vault anything (grounded Q&A, 0 MB VRAM afterwards) |
| `/refresh` | Re-enrich incomplete cards missing covers/sources (0 MB VRAM) |
| `/relink` | Rebuild bidirectional `[[wikilinks]]` across the Vault (0 MB VRAM) |
| `/mode <idle\|instant\|manual>` | Switch scheduler mode |
| `/lang <ru\|en>` | Switch active language (Whisper, LLM, search sources, cards, UI) |
| `/shelves` | List shelves and card counts |
| `/list [shelf]` | Show the 10 most recent cards |
| `/find <query>` | Case-insensitive search across titles, aliases, tags, summaries, and bodies |

## Quick Start

1. Install prerequisites and local models (see [docs/SETUP.en.md](docs/SETUP.en.md) for Windows + AMD Vulkan / compact GNU Rust setup, or [docs/SETUP.md](docs/SETUP.md) in Russian).
2. Copy the example config and fill in your Telegram bot token, user ID, and paths:
   ```powershell
   Copy-Item secretar.example.toml secretar.toml
   ```
3. Run tests and launch the bot:
   ```powershell
   cargo test --workspace
   cargo run -p secretar-bot
   ```
4. Open the generated `vault_path` in **Obsidian** (with core plugin **Bases** enabled).

## Documentation

- [docs/LIBRARY_API.md](docs/LIBRARY_API.md) — Book & Video Library API contract (OPDS 1.2/2.0, Custom JSON, Jellyfin/Emby, Plex).
- [docs/SETUP.en.md](docs/SETUP.en.md) — Step-by-step setup guide (English).
- [docs/SETUP.md](docs/SETUP.md) — Step-by-step setup guide (Russian).
- [docs/SPEC.md](docs/SPEC.md) — Architecture and product specification (Russian).
- [AGENTS.md](AGENTS.md) — Repository invariants and workspace skills.

## License

[MIT](LICENSE)
