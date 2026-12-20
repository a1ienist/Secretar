---
name: secretar-obsidian-vault
description: Use when creating or modifying Obsidian Markdown card templates, YAML frontmatter, `.base` shelf views, filename sanitization, or duplicate-shelf checks in Secretar.
---

# Secretar Obsidian Vault Conventions

## Card Layout & Frontmatter Schema

Every record (movie, book, video, article, or diary thought) is stored as an individual `.md` file at `<Vault>/<Shelf>/<Sanitized Title>.md`. Local cover images live in `<Vault>/assets/`.

Required YAML frontmatter fields:
- `id`: 8-character hex string matching `cards_index.json`
- `title`: human-readable title (YAML-quoted)
- `shelf`: canonical shelf name (e.g. `Фильмы`, `Книги`, `Видео`, `Статьи`, `Дневник`)
- `type`: item type (`movie`, `book`, `video`, `article`, `diary`, `note`)
- `status`: workflow status (e.g. `хочу посмотреть`, `просмотрено`, `хочу прочитать`, `прочитано`, `записано`)
- `created`: ISO date `YYYY-MM-DD`
- `source_url`: verified external URL string (empty `""` if none; never hallucinated)
- `cover`: vault-relative path to local image (e.g. `assets/interstellar.jpg` or empty `""`)
- `tags`: YAML list of normalized lowercase Obsidian tags (no `#`, contains at least one non-numeric character)
- `aliases`: YAML list of alternate names (including original/English titles for fuzzy updates)

Optional metadata fields (include when available):
- `rating`: numeric `1..=10` (formatted cleanly without `.0`)
- `updated`: ISO date `YYYY-MM-DD` (set on in-place updates)
- `author_or_creator`
- `year`
- `summary`

## Wikipedia-Style Article Template & In-Place Updates

1. Title header (`# Title`), optional poster embed (`![[assets/<cover>|280]]`).
2. Clean infobox callout (`> [!info] Карточка`) with `Полка`, `Статус` (emoji), `Оценка` (`⭐️ X / 10`), `Год`, `Режиссёр / Автор`, `Кратко`, and `Источник`.
3. `## Описание` — verified encyclopedic lead paragraph (Wikipedia / TMDB / enricher), separated from user opinion.
4. `## Мои заметки` (or `## Заметка` for `Дневник`) — user's rating thoughts, review, or structured diary entry.
5. `> [!quote]- Исходная расшифровка` — collapsed raw voice transcript(s), preserved across updates (separated by `> ---`).
6. In-place updates (`VaultManager::upsert_card`) match existing cards by `target_card_id`, exact normalized title/alias, or Levenshtein distance `<= 2` (for length `>= 6`), keeping the original shelf so movie reviews never drift into `Статьи`.

## Obsidian Bases (`.base`) Strict Rules

When generating or editing `<Shelf>/<Shelf>.base`:
1. Use valid YAML and global `filters` selecting notes in the shelf folder:
   ```yaml
   filters:
     and:
       - 'file.inFolder("Фильмы")'
       - 'file.ext == "md"'
   ```
2. In the top-level `properties:` section, ALWAYS prefix note frontmatter keys with `note.` (including `note.rating` and `note.updated`). Bare names are ignored by Obsidian Bases!
3. Every `formula.X` referenced in `properties:` or `order:` MUST be defined under `formulas:`.
4. Wrap formulas containing double quotes in **single quotes** (e.g. `'if(rating, "⭐️ " + rating.toString() + "/10", "")'`).
5. Sort `direction` MUST be uppercase `ASC` or `DESC`.
6. Media shelves split wishlist vs completed views (`Хочу посмотреть` / `Просмотрено` for `Фильмы`; `Хочу прочитать` / `Прочитано` for `Книги`, etc.) plus a full `table` view sorted by `rating DESC`, `created DESC`.

## Windows-Safe Filenames & Shelf Anti-Duplicates

- Strip `<>:"/\|?*` and ASCII control characters, trim trailing spaces/dots, guard reserved Windows names (`CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`), bound length to 80 chars, append ` (2)` on collision.
- Normalize shelf keys by lowercasing, trimming, stripping punctuation, and replacing `ё` with `е`; match aliases before creating any new shelf.
