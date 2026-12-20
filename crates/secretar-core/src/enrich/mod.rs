use crate::config::EnrichmentConfig;
use crate::domain::{EnrichedMetadata, ExtractedItem};
use async_trait::async_trait;
use reqwest::Client;
use serde::Deserialize;
use std::path::Path;
use std::time::Duration;
use tracing::{debug, warn};

const USER_AGENT: &str = "Secretar/0.1 (https://github.com/a1ienist/Secretar; personal-assistant)";

/// Optional metadata/cover enrichment contract.
/// Implementations MUST never fail card creation when offline or rate-limited.
#[async_trait]
pub trait Enricher: Send + Sync {
    async fn enrich(&self, item: &ExtractedItem) -> EnrichedMetadata;

    /// Download a remote cover image locally into `dest_dir`, returning the saved filename.
    async fn download_cover(&self, url: &str, dest_dir: &Path, stem: &str) -> Option<String>;
}

/// Hybrid enricher supporting YouTube oEmbed, generic HTML OpenGraph metadata,
/// free Russian/English Wikipedia APIs (movies, books, general topics), OpenLibrary,
/// and optional TMDB movies — with graceful offline fallback.
pub struct HybridEnricher {
    enabled: bool,
    tmdb_api_key: Option<String>,
    client: Client,
}

#[derive(Deserialize)]
struct YouTubeOEmbed {
    title: Option<String>,
    author_name: Option<String>,
    thumbnail_url: Option<String>,
}

#[derive(Deserialize)]
struct WikiSearchResponse {
    query: Option<WikiSearchQuery>,
}

#[derive(Deserialize)]
struct WikiSearchQuery {
    #[serde(default)]
    search: Vec<WikiSearchHit>,
}

#[derive(Deserialize)]
struct WikiSearchHit {
    title: String,
}

#[derive(Deserialize)]
struct WikiSummaryResponse {
    title: Option<String>,
    description: Option<String>,
    extract: Option<String>,
    originalimage: Option<WikiImage>,
    thumbnail: Option<WikiImage>,
    content_urls: Option<WikiContentUrls>,
}

#[derive(Deserialize)]
struct WikiImage {
    source: String,
}

#[derive(Deserialize)]
struct WikiContentUrls {
    desktop: Option<WikiPageUrl>,
}

#[derive(Deserialize)]
struct WikiPageUrl {
    page: Option<String>,
}

#[derive(Deserialize)]
struct OpenLibraryResponse {
    docs: Vec<OpenLibraryDoc>,
}

#[derive(Deserialize)]
struct OpenLibraryDoc {
    title: Option<String>,
    author_name: Option<Vec<String>>,
    first_publish_year: Option<u16>,
    cover_i: Option<u64>,
}

#[derive(Deserialize)]
struct TmdbSearchResponse {
    results: Vec<TmdbMovie>,
}

#[derive(Deserialize)]
struct TmdbMovie {
    title: Option<String>,
    overview: Option<String>,
    release_date: Option<String>,
    poster_path: Option<String>,
}

