use crate::domain::CardIndexEntry;
use crate::vault::markdown::strip_related_links_section;
use crate::vault::search::strip_frontmatter;
use std::collections::{HashMap, HashSet};
use std::path::Path;

pub const MAX_LINKS_PER_CARD: usize = 5;
pub const MIN_TITLE_MENTION_CHARS: usize = 4;
pub const MIN_SHARED_RARE_TAGS: usize = 2;

const GENERIC_TAGS: &[&str] = &[
    "inbox", "note", "заметка", "фильм", "movie", "movies", "книга", "book", "books", "статья",
    "article", "articles", "видео", "video", "videos", "дневник", "diary",
];

/// Return the Obsidian wikilink target (vault-relative path without `.md`).
pub fn wikilink_target(entry: &CardIndexEntry) -> &str {
    entry.rel_path.strip_suffix(".md").unwrap_or(&entry.rel_path)
}

/// Format an Obsidian wikilink string `[[Folder/File|Display Title]]`.
pub fn card_wikilink(entry: &CardIndexEntry) -> String {
    format!("[[{}|{}]]", wikilink_target(entry), entry.title)
}

/// Compute up to `MAX_LINKS_PER_CARD` related cards for a single card.
#[allow(dead_code)]
pub fn compute_links_for_card(
    vault_path: &Path,
    card: &CardIndexEntry,
    all_entries: &[CardIndexEntry],
) -> Vec<CardIndexEntry> {
    let graph = compute_symmetric_link_graph(vault_path, all_entries);
    graph.get(&card.id).cloned().unwrap_or_default()
}

/// Build a symmetric (bidirectional) weighted graph of related notes across the Vault.
/// Direct title/alias mentions score 100; 2+ shared rare tags score `10 * count`.
pub fn compute_symmetric_link_graph(
    vault_path: &Path,
    all_entries: &[CardIndexEntry],
) -> HashMap<String, Vec<CardIndexEntry>> {
    let existing: Vec<&CardIndexEntry> = all_entries
        .iter()
        .filter(|e| vault_path.join(&e.rel_path).exists())
        .collect();

    if existing.len() < 2 {
        return HashMap::new();
    }

    let entry_by_id: HashMap<&str, &CardIndexEntry> =
        existing.iter().map(|e| (e.id.as_str(), *e)).collect();

    // Count tag frequency to ignore overly common tags when Vault grows (>= 10 cards).
    let mut tag_freq: HashMap<String, usize> = HashMap::new();
    let generic: HashSet<&str> = GENERIC_TAGS.iter().copied().collect();
    for entry in &existing {
        let mut seen = HashSet::new();
        for tag in &entry.tags {
            let norm = tag.trim().to_lowercase();
            if !norm.is_empty() && !generic.contains(norm.as_str()) && seen.insert(norm.clone()) {
                *tag_freq.entry(norm).or_insert(0) += 1;
            }
        }
    }
    let rare_threshold = if existing.len() >= 10 {
        existing.len() / 2
    } else {
        usize::MAX
    };

    let rare_tags_by_id: HashMap<&str, HashSet<String>> = existing
        .iter()
        .map(|entry| {
            let set = entry
                .tags
                .iter()
                .map(|t| t.trim().to_lowercase())
                .filter(|norm| {
                    !norm.is_empty()
                        && !generic.contains(norm.as_str())
                        && tag_freq.get(norm).copied().unwrap_or(0) <= rare_threshold
                })
                .collect();
            (entry.id.as_str(), set)
        })
        .collect();

    // Preload clean searchable text per card (title + summary + body without frontmatter/old links).
    let mut text_by_id: HashMap<&str, String> = HashMap::new();
    for entry in &existing {
        let md = std::fs::read_to_string(vault_path.join(&entry.rel_path)).unwrap_or_default();
        let body = strip_related_links_section(strip_frontmatter(&md));
        let combined = format!("{}\n{}\n{}", entry.title, entry.summary, body)
            .to_lowercase()
            .replace('ё', "е");
        text_by_id.insert(entry.id.as_str(), combined);
    }

    // Build symmetric edge weights keyed by sorted (id_a, id_b).
    let mut edge_weights: HashMap<(String, String), i32> = HashMap::new();

    for i in 0..existing.len() {
        let a = existing[i];
        let a_text = text_by_id.get(a.id.as_str()).map(String::as_str).unwrap_or("");
        let a_tags = rare_tags_by_id.get(a.id.as_str());

        for &b in existing.iter().skip(i + 1) {
            let b_text = text_by_id.get(b.id.as_str()).map(String::as_str).unwrap_or("");
            let b_tags = rare_tags_by_id.get(b.id.as_str());

            let mention_ab = card_mentions_other(a_text, b);
            let mention_ba = card_mentions_other(b_text, a);
            let mut weight = 0i32;
            if mention_ab || mention_ba {
                weight += 100;
            }

            if let (Some(ta), Some(tb)) = (a_tags, b_tags) {
                let shared = ta.intersection(tb).count();
                if shared >= MIN_SHARED_RARE_TAGS {
                    weight += (shared as i32) * 10;
                }
            }

            if weight > 0 {
                let key = if a.id < b.id {
                    (a.id.clone(), b.id.clone())
                } else {
                    (b.id.clone(), a.id.clone())
                };
                edge_weights.insert(key, weight);
            }
        }
    }

    let mut adjacency: HashMap<String, Vec<(i32, &CardIndexEntry)>> = HashMap::new();
    for ((id_a, id_b), weight) in edge_weights {
        if let (Some(&ea), Some(&eb)) = (entry_by_id.get(id_a.as_str()), entry_by_id.get(id_b.as_str()))
        {
            adjacency.entry(id_a).or_default().push((weight, eb));
            adjacency.entry(id_b).or_default().push((weight, ea));
        }
    }

    let mut result: HashMap<String, Vec<CardIndexEntry>> = HashMap::new();
    for (id, mut neighbors) in adjacency {
        neighbors.sort_by(|(wa, ea), (wb, eb)| {
            wb.cmp(wa)
                .then_with(|| ea.title.to_lowercase().cmp(&eb.title.to_lowercase()))
        });
        neighbors.truncate(MAX_LINKS_PER_CARD);
        result.insert(id, neighbors.into_iter().map(|(_, e)| e.clone()).collect());
    }

    result
}

