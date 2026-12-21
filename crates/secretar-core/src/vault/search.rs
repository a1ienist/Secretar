use crate::config::AppLanguage;
use crate::domain::{CardIndexEntry, VaultSearchHit};
use crate::vault::markdown::is_completed_status;
use std::collections::HashSet;
use std::path::Path;

const MAX_EXCERPT_CHARS: usize = 900;
const MAX_CATALOG_CARDS: usize = 120;
const MAX_CONTEXT_HITS: usize = 6;
const MAX_CONTEXT_CHARS: usize = 13_000;

const STOP_WORDS: &[&str] = &[
    // Russian
    "а", "без", "бы", "в", "во", "вот", "все", "всё", "вы", "где", "да", "для", "до", "его", "ее",
    "её", "если", "есть", "еще", "ещё", "же", "за", "и", "из", "или", "их", "к", "как", "какая",
    "какие", "какой", "какую", "когда", "ко", "кто", "ли", "мне", "меня", "мои", "мой", "моя",
    "на", "над", "не", "нет", "ни", "но", "о", "об", "обо", "оно", "от", "по", "под", "при",
    "про", "с", "со", "так", "там", "те", "то", "тут", "ты", "у", "уже", "что", "чем", "чтобы",
    "это", "эту", "этого", "этой", "я", // English
    "a", "an", "and", "are", "as", "at", "be", "by", "did", "do", "for", "from", "have", "how",
    "i", "in", "is", "it", "me", "my", "of", "on", "or", "should", "that", "the", "to", "was",
    "what", "when", "where", "which", "who", "with",
];

/// Heuristic classifier distinguishing Vault Q&A questions from create/update/search commands.
pub fn looks_like_vault_question(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed.chars().count() > 350 {
        return false;
    }

    let lower = trimmed.to_lowercase().replace('ё', "е");
    if lower.contains("http://") || lower.contains("https://") {
        return false;
    }

    // Explicit create / update / article-search intents are NEVER vault Q&A.
    const NEGATIVE_CUES: &[&str] = &[
        "хочу посмотреть",
        "хочу прочитать",
        "хочу глянуть",
        "добавь",
        "запиши",
        "сохрани",
        "поставь оценку",
        "поставь ей",
        "поставь ему",
        "оценка ",
        "оцени ",
        "найди статью",
        "найди культурологическую",
        "найди научную",
        "найди разбор",
        "найди материал",
        "find an article",
        "find article",
        "find a paper",
        "find paper",
        "search for an article",
        "want to watch",
        "want to read",
        "save this",
        "add this",
        "rate ",
        "mark as",
    ];
    if NEGATIVE_CUES.iter().any(|cue| lower.contains(cue)) {
        return false;
    }

    const STRONG_PHRASES: &[&str] = &[
        "что посмотреть",
        "что почитать",
        "что глянуть",
        "какой фильм",
        "какое аниме",
        "какие аниме",
        "какую книгу",
        "какую статью",
        "посоветуй",
        "порекомендуй",
        "что я сохранял",
        "что я сохранил",
        "что я сохраняла",
        "что у меня",
        "какие фильмы",
        "какие книги",
        "какие статьи",
        "какие видео",
        "какие заметки",
        "напомни что",
        "подведи итог",
        "итоги дневника",
        "итоги моих мыслей",
        "о чем я писал",
        "о чем я думал",
        "о чем я размышлял",
        "что я писал про",
        "что я думал про",
        "сколько у меня",
        "покажи мои",
        "what should i watch",
        "what should i read",
        "what to watch",
        "what to read",
        "recommend me",
        "recommend a ",
        "suggest a movie",
        "suggest an anime",
        "suggest a book",
        "what did i save",
        "what have i saved",
        "summarize my diary",
        "summarize my notes",
        "summarize my thoughts",
        "what did i write about",
        "which movies",
        "which anime",
        "which books",
        "which articles",
        "how many cards",
        "how many movies",
        "how many anime",
        "how many books",
        "remind me what i saved",
    ];
    if STRONG_PHRASES.iter().any(|phrase| lower.contains(phrase)) {
        return true;
    }

    if trimmed.ends_with('?') {
        const INTERROGATIVES: &[&str] = &[
            "что", "какой", "какая", "какие", "какую", "где", "когда", "сколько", "почему",
            "кто", "как", "есть ли", "what", "which", "where", "when", "how", "who", "did",
            "have", "do",
        ];
        const MEMORY_KEYWORDS: &[&str] = &[
            "фильм", "кино", "аниме", "книг", "стат", "видео", "дневник", "заметк", "полк", "баз", "сохран",
            "смотре", "чита", "писал", "думал", "оценк", "movie", "film", "anime", "book", "article",
            "video", "diary", "note", "shelf", "saved", "watch", "read", "wrote", "rated", "vault",
        ];
        let starts_interrogative = INTERROGATIVES
            .iter()
            .any(|w| lower == *w || lower.starts_with(&format!("{w} ")));
        let mentions_vault = MEMORY_KEYWORDS.iter().any(|k| lower.contains(k));
        return starts_interrogative && mentions_vault;
    }

    false
}