impl HybridEnricher {
    pub fn new(cfg: EnrichmentConfig) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(cfg.timeout_secs.max(3)))
            .user_agent(USER_AGENT)
            .build()
            .unwrap_or_else(|_| Client::new());
        Self {
            enabled: cfg.enabled,
            tmdb_api_key: cfg.tmdb_api_key.filter(|k| !k.trim().is_empty()),
            client,
        }
    }

    async fn enrich_youtube(&self, url: &str) -> Option<EnrichedMetadata> {
        let api = format!(
            "https://www.youtube.com/oembed?url={}&format=json",
            percent_encode(url)
        );
        let resp = self.client.get(&api).send().await.ok()?;
        if !resp.status().is_success() {
            return None;
        }
        let data: YouTubeOEmbed = resp.json().await.ok()?;
        Some(EnrichedMetadata {
            title: data.title,
            author_or_creator: data.author_name,
            cover_url: data.thumbnail_url,
            source_url: Some(url.to_string()),
            ..Default::default()
        })
    }

    async fn enrich_article(&self, url: &str) -> Option<EnrichedMetadata> {
        let resp = self.client.get(url).send().await.ok()?;
        if !resp.status().is_success() {
            return None;
        }
        let html = resp.text().await.ok()?;
        let parsed = parse_html_metadata(&html);
        Some(EnrichedMetadata {
            title: parsed.title,
            description: parsed.description,
            cover_url: parsed.image,
            source_url: Some(url.to_string()),
            ..Default::default()
        })
    }

    async fn wiki_lookup_lang(
        &self,
        lang: &str,
        query: &str,
        hint: Option<&str>,
    ) -> Option<EnrichedMetadata> {
        let mut attempts = Vec::new();
        if let Some(h) = hint.filter(|h| !h.trim().is_empty()) {
            attempts.push(format!("{query} {h}"));
        }
        attempts.push(query.to_string());

        let mut page_title = None;
        for q in attempts {
            let search_url = format!(
                "https://{lang}.wikipedia.org/w/api.php?action=query&list=search&srsearch={}&srlimit=1&format=json",
                percent_encode(&q)
            );
            let Ok(resp) = self.client.get(&search_url).send().await else {
                continue;
            };
            if !resp.status().is_success() {
                continue;
            }
            let Ok(parsed) = resp.json::<WikiSearchResponse>().await else {
                continue;
            };
            if let Some(hit) = parsed.query.and_then(|q| q.search.into_iter().next()) {
                page_title = Some(hit.title);
                break;
            }
        }

        let title = page_title?;
        let slug = title.replace(' ', "_");
        let summary_url = format!(
            "https://{lang}.wikipedia.org/api/rest_v1/page/summary/{}",
            percent_encode(&slug)
        );
        let resp = self.client.get(&summary_url).send().await.ok()?;
        if !resp.status().is_success() {
            return None;
        }
        let summary: WikiSummaryResponse = resp.json().await.ok()?;
        Some(parse_wiki_summary(summary, query))
    }

    async fn enrich_wikipedia(
        &self,
        query: &str,
        hint_ru: Option<&str>,
        hint_en: Option<&str>,
    ) -> Option<EnrichedMetadata> {
        let ru = self.wiki_lookup_lang("ru", query, hint_ru).await;
        if let Some(mut meta) = ru {
            // If Russian article lacks a poster/image, check English Wikipedia for cover.
            if meta.cover_url.is_none() {
                if let Some(en) = self.wiki_lookup_lang("en", query, hint_en).await {
                    merge_missing_metadata(&mut meta, en);
                }
            }
            return Some(meta);
        }
        self.wiki_lookup_lang("en", query, hint_en).await
    }

    async fn enrich_book_openlibrary(&self, title: &str) -> Option<EnrichedMetadata> {
        let api = format!(
            "https://openlibrary.org/search.json?title={}&limit=1",
            percent_encode(title)
        );
        let resp = self.client.get(&api).send().await.ok()?;
        if !resp.status().is_success() {
            return None;
        }
        let data: OpenLibraryResponse = resp.json().await.ok()?;
        let doc = data.docs.into_iter().next()?;
        let cover_url = doc
            .cover_i
            .map(|id| format!("https://covers.openlibrary.org/b/id/{id}-L.jpg"));
        let author = doc.author_name.and_then(|list| list.into_iter().next());
        Some(EnrichedMetadata {
            title: doc.title,
            cover_url,
            author_or_creator: author,
            year: doc.first_publish_year,
            ..Default::default()
        })
    }

    async fn enrich_movie_tmdb(&self, title: &str, api_key: &str) -> Option<EnrichedMetadata> {
        let api = format!(
            "https://api.themoviedb.org/3/search/movie?api_key={}&language=ru-RU&query={}",
            percent_encode(api_key),
            percent_encode(title)
        );
        let resp = self.client.get(&api).send().await.ok()?;
        if !resp.status().is_success() {
            return None;
        }
        let data: TmdbSearchResponse = resp.json().await.ok()?;
        let movie = data.results.into_iter().next()?;
        let year = movie
            .release_date
            .as_deref()
            .and_then(|d| d.get(0..4))
            .and_then(|y| y.parse::<u16>().ok());
        let cover_url = movie
            .poster_path
            .map(|p| format!("https://image.tmdb.org/t/p/w500{p}"));
        let description = movie.overview.filter(|o| !o.trim().is_empty());
        Some(EnrichedMetadata {
            title: movie.title,
            description: description.clone(),
            extract: description,
            cover_url,
            year,
            ..Default::default()
        })
    }
}

