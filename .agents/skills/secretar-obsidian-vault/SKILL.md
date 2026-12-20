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
- `status`: workflow status (e.g. `хочу посмотреть`, `хочу прочитать`, `посмотреть позже`, `прочитать позже`, `записано`)
- `created`: ISO date `YYYY-MM-DD`
- `source_url`: external URL string (empty `""` if none)
- `cover`: vault-relative path to local image (e.g. `assets/interstellar.jpg` or empty `""`)
- `tags`: YAML list of normalized lowercase Obsidian tags (no `#`, contains at least one non-numeric character)
- `aliases`: YAML list of alternate names

Optional metadata fields (include when available):
- `author_or_creator`
- `year`
- `summary`

## Diary & Voice Transcript Convention

For voice/diary notes:
1. Keep cleaned, structured prose (remove filler words, add clear title, short summary, and bullet takeaways).
2. Always preserve the original raw text/transcript in a collapsed Obsidian callout at the bottom:

```markdown
> [!quote]- Исходная расшифровка
> Полный исходный текст...
```

## Obsidian Bases (`.base`) Strict Rules

When generating or editing `<Shelf>/<Shelf>.base`:
1. Use valid YAML and global `filters` selecting notes in the shelf folder:
   ```yaml
   filters:
     and:
       - 'file.inFolder("Фильмы")'
       - 'file.ext == "md"'
   ```
2. In the top-level `properties:` section, ALWAYS prefix note frontmatter keys with `note.` (e.g. `note.status`, `note.summary`, `note.cover`, `note.year`, `note.author_or_creator`). Bare names are ignored by Obsidian Bases!
3. Every `formula.X` referenced in `properties:` or `order:` MUST be defined under `formulas:`.
4. Wrap formulas containing double quotes in **single quotes** (e.g. `'if(cover, "🖼", "—")'`).
5. Sort `direction` MUST be uppercase `ASC` or `DESC`.
6. Never overwrite an existing user-customized `.base` file during `VaultManager::ensure_initialized()`.
7. Provide both a `cards` gallery view and a `table` view sorted by `created DESC`.

## Windows-Safe Filenames & Collision Handling

- Strip `<>:"/\|?*` and ASCII control characters.
- Trim trailing spaces and dots.
- Guard Windows reserved stems (`CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`) by prefixing `_`.
- Bound filename stem length cleanly (e.g. 80 Unicode chars).
- On collision inside a shelf folder, append ` (2)`, ` (3)`, etc.

## Shelf Normalization & Anti-Duplicate Check

Before creating a new shelf:
- Normalize by lowercasing, trimming, and replacing `ё` with `е`.
- Match against canonical shelf names AND all aliases (e.g. `кино`, `фильм`, `сериал` → `Фильмы`).
- Only create a new folder + `.base` file when no existing shelf matches and `allow_create` is true.
