use crate::domain::{EnrichedMetadata, ExtractedItem};
use chrono::{DateTime, Utc};

const WINDOWS_RESERVED_NAMES: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// Convert any title into a Windows-safe, clean Obsidian filename stem (no extension).
pub fn sanitize_filename(title: &str) -> String {
    let mut cleaned: String = title
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                ' '
            } else {
                c
            }
        })
        .collect();

    // Collapse repeated whitespace.
    let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    cleaned = collapsed.trim_matches(|c: char| c == '.' || c == ' ').to_string();

    if cleaned.is_empty() {
        cleaned = "Заметка".to_string();
    }

    // Bound length cleanly in Unicode scalar values.
    if cleaned.chars().count() > 80 {
        cleaned = cleaned
            .chars()
            .take(80)
            .collect::<String>()
            .trim_matches(|c: char| c == '.' || c == ' ')
            .to_string();
    }

    let upper = cleaned.to_uppercase();
    if WINDOWS_RESERVED_NAMES.contains(&upper.as_str()) {
        cleaned = format!("_{cleaned}");
    }

    cleaned
}

/// Escape a string as a double-quoted YAML scalar.
pub fn yaml_quote(s: &str) -> String {
    let escaped = s
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace(['\r', '\n'], " ");
    format!("\"{escaped}\"")
}

/// Render a complete Obsidian Flavored Markdown card with YAML frontmatter.
#[allow(clippy::too_many_arguments)]
pub fn render_card_markdown(
    card_id: &str,
    shelf_name: &str,
    item: &ExtractedItem,
    enriched: &EnrichedMetadata,
    cover_rel_path: Option<&str>,
    raw_transcript: Option<&str>,
    include_transcript_callout: bool,
    created_at: DateTime<Utc>,
) -> String {
    let final_title = enriched
        .title
        .as_deref()
        .filter(|t| !t.trim().is_empty())
        .unwrap_or(&item.title);
    let final_summary = if !item.summary.trim().is_empty() {
        item.summary.as_str()
    } else {
        enriched.description.as_deref().unwrap_or("")
    };
    let final_author = item
        .author_or_creator
        .as_deref()
        .or(enriched.author_or_creator.as_deref())
        .unwrap_or("");
    let final_year = item.year.or(enriched.year);
    let final_url = item
        .source_url
        .as_deref()
        .or(enriched.source_url.as_deref())
        .unwrap_or("");
    let cover = cover_rel_path.unwrap_or("");
    let date_str = created_at.format("%Y-%m-%d").to_string();

    let mut out = String::new();
    out.push_str("---\n");
    out.push_str(&format!("id: {}\n", yaml_quote(card_id)));
    out.push_str(&format!("title: {}\n", yaml_quote(final_title)));
    out.push_str(&format!("shelf: {}\n", yaml_quote(shelf_name)));
    out.push_str(&format!("type: {}\n", yaml_quote(&item.item_type)));
    out.push_str(&format!("status: {}\n", yaml_quote(&item.status)));
    out.push_str(&format!("created: {date_str}\n"));
    out.push_str(&format!("source_url: {}\n", yaml_quote(final_url)));
    out.push_str(&format!("cover: {}\n", yaml_quote(cover)));
    if !final_author.is_empty() {
        out.push_str(&format!("author_or_creator: {}\n", yaml_quote(final_author)));
    }
    if let Some(year) = final_year {
        out.push_str(&format!("year: {year}\n"));
    }
    if !final_summary.is_empty() {
        out.push_str(&format!("summary: {}\n", yaml_quote(final_summary)));
    }
    if item.tags.is_empty() {
        out.push_str("tags: []\n");
    } else {
        out.push_str("tags:\n");
        for tag in &item.tags {
            out.push_str(&format!("  - {}\n", yaml_quote(tag)));
        }
    }
    out.push_str("aliases: []\n");
    out.push_str("---\n\n");

    out.push_str(&format!("# {final_title}\n\n"));

    if !cover.is_empty() {
        out.push_str(&format!("![[{cover}|300]]\n\n"));
    }

    if !final_summary.is_empty() {
        out.push_str(&format!("> [!abstract] Кратко\n> {final_summary}\n\n"));
    }

    let mut meta_bits = Vec::new();
    if !final_author.is_empty() {
        meta_bits.push(format!("**Автор:** {final_author}"));
    }
    if let Some(year) = final_year {
        meta_bits.push(format!("**Год:** {year}"));
    }
    if !final_url.is_empty() {
        meta_bits.push(format!("**Источник:** [Открыть ссылку]({final_url})"));
    }
    if !meta_bits.is_empty() {
        out.push_str(&meta_bits.join(" · "));
        out.push_str("\n\n");
    }

    if !item.body_markdown.trim().is_empty() {
        out.push_str(item.body_markdown.trim());
        out.push_str("\n\n");
    }

    if include_transcript_callout {
        if let Some(raw) = raw_transcript.filter(|t| !t.trim().is_empty()) {
            out.push_str("> [!quote]- Исходная расшифровка\n");
            for line in raw.trim().lines() {
                if line.trim().is_empty() {
                    out.push_str(">\n");
                } else {
                    out.push_str(&format!("> {line}\n"));
                }
            }
        }
    }

    out
}

