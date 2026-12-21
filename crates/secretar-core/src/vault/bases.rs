use crate::domain::ShelfInfo;

pub const BASE_VERSION_MARKER: &str = "# secretar-base-v3";
pub const HOME_VERSION_MARKER: &str = "secretar_home: 5";

/// Generate a valid Obsidian Bases (`.base`) YAML file with a poster showcase gallery (`🎬 Витрина`),
/// glass status pills (`✅ Просмотрено` / `📌 Не просмотрено`), and bilingual status filters.
pub fn render_shelf_base(shelf_name: &str, folder: &str) -> String {
    let escaped_folder = folder.replace('\\', "\\\\").replace('"', "\\\"");
    let lower = shelf_name.to_lowercase();

    let status_pill_formula = if lower == "фильмы"
        || lower == "movies"
        || lower == "аниме"
        || lower == "anime"
        || lower == "видео"
        || lower == "videos"
    {
        r#"if(status == "просмотрено" || status == "watched", html("<span class=\"sg-pill sg-pill-done\">✅ Просмотрено</span>"), html("<span class=\"sg-pill sg-pill-todo\">📌 Не просмотрено</span>"))"#
    } else if lower == "книги"
        || lower == "books"
        || lower == "статьи"
        || lower == "articles"
    {
        r#"if(status == "прочитано" || status == "read", html("<span class=\"sg-pill sg-pill-done\">✅ Прочитано</span>"), html("<span class=\"sg-pill sg-pill-todo\">📌 Не прочитано</span>"))"#
    } else {
        r#"if(status == "готово" || status == "done" || status == "просмотрено" || status == "watched" || status == "прочитано" || status == "read", html("<span class=\"sg-pill sg-pill-done\">✅ " + status + "</span>"), html("<span class=\"sg-pill sg-pill-note\">📝 " + status + "</span>"))"#
    };

    let header = format!(
        r##"{BASE_VERSION_MARKER}
filters:
  and:
    - 'file.inFolder("{escaped_folder}")'
    - 'file.ext == "md"'

formulas:
  poster: 'if(file.embeds.length > 0, file.embeds[0], if(cover, link(cover), "#182236"))'
  status_pill: '{status_pill_formula}'
  meta_line: 'if(year || rating, html("<div class=\"sg-meta\">" + if(year, "<span class=\"sg-year\">" + year.toString() + "</span>", "") + if(rating, "<span class=\"sg-rating\">★ " + rating.toString() + "/10</span>", "") + "</div>"), "")'
  rating_stars: 'if(rating, "⭐️ " + rating.toString() + "/10", "")'
  status_badge: 'if(status == "просмотрено" || status == "watched" || status == "прочитано" || status == "read" || status == "готово" || status == "done" || status == "оценено" || status == "rated", "✅ " + status, "📌 " + status)'
  has_cover: 'if(cover, "🖼", "—")'
  created_day: 'if(created, date(created).format("YYYY-MM-DD"), file.ctime.format("YYYY-MM-DD"))'

properties:
  note.title:
    displayName: "Название"
  note.status:
    displayName: "Статус"
  note.rating:
    displayName: "Оценка"
  note.summary:
    displayName: "Описание"
  note.author_or_creator:
    displayName: "Автор"
  note.year:
    displayName: "Год"
  note.cover:
    displayName: "Обложка"
  note.source_url:
    displayName: "Источник"
  note.tags:
    displayName: "Теги"
  note.updated:
    displayName: "Обновлено"
  formula.poster:
    displayName: "Постер"
  formula.status_pill:
    displayName: "Статус"
  formula.meta_line:
    displayName: "Инфо"
  formula.rating_stars:
    displayName: "Оценка"
  formula.status_badge:
    displayName: "Статус"
  formula.has_cover:
    displayName: "Превью"
  formula.created_day:
    displayName: "Дата"
  note.created_time:
    displayName: "Время"

"##
    );

    let views = if lower == "аниме" || lower == "anime" {
        r#"views:
  - type: cards
    name: "🎌 Витрина"
    image: formula.poster
    imageFit: cover
    imageAspectRatio: 1.48
    cardSize: 220
    sort:
      - property: created
        direction: DESC
    order:
      - file.name
      - formula.status_pill
      - formula.meta_line

  - type: cards
    name: "📌 Хочу посмотреть"
    image: formula.poster
    imageFit: cover
    imageAspectRatio: 1.48
    cardSize: 220
    filters:
      and:
        - 'status != "просмотрено" && status != "watched"'
    sort:
      - property: created
        direction: DESC
    order:
      - file.name
      - formula.status_pill
      - formula.meta_line

  - type: cards
    name: "✅ Просмотрено"
    image: formula.poster
    imageFit: cover
    imageAspectRatio: 1.48
    cardSize: 220
    filters:
      and:
        - 'status == "просмотрено" || status == "watched"'
    sort:
      - property: rating
        direction: DESC
      - property: created
        direction: DESC
    order:
      - file.name
      - formula.status_pill
      - formula.meta_line

  - type: table
    name: "📋 Таблица"
    sort:
      - property: rating
        direction: DESC
      - property: created
        direction: DESC
    order:
      - file.name
      - formula.status_badge
      - formula.rating_stars
      - year
      - author_or_creator
      - tags
      - formula.created_day
"#
        .to_string()
    } else if lower == "фильмы" || lower == "movies" {
        r#"views:
  - type: cards
    name: "🎬 Витрина"
    image: formula.poster
    imageFit: cover
    imageAspectRatio: 1.48
    cardSize: 220
    sort:
      - property: created
        direction: DESC
    order:
      - file.name
      - formula.status_pill
      - formula.meta_line

  - type: cards
    name: "📌 Хочу посмотреть"
    image: formula.poster
    imageFit: cover
    imageAspectRatio: 1.48
    cardSize: 220
    filters:
      and:
        - 'status != "просмотрено" && status != "watched"'
    sort:
      - property: created
        direction: DESC
    order:
      - file.name
      - formula.status_pill
      - formula.meta_line

  - type: cards
    name: "✅ Просмотрено"
    image: formula.poster
    imageFit: cover
    imageAspectRatio: 1.48
    cardSize: 220
    filters:
      and:
        - 'status == "просмотрено" || status == "watched"'
    sort:
      - property: rating
        direction: DESC
      - property: created
        direction: DESC
    order:
      - file.name
      - formula.status_pill
      - formula.meta_line

  - type: table
    name: "📋 Таблица"
    sort:
      - property: rating
        direction: DESC
      - property: created
        direction: DESC
    order:
      - file.name
      - formula.status_badge
      - formula.rating_stars
      - year
      - author_or_creator
      - tags
      - formula.created_day
"#
        .to_string()
    } else if lower == "книги" || lower == "books" {
        r#"views:
  - type: cards
    name: "📚 Витрина"
    image: formula.poster
    imageFit: cover
    imageAspectRatio: 1.48
    cardSize: 220
    sort:
      - property: created
        direction: DESC
    order:
      - file.name
      - formula.status_pill
      - formula.meta_line

  - type: cards
    name: "📌 Хочу прочитать"
    image: formula.poster
    imageFit: cover
    imageAspectRatio: 1.48
    cardSize: 220
    filters:
      and:
        - 'status != "прочитано" && status != "read"'
    sort:
      - property: created
        direction: DESC
    order:
      - file.name
      - formula.status_pill
      - formula.meta_line

  - type: cards
    name: "✅ Прочитано"
    image: formula.poster
    imageFit: cover
    imageAspectRatio: 1.48
    cardSize: 220
    filters:
      and:
        - 'status == "прочитано" || status == "read"'
    sort:
      - property: rating
        direction: DESC
      - property: created
        direction: DESC
    order:
      - file.name
      - formula.status_pill
      - formula.meta_line

  - type: table
    name: "📋 Таблица"
    sort:
      - property: rating
        direction: DESC
      - property: created
        direction: DESC
    order:
      - file.name
      - formula.status_badge
      - formula.rating_stars
      - author_or_creator
      - year
      - tags
      - formula.created_day
"#
        .to_string()
    } else if lower == "видео" || lower == "videos" {
        r#"views:
  - type: cards
    name: "🎥 Витрина"
    image: formula.poster
    imageFit: cover
    imageAspectRatio: 0.5625
    cardSize: 260
    sort:
      - property: created
        direction: DESC
    order:
      - file.name
      - formula.status_pill
      - formula.meta_line

  - type: cards
    name: "📌 Посмотреть позже"
    image: formula.poster
    imageFit: cover
    imageAspectRatio: 0.5625
    cardSize: 260
    filters:
      and:
        - 'status != "просмотрено" && status != "watched"'
    sort:
      - property: created
        direction: DESC
    order:
      - file.name
      - formula.status_pill
      - formula.meta_line

  - type: cards
    name: "✅ Просмотрено"
    image: formula.poster
    imageFit: cover
    imageAspectRatio: 0.5625
    cardSize: 260
    filters:
      and:
        - 'status == "просмотрено" || status == "watched"'
    sort:
      - property: rating
        direction: DESC
      - property: created
        direction: DESC
    order:
      - file.name
      - formula.status_pill
      - formula.meta_line

  - type: table
    name: "📋 Таблица"
    sort:
      - property: created
        direction: DESC
    order:
      - file.name
      - formula.status_badge
      - formula.rating_stars
      - author_or_creator
      - tags
      - formula.created_day
"#
        .to_string()
    } else if lower == "статьи" || lower == "articles" {
        r#"views:
  - type: cards
    name: "📰 Витрина"
    image: formula.poster
    imageFit: cover
    imageAspectRatio: 0.65
    cardSize: 240
    sort:
      - property: created
        direction: DESC
    order:
      - file.name
      - formula.status_pill
      - formula.meta_line

  - type: cards
    name: "📌 Прочитать позже"
    image: formula.poster
    imageFit: cover
    imageAspectRatio: 0.65
    cardSize: 240
    filters:
      and:
        - 'status != "прочитано" && status != "read"'
    sort:
      - property: created
        direction: DESC
    order:
      - file.name
      - formula.status_pill
      - formula.meta_line

  - type: cards
    name: "✅ Прочитано"
    image: formula.poster
    imageFit: cover
    imageAspectRatio: 0.65
    cardSize: 240
    filters:
      and:
        - 'status == "прочитано" || status == "read"'
    sort:
      - property: rating
        direction: DESC
      - property: created
        direction: DESC
    order:
      - file.name
      - formula.status_pill
      - formula.meta_line

  - type: table
    name: "📋 Таблица"
    sort:
      - property: created
        direction: DESC
    order:
      - file.name
      - formula.status_badge
      - formula.rating_stars
      - source_url
      - tags
      - formula.created_day
"#
        .to_string()
    } else if lower == "дневник" || lower == "diary" {
        r#"views:
  - type: cards
    name: "✨ Витрина"
    image: formula.poster
    imageFit: cover
    imageAspectRatio: 0.7
    cardSize: 240
    sort:
      - property: created_at
        direction: DESC
      - property: created
        direction: DESC
    order:
      - file.name
      - formula.status_pill
      - summary
      - formula.created_day
      - created_time

  - type: table
    name: "📋 Таблица"
    sort:
      - property: created_at
        direction: DESC
      - property: created
        direction: DESC
    order:
      - file.name
      - formula.created_day
      - created_time
      - formula.status_badge
      - tags
"#
        .to_string()
    } else {
        r#"views:
  - type: cards
    name: "✨ Витрина"
    image: formula.poster
    imageFit: cover
    imageAspectRatio: 0.7
    cardSize: 240
    sort:
      - property: created
        direction: DESC
    order:
      - file.name
      - formula.status_pill
      - summary
      - formula.created_day

  - type: table
    name: "📋 Таблица"
    sort:
      - property: created
        direction: DESC
    order:
      - file.name
      - formula.status_badge
      - formula.rating_stars
      - author_or_creator
      - year
      - tags
      - formula.has_cover
      - formula.created_day
"#
        .to_string()
    };

    format!("{header}{views}")
}