fn parse_wiki_summary(summary: WikiSummaryResponse, user_query: &str) -> EnrichedMetadata {
    let raw_title = summary.title.unwrap_or_default();
    let clean_title = clean_wiki_title(&raw_title);
    let short_description = summary
        .description
        .map(|d| d.trim().to_string())
        .filter(|d| !d.is_empty());
    let extract = summary
        .extract
        .map(|e| e.trim().to_string())
        .filter(|e| !e.is_empty());

    let cover_url = summary
        .originalimage
        .or(summary.thumbnail)
        .map(|img| strip_tracking_query(&img.source));

    let source_url = summary.content_urls.and_then(|u| u.desktop).and_then(|d| d.page);

    let year = short_description
        .as_deref()
        .and_then(extract_year_from_text)
        .or_else(|| extract.as_deref().and_then(extract_year_from_text));

    let author_or_creator = short_description
        .as_deref()
        .and_then(extract_creator_from_ru_desc);

    let mut aliases = Vec::new();
    let query_trimmed = user_query.trim();
    if !query_trimmed.is_empty() && !query_trimmed.eq_ignore_ascii_case(&clean_title) {
        aliases.push(query_trimmed.to_string());
    }
    if !raw_title.is_empty() && raw_title != clean_title {
        aliases.push(raw_title);
    }

    EnrichedMetadata {
        title: if clean_title.is_empty() {
            None
        } else {
            Some(clean_title)
        },
        description: short_description.clone(),
        short_description,
        extract,
        cover_url,
        author_or_creator,
        year,
        source_url,
        aliases,
    }
}

fn merge_missing_metadata(target: &mut EnrichedMetadata, extra: EnrichedMetadata) {
    if target.title.is_none() {
        target.title = extra.title;
    }
    if target.description.is_none() {
        target.description = extra.description;
    }
    if target.short_description.is_none() {
        target.short_description = extra.short_description;
    }
    if target.extract.is_none() {
        target.extract = extra.extract;
    }
    if target.cover_url.is_none() {
        target.cover_url = extra.cover_url;
    }
    if target.author_or_creator.is_none() {
        target.author_or_creator = extra.author_or_creator;
    }
    if target.year.is_none() {
        target.year = extra.year;
    }
    if target.source_url.is_none() {
        target.source_url = extra.source_url;
    }
    for alias in extra.aliases {
        if !target.aliases.iter().any(|a| a.eq_ignore_ascii_case(&alias)) {
            target.aliases.push(alias);
        }
    }
}

/// Remove parenthetical Wikipedia disambiguation like ` (фильм)`, ` (фильм, 2021)`, ` (роман)`.
pub fn clean_wiki_title(title: &str) -> String {
    let trimmed = title.trim();
    if let Some(open) = trimmed.rfind(" (") {
        if trimmed.ends_with(')') {
            let inside = trimmed[open + 2..trimmed.len() - 1].to_lowercase();
            let is_disambig = inside.contains("фильм")
                || inside.contains("film")
                || inside.contains("сериал")
                || inside.contains("роман")
                || inside.contains("novel")
                || inside.contains("книга")
                || inside.contains("book")
                || inside.contains("игра")
                || inside.contains("game")
                || inside.contains("мультфильм")
                || inside.contains("аниме");
            if is_disambig {
                return trimmed[..open].trim().to_string();
            }
        }
    }
    trimmed.to_string()
}

/// Extract the first plausible release/publication year (1880..=2035) from free text.
pub fn extract_year_from_text(text: &str) -> Option<u16> {
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0usize;
    while i + 4 <= chars.len() {
        if chars[i..i + 4].iter().all(|c| c.is_ascii_digit()) {
            let prev_ok = i == 0 || !chars[i - 1].is_ascii_digit();
            let next_ok = i + 4 == chars.len() || !chars[i + 4].is_ascii_digit();
            if prev_ok && next_ok {
                let s: String = chars[i..i + 4].iter().collect();
                if let Ok(year) = s.parse::<u16>() {
                    if (1880..=2035).contains(&year) {
                        return Some(year);
                    }
                }
            }
        }
        i += 1;
    }
    None
}

