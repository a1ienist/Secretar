use crate::domain::{ExtractedItem, ExtractionBatch};
use crate::error::{CoreError, CoreResult};

/// Strip Qwen3-style `<think>...</think>` blocks and markdown code fences, then extract JSON.
pub fn clean_llm_json(raw: &str) -> String {
    let mut s = raw.trim().to_string();

    // Remove all `<think>...</think>` blocks (case-insensitive).
    loop {
        let lower = s.to_lowercase();
        let Some(start) = lower.find("<think>") else {
            break;
        };
        if let Some(rel_end) = lower[start..].find("</think>") {
            let end = start + rel_end + "</think>".len();
            s.replace_range(start..end, "");
        } else {
            // Unclosed think tag — drop trailing reasoning.
            s.truncate(start);
            break;
        }
    }

    let trimmed = s.trim();

    // Strip wrapping markdown code fence if present.
    let unfenced = if let Some(rest) = trimmed.strip_prefix("```") {
        let after_lang = rest
            .split_once('\n')
            .map(|(_, body)| body)
            .unwrap_or(rest);
        after_lang
            .trim()
            .strip_suffix("```")
            .unwrap_or(after_lang)
            .trim()
    } else {
        trimmed
    };

    // Extract outermost JSON object `{ ... }` if surrounded by extra prose.
    if let (Some(first), Some(last)) = (unfenced.find('{'), unfenced.rfind('}')) {
        if last >= first {
            return unfenced[first..=last].to_string();
        }
    }

    unfenced.to_string()
}

/// Parse an LLM response into a validated `ExtractionBatch`.
pub fn parse_extraction_batch(raw: &str) -> CoreResult<ExtractionBatch> {
    let cleaned = clean_llm_json(raw);
    let mut batch: ExtractionBatch = serde_json::from_str(&cleaned).map_err(|err| {
        CoreError::Llm(format!(
            "failed to parse JSON from LLM output: {err}; snippet={}",
            truncate_chars(&cleaned, 240)
        ))
    })?;

    batch.items.retain(|item| !item.title.trim().is_empty());
    if batch.items.is_empty() {
        return Err(CoreError::Llm("LLM returned an empty items list".to_string()));
    }

    for item in &mut batch.items {
        item.title = item.title.trim().to_string();
        item.shelf = item.shelf.trim().to_string();
        if item.shelf.is_empty() {
            item.shelf = "Дневник".to_string();
        }
        item.tags = item
            .tags
            .iter()
            .map(|t| normalize_tag(t))
            .filter(|t| !t.is_empty())
            .collect();
    }

    Ok(batch)
}

/// Safe fallback item so raw user input is NEVER lost if a small LLM emits invalid JSON.
pub fn fallback_diary_item(raw_text: &str) -> ExtractedItem {
    let trimmed = raw_text.trim();
    let title_source = trimmed
        .lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("Новая заметка");
    let title = truncate_chars(title_source.trim(), 60);
    let summary = truncate_chars(trimmed, 160);
    let source_url = extract_first_url(trimmed);

    ExtractedItem {
        title,
        shelf: "Дневник".to_string(),
        create_new_shelf: false,
        item_type: "diary".to_string(),
        status: "записано".to_string(),
        summary,
        body_markdown: trimmed.to_string(),
        tags: vec!["inbox".to_string()],
        source_url,
        author_or_creator: None,
        year: None,
        is_diary: true,
    }
}

/// Normalize a tag to valid Obsidian format (lowercase, no `#`, no whitespace).
pub fn normalize_tag(tag: &str) -> String {
    let cleaned: String = tag
        .trim()
        .trim_start_matches('#')
        .to_lowercase()
        .replace(' ', "-")
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '/'))
        .collect();
    // Obsidian rejects purely numeric tags like `#1984`.
    if cleaned.is_empty() || cleaned.chars().all(|c| c.is_ascii_digit()) {
        String::new()
    } else {
        cleaned
    }
}

pub fn extract_first_url(text: &str) -> Option<String> {
    text.split_whitespace().find_map(|token| {
        let trimmed = token.trim_matches(|c: char| {
            matches!(c, '(' | ')' | '[' | ']' | '<' | '>' | '"' | '\'' | ',' | ';')
        });
        let trimmed = trimmed.trim_end_matches('.');
        if trimmed.starts_with("https://") || trimmed.starts_with("http://") {
            Some(trimmed.to_string())
        } else {
            None
        }
    })
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    let mut chars = s.chars();
    let collected: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{collected}...")
    } else {
        collected
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_think_blocks_and_fences() {
        let raw = r##"<think>
Подумаю над категорией...
</think>
Вот результат:
```json
{
  "items": [
    {
      "title": "Интерстеллар",
      "shelf": "Фильмы",
      "create_new_shelf": false,
      "item_type": "movie",
      "status": "хочу посмотреть",
      "summary": "Научно-фантастический фильм о космосе.",
      "body_markdown": "Посмотреть вечером.",
      "tags": ["#Sci Fi", "1984", "космос"],
      "is_diary": false
    }
  ]
}
```
Готово!"##;

        let batch = parse_extraction_batch(raw).expect("valid batch");
        assert_eq!(batch.items.len(), 1);
        let item = &batch.items[0];
        assert_eq!(item.title, "Интерстеллар");
        assert_eq!(item.shelf, "Фильмы");
        assert_eq!(item.tags, vec!["sci-fi", "космос"]);
    }

    #[test]
    fn fallback_preserves_text_and_url() {
        let item = fallback_diary_item("Почитать позже https://example.com/post, очень интересно");
        assert_eq!(item.shelf, "Дневник");
        assert_eq!(item.source_url.as_deref(), Some("https://example.com/post"));
        assert!(item.is_diary);
    }
}
