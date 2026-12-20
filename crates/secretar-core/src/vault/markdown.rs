use crate::config::AppLanguage;
use crate::domain::EnrichedMetadata;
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

    let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    cleaned = collapsed
        .trim_matches(|c: char| c == '.' || c == ' ')
        .to_string();

    if cleaned.is_empty() {
        cleaned = "Note".to_string();
    }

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

/// Format a 1..=10 rating cleanly (`10`, `8.5`).
pub fn format_rating(rating: f32) -> String {
    let rounded = (rating * 10.0).round() / 10.0;
    if (rounded.fract()).abs() < f32::EPSILON {
        format!("{}", rounded as i32)
    } else {
        format!("{rounded:.1}")
    }
}

/// Escape a string as a double-quoted YAML scalar.
pub fn yaml_quote(s: &str) -> String {
    let escaped = s
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace(['\r', '\n'], " ");
    format!("\"{escaped}\"")
}

/// All fields needed to render a Wikipedia-style Obsidian card.
#[derive(Debug, Clone)]
pub struct CardRenderData {
    pub lang: AppLanguage,
    pub id: String,
    pub title: String,
    pub shelf: String,
    pub item_type: String,
    pub status: String,
    pub rating: Option<f32>,
    pub created: DateTime<Utc>,
    pub updated: Option<DateTime<Utc>>,
    pub source_url: String,
    pub cover_rel_path: String,
    pub attachment_rel_path: String,
    pub author_or_creator: String,
    pub year: Option<u16>,
    pub summary: String,
    pub short_description: String,
    pub description_body: String,
    pub user_notes: String,
    pub tags: Vec<String>,
    pub aliases: Vec<String>,
    pub transcripts: Vec<String>,
    pub is_diary: bool,
}

/// Parsed content of an existing Markdown card for lossless in-place updates.
#[derive(Debug, Clone, Default)]
pub struct ExistingCardData {
    pub title: Option<String>,
    pub shelf: Option<String>,
    pub item_type: Option<String>,
    pub status: Option<String>,
    pub rating: Option<f32>,
    pub created: Option<DateTime<Utc>>,
    pub source_url: Option<String>,
    pub cover_rel_path: Option<String>,
    pub attachment_rel_path: Option<String>,
    pub author_or_creator: Option<String>,
    pub year: Option<u16>,
    pub summary: Option<String>,
    pub tags: Vec<String>,
    pub aliases: Vec<String>,
    pub description_body: String,
    pub user_notes: String,
    pub transcripts: Vec<String>,
}