/// Rank on-disk Vault cards for a natural-language question with relevant excerpts.
pub fn rank_cards_for_query(
    vault_path: &Path,
    entries: &[CardIndexEntry],
    query: &str,
    top_k: usize,
) -> Vec<VaultSearchHit> {
    if top_k == 0 {
        return Vec::new();
    }

    let lower_q = query.trim().to_lowercase().replace('ё', "е");
    let tokens = tokenize_query(&lower_q);
    let shelf_intent = detect_shelf_intent(&lower_q);
    let wants_backlog = detects_backlog_intent(&lower_q);
    let wants_summary = lower_q.contains("итог")
        || lower_q.contains("summarize")
        || lower_q.contains("summary")
        || lower_q.contains("недел")
        || lower_q.contains("week")
        || lower_q.contains("подведи");

    let mut hits: Vec<VaultSearchHit> = Vec::new();
    let mut keyword_matches = 0usize;

    for entry in entries {
        let full_path = vault_path.join(&entry.rel_path);
        if !full_path.exists() {
            continue;
        }
        let raw_md = std::fs::read_to_string(&full_path).unwrap_or_default();
        let body = strip_frontmatter(&raw_md);
        let body_lower = body.to_lowercase().replace('ё', "е");
        let title_lower = entry.title.to_lowercase().replace('ё', "е");
        let summary_lower = entry.summary.to_lowercase().replace('ё', "е");
        let aliases_lower: Vec<String> = entry
            .aliases
            .iter()
            .map(|a| a.to_lowercase().replace('ё', "е"))
            .collect();
        let tags_lower: Vec<String> = entry
            .tags
            .iter()
            .map(|t| t.to_lowercase().replace('ё', "е"))
            .collect();

        let mut score = 0.0f32;
        let mut kw_hit = false;

        for tok in &tokens {
            let mut matched_tok = false;
            if title_lower.contains(tok) {
                score += 10.0;
                matched_tok = true;
            }
            if aliases_lower.iter().any(|a| a.contains(tok)) {
                score += 8.0;
                matched_tok = true;
            }
            if tags_lower.iter().any(|t| t.contains(tok)) {
                score += 6.0;
                matched_tok = true;
            }
            if summary_lower.contains(tok) {
                score += 4.0;
                matched_tok = true;
            }
            if body_lower.contains(tok) {
                score += 2.0;
                matched_tok = true;
            }
            if matched_tok {
                kw_hit = true;
            }
        }

        if kw_hit {
            keyword_matches += 1;
        }

        if let Some(target_shelf) = shelf_intent {
            let entry_shelf = entry.shelf.to_lowercase();
            if entry_shelf.contains(target_shelf)
                || (target_shelf == "фильм" && entry_shelf.contains("movie"))
                || (target_shelf == "аниме" && entry_shelf.contains("anime"))
                || (target_shelf == "книг" && entry_shelf.contains("book"))
                || (target_shelf == "стат" && entry_shelf.contains("article"))
                || (target_shelf == "видео" && entry_shelf.contains("video"))
                || (target_shelf == "дневник" && entry_shelf.contains("diary"))
            {
                score += 5.0;
            }
        }

        if wants_backlog && !is_completed_status(&entry.status) {
            score += 4.0;
        }
        if wants_summary && entry.shelf.to_lowercase().contains("дневник") {
            score += 3.0;
        }

        let excerpt = extract_relevant_excerpt(body, &tokens, MAX_EXCERPT_CHARS);
        hits.push(VaultSearchHit {
            card: entry.clone(),
            score,
            excerpt,
        });
    }

    if keyword_matches > 0 || shelf_intent.is_some() || wants_backlog || wants_summary {
        hits.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| b.card.created_at.cmp(&a.card.created_at))
        });
        let positive: Vec<VaultSearchHit> = hits.iter().filter(|h| h.score > 0.0).cloned().collect();
        if !positive.is_empty() {
            return positive.into_iter().take(top_k).collect();
        }
    }

    // Broad fallback: return most recent existing cards so LLM always sees real Vault data.
    hits.sort_by_key(|a| std::cmp::Reverse(a.card.created_at));
    hits.into_iter().take(top_k).collect()
}

