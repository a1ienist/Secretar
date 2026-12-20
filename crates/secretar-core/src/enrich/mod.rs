use crate::config::EnrichmentConfig;
use crate::domain::{EnrichedMetadata, ExtractedItem};
use async_trait::async_trait;
use reqwest::Client;
use serde::Deserialize;
use std::path::Path;
use std::time::Duration;
use tracing::{debug, warn};

/// Optional metadata/cover enrichment contract.
/// Implementations MUST never fail card creation when offline or rate-limited.
#[async_trait]
pub trait Enricher: Send + Sync {
    async fn enrich(&self, item: &ExtractedItem) -> EnrichedMetadata;

    /// Download a remote cover image locally into `dest_dir`, returning the saved filename.
    async fn download_cover(&self, url: &str, dest_dir: &Path, stem: &str) -> Option<String>;
}

/// Hybrid enricher supporting YouTube oEmbed, generic HTML OpenGraph metadata,
/// OpenLibrary books, and optional TMDB movies — with graceful offline fallback.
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
            .user_agent("Secretar/0.1 (local personal assistant)")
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
            description: None,
            cover_url: data.thumbnail_url,
            author_or_creator: data.author_name,
            year: None,
            source_url: Some(url.to_string()),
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
            author_or_creator: None,
            year: None,
            source_url: Some(url.to_string()),
        })
    }

    async fn enrich_book(&self, title: &str) -> Option<EnrichedMetadata> {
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
            description: None,
            cover_url,
            author_or_creator: author,
            year: doc.first_publish_year,
            source_url: None,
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
            description,
            cover_url,
            author_or_creator: None,
            year,
            source_url: None,
        })
    }
}

#[async_trait]
impl Enricher for HybridEnricher {
    async fn enrich(&self, item: &ExtractedItem) -> EnrichedMetadata {
        if !self.enabled {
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

        if type_lower == "book" || shelf_lower.contains("книг") {
            debug!(title = %item.title, "enriching book via OpenLibrary");
            if let Some(meta) = self.enrich_book(&item.title).await {
                return meta;
            }
            warn!(title = %item.title, "OpenLibrary lookup failed; continuing offline");
        } else if type_lower == "movie" || shelf_lower.contains("фильм") {
            if let Some(api_key) = self.tmdb_api_key.as_deref() {
                debug!(title = %item.title, "enriching movie via TMDB");
                if let Some(meta) = self.enrich_movie_tmdb(&item.title, api_key).await {
                    return meta;
                }
                warn!(title = %item.title, "TMDB lookup failed; continuing offline");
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

    // Parse `<meta ...>` tags for og:title, og:description, description, og:image.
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

    // Fallback to `<title>...</title>` when `og:title` is missing.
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
        // Ensure we matched a full attribute name (preceded by whitespace).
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
}
