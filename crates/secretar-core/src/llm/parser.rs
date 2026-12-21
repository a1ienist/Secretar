use crate::config::AppLanguage;
use crate::domain::{
    ArticleDigest, CardAction, ExtractedItem, ExtractionBatch, VaultQaLlmResponse,
};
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

/// Parse an LLM response into a validated `ExtractionBatch` and filter hallucinated URLs.
pub fn parse_extraction_batch(
    raw: &str,
    user_input: &str,
    lang: AppLanguage,
) -> CoreResult<ExtractionBatch> {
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

    let input_lower = user_input.to_lowercase();

    for item in &mut batch.items {
        item.title = item.title.trim().to_string();
        item.original_title = item
            .original_title
            .take()
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty() && !t.eq_ignore_ascii_case(&item.title));
        item.shelf = item.shelf.trim().to_string();
        if item.shelf.is_empty() {
            item.shelf = "Дневник".to_string();
        }
        item.target_card_id = item
            .target_card_id
            .take()
            .map(|id| id.trim().to_string())
            .filter(|id| !id.is_empty());

        item.search_query = item
            .search_query
            .take()
            .map(|q| q.trim().to_string())
            .filter(|q| !q.is_empty());

        // Validate rating range 0..=10 and round to 1 decimal place.
        item.rating = item
            .rating
            .filter(|r| r.is_finite() && (0.0..=10.0).contains(r))
            .map(|r| (r * 10.0).round() / 10.0);

        // Strip hallucinated URLs that never appeared in the user's message.
        item.source_url = item.source_url.take().and_then(|url| {
            let trimmed = url.trim().to_string();
            if trimmed.is_empty() {
                return None;
            }
            if url_appears_in_input(&trimmed, &input_lower) {
                Some(trimmed)
            } else {
                None
            }
        });

        item.user_notes = item
            .user_notes
            .take()
            .map(|n| n.trim().to_string())
            .filter(|n| !n.is_empty());

        // Auto-promote wishlist status when user provides a rating.
        if item.rating.is_some() {
            let promoted =
                promote_status_for_rating(&item.shelf, &item.item_type, &item.status, lang);
            if let Some(new_status) = promoted {
                item.status = new_status.to_string();
            }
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

fn url_appears_in_input(url: &str, input_lower: &str) -> bool {
    let url_lower = url.to_lowercase();
    if input_lower.contains(&url_lower) {
        return true;
    }
    let without_scheme = url_lower
        .strip_prefix("https://")
        .or_else(|| url_lower.strip_prefix("http://"))
        .unwrap_or(&url_lower);
    let host = without_scheme
        .split('/')
        .next()
        .unwrap_or("")
        .strip_prefix("www.")
        .unwrap_or(without_scheme.split('/').next().unwrap_or(""));
    !host.is_empty() && input_lower.contains(host)
}

fn promote_status_for_rating(
    shelf: &str,
    item_type: &str,
    current: &str,
    lang: AppLanguage,
) -> Option<&'static str> {
    let status_lower = current.trim().to_lowercase();
    let is_empty_or_wishlist = status_lower.is_empty()
        || status_lower.contains("хочу")
        || status_lower.contains("позже")
        || status_lower.contains("сохранено")
        || status_lower.contains("to watch")
        || status_lower.contains("watch later")
        || status_lower.contains("to read")
        || status_lower.contains("read later")
        || status_lower == "saved";
    if !is_empty_or_wishlist {
        return None;
    }

    let shelf_lower = shelf.to_lowercase();
    let type_lower = item_type.to_lowercase();
    if shelf_lower.contains("фильм")
        || shelf_lower.contains("аниме")
        || shelf_lower.contains("anime")
        || shelf_lower.contains("видео")
        || shelf_lower.contains("movie")
        || shelf_lower.contains("video")
        || type_lower == "movie"
        || type_lower == "anime"
        || type_lower == "video"
    {
        Some(match lang {
            AppLanguage::Ru => "просмотрено",
            AppLanguage::En => "watched",
        })
    } else if shelf_lower.contains("книг")
        || shelf_lower.contains("стат")
        || shelf_lower.contains("book")
        || shelf_lower.contains("article")
        || type_lower == "book"
        || type_lower == "article"
    {
        Some(match lang {
            AppLanguage::Ru => "прочитано",
            AppLanguage::En => "read",
        })
    } else {
        Some(match lang {
            AppLanguage::Ru => "оценено",
            AppLanguage::En => "rated",
        })
    }
}

/// Safe fallback item so raw user input is NEVER lost if a small LLM emits invalid JSON.
pub fn fallback_diary_item(raw_text: &str, lang: AppLanguage) -> ExtractedItem {
    let trimmed = raw_text.trim();
    let default_title = match lang {
        AppLanguage::Ru => "Новая заметка",
        AppLanguage::En => "New Note",
    };
    let status = match lang {
        AppLanguage::Ru => "записано",
        AppLanguage::En => "recorded",
    };
    let title_source = trimmed
        .lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or(default_title);
    let title = truncate_chars(title_source.trim(), 60);
    let summary = truncate_chars(trimmed, 160);
    let source_url = extract_first_url(trimmed);

    ExtractedItem {
        action: CardAction::Create,
        target_card_id: None,
        title,
        original_title: None,
        shelf: "Дневник".to_string(),
        create_new_shelf: false,
        item_type: "diary".to_string(),
        status: status.to_string(),
        rating: None,
        summary,
        body_markdown: trimmed.to_string(),
        user_notes: None,
        tags: vec!["inbox".to_string()],
        source_url,
        search_query: None,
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

/// Parse an LLM article-digest JSON response into a cleaned `ArticleDigest`.
pub fn parse_article_digest(raw: &str) -> CoreResult<ArticleDigest> {
    let cleaned = clean_llm_json(raw);
    let mut digest: ArticleDigest = serde_json::from_str(&cleaned).map_err(|err| {
        CoreError::Llm(format!(
            "failed to parse article digest JSON: {err}; snippet={}",
            truncate_chars(&cleaned, 240)
        ))
    })?;
    digest.summary = digest.summary.trim().to_string();
    digest.structured_markdown = digest.structured_markdown.trim().to_string();
    digest.key_points = digest
        .key_points
        .into_iter()
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty())
        .collect();
    digest.tags = digest
        .tags
        .into_iter()
        .map(|t| normalize_tag(&t))
        .filter(|t| !t.is_empty())
        .collect();
    if digest.summary.is_empty()
        && digest.key_points.is_empty()
        && digest.structured_markdown.is_empty()
    {
        return Err(CoreError::Llm("LLM returned an empty article digest".to_string()));
    }
    Ok(digest)
}

/// Parse an LLM Q&A JSON response, gracefully falling back to plain prose if JSON fails.
pub fn parse_qa_response(raw: &str) -> CoreResult<VaultQaLlmResponse> {
    let cleaned = clean_llm_json(raw);
    if let Ok(mut parsed) = serde_json::from_str::<VaultQaLlmResponse>(&cleaned) {
        parsed.answer = parsed.answer.trim().to_string();
        let mut deduped = Vec::new();
        for id in parsed.cited_card_ids {
            let trimmed = id.trim().to_string();
            if !trimmed.is_empty() && !deduped.iter().any(|existing: &String| existing == &trimmed)
            {
                deduped.push(trimmed);
            }
        }
        parsed.cited_card_ids = deduped;
        if !parsed.answer.is_empty() {
            return Ok(parsed);
        }
    }

    // Fallback: strip <think> blocks and fences and return plain text answer.
    let mut plain = raw.trim().to_string();
    loop {
        let lower = plain.to_lowercase();
        let Some(start) = lower.find("<think>") else {
            break;
        };
        if let Some(rel_end) = lower[start..].find("</think>") {
            let end = start + rel_end + "</think>".len();
            plain.replace_range(start..end, "");
        } else {
            plain.truncate(start);
            break;
        }
    }
    let unfenced = plain
        .trim()
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim()
        .to_string();
    if unfenced.is_empty() {
        return Err(CoreError::Llm("LLM returned an empty Q&A answer".to_string()));
    }
    Ok(VaultQaLlmResponse {
        answer: unfenced,
        cited_card_ids: Vec::new(),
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

        let batch =
            parse_extraction_batch(raw, "Хочу посмотреть Интерстеллар", AppLanguage::Ru)
                .expect("valid");
        assert_eq!(batch.items.len(), 1);
        let item = &batch.items[0];
        assert_eq!(item.title, "Интерстеллар");
        assert_eq!(item.shelf, "Фильмы");
        assert_eq!(item.action, CardAction::Create);
        assert_eq!(item.tags, vec!["sci-fi", "космос"]);
    }

    #[test]
    fn parses_update_rating_and_strips_hallucinated_url() {
        let raw = r#"{
          "items": [
            {
              "action": "update",
              "target_card_id": "70bad41a",
              "title": "LA Confidential",
              "shelf": "Фильмы",
              "item_type": "movie",
              "status": "хочу посмотреть",
              "rating": 10,
              "user_notes": "Неплохой нуарчик.",
              "source_url": "https://www.laconfidential.com",
              "tags": ["нуар"],
              "is_diary": false
            }
          ]
        }"#;

        let batch = parse_extraction_batch(
            raw,
            "в LA Confidental поставь оценку 10, неплохой нуарчик",
            AppLanguage::Ru,
        )
        .expect("valid update");
        let item = &batch.items[0];
        assert_eq!(item.action, CardAction::Update);
        assert_eq!(item.target_card_id.as_deref(), Some("70bad41a"));
        assert_eq!(item.rating, Some(10.0));
        assert_eq!(item.status, "просмотрено");
        assert_eq!(item.user_notes.as_deref(), Some("Неплохой нуарчик."));
        assert!(item.source_url.is_none());
    }

    #[test]
    fn keeps_real_url_from_user_input() {
        let raw = r#"{
          "items": [
            {
              "title": "Статья",
              "shelf": "Статьи",
              "item_type": "article",
              "source_url": "https://example.com/post",
              "tags": []
            }
          ]
        }"#;
        let batch = parse_extraction_batch(
            raw,
            "Почитай https://example.com/post",
            AppLanguage::Ru,
        )
        .expect("valid");
        assert_eq!(
            batch.items[0].source_url.as_deref(),
            Some("https://example.com/post")
        );
    }

    #[test]
    fn fallback_preserves_text_and_url() {
        let item = fallback_diary_item(
            "Почитать позже https://example.com/post, очень интересно",
            AppLanguage::Ru,
        );
        assert_eq!(item.shelf, "Дневник");
        assert_eq!(item.source_url.as_deref(), Some("https://example.com/post"));
        assert!(item.is_diary);

        let en = fallback_diary_item("Random thought", AppLanguage::En);
        assert_eq!(en.status, "recorded");
    }

    #[test]
    fn english_rating_promotes_to_watched() {
        let raw = r#"{
          "items": [
            {
              "action": "update",
              "title": "Dune",
              "shelf": "Фильмы",
              "item_type": "movie",
              "status": "to watch",
              "rating": 9,
              "tags": ["scifi"]
            }
          ]
        }"#;
        let batch = parse_extraction_batch(raw, "Rate Dune 9/10", AppLanguage::En).unwrap();
        assert_eq!(batch.items[0].status, "watched");
    }

    #[test]
    fn parses_article_digest_with_think_and_fence() {
        let raw = r####"<think>анализирую</think>
```json
{
  "summary": "Статья разбирает тему свободы воли.",
  "key_points": ["Насилие как выбор", "Сленг надсат"],
  "structured_markdown": "### Основные идеи\n\nАвтор анализирует роман.",
  "tags": ["#Антиутопия", "1962", "свобода воли"]
}
```"####;
        let digest = parse_article_digest(raw).expect("digest");
        assert_eq!(digest.key_points.len(), 2);
        assert_eq!(digest.tags, vec!["антиутопия", "свобода-воли"]);
    }

    #[test]
    fn parses_qa_json_and_plain_fallback() {
        let raw_json = r#"<think>ищу</think>
```json
{
  "answer": "Советую посмотреть LA Confidential.",
  "cited_card_ids": ["70bad41a", " 70bad41a ", "18a0ca7f"]
}
```"#;
        let qa = parse_qa_response(raw_json).expect("qa json");
        assert_eq!(qa.answer, "Советую посмотреть LA Confidential.");
        assert_eq!(qa.cited_card_ids, vec!["70bad41a", "18a0ca7f"]);

        let plain = "<think>hmm</think>Посмотри «Заводной апельсин» — у тебя оценка 10.";
        let fallback = parse_qa_response(plain).expect("qa plain fallback");
        assert!(fallback.answer.contains("Заводной апельсин"));
        assert!(fallback.cited_card_ids.is_empty());
    }
}