/// Build compact catalog + top excerpt context for `LlmProvider::answer_question`.
pub fn build_qa_context(
    vault_path: &Path,
    all_entries: &[CardIndexEntry],
    hits: &[VaultSearchHit],
    lang: AppLanguage,
) -> String {
    let mut out = String::new();
    let catalog_header = match lang {
        AppLanguage::Ru => "=== Каталог карточек в базе ===\n",
        AppLanguage::En => "=== Vault Card Catalog ===\n",
    };
    out.push_str(catalog_header);

    let mut count = 0usize;
    for entry in all_entries {
        if count >= MAX_CATALOG_CARDS {
            break;
        }
        if !vault_path.join(&entry.rel_path).exists() {
            continue;
        }
        let rating = entry
            .rating
            .map(|r| format!(", rating={r}"))
            .unwrap_or_default();
        let tags = if entry.tags.is_empty() {
            String::new()
        } else {
            format!(", tags=[{}]", entry.tags.iter().take(5).cloned().collect::<Vec<_>>().join(", "))
        };
        let status = if entry.status.trim().is_empty() {
            "saved"
        } else {
            entry.status.as_str()
        };
        out.push_str(&format!(
            "- id=\"{}\", shelf=\"{}\", title=\"{}\", status=\"{}\", date={}{}{}\n",
            entry.id,
            entry.shelf,
            entry.title,
            status,
            entry.created_at.format("%Y-%m-%d"),
            rating,
            tags
        ));
        count += 1;
    }

    let excerpts_header = match lang {
        AppLanguage::Ru => "\n=== Фрагменты наиболее подходящих карточек ===\n",
        AppLanguage::En => "\n=== Excerpts of Most Relevant Cards ===\n",
    };
    out.push_str(excerpts_header);

    for hit in hits.iter().take(MAX_CONTEXT_HITS) {
        if out.chars().count() >= MAX_CONTEXT_CHARS {
            break;
        }
        let snippet: String = hit.excerpt.chars().take(1000).collect();
        let block = format!(
            "\n[id=\"{}\" | {} | {}]\n{}\n",
            hit.card.id, hit.card.shelf, hit.card.title, snippet
        );
        if out.chars().count() + block.chars().count() <= MAX_CONTEXT_CHARS {
            out.push_str(&block);
        } else {
            let remaining = MAX_CONTEXT_CHARS.saturating_sub(out.chars().count());
            if remaining > 120 {
                out.push_str(&block.chars().take(remaining).collect::<String>());
            }
            break;
        }
    }

    out
}

fn tokenize_query(lower_q: &str) -> Vec<String> {
    let stop: HashSet<&str> = STOP_WORDS.iter().copied().collect();
    let mut out = Vec::new();
    for raw in lower_q.split(|c: char| !c.is_alphanumeric() && c != '-') {
        let word = raw.trim_matches('-');
        if word.chars().count() < 3 || stop.contains(word) {
            continue;
        }
        let stem = light_stem(word);
        if !out.contains(&stem) {
            out.push(stem);
        }
    }
    out
}