fn card_mentions_other(normalized_text: &str, other: &CardIndexEntry) -> bool {
    if contains_title_mention(normalized_text, &other.title) {
        return true;
    }
    other
        .aliases
        .iter()
        .any(|alias| contains_title_mention(normalized_text, alias))
}

fn contains_title_mention(text_lower: &str, raw_candidate: &str) -> bool {
    let candidate = raw_candidate
        .trim()
        .to_lowercase()
        .replace('ё', "е")
        .replace(['«', '»', '"', '\''], "");
    if candidate.chars().count() < MIN_TITLE_MENTION_CHARS {
        return false;
    }

    // 1. Exact word-boundary phrase match.
    if contains_whole_phrase(text_lower, &candidate) {
        return true;
    }

    // 2. Inflection-aware multi-word stem match (e.g. "о заводном апельсине" -> "заводной апельсин").
    let words: Vec<&str> = candidate
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 4)
        .collect();
    if words.len() >= 2 && words.len() <= 5 {
        let all_present = words.iter().all(|w| {
            let stem = russian_inflection_stem(w);
            contains_word_prefix(text_lower, &stem)
        });
        if all_present {
            return true;
        }
    }

    false
}

fn contains_whole_phrase(text: &str, phrase: &str) -> bool {
    let mut start = 0usize;
    while let Some(rel) = text[start..].find(phrase) {
        let pos = start + rel;
        let end = pos + phrase.len();
        let before_ok = text[..pos]
            .chars()
            .next_back()
            .map(|c| !c.is_alphanumeric())
            .unwrap_or(true);
        let after_ok = text[end..]
            .chars()
            .next()
            .map(|c| !c.is_alphanumeric())
            .unwrap_or(true);
        if before_ok && after_ok {
            return true;
        }
        start = pos + phrase.chars().next().map(char::len_utf8).unwrap_or(1);
    }
    false
}

fn contains_word_prefix(text: &str, prefix: &str) -> bool {
    let mut start = 0usize;
    while let Some(rel) = text[start..].find(prefix) {
        let pos = start + rel;
        let before_ok = text[..pos]
            .chars()
            .next_back()
            .map(|c| !c.is_alphanumeric())
            .unwrap_or(true);
        if before_ok {
            return true;
        }
        start = pos + prefix.chars().next().map(char::len_utf8).unwrap_or(1);
    }
    false
}

