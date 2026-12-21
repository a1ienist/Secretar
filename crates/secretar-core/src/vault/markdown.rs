use crate::config::AppLanguage;
use crate::domain::EnrichedMetadata;
use chrono::{DateTime, Local, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Utc};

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
    pub highlights_markdown: String,
    pub related_links: Vec<String>,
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
    pub created_has_time: bool,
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
    pub highlights_markdown: String,
    pub related_links: Vec<String>,
    pub transcripts: Vec<String>,
}

/// Render a clean Wikipedia-style Obsidian Flavored Markdown card with Infobox callout.
pub fn render_card_markdown(data: &CardRenderData) -> String {
    let is_en = data.lang == AppLanguage::En;
    let local_created = data.created.with_timezone(&Local);
    let created_str = local_created.format("%Y-%m-%d").to_string();
    let created_time_str = local_created.format("%H:%M").to_string();
    let created_at_str = local_created.format("%Y-%m-%dT%H:%M:%S").to_string();
    let display_date = if is_en {
        local_created.format("%Y-%m-%d %H:%M").to_string()
    } else {
        local_created.format("%d.%m.%Y, %H:%M").to_string()
    };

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
    out.push_str(&format!("created_time: {}\n", yaml_quote(&created_time_str)));
    out.push_str(&format!("created_at: {created_at_str}\n"));
    if let Some(updated) = data.updated {
        out.push_str(&format!(
            "updated: {}\n",
            updated.with_timezone(&Local).format("%Y-%m-%d")
        ));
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
    let lbl_date = if is_en { "Date" } else { "Дата" };
    out.push_str(&format!("> - **{lbl_date}:** {display_date}\n"));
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
        let label = if lower_shelf.contains("аниме")
            || lower_shelf.contains("anime")
            || data.item_type == "anime"
        {
            if is_en { "Studio" } else { "Студия" }
        } else if lower_shelf.contains("фильм")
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

    if !data.highlights_markdown.trim().is_empty() {
        let heading = if is_en {
            "## My Highlights"
        } else {
            "## Мои отметки"
        };
        out.push_str(heading);
        out.push_str("\n\n");
        out.push_str(data.highlights_markdown.trim());
        out.push_str("\n\n");
    }

    if !data.related_links.is_empty() {
        let heading = if is_en {
            "## Related Notes"
        } else {
            "## Связанные заметки"
        };
        out.push_str(heading);
        out.push_str("\n\n");
        for link in &data.related_links {
            out.push_str(&format!("- {link}\n"));
        }
        out.push('\n');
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
    } else if lower.contains("shikimori.one") {
        "Shikimori"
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

pub fn is_completed_status(status: &str) -> bool {
    let lower = status.trim().to_lowercase();
    matches!(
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
    )
}

pub fn status_emoji(status: &str) -> &'static str {
    let lower = status.trim().to_lowercase();
    if is_completed_status(&lower) {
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

    data.highlights_markdown = extract_section(body, "## Мои отметки")
        .or_else(|| extract_section(body, "## Цитаты и заметки"))
        .or_else(|| extract_section(body, "## My Highlights"))
        .or_else(|| extract_section(body, "## Highlights & Notes"))
        .unwrap_or_default();

    if let Some(rel_sec) = extract_section(body, "## Связанные заметки")
        .or_else(|| extract_section(body, "## Related Notes"))
    {
        for line in rel_sec.lines() {
            let trimmed = line.trim();
            if let Some(item) = trimmed.strip_prefix("- ") {
                let link = item.trim();
                if link.starts_with("[[") && link.ends_with("]]") {
                    data.related_links.push(link.to_string());
                }
            }
        }
    }

    data
}

fn parse_frontmatter(fm: &str, data: &mut ExistingCardData) {
    let mut current_list: Option<&str> = None;
    let mut parsed_date: Option<NaiveDate> = None;
    let mut parsed_time: Option<NaiveTime> = None;
    let mut parsed_full_dt: Option<DateTime<Utc>> = None;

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
            "created_at" => {
                let raw_dt = unquote_yaml(val);
                if let Ok(dt) = DateTime::parse_from_rfc3339(&raw_dt) {
                    parsed_full_dt = Some(dt.with_timezone(&Utc));
                } else if let Ok(naive) = NaiveDateTime::parse_from_str(&raw_dt, "%Y-%m-%dT%H:%M:%S")
                {
                    let resolved = Local
                        .from_local_datetime(&naive)
                        .single()
                        .map(|d| d.with_timezone(&Utc))
                        .unwrap_or_else(|| DateTime::<Utc>::from_naive_utc_and_offset(naive, Utc));
                    parsed_full_dt = Some(resolved);
                }
            }
            "created_time" => {
                let raw_t = unquote_yaml(val);
                parsed_time = NaiveTime::parse_from_str(&raw_t, "%H:%M")
                    .or_else(|_| NaiveTime::parse_from_str(&raw_t, "%H:%M:%S"))
                    .ok();
            }
            "created" => {
                let raw_d = unquote_yaml(val);
                if let Ok(date) = NaiveDate::parse_from_str(&raw_d, "%Y-%m-%d") {
                    parsed_date = Some(date);
                }
            }
            "source_url" => data.source_url = non_empty(unquote_yaml(val)),
            "cover" => {
                let raw = unquote_yaml(val);
                let cleaned = raw
                    .trim()
                    .strip_prefix("[[")
                    .and_then(|s| s.strip_suffix("]]"))
                    .map(|inner| inner.split('|').next().unwrap_or(inner).trim())
                    .unwrap_or(raw.trim());
                data.cover_rel_path = non_empty(cleaned.to_string());
            }
            "file" => data.attachment_rel_path = non_empty(unquote_yaml(val)),
            "author_or_creator" => data.author_or_creator = non_empty(unquote_yaml(val)),
            "year" => data.year = val.parse::<u16>().ok(),
            "summary" => data.summary = non_empty(unquote_yaml(val)),
            "tags" if val.is_empty() => current_list = Some("tags"),
            "aliases" if val.is_empty() => current_list = Some("aliases"),
            _ => {}
        }
    }

    let zero_time = NaiveTime::from_hms_opt(0, 0, 0).unwrap();
    let has_real_full_dt = parsed_full_dt
        .map(|dt| dt.with_timezone(&Local).time() != zero_time)
        .unwrap_or(false);
    let has_real_time = parsed_time.map(|t| t != zero_time).unwrap_or(false);
    data.created_has_time = has_real_full_dt || has_real_time;

    data.created = parsed_full_dt.or_else(|| {
        let date = parsed_date?;
        let time = parsed_time.unwrap_or(zero_time);
        let naive = NaiveDateTime::new(date, time);
        Some(
            Local
                .from_local_datetime(&naive)
                .single()
                .map(|d| d.with_timezone(&Utc))
                .unwrap_or_else(|| DateTime::<Utc>::from_naive_utc_and_offset(naive, Utc)),
        )
    });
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

/// Surgically remove any `## Связанные заметки` / `## Related Notes` section (for clean link scanning).
pub fn strip_related_links_section(markdown: &str) -> String {
    let normalized = markdown.replace("\r\n", "\n");
    let Some((start, end)) = find_related_links_span(&normalized) else {
        return normalized;
    };
    let before = normalized[..start].trim_end();
    let after = normalized[end..].trim_start();
    if before.is_empty() {
        after.to_string()
    } else if after.is_empty() {
        format!("{before}\n")
    } else {
        format!("{before}\n\n{after}")
    }
}

/// Surgically replace, insert, or remove the `## Связанные заметки` / `## Related Notes` section
/// without touching any other part of the Markdown card (preserving legacy cards intact).
pub fn replace_related_links_section(
    markdown: &str,
    links: &[String],
    default_lang: AppLanguage,
) -> String {
    let normalized = markdown.replace("\r\n", "\n");
    let heading = if normalized.contains("## Related Notes") {
        "## Related Notes"
    } else if normalized.contains("## Связанные заметки") {
        "## Связанные заметки"
    } else if normalized.contains("> [!info] Card")
        || (default_lang == AppLanguage::En && !normalized.contains("> [!info] Карточка"))
    {
        "## Related Notes"
    } else {
        "## Связанные заметки"
    };

    let base = strip_related_links_section(&normalized);
    if links.is_empty() {
        return base;
    }

    let mut block = format!("{heading}\n\n");
    for link in links {
        block.push_str(&format!("- {link}\n"));
    }

    if let Some(quote_pos) = base
        .find("> [!quote]- Исходная расшифровка")
        .or_else(|| base.find("> [!quote]- Original Transcript"))
    {
        let before = base[..quote_pos].trim_end();
        let after = base[quote_pos..].trim_start();
        format!("{before}\n\n{block}\n{after}")
    } else {
        format!("{}\n\n{block}", base.trim_end())
    }
}

fn find_related_links_span(text: &str) -> Option<(usize, usize)> {
    let start = text
        .find("\n## Связанные заметки")
        .map(|i| i + 1)
        .or_else(|| text.find("\n## Related Notes").map(|i| i + 1))
        .or_else(|| {
            if text.starts_with("## Связанные заметки") || text.starts_with("## Related Notes") {
                Some(0)
            } else {
                None
            }
        })?;
    let after_start = &text[start..];
    let after_first_line = after_start.find('\n').map(|i| i + 1).unwrap_or(after_start.len());
    let rest = &after_start[after_first_line..];
    let rel_end = rest
        .find("\n## ")
        .or_else(|| rest.find("\n> [!quote]-"))
        .map(|i| after_first_line + i)
        .unwrap_or(after_start.len());
    Some((start, start + rel_end))
}

/// Rewrite `[[old_target|...]]` wikilinks to `[[new_target|title]]` after moving a card.
/// Returns `Some(updated)` only when the file actually changed.
pub fn update_wikilink_target(
    markdown: &str,
    old_target: &str,
    new_target: &str,
    title: &str,
) -> Option<String> {
    let needle = format!("[[{old_target}|");
    let bare = format!("[[{old_target}]]");
    if !markdown.contains(&needle) && !markdown.contains(&bare) {
        return None;
    }

    let mut out = String::with_capacity(markdown.len() + 16);
    let mut changed = false;
    let mut rest = markdown;
    while let Some(pos) = rest.find(&needle) {
        out.push_str(&rest[..pos]);
        let after = &rest[pos + needle.len()..];
        if let Some(close) = after.find("]]") {
            let label = &after[..close];
            let final_label = if label.is_empty() { title } else { label };
            out.push_str(&format!("[[{new_target}|{final_label}]]"));
            rest = &after[close + 2..];
            changed = true;
        } else {
            out.push_str(&needle);
            rest = after;
        }
    }
    out.push_str(rest);

    if out.contains(&bare) {
        out = out.replace(&bare, &format!("[[{new_target}|{title}]]"));
        changed = true;
    }

    if changed { Some(out) } else { None }
}

/// Remove dead `- [[old_target|...]]` entries after deleting a card.
/// Drops the entire `## Связанные заметки` / `## Related Notes` section if it becomes empty.
pub fn remove_wikilink_target(markdown: &str, old_target: &str) -> Option<String> {
    let needle_pipe = format!("[[{old_target}|");
    let needle_bare = format!("[[{old_target}]]");
    if !markdown.contains(&needle_pipe) && !markdown.contains(&needle_bare) {
        return None;
    }

    let normalized = markdown.replace("\r\n", "\n");
    let filtered_lines: Vec<&str> = normalized
        .lines()
        .filter(|line| {
            let trimmed = line.trim();
            !(trimmed.starts_with("- ")
                && (trimmed.contains(&needle_pipe) || trimmed.contains(&needle_bare)))
        })
        .collect();
    let mut result = filtered_lines.join("\n");
    if normalized.ends_with('\n') {
        result.push('\n');
    }

    // If related notes section is now empty, strip the dangling header.
    let parsed = parse_existing_card_sections(&result);
    if parsed.related_links.is_empty()
        && (result.contains("## Связанные заметки") || result.contains("## Related Notes"))
    {
        result = strip_related_links_section(&result);
    }

    Some(result)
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
            highlights_markdown: "> [!note] Chapter 1 · 2026-12-20\n> «Rollo Tomassi.»\n>\n> **Note:** Key motif.".into(),
            related_links: vec!["[[Книги/Джеймс Эллрой|Джеймс Эллрой]]".into()],
            transcripts: vec!["Rate LA Confidential 10".into()],
            is_diary: false,
        };

        let md = render_card_markdown(&data);
        assert!(md.contains("created_time: \""));
        assert!(md.contains("created_at: "));
        assert!(md.contains("> [!info] Card"));
        assert!(md.contains("> - **Date:** "));
        assert!(md.contains("> - **Rating:** ⭐️ 10 / 10"));
        assert!(md.contains("## Description"));
        assert!(md.contains("## My Notes"));
        assert!(md.contains("## My Highlights"));
        assert!(md.contains("Rollo Tomassi."));
        assert!(md.contains("## Related Notes"));
        assert!(md.contains("> [!quote]- Original Transcript"));

        let parsed = parse_existing_card_sections(&md);
        assert_eq!(parsed.rating, Some(10.0));
        assert!(parsed.created.is_some());
        assert_eq!(
            parsed.created.unwrap().timestamp(),
            data.created.timestamp()
        );
        assert_eq!(parsed.user_notes, "Great noir.");
        assert!(parsed.highlights_markdown.contains("Key motif."));
        assert_eq!(parsed.transcripts.len(), 1);
        assert_eq!(
            parsed.related_links,
            vec!["[[Книги/Джеймс Эллрой|Джеймс Эллрой]]"]
        );
    }

    #[test]
    fn surgical_related_links_replace_move_and_delete() {
        let base = "---\nid: \"1\"\ntitle: \"A\"\n---\n\n# A\n\n> [!info] Карточка\n\n## Описание\nТекст.\n\n> [!quote]- Исходная расшифровка\n> Оригинал\n";
        let linked = replace_related_links_section(
            base,
            &["[[Фильмы/LA Confidential|LA Confidential]]".to_string()],
            AppLanguage::Ru,
        );
        assert!(linked.contains("## Связанные заметки"));
        assert!(linked.contains("- [[Фильмы/LA Confidential|LA Confidential]]"));
        assert!(linked.contains("> [!quote]- Исходная расшифровка"));
        assert!(
            linked.find("## Связанные заметки").unwrap()
                < linked.find("> [!quote]- Исходная расшифровка").unwrap()
        );

        let moved = update_wikilink_target(
            &linked,
            "Фильмы/LA Confidential",
            "Книги/LA Confidential",
            "LA Confidential",
        )
        .expect("updated target");
        assert!(moved.contains("[[Книги/LA Confidential|LA Confidential]]"));

        let removed =
            remove_wikilink_target(&moved, "Книги/LA Confidential").expect("removed link");
        assert!(!removed.contains("LA Confidential"));
        assert!(!removed.contains("## Связанные заметки"));
        assert!(removed.contains("> [!quote]- Исходная расшифровка"));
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