fn shelf_icon(name: &str) -> &'static str {
    let lower = name.to_lowercase();
    if lower.contains("аниме") || lower.contains("anime") {
        "🎌"
    } else if lower.contains("фильм") || lower.contains("movie") {
        "🎬"
    } else if lower.contains("книг") || lower.contains("book") {
        "📚"
    } else if lower.contains("видео") || lower.contains("video") {
        "🎥"
    } else if lower.contains("стат") || lower.contains("article") {
        "📰"
    } else if lower.contains("дневник") || lower.contains("diary") {
        "📔"
    } else {
        "✨"
    }
}

/// Generate the glass-styled `Главная.md` dashboard hub with clickable shelf tiles,
/// import button, and embedded "What to watch" / "What to read" poster showcases.
pub fn render_home_markdown(shelves: &[ShelfInfo]) -> String {
    let mut out = format!(
        "---\ntitle: \"Главная\"\n{HOME_VERSION_MARKER}\ncssclasses:\n  - secretar-dashboard\ntags:\n  - secretar\n  - dashboard\n---\n\n# Secretar — Мои полки\n\n> [!shelves]\n"
    );

    for shelf in shelves {
        let icon = shelf_icon(&shelf.name);
        out.push_str(&format!(
            "> - {icon} **[[{folder}/{name}.base|{name}]]**<br>{desc}\n",
            folder = shelf.folder,
            name = shelf.name,
            desc = shelf.description
        ));
    }

    out.push_str("\n[📥 Закинуть книгу или файл](#secretar-import)   [📅 Открыть календарь](#secretar-calendar)\n\n");

    if let Some(movies) = shelves.iter().find(|s| {
        let l = s.name.to_lowercase();
        l == "фильмы" || l == "movies"
    }) {
        out.push_str(&format!(
            "## 🎬 Что посмотреть\n\n![[{folder}/{name}.base#📌 Хочу посмотреть]]\n\n",
            folder = movies.folder,
            name = movies.name
        ));
    }

    if let Some(anime) = shelves.iter().find(|s| {
        let l = s.name.to_lowercase();
        l == "аниме" || l == "anime"
    }) {
        out.push_str(&format!(
            "## 🎌 Что посмотреть из аниме\n\n![[{folder}/{name}.base#📌 Хочу посмотреть]]\n\n",
            folder = anime.folder,
            name = anime.name
        ));
    }

    if let Some(books) = shelves.iter().find(|s| {
        let l = s.name.to_lowercase();
        l == "книги" || l == "books"
    }) {
        out.push_str(&format!(
            "## 📚 Что почитать\n\n![[{folder}/{name}.base#📌 Хочу прочитать]]\n\n",
            folder = books.folder,
            name = books.name
        ));
    }

    out.push_str(
        "> [!tip]- Темы оформления, читалка и календарь\n\
> **Встроенная читалка Secretar Reader** открывает `.epub`, `.fb2`, `.mobi`, `.cbz`, `.docx`, `.odt`, `.rtf`, `.html` и текстовые файлы прямо внутри Obsidian. Выдели любой фрагмент текста в книге и нажми **«Цитата»** или **«Комментарий»** — он сразу сохранится в раздел **«Мои отметки»** внизу книги и в её карточке.\n\
> - Добавить книгу можно кнопкой выше, через иконку книги на левой панели или просто перетащив файл в папку `vault/Inbox/`.\n\
> - **Календарь записей** (`📅 Открыть календарь` или иконка календаря слева) показывает все записи и дневник по дням и точному времени, а также позволяет быстро добавить запись в дневник прямо за выбранный день.\n\
> - Переключай стеклянные темы в **Настройки → Оформление → Темы**:\n\
>   - **Secretar Midnight Glass** — тёмное графитово-синее стекло (Apple TV+)\n\
>   - **Secretar Aurora Emerald** — северное сияние и изумрудное стекло\n\
>   - **Secretar Cinema Amber** — тёплый кинозал и дымчато-янтарное стекло\n\
>   - **Secretar Cyber Violet** — глубокий аметист и неоновое стекло\n\
>   - **Secretar Frost Light** — светлое «морозное» стекло (visionOS)\n\
> - Отправляй голосовые, текст, ссылки или файлы Telegram-боту — карточки, обложки и `[[связи]]` появятся здесь автоматически. Для английского режима: `/lang en`.\n",
    );

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::default_shelves;

    #[test]
    fn generated_movie_base_has_poster_showcase_and_pills() {
        let yaml = render_shelf_base("Фильмы", "Фильмы");
        assert!(yaml.starts_with(BASE_VERSION_MARKER));
        assert!(yaml.contains("file.inFolder(\"Фильмы\")"));
        assert!(yaml.contains("image: formula.poster"));
        assert!(yaml.contains("imageAspectRatio: 1.48"));
        assert!(yaml.contains("🎬 Витрина"));
        assert!(yaml.contains("📌 Хочу посмотреть"));
        assert!(yaml.contains("✅ Просмотрено"));
        assert!(yaml.contains("status_pill"));
        assert!(yaml.contains("note.rating:"));
        assert!(yaml.contains("status == \"просмотрено\" || status == \"watched\""));
        assert!(yaml.contains("direction: DESC"));
    }

    #[test]
    fn generated_video_base_uses_widescreen_aspect() {
        let yaml = render_shelf_base("Видео", "Видео");
        assert!(yaml.contains("imageAspectRatio: 0.5625"));
        assert!(yaml.contains("🎥 Витрина"));
    }

    #[test]
    fn generated_diary_base_uses_showcase_and_table() {
        let yaml = render_shelf_base("Дневник", "Дневник");
        assert!(yaml.contains("✨ Витрина"));
        assert!(yaml.contains("📋 Таблица"));
        assert!(yaml.contains("created_time"));
    }

    #[test]
    fn generated_anime_base_has_poster_showcase_and_pills() {
        let yaml = render_shelf_base("Аниме", "Аниме");
        assert!(yaml.starts_with(BASE_VERSION_MARKER));
        assert!(yaml.contains("file.inFolder(\"Аниме\")"));
        assert!(yaml.contains("imageAspectRatio: 1.48"));
        assert!(yaml.contains("🎌 Витрина"));
        assert!(yaml.contains("📌 Хочу посмотреть"));
        assert!(yaml.contains("✅ Просмотрено"));
        assert!(yaml.contains("status_pill"));
    }

    #[test]
    fn generated_home_dashboard_uses_glass_classes_and_embeds() {
        let md = render_home_markdown(&default_shelves());
        assert!(md.contains("secretar-dashboard"));
        assert!(md.contains(HOME_VERSION_MARKER));
        assert!(!md.contains("<!--"));
        assert!(md.contains("#secretar-import"));
        assert!(md.contains("#secretar-calendar"));
        assert!(md.contains("> [!shelves]"));
        assert!(md.contains("![[Фильмы/Фильмы.base#📌 Хочу посмотреть]]"));
        assert!(md.contains("![[Аниме/Аниме.base#📌 Хочу посмотреть]]"));
        assert!(md.contains("Secretar Midnight Glass"));
        assert!(md.contains("Secretar Frost Light"));
    }
}