fn russian_inflection_stem(word: &str) -> String {
    let count = word.chars().count();
    let is_cyrillic = word.chars().any(|c| ('\u{0400}'..='\u{04FF}').contains(&c));
    if is_cyrillic && count >= 6 {
        word.chars().take(count - 2).collect()
    } else if is_cyrillic && count == 5 {
        word.chars().take(4).collect()
    } else {
        word.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use uuid::Uuid;

    fn make_entry(id: &str, title: &str, shelf: &str, tags: Vec<&str>) -> CardIndexEntry {
        CardIndexEntry {
            id: id.into(),
            title: title.into(),
            shelf: shelf.into(),
            status: "saved".into(),
            rating: None,
            aliases: vec![],
            rel_path: format!("{shelf}/{title}.md"),
            cover_rel_path: None,
            attachment_rel_path: None,
            tags: tags.into_iter().map(String::from).collect(),
            summary: String::new(),
            created_at: Utc::now(),
        }
    }

    #[test]
    fn links_inflected_mentions_and_rare_tags_with_cap() {
        let root = std::env::temp_dir().join(format!("secretar-ltest-{}", Uuid::new_v4().simple()));
        std::fs::create_dir_all(root.join("Фильмы")).unwrap();
        std::fs::create_dir_all(root.join("Дневник")).unwrap();
        std::fs::create_dir_all(root.join("Статьи")).unwrap();

        let movie = make_entry("m1", "Заводной апельсин", "Фильмы", vec!["фильм", "антиутопия"]);
        let diary = make_entry("d1", "Мысли о свободе", "Дневник", vec!["фильм"]);
        let art1 = make_entry(
            "a1",
            "Эссе про неонуар",
            "Статьи",
            vec!["нуар", "кинематограф", "детектив"],
        );
        let art2 = make_entry(
            "a2",
            "Разбор детективов",
            "Статьи",
            vec!["нуар", "детектив", "фильм"],
        );
        let unrelated = make_entry("u1", "Рецепт борща", "Дневник", vec!["фильм", "еда"]);

        std::fs::write(
            root.join(&movie.rel_path),
            "---\nid: \"m1\"\n---\n# Заводной апельсин\n\nФильм Кубрика.",
        )
        .unwrap();
        std::fs::write(
            root.join(&diary.rel_path),
            "---\nid: \"d1\"\n---\n# Мысли о свободе\n\nСегодня долго думал о заводного апельсина и свободе воли.",
        )
        .unwrap();
        std::fs::write(root.join(&art1.rel_path), "---\nid: \"a1\"\n---\n# Эссе\n").unwrap();
        std::fs::write(root.join(&art2.rel_path), "---\nid: \"a2\"\n---\n# Разбор\n").unwrap();
        std::fs::write(root.join(&unrelated.rel_path), "---\nid: \"u1\"\n---\n# Борщ\n").unwrap();

        let all = vec![movie, diary, art1, art2, unrelated];
        let graph = compute_symmetric_link_graph(&root, &all);

        // Bidirectional mention link between movie and diary.
        assert!(graph["m1"].iter().any(|e| e.id == "d1"));
        assert!(graph["d1"].iter().any(|e| e.id == "m1"));
        // 2 shared rare tags link art1 <-> art2.
        assert!(graph["a1"].iter().any(|e| e.id == "a2"));
        assert!(graph["a2"].iter().any(|e| e.id == "a1"));
        // Single generic tag ("фильм") MUST NOT create a link.
        assert!(!graph.contains_key("u1"));

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn enforces_max_five_links_per_card() {
        let root = std::env::temp_dir().join(format!("secretar-lcap-{}", Uuid::new_v4().simple()));
        std::fs::create_dir_all(root.join("Статьи")).unwrap();

        let mut all = Vec::new();
        for i in 0..8 {
            let e = make_entry(
                &format!("c{i}"),
                &format!("Card {i}"),
                "Статьи",
                vec!["rare-alpha", "rare-beta"],
            );
            std::fs::write(root.join(&e.rel_path), format!("---\nid: \"c{i}\"\n---\n# Card {i}\n"))
                .unwrap();
            all.push(e);
        }

        let graph = compute_symmetric_link_graph(&root, &all);
        for links in graph.values() {
            assert!(links.len() <= MAX_LINKS_PER_CARD);
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}