/// Render a clean Wikipedia-style Obsidian Flavored Markdown card with Infobox callout.
pub fn render_card_markdown(data: &CardRenderData) -> String {
    let is_en = data.lang == AppLanguage::En;
    let created_str = data.created.format("%Y-%m-%d").to_string();

    let mut out = String::new();
    out.push_str("---\n");
    out.push_str(&format!("id: {}\n", yaml_quote(&data.id)));
    out.push_str(&format!("title: {}\n", yaml_quote(&data.title)));
    out.push_str(&format!("shelf: {}\n", yaml_quote(&data.shelf)));
    out.push_str(&format!("type: {}\n", yaml_quote(&data.item_type)));
    out.push_str(&format!("status: {}\n", yaml_quote(&data.status)));
    if let Some(rating) = data.rating {
        out.push_str(&format!("rating: {}\n", format_rating(rating)));
    }
    out.push_str(&format!("created: {created_str}\n"));
    if let Some(updated) = data.updated {
        out.push_str(&format!("updated: {}\n", updated.format("%Y-%m-%d")));
    }
    out.push_str(&format!("source_url: {}\n", yaml_quote(&data.source_url)));
    out.push_str(&format!("cover: {}\n", yaml_quote(&data.cover_rel_path)));
    if !data.attachment_rel_path.is_empty() {
        out.push_str(&format!(
            "file: {}\n",
            yaml_quote(&data.attachment_rel_path)
        ));
    }
    if !data.author_or_creator.is_empty() {
        out.push_str(&format!(
            "author_or_creator: {}\n",
            yaml_quote(&data.author_or_creator)
        ));
    }
    if let Some(year) = data.year {
        out.push_str(&format!("year: {year}\n"));
    }
    if !data.summary.is_empty() {
        out.push_str(&format!("summary: {}\n", yaml_quote(&data.summary)));
    }
    if data.tags.is_empty() {
        out.push_str("tags: []\n");
    } else {
        out.push_str("tags:\n");
        for tag in &data.tags {
            out.push_str(&format!("  - {}\n", yaml_quote(tag)));
        }
    }
    if data.aliases.is_empty() {
        out.push_str("aliases: []\n");
    } else {
        out.push_str("aliases:\n");
        for alias in &data.aliases {
            out.push_str(&format!("  - {}\n", yaml_quote(alias)));
        }
    }
    out.push_str("---\n\n");

    out.push_str(&format!("# {}\n\n", data.title));

    if !data.cover_rel_path.is_empty() {
        out.push_str(&format!("![[{}|280]]\n\n", data.cover_rel_path));
    }

    let (infobox_title, lbl_shelf, lbl_status, lbl_rating, lbl_year, lbl_summary, lbl_source) =
        if is_en {
            (
                "Card", "Shelf", "Status", "Rating", "Year", "Summary", "Source",
            )
        } else {
            (
                "Карточка",
                "Полка",
                "Статус",
                "Оценка",
                "Год",
                "Кратко",
                "Источник",
            )
        };

    out.push_str(&format!("> [!info] {infobox_title}\n"));
    out.push_str(&format!("> - **{lbl_shelf}:** {}\n", data.shelf));
    let status_icon = status_emoji(&data.status);
    out.push_str(&format!(
        "> - **{lbl_status}:** {status_icon} {}\n",
        data.status
    ));
    if let Some(rating) = data.rating {
        out.push_str(&format!(
            "> - **{lbl_rating}:** ⭐️ {} / 10\n",
            format_rating(rating)
        ));
    }
    if let Some(year) = data.year {
        out.push_str(&format!("> - **{lbl_year}:** {year}\n"));
    }
    if !data.author_or_creator.is_empty() {
        let lower_shelf = data.shelf.to_lowercase();
        let label = if lower_shelf.contains("фильм")
            || lower_shelf.contains("movie")
            || data.item_type == "movie"
        {
            if is_en { "Director" } else { "Режиссёр" }
        } else if lower_shelf.contains("книг")
            || lower_shelf.contains("book")
            || data.item_type == "book"
        {
            if is_en { "Author" } else { "Автор" }
        } else if is_en {
            "Author / Channel"
        } else {
            "Автор / Канал"
        };
        out.push_str(&format!("> - **{label}:** {}\n", data.author_or_creator));
    }
    if !data.short_description.is_empty() {
        out.push_str(&format!(
            "> - **{lbl_summary}:** {}\n",
            data.short_description
        ));
    }
    if !data.source_url.is_empty() {
        let link_label = source_label(&data.source_url, is_en);
        out.push_str(&format!(
            "> - **{lbl_source}:** [{link_label}]({})\n",
            data.source_url
        ));
    }
    if !data.attachment_rel_path.is_empty() {
        let file_label = if is_en { "File" } else { "Файл" };
        out.push_str(&format!(
            "> - **{file_label}:** [[{}]]\n",
            data.attachment_rel_path
        ));
    }
    out.push('\n');

    if !data.is_diary && !data.description_body.trim().is_empty() {
        let desc_heading = if is_en {
            "## Description"
        } else {
            "## Описание"
        };
        out.push_str(&format!("{desc_heading}\n\n"));
        out.push_str(data.description_body.trim());
        out.push_str("\n\n");
    }

    if !data.user_notes.trim().is_empty() {
        let heading = match (data.is_diary, is_en) {
            (true, true) => "## Note",
            (true, false) => "## Заметка",
            (false, true) => "## My Notes",
            (false, false) => "## Мои заметки",
        };
        out.push_str(heading);
        out.push_str("\n\n");
        out.push_str(data.user_notes.trim());
        out.push_str("\n\n");
    }

    if !data.transcripts.is_empty() {
        let t_heading = if is_en {
            "Original Transcript"
        } else {
            "Исходная расшифровка"
        };
        out.push_str(&format!("> [!quote]- {t_heading}\n"));
        for (idx, transcript) in data.transcripts.iter().enumerate() {
            if idx > 0 {
                out.push_str(">\n> ---\n>\n");
            }
            for line in transcript.trim().lines() {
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

fn source_label(url: &str, is_en: bool) -> &'static str {
    let lower = url.to_lowercase();
    if lower.contains("wikipedia.org") {
        "Wikipedia"
    } else if lower.contains("cyberleninka.ru") {
        "CyberLeninka"
    } else if lower.contains("openalex.org") {
        "OpenAlex"
    } else if lower.contains("doaj.org") {
        "DOAJ"
    } else if lower.contains("doi.org") {
        "DOI"
    } else if is_en {
        "Open link"
    } else {
        "Открыть ссылку"
    }
}

pub fn status_emoji(status: &str) -> &'static str {
    let lower = status.trim().to_lowercase();
    if matches!(
        lower.as_str(),
        "просмотрено"
            | "прочитано"
            | "готово"
            | "оценено"
            | "завершено"
            | "watched"
            | "read"
            | "done"
            | "rated"
            | "completed"
    ) {
        "✅"
    } else if lower.contains("запис") || lower == "recorded" {
        "📝"
    } else {
        "📌"
    }
}

/// Extract existing frontmatter fields, sections, and collapsed transcript (RU & EN headings).
pub fn parse_existing_card_sections(markdown: &str) -> ExistingCardData {
    let mut data = ExistingCardData::default();
    let normalized = markdown.replace("\r\n", "\n");

    let body = if let Some(after_open) = normalized.strip_prefix("---\n") {
        if let Some(fm_end) = after_open.find("\n---") {
            let fm = &after_open[..fm_end];
            parse_frontmatter(fm, &mut data);
            after_open[fm_end + 4..].trim_start_matches('\n')
        } else {
            normalized.as_str()
        }
    } else {
        normalized.as_str()
    };

    if let Some(pos) = body
        .find("> [!quote]- Исходная расшифровка")
        .or_else(|| body.find("> [!quote]- Original Transcript"))
    {
        let after_header = &body[pos..];
        let mut lines = after_header.lines();
        let _ = lines.next();
        let mut chunk = Vec::new();
        for line in lines {
            if let Some(stripped) = line.strip_prefix("> ") {
                if stripped.trim() == "---" {
                    let joined = chunk.join("\n").trim().to_string();
                    if !joined.is_empty() {
                        data.transcripts.push(joined);
                    }
                    chunk.clear();
                } else {
                    chunk.push(stripped);
                }
            } else if line.trim() == ">" {
                chunk.push("");
            } else {
                break;
            }
        }
        let joined = chunk.join("\n").trim().to_string();
        if !joined.is_empty() {
            data.transcripts.push(joined);
        }
    }

    data.description_body = extract_section(body, "## Описание")
        .or_else(|| extract_section(body, "## Description"))
        .unwrap_or_default();
    data.user_notes = extract_section(body, "## Мои заметки")
        .or_else(|| extract_section(body, "## My Notes"))
        .or_else(|| extract_section(body, "## Заметка"))
        .or_else(|| extract_section(body, "## Note"))
        .unwrap_or_default();

    data
}

fn parse_frontmatter(fm: &str, data: &mut ExistingCardData) {
    let mut current_list: Option<&str> = None;

    for line in fm.lines() {
        let trimmed = line.trim();
        if let Some(item) = trimmed.strip_prefix("- ") {
            let val = unquote_yaml(item.trim());
            if !val.is_empty() {
                match current_list {
                    Some("tags") => data.tags.push(val),
                    Some("aliases") => data.aliases.push(val),
                    _ => {}
                }
            }
            continue;
        }

        current_list = None;
        let Some((key, raw_val)) = line.split_once(':') else {
            continue;
        };
        let key = key.trim();
        let val = raw_val.trim();
        match key {
            "title" => data.title = non_empty(unquote_yaml(val)),
            "shelf" => data.shelf = non_empty(unquote_yaml(val)),
            "type" => data.item_type = non_empty(unquote_yaml(val)),
            "status" => data.status = non_empty(unquote_yaml(val)),
            "rating" => data.rating = val.parse::<f32>().ok(),
            "created" => {
                if let Ok(date) = chrono::NaiveDate::parse_from_str(val, "%Y-%m-%d") {
                    data.created = date
                        .and_hms_opt(0, 0, 0)
                        .map(|dt| DateTime::<Utc>::from_naive_utc_and_offset(dt, Utc));
                }
            }
            "source_url" => data.source_url = non_empty(unquote_yaml(val)),
            "cover" => data.cover_rel_path = non_empty(unquote_yaml(val)),
            "file" => data.attachment_rel_path = non_empty(unquote_yaml(val)),
            "author_or_creator" => data.author_or_creator = non_empty(unquote_yaml(val)),
            "year" => data.year = val.parse::<u16>().ok(),
            "summary" => data.summary = non_empty(unquote_yaml(val)),
            "tags" if val.is_empty() => current_list = Some("tags"),
            "aliases" if val.is_empty() => current_list = Some("aliases"),
            _ => {}
        }
    }
}

fn unquote_yaml(s: &str) -> String {
    let trimmed = s.trim();
    if let Some(inner) = trimmed
        .strip_prefix('"')
        .and_then(|r| r.strip_suffix('"'))
    {
        inner.replace("\\\"", "\"").replace("\\\\", "\\")
    } else if let Some(inner) = trimmed
        .strip_prefix('\'')
        .and_then(|r| r.strip_suffix('\''))
    {
        inner.to_string()
    } else {
        trimmed.to_string()
    }
}

fn non_empty(s: String) -> Option<String> {
    if s.trim().is_empty() {
        None
    } else {
        Some(s)
    }
}

fn extract_section(body: &str, heading: &str) -> Option<String> {
    let start = body.find(heading)?;
    let after_heading = &body[start + heading.len()..];
    let after_newline = after_heading.strip_prefix('\n').unwrap_or(after_heading);
    let end = after_newline
        .find("\n## ")
        .or_else(|| after_newline.find("\n> [!quote]-"))
        .unwrap_or(after_newline.len());
    let text = after_newline[..end].trim();
    if text.is_empty() {
        None
    } else {
        Some(text.to_string())
    }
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

/// Helper to pick the best encyclopedic description string when creating/updating a card.
pub fn pick_description(
    enriched: &EnrichedMetadata,
    item_summary: &str,
    item_body: &str,
    existing_desc: &str,
) -> String {
    if let Some(extract) = enriched.extract.as_deref().filter(|s| !s.trim().is_empty()) {
        return extract.trim().to_string();
    }
    if !existing_desc.trim().is_empty() {
        return existing_desc.trim().to_string();
    }
    if !item_body.trim().is_empty() && !item_body.contains('|') {
        return item_body.trim().to_string();
    }
    item_summary.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_windows_unsafe_and_reserved_names() {
        assert_eq!(
            sanitize_filename("Dune: Part Two? / 2024."),
            "Dune Part Two 2024"
        );
        assert_eq!(sanitize_filename("CON"), "_CON");
        assert_eq!(sanitize_filename("   ...  "), "Note");
    }

    #[test]
    fn renders_english_card_and_parses_back() {
        let data = CardRenderData {
            lang: AppLanguage::En,
            id: "70bad41a".into(),
            title: "L.A. Confidential".into(),
            shelf: "Фильмы".into(),
            item_type: "movie".into(),
            status: "watched".into(),
            rating: Some(10.0),
            created: Utc::now(),
            updated: Some(Utc::now()),
            source_url: "https://en.wikipedia.org/wiki/L.A._Confidential_(film)".into(),
            cover_rel_path: "assets/la.jpg".into(),
            attachment_rel_path: String::new(),
            author_or_creator: "Curtis Hanson".into(),
            year: Some(1997),
            summary: "Neo-noir crime thriller.".into(),
            short_description: "1997 film directed by Curtis Hanson".into(),
            description_body: "L.A. Confidential is a 1997 neo-noir film.".into(),
            user_notes: "Great noir.".into(),
            tags: vec!["noir".into()],
            aliases: vec!["LA Confidential".into()],
            transcripts: vec!["Rate LA Confidential 10".into()],
            is_diary: false,
        };

        let md = render_card_markdown(&data);
        assert!(md.contains("> [!info] Card"));
        assert!(md.contains("> - **Rating:** ⭐️ 10 / 10"));
        assert!(md.contains("## Description"));
        assert!(md.contains("## My Notes"));
        assert!(md.contains("> [!quote]- Original Transcript"));

        let parsed = parse_existing_card_sections(&md);
        assert_eq!(parsed.rating, Some(10.0));
        assert_eq!(parsed.user_notes, "Great noir.");
        assert_eq!(parsed.transcripts.len(), 1);
    }

    #[test]
    fn updates_frontmatter_shelf_in_place() {
        let input = "---\nid: \"1\"\nshelf: \"Дневник\"\ntitle: \"Тест\"\n---\n\n# Тест\n";
        let output = replace_frontmatter_shelf(input, "Статьи");
        assert!(output.contains("shelf: \"Статьи\""));
        assert!(output.contains("# Тест"));
    }

    #[test]
    fn status_emoji_distinguishes_wishlist_from_completed() {
        assert_eq!(status_emoji("прочитать позже"), "📌");
        assert_eq!(status_emoji("хочу посмотреть"), "📌");
        assert_eq!(status_emoji("to watch"), "📌");
        assert_eq!(status_emoji("to read"), "📌");
        assert_eq!(status_emoji("прочитано"), "✅");
        assert_eq!(status_emoji("просмотрено"), "✅");
        assert_eq!(status_emoji("watched"), "✅");
        assert_eq!(status_emoji("read"), "✅");
        assert_eq!(status_emoji("записано"), "📝");
        assert_eq!(status_emoji("recorded"), "📝");
    }
}