/// Lightweight Russian/English suffix trimmer for recall in keyword search.
fn light_stem(word: &str) -> String {
    let char_count = word.chars().count();
    let is_cyrillic = word.chars().any(|c| ('\u{0400}'..='\u{04FF}').contains(&c));
    if is_cyrillic && char_count >= 6 {
        word.chars().take(char_count - 2).collect()
    } else if !is_cyrillic && char_count >= 6 {
        if let Some(base) = word.strip_suffix("ing").or_else(|| word.strip_suffix("ed")) {
            if base.chars().count() >= 4 {
                return base.to_string();
            }
        }
        word.to_string()
    } else {
        word.to_string()
    }
}

fn detect_shelf_intent(lower_q: &str) -> Option<&'static str> {
    if lower_q.contains("аниме") || lower_q.contains("anime") {
        Some("аниме")
    } else if lower_q.contains("фильм")
        || lower_q.contains("кино")
        || lower_q.contains("посмотреть")
        || lower_q.contains("глянуть")
        || lower_q.contains("movie")
        || lower_q.contains("watch")
    {
        Some("фильм")
    } else if lower_q.contains("книг")
        || lower_q.contains("почитать")
        || lower_q.contains("book")
        || lower_q.contains("novel")
    {
        Some("книг")
    } else if lower_q.contains("стат")
        || lower_q.contains("article")
        || lower_q.contains("essay")
        || lower_q.contains("paper")
    {
        Some("стат")
    } else if lower_q.contains("видео")
        || lower_q.contains("ютуб")
        || lower_q.contains("youtube")
        || lower_q.contains("video")
    {
        Some("видео")
    } else if lower_q.contains("дневник")
        || lower_q.contains("мысл")
        || lower_q.contains("заметк")
        || lower_q.contains("писал")
        || lower_q.contains("думал")
        || lower_q.contains("diary")
        || lower_q.contains("thought")
        || lower_q.contains("journal")
    {
        Some("дневник")
    } else {
        None
    }
}

fn detects_backlog_intent(lower_q: &str) -> bool {
    lower_q.contains("посмотреть")
        || lower_q.contains("почитать")
        || lower_q.contains("глянуть")
        || lower_q.contains("посоветуй")
        || lower_q.contains("порекомендуй")
        || lower_q.contains("отложен")
        || lower_q.contains("what to watch")
        || lower_q.contains("what should i watch")
        || lower_q.contains("what to read")
        || lower_q.contains("what should i read")
        || lower_q.contains("recommend")
        || lower_q.contains("suggest")
        || lower_q.contains("watchlist")
        || lower_q.contains("backlog")
}

pub(crate) fn strip_frontmatter(markdown: &str) -> &str {
    let normalized = markdown;
    if let Some(after_open) = normalized
        .strip_prefix("---\r\n")
        .or_else(|| normalized.strip_prefix("---\n"))
    {
        if let Some(pos) = after_open
            .find("\r\n---")
            .or_else(|| after_open.find("\n---"))
        {
            let rest = &after_open[pos..];
            let skip = if rest.starts_with("\r\n---") { 5 } else { 4 };
            return rest[skip..].trim_start_matches(['\r', '\n']);
        }
    }
    normalized
}

