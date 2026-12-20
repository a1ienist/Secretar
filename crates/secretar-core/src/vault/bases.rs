use crate::domain::ShelfInfo;

/// Generate a valid Obsidian Bases (`.base`) YAML file for a shelf.
/// Supports both Russian and English statuses (`просмотрено`/`watched`, `прочитано`/`read`).
pub fn render_shelf_base(shelf_name: &str, folder: &str) -> String {
    let escaped_folder = folder.replace('\\', "\\\\").replace('"', "\\\"");
    let header = format!(
        r#"filters:
  and:
    - 'file.inFolder("{escaped_folder}")'
    - 'file.ext == "md"'

formulas:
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
  formula.rating_stars:
    displayName: "Оценка"
  formula.status_badge:
    displayName: "Статус"
  formula.has_cover:
    displayName: "Превью"
  formula.created_day:
    displayName: "Дата"

"#
    );

    let lower = shelf_name.to_lowercase();
    let views = if lower == "фильмы" || lower == "movies" {
        r#"views:
  - type: cards
    name: "Хочу посмотреть"
    filters:
      and:
        - 'status != "просмотрено" && status != "watched"'
    sort:
      - property: created
        direction: DESC
    order:
      - cover
      - file.name
      - year
      - formula.status_badge
      - summary

  - type: cards
    name: "Просмотрено"
    filters:
      and:
        - 'status == "просмотрено" || status == "watched"'
    sort:
      - property: rating
        direction: DESC
      - property: created
        direction: DESC
    order:
      - cover
      - file.name
      - formula.rating_stars
      - year
      - summary

  - type: table
    name: "Все фильмы"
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
    name: "Хочу прочитать"
    filters:
      and:
        - 'status != "прочитано" && status != "read"'
    sort:
      - property: created
        direction: DESC
    order:
      - cover
      - file.name
      - author_or_creator
      - formula.status_badge
      - summary

  - type: cards
    name: "Прочитано"
    filters:
      and:
        - 'status == "прочитано" || status == "read"'
    sort:
      - property: rating
        direction: DESC
      - property: created
        direction: DESC
    order:
      - cover
      - file.name
      - author_or_creator
      - formula.rating_stars
      - summary

  - type: table
    name: "Все книги"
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
    name: "Посмотреть позже"
    filters:
      and:
        - 'status != "просмотрено" && status != "watched"'
    sort:
      - property: created
        direction: DESC
    order:
      - cover
      - file.name
      - author_or_creator
      - formula.status_badge

  - type: cards
    name: "Просмотрено"
    filters:
      and:
        - 'status == "просмотрено" || status == "watched"'
    sort:
      - property: rating
        direction: DESC
      - property: created
        direction: DESC
    order:
      - cover
      - file.name
      - formula.rating_stars
      - author_or_creator

  - type: table
    name: "Все видео"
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
    name: "Прочитать позже"
    filters:
      and:
        - 'status != "прочитано" && status != "read"'
    sort:
      - property: created
        direction: DESC
    order:
      - cover
      - file.name
      - formula.status_badge
      - summary

  - type: cards
    name: "Прочитано"
    filters:
      and:
        - 'status == "прочитано" || status == "read"'
    sort:
      - property: rating
        direction: DESC
      - property: created
        direction: DESC
    order:
      - cover
      - file.name
      - formula.rating_stars
      - summary

  - type: table
    name: "Все статьи"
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
    } else {
        format!(
            r#"views:
  - type: cards
    name: "{shelf_name} — Карточки"
    sort:
      - property: created
        direction: DESC
    order:
      - cover
      - file.name
      - formula.status_badge
      - formula.rating_stars
      - summary
      - formula.created_day

  - type: table
    name: "{shelf_name} — Таблица"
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
        )
    };

    format!("{header}{views}")
}

/// Generate the root `Главная.md` dashboard note linking to all shelves.
pub fn render_home_markdown(shelves: &[ShelfInfo]) -> String {
    let mut out = String::from(
        "---\ntitle: \"Главная\"\ntags:\n  - secretar\n  - dashboard\n---\n\n# Secretar — Мои полки\n\n",
    );
    out.push_str("> [!tip] Как это работает\n> Отправляй голосовые, текст или ссылки Telegram-боту — он разберёт их и разложит карточки по полкам ниже. Если уже посмотрел фильм или прочитал книгу, просто скажи ему об этом и поставь оценку — он обновит существующую карточку. Для английского режима используй `/lang en`.\n\n");
    out.push_str("## Полки\n\n");
    for shelf in shelves {
        out.push_str(&format!(
            "- [[{folder}/{name}.base|{name}]] — {desc}\n",
            folder = shelf.folder,
            name = shelf.name,
            desc = shelf.description
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_movie_base_splits_bilingual_wishlist_and_watched() {
        let yaml = render_shelf_base("Фильмы", "Фильмы");
        assert!(yaml.contains("file.inFolder(\"Фильмы\")"));
        assert!(yaml.contains("note.rating:"));
        assert!(yaml.contains("status == \"просмотрено\" || status == \"watched\""));
        assert!(yaml.contains("direction: DESC"));
    }

    #[test]
    fn generated_diary_base_uses_cards_and_table() {
        let yaml = render_shelf_base("Дневник", "Дневник");
        assert!(yaml.contains("Дневник — Карточки"));
        assert!(yaml.contains("Дневник — Таблица"));
    }
}