/// Extract director/author name from common Russian Wikidata/Wikipedia descriptions.
pub fn extract_creator_from_ru_desc(desc: &str) -> Option<String> {
    for marker in ["режиссёра ", "режиссера ", "режиссёр ", "режиссер "] {
        if let Some(pos) = desc.find(marker) {
            let rest = desc[pos + marker.len()..].trim();
            let name = take_name_words(rest, 3);
            if !name.is_empty() {
                return Some(name);
            }
        }
    }
    for marker in ["роман ", "книга ", "повесть ", "фильм "] {
        if let Some(pos) = desc.to_lowercase().find(marker) {
            let rest = desc[pos + marker.len()..].trim();
            if rest.starts_with(char::is_uppercase) {
                let name = take_name_words(rest, 2);
                if !name.is_empty() {
                    return Some(name);
                }
            }
        }
    }
    None
}

fn take_name_words(rest: &str, max_words: usize) -> String {
    let mut words = Vec::new();
    for raw in rest.split_whitespace().take(max_words) {
        let cleaned = raw.trim_matches(|c: char| matches!(c, ',' | '.' | ';' | '(' | ')'));
        if cleaned.is_empty()
            || cleaned.chars().all(|c| c.is_ascii_digit())
            || matches!(cleaned.to_lowercase().as_str(), "года" | "по" | "в" | "и")
        {
            break;
        }
        words.push(cleaned);
    }
    if words.len() >= 2 {
        words.join(" ")
    } else {
        String::new()
    }
}

fn strip_tracking_query(url: &str) -> String {
    url.split('?').next().unwrap_or(url).to_string()
}

#[async_trait]
impl Enricher for HybridEnricher {
    async fn enrich(&self, item: &ExtractedItem) -> EnrichedMetadata {
        if !self.enabled || item.is_diary {
            return EnrichedMetadata::default();
        }

        if let Some(url) = item.source_url.as_deref().filter(|u| !u.trim().is_empty()) {
            if is_youtube_url(url) {
                debug!(url = %url, "enriching YouTube link via oEmbed");
                if let Some(meta) = self.enrich_youtube(url).await {
                    return meta;
                }
                warn!(url = %url, "YouTube enrichment failed; continuing offline");
                return EnrichedMetadata::default();
            }

            if url.starts_with("http://") || url.starts_with("https://") {
                debug!(url = %url, "enriching web URL via HTML metadata");
                if let Some(meta) = self.enrich_article(url).await {
                    return meta;
                }
                warn!(url = %url, "article enrichment failed; continuing offline");
                return EnrichedMetadata::default();
            }
        }

        let shelf_lower = item.shelf.to_lowercase();
        let type_lower = item.item_type.to_lowercase();

        if type_lower == "movie" || shelf_lower.contains("фильм") {
            let mut result = EnrichedMetadata::default();
            if let Some(api_key) = self.tmdb_api_key.as_deref() {
                debug!(title = %item.title, "enriching movie via TMDB");
                if let Some(tmdb) = self.enrich_movie_tmdb(&item.title, api_key).await {
                    result = tmdb;
                }
            }
            if result.cover_url.is_none() || result.extract.is_none() {
                debug!(title = %item.title, "enriching movie via Wikipedia");
                if let Some(wiki) = self
                    .enrich_wikipedia(&item.title, Some("фильм"), Some("film"))
                    .await
                {
                    merge_missing_metadata(&mut result, wiki);
                } else if result.cover_url.is_none() {
                    warn!(title = %item.title, "Wikipedia movie lookup failed; continuing offline");
                }
            }
            return result;
        }

        if type_lower == "book" || shelf_lower.contains("книг") {
            debug!(title = %item.title, "enriching book via Wikipedia + OpenLibrary");
            let mut result = self
                .enrich_wikipedia(&item.title, Some("роман"), Some("novel"))
                .await
                .unwrap_or_default();
            if result.cover_url.is_none() || result.author_or_creator.is_none() {
                if let Some(ol) = self.enrich_book_openlibrary(&item.title).await {
                    merge_missing_metadata(&mut result, ol);
                } else if result.cover_url.is_none() {
                    warn!(title = %item.title, "book enrichment failed; continuing offline");
                }
            }
            return result;
        }

        if !shelf_lower.contains("дневник") {
            debug!(title = %item.title, shelf = %item.shelf, "enriching item via Wikipedia");
            if let Some(wiki) = self.enrich_wikipedia(&item.title, None, None).await {
                return wiki;
            }
        }

        EnrichedMetadata::default()
    }