fn extract_relevant_excerpt(body: &str, tokens: &[String], max_chars: usize) -> String {
    let clean: String = body
        .lines()
        .filter(|l| !l.trim().starts_with("![["))
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string();

    if clean.chars().count() <= max_chars {
        return clean;
    }

    if !tokens.is_empty() {
        let mut best_para: Option<(usize, &str)> = None;
        for para in clean.split("\n\n") {
            let p_lower = para.to_lowercase().replace('ё', "е");
            let hits = tokens.iter().filter(|t| p_lower.contains(t.as_str())).count();
            if hits > 0 {
                let replace = best_para.map(|(best, _)| hits > best).unwrap_or(true);
                if replace {
                    best_para = Some((hits, para.trim()));
                }
            }
        }
        if let Some((_, para)) = best_para {
            if para.chars().count() >= 60 {
                let head: String = clean.lines().take(5).collect::<Vec<_>>().join("\n");
                let combined = if head.contains(para) {
                    para.to_string()
                } else {
                    format!("{head}\n...\n{para}")
                };
                return combined.chars().take(max_chars).collect();
            }
        }
    }

    clean.chars().take(max_chars).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use uuid::Uuid;

    #[test]
    fn classifies_vault_questions_accurately() {
        assert!(looks_like_vault_question("Что из фильмов посмотреть вечером?"));
        assert!(looks_like_vault_question("Посоветуй книгу на выходные"));
        assert!(looks_like_vault_question("Что я сохранял про Древний Рим?"));
        assert!(looks_like_vault_question("Подведи итоги моих мыслей за неделю"));
        assert!(looks_like_vault_question("What should I watch tonight?"));
        assert!(looks_like_vault_question("Summarize my diary notes"));
        assert!(looks_like_vault_question("Какие фильмы у меня есть?"));

        assert!(!looks_like_vault_question("Хочу посмотреть фильм Дюна"));
        assert!(!looks_like_vault_question(
            "Найди культурологическую статью по заводному апельсину"
        ));
        assert!(!looks_like_vault_question("Find an article about Kubrick"));
        assert!(!looks_like_vault_question("Поставь оценку 9 фильму Дюна"));
        assert!(!looks_like_vault_question("https://example.com/post"));
        assert!(!looks_like_vault_question("Запиши мысль про фокус"));
    }

    #[test]
    fn ranks_backlog_and_keyword_hits_ignoring_missing_files() {
        let dir = std::env::temp_dir().join(format!("secretar-stest-{}", Uuid::new_v4().simple()));
        std::fs::create_dir_all(dir.join("Фильмы")).unwrap();
        std::fs::create_dir_all(dir.join("Книги")).unwrap();

        std::fs::write(
            dir.join("Фильмы/LA Confidential.md"),
            "---\nid: \"1\"\n---\n# LA Confidential\n\nНеонуар о полиции Лос-Анджелеса.",
        )
        .unwrap();
        std::fs::write(
            dir.join("Фильмы/Заводной апельсин.md"),
            "---\nid: \"2\"\n---\n# Заводной апельсин\n\nФильм Стэнли Кубрика.",
        )
        .unwrap();

        let entries = vec![
            CardIndexEntry {
                id: "1".into(),
                title: "LA Confidential".into(),
                shelf: "Фильмы".into(),
                status: "хочу посмотреть".into(),
                rating: None,
                aliases: vec![],
                rel_path: "Фильмы/LA Confidential.md".into(),
                cover_rel_path: None,
                attachment_rel_path: None,
                tags: vec!["нуар".into()],
                summary: "Криминальный нуар".into(),
                created_at: Utc::now(),
            },
            CardIndexEntry {
                id: "2".into(),
                title: "Заводной апельсин".into(),
                shelf: "Фильмы".into(),
                status: "просмотрено".into(),
                rating: Some(10.0),
                aliases: vec![],
                rel_path: "Фильмы/Заводной апельсин.md".into(),
                cover_rel_path: None,
                attachment_rel_path: None,
                tags: vec!["антиутопия".into()],
                summary: "Фильм Кубрика".into(),
                created_at: Utc::now(),
            },
            CardIndexEntry {
                id: "3".into(),
                title: "Удалённая книга".into(),
                shelf: "Книги".into(),
                status: "хочу прочитать".into(),
                rating: None,
                aliases: vec![],
                rel_path: "Книги/Удалённая книга.md".into(),
                cover_rel_path: None,
                attachment_rel_path: None,
                tags: vec![],
                summary: "Нет на диске".into(),
                created_at: Utc::now(),
            },
        ];

        let hits = rank_cards_for_query(&dir, &entries, "что посмотреть вечером?", 5);
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].card.id, "1"); // backlog movie boosted above watched movie

        let noir_hits = rank_cards_for_query(&dir, &entries, "что у меня про нуар?", 5);
        assert_eq!(noir_hits[0].card.id, "1");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