/// Update only the `shelf:` line inside an existing card's YAML frontmatter.
pub fn replace_frontmatter_shelf(markdown: &str, new_shelf: &str) -> String {
    if !markdown.starts_with("---\n") {
        return markdown.to_string();
    }
    let Some(end_offset) = markdown[4..].find("\n---") else {
        return markdown.to_string();
    };
    let fm_end = 4 + end_offset;
    let fm = &markdown[4..fm_end];
    let rest = &markdown[fm_end..];

    let mut updated = false;
    let mut new_lines = Vec::new();
    for line in fm.lines() {
        if line.starts_with("shelf:") {
            new_lines.push(format!("shelf: {}", yaml_quote(new_shelf)));
            updated = true;
        } else {
            new_lines.push(line.to_string());
        }
    }
    if !updated {
        new_lines.push(format!("shelf: {}", yaml_quote(new_shelf)));
    }

    format!("---\n{}{}", new_lines.join("\n"), rest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_windows_unsafe_and_reserved_names() {
        assert_eq!(sanitize_filename("Dune: Part Two? / 2024."), "Dune Part Two 2024");
        assert_eq!(sanitize_filename("CON"), "_CON");
        assert_eq!(sanitize_filename("   ...  "), "Заметка");
    }

    #[test]
    fn renders_diary_with_collapsed_transcript_callout() {
        let item = ExtractedItem {
            title: "Мысль про фокус".into(),
            shelf: "Дневник".into(),
            create_new_shelf: false,
            item_type: "diary".into(),
            status: "записано".into(),
            summary: "Уменьшить переключения контекста.".into(),
            body_markdown: "- Работать блоками по 50 минут.".into(),
            tags: vec!["продуктивность".into()],
            source_url: None,
            author_or_creator: None,
            year: None,
            is_diary: true,
        };
        let md = render_card_markdown(
            "abc12345",
            "Дневник",
            &item,
            &EnrichedMetadata::default(),
            None,
            Some("Ну короче надо работать блоками по 50 минут."),
            true,
            Utc::now(),
        );
        assert!(md.contains("shelf: \"Дневник\""));
        assert!(md.contains("> [!quote]- Исходная расшифровка"));
        assert!(md.contains("> Ну короче надо работать блоками по 50 минут."));
    }

    #[test]
    fn updates_frontmatter_shelf_in_place() {
        let input = "---\nid: \"1\"\nshelf: \"Дневник\"\ntitle: \"Тест\"\n---\n\n# Тест\n";
        let output = replace_frontmatter_shelf(input, "Статьи");
        assert!(output.contains("shelf: \"Статьи\""));
        assert!(output.contains("# Тест"));
    }
}