    async fn download_cover(&self, url: &str, dest_dir: &Path, stem: &str) -> Option<String> {
        if !self.enabled || url.trim().is_empty() {
            return None;
        }
        let resp = match self.client.get(url).send().await {
            Ok(r) if r.status().is_success() => r,
            Ok(r) => {
                warn!(url = %url, status = %r.status(), "cover download returned non-success status");
                return None;
            }
            Err(err) => {
                warn!(url = %url, error = %err, "cover download failed; skipping cover");
                return None;
            }
        };

        let content_type = resp
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_lowercase();

        let ext = guess_image_extension(url, &content_type);
        let bytes = match resp.bytes().await {
            Ok(b) if !b.is_empty() => b,
            _ => return None,
        };

        if let Err(err) = tokio::fs::create_dir_all(dest_dir).await {
            warn!(dir = %dest_dir.display(), error = %err, "failed to create assets dir");
            return None;
        }

        let filename = format!("{stem}.{ext}");
        let target = dest_dir.join(&filename);
        match tokio::fs::write(&target, &bytes).await {
            Ok(()) => Some(filename),
            Err(err) => {
                warn!(path = %target.display(), error = %err, "failed to write cover image");
                None
            }
        }
    }
}

pub fn is_youtube_url(url: &str) -> bool {
    let lower = url.to_lowercase();
    lower.contains("youtube.com/") || lower.contains("youtu.be/")
}

fn guess_image_extension(url: &str, content_type: &str) -> &'static str {
    if content_type.contains("png") {
        return "png";
    }
    if content_type.contains("webp") {
        return "webp";
    }
    if content_type.contains("jpeg") || content_type.contains("jpg") {
        return "jpg";
    }
    let clean = url.split('?').next().unwrap_or(url).to_lowercase();
    if clean.ends_with(".png") {
        "png"
    } else if clean.ends_with(".webp") {
        "webp"
    } else {
        "jpg"
    }
}

/// Pure-Rust RFC 3986 query parameter encoder.
fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ParsedHtmlMeta {
    pub title: Option<String>,
    pub description: Option<String>,
    pub image: Option<String>,
}

/// Lightweight HTML `<title>` and OpenGraph `<meta>` extractor with zero extra dependencies.
pub fn parse_html_metadata(html: &str) -> ParsedHtmlMeta {
    let mut out = ParsedHtmlMeta::default();
    let lower = html.to_lowercase();

    let mut cursor = 0usize;
    while let Some(rel_start) = lower[cursor..].find("<meta") {
        let start = cursor + rel_start;
        let Some(rel_end) = lower[start..].find('>') else {
            break;
        };
        let tag = &html[start..start + rel_end + 1];
        cursor = start + rel_end + 1;

        let key = extract_attr(tag, "property")
            .or_else(|| extract_attr(tag, "name"))
            .map(|k| k.to_lowercase());
        let Some(content) = extract_attr(tag, "content").map(|c| decode_html_entities(c.trim()))
        else {
            continue;
        };
        if content.is_empty() {
            continue;
        }

        match key.as_deref() {
            Some("og:title") | Some("twitter:title") if out.title.is_none() => {
                out.title = Some(content);
            }
            Some("og:description") | Some("twitter:description") | Some("description")
                if out.description.is_none() =>
            {
                out.description = Some(content);
            }
            Some("og:image") | Some("twitter:image") if out.image.is_none() => {
                out.image = Some(content);
            }
            _ => {}
        }
    }

    if out.title.is_none() {
        if let Some(start) = lower.find("<title") {
            if let Some(rel_gt) = lower[start..].find('>') {
                let body_start = start + rel_gt + 1;
                if let Some(rel_end) = lower[body_start..].find("</title>") {
                    let title = decode_html_entities(html[body_start..body_start + rel_end].trim());
                    if !title.is_empty() {
                        out.title = Some(title);
                    }
                }
            }
        }
    }

    out
}

