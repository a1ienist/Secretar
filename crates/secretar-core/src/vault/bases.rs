use crate::domain::ShelfInfo;

/// Generate a valid Obsidian Bases (`.base`) YAML file for a shelf.
/// Follows `obsidian-bases` rules strictly:
/// - `note.` prefix on all note properties in the top-level `properties:` map
/// - single-quoted formula expressions containing double quotes
/// - uppercase `ASC` / `DESC` sort directions
pub fn render_shelf_base(shelf_name: &str, folder: &str) -> String {
    let escaped_folder = folder.replace('\\', "\\\\").replace('"', "\\\"");
    format!(
        r#"filters:
  and:
    - 'file.inFolder("{escaped_folder}")'
    - 'file.ext == "md"'

formulas:
  has_cover: 'if(cover, "🖼", "—")'
  created_day: 'if(created, date(created).format("YYYY-MM-DD"), file.ctime.format("YYYY-MM-DD"))'

properties:
  note.title:
    displayName: "Название"
  note.status:
    displayName: "Статус"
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
  formula.has_cover:
    displayName: "Превью"
  formula.created_day:
    displayName: "Дата"

views:
  - type: cards
    name: "{shelf_name} — Карточки"
    sort:
      - property: created
        direction: DESC
    order:
      - cover
      - file.name
      - status
      - summary
      - formula.created_day

  - type: table
    name: "{shelf_name} — Таблица"
    sort:
      - property: created
        direction: DESC
    order:
      - file.name
      - status
      - author_or_creator
      - year
      - tags
      - formula.has_cover
      - formula.created_day
"#
    )
}

/// Generate the root `Главная.md` dashboard note linking to all shelves.
pub fn render_home_markdown(shelves: &[ShelfInfo]) -> String {
    let mut out = String::from(
        "---\ntitle: \"Главная\"\ntags:\n  - secretar\n  - dashboard\n---\n\n# Secretar — Мои полки\n\n",
    );
    out.push_str("> [!tip] Как это работает\n> Отправляй голосовые, текст или ссылки Telegram-боту — он разберёт их и разложит карточки по полкам ниже.\n\n");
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
    fn generated_base_obeys_obsidian_bases_rules() {
        let yaml = render_shelf_base("Фильмы", "Фильмы");
        assert!(yaml.contains("file.inFolder(\"Фильмы\")"));
        assert!(yaml.contains("note.status:"));
        assert!(yaml.contains("note.summary:"));
        assert!(yaml.contains("direction: DESC"));
        assert!(yaml.contains("has_cover: 'if(cover, \"🖼\", \"—\")'"));
        assert!(yaml.contains("type: cards"));
        assert!(yaml.contains("type: table"));
    }
}