fn extract_attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let lower = tag.to_lowercase();
    let needle = format!("{name}=");
    let mut search_from = 0usize;
    while let Some(rel) = lower[search_from..].find(&needle) {
        let pos = search_from + rel;
        if pos > 0 && !tag.as_bytes()[pos - 1].is_ascii_whitespace() {
            search_from = pos + needle.len();
            continue;
        }
        let val_start = pos + needle.len();
        let bytes = tag.as_bytes();
        if val_start >= bytes.len() {
            return None;
        }
        let quote = bytes[val_start];
        if quote == b'"' || quote == b'\'' {
            let inner = &tag[val_start + 1..];
            let end = inner.find(quote as char)?;
            return Some(&inner[..end]);
        }
        let inner = &tag[val_start..];
        let end = inner
            .find(|c: char| c.is_ascii_whitespace() || c == '>' || c == '/')
            .unwrap_or(inner.len());
        return Some(&inner[..end]);
    }
    None
}

fn decode_html_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_opengraph_and_title_fallback() {
        let html = r#"
        <html><head>
          <title>Fallback &amp; Title</title>
          <meta content="Описание статьи &quot;Rust&quot;" property="og:description" />
          <meta property="og:image" content="https://example.com/cover.png" />
        </head></html>"#;

        let meta = parse_html_metadata(html);
        assert_eq!(meta.title.as_deref(), Some("Fallback & Title"));
        assert_eq!(
            meta.description.as_deref(),
            Some("Описание статьи \"Rust\"")
        );
        assert_eq!(meta.image.as_deref(), Some("https://example.com/cover.png"));
    }

    #[test]
    fn detects_youtube_urls() {
        assert!(is_youtube_url("https://www.youtube.com/watch?v=dQw4w9WgXcQ"));
        assert!(is_youtube_url("https://youtu.be/dQw4w9WgXcQ"));
        assert!(!is_youtube_url("https://habr.com/ru/articles/1/"));
    }

    #[test]
    fn cleans_wiki_disambiguation_titles() {
        assert_eq!(
            clean_wiki_title("Секреты Лос-Анджелеса (фильм)"),
            "Секреты Лос-Анджелеса"
        );
        assert_eq!(clean_wiki_title("Дюна (фильм, 2021)"), "Дюна");
        assert_eq!(clean_wiki_title("1984 (роман)"), "1984");
        assert_eq!(clean_wiki_title("Интерстеллар"), "Интерстеллар");
    }

    #[test]
    fn extracts_year_and_creator_from_wiki_summary() {
        let summary = WikiSummaryResponse {
            title: Some("Секреты Лос-Анджелеса (фильм)".into()),
            description: Some("фильм 1997 года режиссёра Кёртиса Хэнсона".into()),
            extract: Some("«Секреты Лос-Анджелеса» — американский драматический фильм.".into()),
            originalimage: Some(WikiImage {
                source: "https://upload.wikimedia.org/wikipedia/ru/d/d8/La_confidential.jpg?utm_source=ru".into(),
            }),
            thumbnail: None,
            content_urls: Some(WikiContentUrls {
                desktop: Some(WikiPageUrl {
                    page: Some("https://ru.wikipedia.org/wiki/test".into()),
                }),
            }),
        };
        let meta = parse_wiki_summary(summary, "LA Confidential");
        assert_eq!(meta.title.as_deref(), Some("Секреты Лос-Анджелеса"));
        assert_eq!(meta.year, Some(1997));
        assert_eq!(meta.author_or_creator.as_deref(), Some("Кёртиса Хэнсона"));
        assert_eq!(
            meta.cover_url.as_deref(),
            Some("https://upload.wikimedia.org/wikipedia/ru/d/d8/La_confidential.jpg")
        );
        assert!(meta.aliases.contains(&"LA Confidential".to_string()));
    }
}
