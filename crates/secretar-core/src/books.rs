use crate::config::{BookSourceConfig, BookSourceKind, BooksConfig};
use crate::error::{CoreError, CoreResult};
use async_trait::async_trait;
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, ACCEPT};
use reqwest::{Client, Url};
use serde_json::Value;
use std::collections::HashSet;
use std::fmt;
use std::time::Duration;
use tracing::{debug, warn};

const USER_AGENT: &str = "Secretar/0.1 (https://github.com/a1ienist/Secretar; personal-assistant)";

/// A single downloadable book candidate returned by a `BookCatalog`.
#[derive(Clone)]
pub struct BookCandidate {
    pub title: String,
    pub author: String,
    pub format: String,
    pub source_name: String,
    pub download_url: String,
    pub fallback_url: Option<String>,
    pub cover_url: Option<String>,
    pub year: Option<String>,
    pub auth_headers: Vec<(String, String)>,
}

impl fmt::Debug for BookCandidate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BookCandidate")
            .field("title", &self.title)
            .field("author", &self.author)
            .field("format", &self.format)
            .field("source_name", &self.source_name)
            .field("download_url", &self.download_url)
            .field("fallback_url", &self.fallback_url)
            .field("cover_url", &self.cover_url)
            .field("year", &self.year)
            .field(
                "auth_headers",
                &format!("<{} redacted header(s)>", self.auth_headers.len()),
            )
            .finish()
    }
}

/// Downloaded book payload and optional cover image.
pub struct DownloadedBook {
    pub bytes: Vec<u8>,
    pub ext: String,
    pub cover_bytes: Option<Vec<u8>>,
    pub cover_ext: String,
}

/// Swappable book catalog contract for searching and downloading ebooks.
#[async_trait]
pub trait BookCatalog: Send + Sync {
    async fn search(&self, query: &str, limit: usize) -> Vec<BookCandidate>;
    async fn download(&self, candidate: &BookCandidate) -> CoreResult<DownloadedBook>;
}

/// Hybrid catalog combining user-configured OPDS/JSON sources with legal open-access catalogs
/// (Project Gutenberg via Gutendex, Wikisource RU/EN EPUB, Internet Archive, OpenLibrary, and arXiv PDF).
pub struct HybridBookCatalog {
    config: BooksConfig,
    client: Client,
}

impl HybridBookCatalog {
    pub fn new(config: BooksConfig) -> Self {
        let timeout = Duration::from_secs(config.timeout_secs.max(5));
        let client = Client::builder()
            .user_agent(USER_AGENT)
            .timeout(timeout)
            .redirect(reqwest::redirect::Policy::limited(6))
            .build()
            .unwrap_or_else(|_| Client::new());
        Self { config, client }
    }

    async fn search_json_source(
        &self,
        source: &BookSourceConfig,
        query: &str,
        limit: usize,
    ) -> CoreResult<Vec<BookCandidate>> {
        let url = build_search_url(&source.url, query, Some("q"));
        if url.is_empty() {
            return Ok(Vec::new());
        }
        let auth_headers = build_auth_headers(source);
        let mut req_headers = to_header_map(&auth_headers);
        req_headers.insert(ACCEPT, HeaderValue::from_static("application/json"));

        let resp = self.client.get(&url).headers(req_headers).send().await?;
        let status = resp.status();
        if !status.is_success() {
            return Err(CoreError::Catalog(format!(
                "source '{}' returned HTTP {status}",
                source.name
            )));
        }
        let text = resp.text().await?;
        let data: Value = serde_json::from_str(&text)?;
        Ok(parse_json_book_response(
            &data,
            &url,
            &source.name,
            source.download_url_template.as_deref(),
            &auth_headers,
            limit,
        ))
    }

    async fn search_opds_source(
        &self,
        source: &BookSourceConfig,
        query: &str,
        limit: usize,
    ) -> CoreResult<Vec<BookCandidate>> {
        let raw_url = source.url.trim();
        if raw_url.is_empty() {
            return Ok(Vec::new());
        }
        let auth_headers = build_auth_headers(source);
        let mut used_template = raw_url.contains("{query}") || raw_url.contains("{searchTerms}");
        let mut search_url = build_search_url(raw_url, query, None);

        let resp = self
            .client
            .get(&search_url)
            .headers(to_header_map(&auth_headers))
            .send()
            .await?;
        let status = resp.status();
        if !status.is_success() {
            return Err(CoreError::Catalog(format!(
                "OPDS source '{}' returned HTTP {status}",
                source.name
            )));
        }
        let ctype = resp
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_lowercase();
        let mut body = resp.text().await?;

        if ctype.contains("json") || body.trim_start().starts_with('{') {
            let mut data: Value = serde_json::from_str(&body)?;
            if !used_template {
                if let Some(search_href) = find_opds2_search_href(&data) {
                    let next = build_search_url(&resolve_http_url(&search_url, &search_href), query, Some("q"));
                    if !next.is_empty() && next != search_url {
                        if let Ok(r2) = self
                            .client
                            .get(&next)
                            .headers(to_header_map(&auth_headers))
                            .send()
                            .await
                        {
                            if r2.status().is_success() {
                                if let Ok(t2) = r2.text().await {
                                    if let Ok(d2) = serde_json::from_str::<Value>(&t2) {
                                        search_url = next;
                                        data = d2;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            return Ok(parse_opds2_json(
                &data,
                &search_url,
                &source.name,
                &auth_headers,
                limit,
            ));
        }

        // OPDS 1.2 Atom XML with optional OpenSearch auto-discovery.
        if !used_template {
            if let Some((s_href, s_type)) = find_atom_search_link(&body) {
                let resolved_search = resolve_http_url(&search_url, &s_href);
                let mut template_url = None;
                if s_type.contains("opensearchdescription") {
                    if let Ok(os_resp) = self
                        .client
                        .get(&resolved_search)
                        .headers(to_header_map(&auth_headers))
                        .send()
                        .await
                    {
                        if os_resp.status().is_success() {
                            if let Ok(os_xml) = os_resp.text().await {
                                if let Some(tpl) = find_opensearch_template(&os_xml) {
                                    template_url = Some(resolve_http_url(&resolved_search, &tpl));
                                }
                            }
                        }
                    }
                } else if resolved_search.contains("{searchTerms}")
                    || resolved_search.contains("{query}")
                {
                    template_url = Some(resolved_search);
                }

                if let Some(tpl) = template_url {
                    let next = build_search_url(&tpl, query, Some("q"));
                    if let Ok(r2) = self
                        .client
                        .get(&next)
                        .headers(to_header_map(&auth_headers))
                        .send()
                        .await
                    {
                        if r2.status().is_success() {
                            if let Ok(t2) = r2.text().await {
                                search_url = next;
                                body = t2;
                                used_template = true;
                            }
                        }
                    }
                }
            }
        }

        let filter_query = if used_template { None } else { Some(query) };
        Ok(parse_opds_atom_entries(
            &body,
            &search_url,
            &source.name,
            filter_query,
            &auth_headers,
            limit,
        ))
    }

    async fn search_gutenberg(&self, query: &str, limit: usize) -> CoreResult<Vec<BookCandidate>> {
        let url = format!(
            "https://gutendex.com/books/?search={}",
            percent_encode(query.trim())
        );
        let resp = self.client.get(&url).send().await?;
        if !resp.status().is_success() {
            return Err(CoreError::Catalog(format!(
                "Gutendex returned HTTP {}",
                resp.status()
            )));
        }
        let data: Value = resp.json().await?;
        let results = data
            .get("results")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        let mut items = Vec::new();
        for b in results {
            let Some(fmts) = b.get("formats").and_then(Value::as_object) else {
                continue;
            };
            let (dl_url, ext) = if let Some(u) = fmts
                .get("application/epub+zip")
                .and_then(Value::as_str)
            {
                (u, "epub")
            } else if let Some(u) = fmts
                .get("text/plain; charset=utf-8")
                .or_else(|| fmts.get("text/plain"))
                .and_then(Value::as_str)
            {
                (u, "txt")
            } else {
                continue;
            };
            let title = b
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or("Untitled")
                .to_string();
            let author = b
                .get("authors")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(|a| a.get("name").and_then(Value::as_str))
                        .take(2)
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default();
            let cover_url = fmts
                .get("image/jpeg")
                .and_then(Value::as_str)
                .map(str::to_string);
            items.push(BookCandidate {
                title,
                author,
                format: ext.to_string(),
                source_name: "Gutenberg".to_string(),
                download_url: dl_url.to_string(),
                fallback_url: None,
                cover_url,
                year: None,
                auth_headers: Vec::new(),
            });
            if items.len() >= limit {
                break;
            }
        }
        Ok(items)
    }

    async fn search_openlibrary(&self, query: &str, limit: usize) -> CoreResult<Vec<BookCandidate>> {
        let url = format!(
            "https://openlibrary.org/search.json?q={}&limit=8&fields=title,author_name,first_publish_year,ia,ebook_access,cover_i",
            percent_encode(query.trim())
        );
        let resp = self.client.get(&url).send().await?;
        if !resp.status().is_success() {
            return Err(CoreError::Catalog(format!(
                "OpenLibrary returned HTTP {}",
                resp.status()
            )));
        }
        let data: Value = resp.json().await?;
        let docs = data
            .get("docs")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        let mut items = Vec::new();
        for d in docs {
            if d.get("ebook_access").and_then(Value::as_str) != Some("public") {
                continue;
            }
            let Some(ia) = d
                .get("ia")
                .and_then(Value::as_array)
                .and_then(|arr| arr.first())
                .and_then(Value::as_str)
            else {
                continue;
            };
            let title = d
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or("Untitled")
                .to_string();
            let author = d
                .get("author_name")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(Value::as_str)
                        .take(2)
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default();
            let year = d
                .get("first_publish_year")
                .and_then(Value::as_i64)
                .map(|y| y.to_string());
            let cover_url = d
                .get("cover_i")
                .and_then(Value::as_i64)
                .map(|id| format!("https://covers.openlibrary.org/b/id/{id}-L.jpg"));
            let ia_enc = percent_encode(ia);
            items.push(BookCandidate {
                title,
                author,
                format: "epub".to_string(),
                source_name: "Archive.org".to_string(),
                download_url: format!("https://archive.org/download/{ia_enc}/{ia_enc}.epub"),
                fallback_url: Some(format!("https://archive.org/download/{ia_enc}/{ia_enc}.pdf")),
                cover_url,
                year,
                auth_headers: Vec::new(),
            });
            if items.len() >= limit {
                break;
            }
        }
        Ok(items)
    }

    async fn search_archive_org(&self, query: &str, limit: usize) -> CoreResult<Vec<BookCandidate>> {
        let search_url = format!(
            "https://archive.org/advancedsearch.php?q=mediatype:texts+AND+NOT+access-restricted-item:true+AND+format:EPUB+AND+({})&fl[]=identifier&fl[]=title&fl[]=creator&fl[]=year&rows=5&output=json",
            percent_encode(query.trim())
        );
        let resp = self.client.get(&search_url).send().await?;
        if !resp.status().is_success() {
            return Err(CoreError::Catalog(format!(
                "Archive.org search returned HTTP {}",
                resp.status()
            )));
        }
        let data: Value = resp.json().await?;
        let docs = data
            .get("response")
            .and_then(|r| r.get("docs"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        let cap = limit.min(3);
        let mut items = Vec::new();
        for doc in docs {
            if items.len() >= cap {
                break;
            }
            let Some(id) = doc
                .get("identifier")
                .and_then(Value::as_str)
                .filter(|s| !s.trim().is_empty())
            else {
                continue;
            };
            let id_enc = percent_encode(id);
            let meta_url = format!("https://archive.org/metadata/{id_enc}/files");
            let meta_resp = match self.client.get(&meta_url).send().await {
                Ok(r) if r.status().is_success() => r,
                _ => continue,
            };
            let meta_json: Value = match meta_resp.json().await {
                Ok(v) => v,
                Err(_) => continue,
            };
            let (epub_name, pdf_name) = pick_archive_files(&meta_json);
            let (primary_name, primary_ext, fallback_name) = match (epub_name, pdf_name) {
                (Some(e), p) => (e, "epub", p),
                (None, Some(p)) => (p, "pdf", None),
                (None, None) => continue,
            };
            let dl_url = format!(
                "https://archive.org/download/{id_enc}/{}",
                encode_path_segments(&primary_name)
            );
            let fallback_url = fallback_name.map(|f| {
                format!(
                    "https://archive.org/download/{id_enc}/{}",
                    encode_path_segments(&f)
                )
            });
            let title = doc
                .get("title")
                .and_then(|v| match v {
                    Value::String(s) => Some(s.trim().to_string()),
                    Value::Array(a) => a.first().and_then(Value::as_str).map(|s| s.trim().to_string()),
                    _ => None,
                })
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| id.to_string());
            let author = match doc.get("creator") {
                Some(Value::String(s)) => s.trim().to_string(),
                Some(Value::Array(arr)) => arr
                    .iter()
                    .filter_map(Value::as_str)
                    .take(2)
                    .collect::<Vec<_>>()
                    .join(", "),
                _ => String::new(),
            };
            let year = doc.get("year").and_then(|v| match v {
                Value::String(s) if !s.trim().is_empty() => Some(s.trim().to_string()),
                Value::Number(n) => Some(n.to_string()),
                _ => None,
            });
            items.push(BookCandidate {
                title,
                author,
                format: primary_ext.to_string(),
                source_name: "Archive.org".to_string(),
                download_url: dl_url,
                fallback_url,
                cover_url: Some(format!("https://archive.org/services/img/{id_enc}")),
                year,
                auth_headers: Vec::new(),
            });
        }
        Ok(items)
    }

    async fn search_wikisource(&self, query: &str, limit: usize) -> CoreResult<Vec<BookCandidate>> {
        let lang_code = if has_cyrillic(query) { "ru" } else { "en" };
        let url = format!(
            "https://{lang_code}.wikisource.org/w/api.php?action=query&list=search&srsearch={}&srnamespace=0&srlimit=5&format=json",
            percent_encode(query.trim())
        );
        let resp = self.client.get(&url).send().await?;
        if !resp.status().is_success() {
            return Err(CoreError::Catalog(format!(
                "Wikisource returned HTTP {}",
                resp.status()
            )));
        }
        let data: Value = resp.json().await?;
        Ok(parse_wikisource_hits(&data, lang_code, limit))
    }

    async fn search_arxiv(&self, query: &str, limit: usize) -> CoreResult<Vec<BookCandidate>> {
        let max_results = limit.clamp(1, 5);
        let url = format!(
            "https://export.arxiv.org/api/query?search_query=all:{}&start=0&max_results={max_results}",
            percent_encode(query.trim())
        );
        let resp = self.client.get(&url).send().await?;
        if !resp.status().is_success() {
            return Err(CoreError::Catalog(format!(
                "arXiv returned HTTP {}",
                resp.status()
            )));
        }
        let xml = resp.text().await?;
        Ok(parse_arxiv_atom(&xml, limit))
    }

    async fn fetch_binary_book(
        &self,
        url: &str,
        expected_ext: &str,
        auth_headers: &[(String, String)],
    ) -> CoreResult<Vec<u8>> {
        let max_bytes = self.config.max_download_mb.max(1) * 1024 * 1024;
        let resp = self
            .client
            .get(url)
            .headers(to_header_map(auth_headers))
            .send()
            .await?;
        let status = resp.status();
        if !status.is_success() {
            return Err(CoreError::Catalog(format!("HTTP {status}")));
        }
        if let Some(len) = resp.content_length() {
            if len > max_bytes {
                return Err(CoreError::Catalog(format!(
                    "book exceeds max_download_mb ({} MB)",
                    self.config.max_download_mb
                )));
            }
        }
        let ctype = resp
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_lowercase();
        let bytes = resp.bytes().await?;
        if bytes.len() <= 256 {
            return Err(CoreError::Catalog("downloaded file is too small".to_string()));
        }
        if (bytes.len() as u64) > max_bytes {
            return Err(CoreError::Catalog(format!(
                "book exceeds max_download_mb ({} MB)",
                self.config.max_download_mb
            )));
        }
        if is_binary_book_ext(expected_ext) && (ctype.contains("text/html") || looks_like_html(&bytes))
        {
            return Err(CoreError::Catalog(
                "server returned HTML page instead of book file".to_string(),
            ));
        }
        Ok(bytes.to_vec())
    }
}

#[async_trait]
impl BookCatalog for HybridBookCatalog {
    async fn search(&self, query: &str, limit: usize) -> Vec<BookCandidate> {
        let trimmed = query.trim();
        if trimmed.is_empty() || limit == 0 {
            return Vec::new();
        }

        let mut out = Vec::new();
        let mut seen = HashSet::new();

        let push_unique = |items: Vec<BookCandidate>, out: &mut Vec<BookCandidate>, seen: &mut HashSet<String>| {
            for item in items {
                if out.len() >= limit {
                    break;
                }
                let key = item.download_url.to_lowercase();
                if seen.insert(key) {
                    out.push(item);
                }
            }
        };

        // 1. User-configured OPDS / JSON sources first.
        for source in &self.config.sources {
            if !source.enabled || source.url.trim().is_empty() {
                continue;
            }
            let res = match source.kind {
                BookSourceKind::Json => self.search_json_source(source, trimmed, limit).await,
                BookSourceKind::Opds => self.search_opds_source(source, trimmed, limit).await,
            };
            match res {
                Ok(found) => {
                    debug!(source = %source.name, count = found.len(), "book catalog search ok");
                    push_unique(found, &mut out, &mut seen);
                }
                Err(err) => {
                    warn!(source = %source.name, error = %err, "book catalog search failed");
                }
            }
            if out.len() >= limit {
                return out;
            }
        }

        // 2. Built-in legal open-access catalogs (capped per source for diversity).
        let per_builtin = if limit <= 4 { 2 } else { 3 };
        let order: &[&str] = if has_cyrillic(trimmed) {
            &["wikisource", "archive_org", "gutenberg", "openlibrary", "arxiv"]
        } else {
            &["gutenberg", "archive_org", "wikisource", "openlibrary", "arxiv"]
        };

        for catalog in order {
            if out.len() >= limit {
                break;
            }
            match *catalog {
                "wikisource" if self.config.enable_wikisource => {
                    match self.search_wikisource(trimmed, per_builtin).await {
                        Ok(found) => push_unique(found, &mut out, &mut seen),
                        Err(err) => warn!(error = %err, "Wikisource book search failed"),
                    }
                }
                "archive_org" if self.config.enable_archive_org => {
                    match self.search_archive_org(trimmed, per_builtin).await {
                        Ok(found) => push_unique(found, &mut out, &mut seen),
                        Err(err) => warn!(error = %err, "Archive.org book search failed"),
                    }
                }
                "gutenberg" if self.config.enable_gutenberg => {
                    match self.search_gutenberg(trimmed, per_builtin).await {
                        Ok(found) => push_unique(found, &mut out, &mut seen),
                        Err(err) => warn!(error = %err, "Gutenberg book search failed"),
                    }
                }
                "openlibrary" if self.config.enable_openlibrary => {
                    match self.search_openlibrary(trimmed, per_builtin).await {
                        Ok(found) => push_unique(found, &mut out, &mut seen),
                        Err(err) => warn!(error = %err, "OpenLibrary book search failed"),
                    }
                }
                "arxiv" if self.config.enable_arxiv => {
                    match self.search_arxiv(trimmed, per_builtin).await {
                        Ok(found) => push_unique(found, &mut out, &mut seen),
                        Err(err) => warn!(error = %err, "arXiv PDF search failed"),
                    }
                }
                _ => {}
            }
        }

        out
    }

    async fn download(&self, candidate: &BookCandidate) -> CoreResult<DownloadedBook> {
        let mut ext = candidate.format.trim().trim_start_matches('.').to_lowercase();
        if ext.is_empty() {
            ext = guess_ext_from_mime_or_url("", &candidate.download_url).to_string();
        }

        let bytes = match self
            .fetch_binary_book(&candidate.download_url, &ext, &candidate.auth_headers)
            .await
        {
            Ok(b) => b,
            Err(primary_err) => {
                if let Some(fb_url) = candidate.fallback_url.as_deref() {
                    let fb_ext = if fb_url.to_lowercase().ends_with(".pdf") {
                        "pdf".to_string()
                    } else {
                        guess_ext_from_mime_or_url("", fb_url).to_string()
                    };
                    match self
                        .fetch_binary_book(fb_url, &fb_ext, &candidate.auth_headers)
                        .await
                    {
                        Ok(b) => {
                            ext = fb_ext;
                            b
                        }
                        Err(fb_err) => {
                            return Err(CoreError::Catalog(format!(
                                "download failed: {primary_err}; fallback failed: {fb_err}"
                            )));
                        }
                    }
                } else {
                    return Err(primary_err);
                }
            }
        };

        let mut cover_bytes = None;
        let mut cover_ext = "jpg".to_string();
        if let Some(cover_url) = candidate.cover_url.as_deref().filter(|u| !u.trim().is_empty()) {
            if let Ok(resp) = self
                .client
                .get(cover_url)
                .headers(to_header_map(&candidate.auth_headers))
                .send()
                .await
            {
                if resp.status().is_success() {
                    let ctype = resp
                        .headers()
                        .get(reqwest::header::CONTENT_TYPE)
                        .and_then(|v| v.to_str().ok())
                        .unwrap_or("")
                        .to_lowercase();
                    if let Ok(b) = resp.bytes().await {
                        if b.len() > 400 && !looks_like_html(&b) {
                            cover_ext = if ctype.contains("png") {
                                "png"
                            } else if ctype.contains("webp") {
                                "webp"
                            } else {
                                "jpg"
                            }
                            .to_string();
                            cover_bytes = Some(b.to_vec());
                        }
                    }
                }
            }
        }

        Ok(DownloadedBook {
            bytes,
            ext,
            cover_bytes,
            cover_ext,
        })
    }
}

/* -------------------- Helpers & Parsers -------------------- */

pub fn build_auth_headers(source: &BookSourceConfig) -> Vec<(String, String)> {
    let mut headers = Vec::new();
    let mut has_auth = false;

    if let Some(user) = source.username.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let pass = source.password.as_deref().unwrap_or("");
        let encoded = BASE64.encode(format!("{user}:{pass}").as_bytes());
        headers.push(("Authorization".to_string(), format!("Basic {encoded}")));
        has_auth = true;
    }

    if let Some(token) = source.token.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        if let Some(colon) = token.find(':') {
            let name = token[..colon].trim();
            let val = token[colon + 1..].trim();
            if !name.is_empty()
                && !val.is_empty()
                && name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-')
            {
                headers.push((name.to_string(), val.to_string()));
                return headers;
            }
        }
        if !has_auth {
            let value = if token.len() >= 7 && token[..7].eq_ignore_ascii_case("bearer ") {
                token.to_string()
            } else {
                format!("Bearer {token}")
            };
            headers.push(("Authorization".to_string(), value));
        }
    }

    headers
}

fn to_header_map(headers: &[(String, String)]) -> HeaderMap {
    let mut map = HeaderMap::new();
    for (k, v) in headers {
        if let (Ok(name), Ok(val)) = (
            HeaderName::from_bytes(k.as_bytes()),
            HeaderValue::from_str(v),
        ) {
            map.insert(name, val);
        }
    }
    map
}

pub fn build_search_url(template: &str, query: &str, default_param: Option<&str>) -> String {
    let raw = template.trim();
    if raw.is_empty() {
        return String::new();
    }
    let encoded = percent_encode(query.trim());
    if raw.contains("{query}") || raw.contains("{searchTerms}") {
        return raw
            .replace("{query}", &encoded)
            .replace("{searchTerms}", &encoded);
    }
    if let Some(param) = default_param.filter(|p| !p.is_empty()) {
        if !encoded.is_empty() {
            let sep = if raw.contains('?') { '&' } else { '?' };
            return format!("{raw}{sep}{}={encoded}", percent_encode(param));
        }
    }
    raw.to_string()
}

pub fn resolve_http_url(base_url: &str, href: &str) -> String {
    let raw = href.trim();
    if raw.is_empty() {
        return String::new();
    }
    if raw.starts_with("http://") || raw.starts_with("https://") {
        return raw.to_string();
    }
    if let Ok(base) = Url::parse(base_url) {
        if let Ok(joined) = base.join(raw) {
            return joined.to_string();
        }
    }
    raw.to_string()
}

fn has_cyrillic(s: &str) -> bool {
    s.chars()
        .any(|c| ('\u{0400}'..='\u{04FF}').contains(&c) || ('\u{0500}'..='\u{052F}').contains(&c))
}

fn encode_path_segments(path: &str) -> String {
    path.split('/')
        .map(percent_encode)
        .collect::<Vec<_>>()
        .join("/")
}

/// Extract the best `.epub` filename and optional `.pdf` fallback from an Internet Archive `/metadata/{id}/files` response.
pub fn pick_archive_files(data: &Value) -> (Option<String>, Option<String>) {
    let Some(files) = data.get("result").and_then(Value::as_array) else {
        return (None, None);
    };
    let mut epub: Option<String> = None;
    let mut pdf: Option<String> = None;
    for f in files {
        let Some(name) = f.get("name").and_then(Value::as_str) else {
            continue;
        };
        let lower = name.to_lowercase();
        if lower.ends_with(".epub") && epub.is_none() {
            epub = Some(name.to_string());
        } else if lower.ends_with(".pdf") && !lower.ends_with("_text.pdf") && pdf.is_none() {
            pdf = Some(name.to_string());
        }
    }
    if pdf.is_none() {
        for f in files {
            if let Some(name) = f.get("name").and_then(Value::as_str) {
                if name.to_lowercase().ends_with(".pdf") {
                    pdf = Some(name.to_string());
                    break;
                }
            }
        }
    }
    (epub, pdf)
}

/// Parse Wikimedia Wikisource search API hits into official `ws-export` EPUB candidates.
pub fn parse_wikisource_hits(data: &Value, lang_code: &str, limit: usize) -> Vec<BookCandidate> {
    let Some(hits) = data
        .get("query")
        .and_then(|q| q.get("search"))
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };
    let source_name = format!("Wikisource {}", lang_code.to_uppercase());
    let mut items = Vec::new();
    for h in hits {
        if items.len() >= limit {
            break;
        }
        let Some(title) = h
            .get("title")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|t| !t.is_empty())
        else {
            continue;
        };
        if title.contains('/') {
            continue;
        }
        if let Some(size) = h.get("size").and_then(Value::as_u64) {
            if size < 400 {
                continue;
            }
        }
        let page = title.replace(' ', "_");
        let dl_url = format!(
            "https://ws-export.wmcloud.org/?format=epub&lang={}&page={}",
            percent_encode(lang_code),
            percent_encode(&page)
        );
        items.push(BookCandidate {
            title: title.to_string(),
            author: String::new(),
            format: "epub".to_string(),
            source_name: source_name.clone(),
            download_url: dl_url,
            fallback_url: None,
            cover_url: None,
            year: None,
            auth_headers: Vec::new(),
        });
    }
    items
}

/// Parse arXiv Atom XML search feed into direct PDF candidates.
pub fn parse_arxiv_atom(xml: &str, limit: usize) -> Vec<BookCandidate> {
    let mut items = Vec::new();
    let mut pos = 0;

    while let Some(entry_rel) = xml[pos..].find("<entry") {
        if items.len() >= limit {
            break;
        }
        let start = pos + entry_rel;
        let Some(end_rel) = xml[start..].find("</entry>") else {
            break;
        };
        let end = start + end_rel + "</entry>".len();
        let block = &xml[start..end];
        pos = end;

        let Some(title) = extract_xml_text(block, "title")
            .map(|t| collapse_ws(&unescape_xml(&t)))
            .filter(|t| !t.is_empty())
        else {
            continue;
        };

        let mut authors = Vec::new();
        let mut ap = 0;
        while let Some(ar) = block[ap..].find("<author") {
            let a_start = ap + ar;
            let Some(a_end_rel) = block[a_start..].find("</author>") else {
                break;
            };
            let a_end = a_start + a_end_rel + "</author>".len();
            if let Some(name) = extract_xml_text(&block[a_start..a_end], "name") {
                let clean = collapse_ws(&unescape_xml(&name));
                if !clean.is_empty() {
                    authors.push(clean);
                }
            }
            ap = a_end;
            if authors.len() >= 2 {
                break;
            }
        }

        let year = extract_xml_text(block, "published")
            .map(|p| p.trim().chars().take(4).collect::<String>())
            .filter(|y| y.len() == 4 && y.chars().all(|c| c.is_ascii_digit()));

        let mut pdf_url: Option<String> = None;
        let mut lp = 0;
        while let Some(lr) = block[lp..].find("<link") {
            let l_start = lp + lr;
            let Some(l_end_rel) = block[l_start..].find('>') else {
                break;
            };
            let l_end = l_start + l_end_rel + 1;
            let tag = &block[l_start..l_end];
            lp = l_end;

            let mime = extract_xml_attr(tag, "type")
                .unwrap_or_default()
                .to_lowercase();
            let link_title = extract_xml_attr(tag, "title")
                .unwrap_or_default()
                .to_lowercase();
            if mime.contains("application/pdf") || link_title == "pdf" {
                if let Some(href_raw) = extract_xml_attr(tag, "href") {
                    let mut href = unescape_xml(&href_raw);
                    if href.starts_with("http://") {
                        href = format!("https://{}", &href["http://".len()..]);
                    }
                    if !href.to_lowercase().ends_with(".pdf") {
                        href.push_str(".pdf");
                    }
                    pdf_url = Some(href);
                    break;
                }
            }
        }

        let Some(download_url) = pdf_url else {
            continue;
        };

        items.push(BookCandidate {
            title,
            author: authors.join(", "),
            format: "pdf".to_string(),
            source_name: "arXiv".to_string(),
            download_url,
            fallback_url: None,
            cover_url: None,
            year,
            auth_headers: Vec::new(),
        });
    }

    items
}

fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            _ => {
                out.push('%');
                out.push(hex_upper(byte >> 4));
                out.push(hex_upper(byte & 0x0f));
            }
        }
    }
    out
}

fn hex_upper(n: u8) -> char {
    match n {
        0..=9 => (b'0' + n) as char,
        _ => (b'A' + (n - 10)) as char,
    }
}

fn guess_ext_from_mime_or_url(mime: &str, url: &str) -> &'static str {
    let m = mime.to_lowercase();
    if m.contains("epub") {
        return "epub";
    }
    if m.contains("fb2") || m.contains("fictionbook") {
        return "fb2";
    }
    if m.contains("pdf") {
        return "pdf";
    }
    if m.contains("mobi") || m.contains("x-mobipocket") {
        return "mobi";
    }
    if m.contains("cbz") || m.contains("comicbook+zip") {
        return "cbz";
    }
    if m.contains("text/plain") {
        return "txt";
    }
    let clean = url
        .split('?')
        .next()
        .unwrap_or("")
        .split('#')
        .next()
        .unwrap_or("")
        .to_lowercase();
    for ext in ["epub", "fb2.zip", "fb2", "pdf", "mobi", "azw", "cbz", "docx", "odt", "rtf", "txt"] {
        if clean.ends_with(&format!(".{ext}")) {
            return ext;
        }
    }
    "epub"
}

fn format_rank(ext: &str) -> u8 {
    match ext {
        "epub" => 1,
        "fb2" | "fb2.zip" => 2,
        "pdf" => 3,
        "mobi" | "azw" => 4,
        "cbz" => 5,
        "txt" => 6,
        _ => 99,
    }
}

fn is_binary_book_ext(ext: &str) -> bool {
    matches!(
        ext.to_lowercase().as_str(),
        "epub" | "fb2" | "fb2.zip" | "pdf" | "mobi" | "azw" | "prc" | "cbz" | "docx" | "odt"
    )
}

fn looks_like_html(bytes: &[u8]) -> bool {
    let head_len = bytes.len().min(256);
    let head = String::from_utf8_lossy(&bytes[..head_len])
        .trim_start()
        .to_lowercase();
    head.starts_with("<!doctype html") || head.starts_with("<html")
}

/// Parse a generic Custom JSON book catalog response (root array or `items`/`results`/`books`/`data`).
pub fn parse_json_book_response(
    data: &Value,
    base_url: &str,
    source_name: &str,
    download_url_template: Option<&str>,
    auth_headers: &[(String, String)],
    limit: usize,
) -> Vec<BookCandidate> {
    let list = if let Some(arr) = data.as_array() {
        arr
    } else if let Some(arr) = data
        .get("items")
        .or_else(|| data.get("results"))
        .or_else(|| data.get("books"))
        .or_else(|| data.get("data"))
        .and_then(Value::as_array)
    {
        arr
    } else {
        return Vec::new();
    };

    let mut items = Vec::new();
    for row in list {
        if items.len() >= limit {
            break;
        }
        let Some(obj) = row.as_object() else {
            continue;
        };

        let raw_dl = ["download_url", "file_url", "epub_url", "url", "link"]
            .iter()
            .find_map(|k| obj.get(*k).and_then(Value::as_str))
            .filter(|s| !s.trim().is_empty())
            .map(str::to_string)
            .or_else(|| {
                let tpl = download_url_template.filter(|t| !t.trim().is_empty())?;
                let id_val = obj.get("id")?;
                let id_str = match id_val {
                    Value::String(s) => s.clone(),
                    Value::Number(n) => n.to_string(),
                    _ => return None,
                };
                if id_str.trim().is_empty() {
                    return None;
                }
                Some(tpl.replace("{id}", &percent_encode(id_str.trim())))
            });

        let Some(raw_dl) = raw_dl else {
            continue;
        };
        let download_url = resolve_http_url(base_url, &raw_dl);
        let mime = obj
            .get("mime_type")
            .or_else(|| obj.get("content_type"))
            .and_then(Value::as_str)
            .unwrap_or("");
        let format = ["format", "ext", "extension"]
            .iter()
            .find_map(|k| obj.get(*k).and_then(Value::as_str))
            .map(|s| s.trim().trim_start_matches('.').to_lowercase())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| guess_ext_from_mime_or_url(mime, &download_url).to_string());

        let title = obj
            .get("title")
            .or_else(|| obj.get("name"))
            .and_then(Value::as_str)
            .unwrap_or("Untitled")
            .trim()
            .to_string();

        let author = match obj
            .get("authors")
            .or_else(|| obj.get("author"))
            .or_else(|| obj.get("creator"))
        {
            Some(Value::Array(arr)) => arr
                .iter()
                .filter_map(|v| {
                    v.as_str()
                        .or_else(|| v.get("name").and_then(Value::as_str))
                })
                .take(2)
                .collect::<Vec<_>>()
                .join(", "),
            Some(Value::String(s)) => s.trim().to_string(),
            _ => String::new(),
        };

        let cover_url = ["cover_url", "cover", "image", "thumbnail"]
            .iter()
            .find_map(|k| obj.get(*k).and_then(Value::as_str))
            .filter(|s| !s.trim().is_empty())
            .map(|s| resolve_http_url(base_url, s));

        let fallback_url = obj
            .get("fallback_url")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .map(|s| resolve_http_url(base_url, s));

        let year = obj.get("year").and_then(|v| match v {
            Value::String(s) if !s.trim().is_empty() => Some(s.trim().to_string()),
            Value::Number(n) => Some(n.to_string()),
            _ => None,
        });

        items.push(BookCandidate {
            title,
            author,
            format,
            source_name: source_name.to_string(),
            download_url,
            fallback_url,
            cover_url,
            year,
            auth_headers: auth_headers.to_vec(),
        });
    }
    items
}

fn find_opds2_search_href(data: &Value) -> Option<String> {
    data.get("links")
        .and_then(Value::as_array)?
        .iter()
        .find(|l| l.get("rel").and_then(Value::as_str) == Some("search"))
        .and_then(|l| l.get("href").and_then(Value::as_str))
        .map(str::to_string)
}

/// Parse an OPDS 2.0 JSON publication feed.
pub fn parse_opds2_json(
    data: &Value,
    feed_url: &str,
    source_name: &str,
    auth_headers: &[(String, String)],
    limit: usize,
) -> Vec<BookCandidate> {
    let Some(pubs) = data.get("publications").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut items = Vec::new();
    for pub_val in pubs {
        if items.len() >= limit {
            break;
        }
        let meta = pub_val.get("metadata").unwrap_or(&Value::Null);
        let links = pub_val
            .get("links")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut best: Option<(String, &'static str, u8)> = None;
        for l in &links {
            let Some(href) = l.get("href").and_then(Value::as_str) else {
                continue;
            };
            let rel = l
                .get("rel")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_lowercase();
            if !rel.is_empty() && !rel.contains("acquisition") && rel != "enclosure" && rel != "alternate" {
                continue;
            }
            let mime = l.get("type").and_then(Value::as_str).unwrap_or("");
            let ext = guess_ext_from_mime_or_url(mime, href);
            let rank = format_rank(ext);
            if best.as_ref().map(|b| rank < b.2).unwrap_or(true) {
                best = Some((resolve_http_url(feed_url, href), ext, rank));
            }
        }
        let Some((download_url, ext, _)) = best else {
            continue;
        };
        let title = meta
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or("Untitled")
            .trim()
            .to_string();
        let author = match meta.get("author") {
            Some(Value::Array(arr)) => arr
                .iter()
                .filter_map(|a| a.as_str().or_else(|| a.get("name").and_then(Value::as_str)))
                .take(2)
                .collect::<Vec<_>>()
                .join(", "),
            Some(Value::String(s)) => s.trim().to_string(),
            Some(Value::Object(o)) => o
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            _ => String::new(),
        };
        let cover_url = pub_val
            .get("images")
            .and_then(Value::as_array)
            .and_then(|arr| arr.first())
            .and_then(|i| i.get("href").and_then(Value::as_str))
            .map(|h| resolve_http_url(feed_url, h));
        items.push(BookCandidate {
            title,
            author,
            format: ext.to_string(),
            source_name: source_name.to_string(),
            download_url,
            fallback_url: None,
            cover_url,
            year: None,
            auth_headers: auth_headers.to_vec(),
        });
    }
    items
}

fn find_atom_search_link(xml: &str) -> Option<(String, String)> {
    let mut pos = 0;
    while let Some(rel_idx) = xml[pos..].find("<link") {
        let start = pos + rel_idx;
        let end = xml[start..].find('>').map(|i| start + i + 1)?;
        let tag = &xml[start..end];
        pos = end;
        if extract_xml_attr(tag, "rel")
            .map(|r| r.eq_ignore_ascii_case("search"))
            .unwrap_or(false)
        {
            if let Some(href) = extract_xml_attr(tag, "href") {
                let stype = extract_xml_attr(tag, "type")
                    .unwrap_or_default()
                    .to_lowercase();
                return Some((unescape_xml(&href), stype));
            }
        }
    }
    None
}

fn find_opensearch_template(xml: &str) -> Option<String> {
    let mut pos = 0;
    while let Some(rel_idx) = xml[pos..].find("<Url") {
        let start = pos + rel_idx;
        let end = xml[start..].find('>').map(|i| start + i + 1)?;
        let tag = &xml[start..end];
        pos = end;
        let stype = extract_xml_attr(tag, "type")
            .unwrap_or_default()
            .to_lowercase();
        if stype.is_empty() || stype.contains("atom") || stype.contains("opds") {
            if let Some(tpl) = extract_xml_attr(tag, "template") {
                return Some(unescape_xml(&tpl));
            }
        }
    }
    None
}

/// Lightweight OPDS 1.2 Atom XML parser extracting `<entry>` metadata, cover, and best download link.
pub fn parse_opds_atom_entries(
    xml: &str,
    feed_url: &str,
    source_name: &str,
    filter_query: Option<&str>,
    auth_headers: &[(String, String)],
    limit: usize,
) -> Vec<BookCandidate> {
    let q_lower = filter_query
        .map(|q| q.trim().to_lowercase())
        .filter(|q| !q.is_empty());
    let mut items = Vec::new();
    let mut pos = 0;

    while let Some(entry_rel) = xml[pos..].find("<entry") {
        if items.len() >= limit {
            break;
        }
        let start = pos + entry_rel;
        let Some(end_rel) = xml[start..].find("</entry>") else {
            break;
        };
        let end = start + end_rel + "</entry>".len();
        let block = &xml[start..end];
        pos = end;

        let title = extract_xml_text(block, "title")
            .map(|t| collapse_ws(&unescape_xml(&t)))
            .unwrap_or_else(|| "Untitled".to_string());

        let mut authors = Vec::new();
        let mut ap = 0;
        while let Some(ar) = block[ap..].find("<author") {
            let a_start = ap + ar;
            let Some(a_end_rel) = block[a_start..].find("</author>") else {
                break;
            };
            let a_end = a_start + a_end_rel + "</author>".len();
            if let Some(name) = extract_xml_text(&block[a_start..a_end], "name") {
                let clean = collapse_ws(&unescape_xml(&name));
                if !clean.is_empty() {
                    authors.push(clean);
                }
            }
            ap = a_end;
            if authors.len() >= 2 {
                break;
            }
        }
        let author = authors.join(", ");

        if let Some(ref ql) = q_lower {
            let hay = format!("{title} {author}").to_lowercase();
            if !hay.contains(ql) {
                continue;
            }
        }

        let mut best: Option<(String, &'static str, u8)> = None;
        let mut cover_url: Option<String> = None;
        let mut thumb_url: Option<String> = None;
        let mut lp = 0;
        while let Some(lr) = block[lp..].find("<link") {
            let l_start = lp + lr;
            let Some(l_end_rel) = block[l_start..].find('>') else {
                break;
            };
            let l_end = l_start + l_end_rel + 1;
            let tag = &block[l_start..l_end];
            lp = l_end;

            let Some(href_raw) = extract_xml_attr(tag, "href") else {
                continue;
            };
            let href = resolve_http_url(feed_url, &unescape_xml(&href_raw));
            let rel = extract_xml_attr(tag, "rel")
                .unwrap_or_default()
                .to_lowercase();
            let mime = extract_xml_attr(tag, "type")
                .unwrap_or_default()
                .to_lowercase();

            if rel.contains("image") && !rel.contains("thumbnail") && cover_url.is_none() {
                cover_url = Some(href.clone());
            } else if rel.contains("thumbnail") && thumb_url.is_none() {
                thumb_url = Some(href.clone());
            }

            if rel.contains("acquisition") || rel == "enclosure" {
                let ext = guess_ext_from_mime_or_url(&mime, &href);
                let rank = format_rank(ext);
                if best.as_ref().map(|b| rank < b.2).unwrap_or(true) {
                    best = Some((href, ext, rank));
                }
            }
        }
        let cover_url = cover_url.or(thumb_url);

        let Some((download_url, ext, _)) = best else {
            continue;
        };

        items.push(BookCandidate {
            title,
            author,
            format: ext.to_string(),
            source_name: source_name.to_string(),
            download_url,
            fallback_url: None,
            cover_url,
            year: None,
            auth_headers: auth_headers.to_vec(),
        });
    }

    items
}

fn extract_xml_text(block: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}");
    let start_idx = block.find(&open)?;
    let after_open = block[start_idx..].find('>')?;
    let content_start = start_idx + after_open + 1;
    let close = format!("</{tag}>");
    let content_end = block[content_start..].find(&close)?;
    Some(block[content_start..content_start + content_end].to_string())
}

fn extract_xml_attr(tag: &str, attr: &str) -> Option<String> {
    let bytes = tag.as_bytes();
    let needle = attr.as_bytes();
    let mut i = 0;
    while i + needle.len() < bytes.len() {
        if bytes[i..i + needle.len()].eq_ignore_ascii_case(needle) {
            let prev_ok = i == 0 || bytes[i - 1].is_ascii_whitespace();
            let mut j = i + needle.len();
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if prev_ok && j < bytes.len() && bytes[j] == b'=' {
                j += 1;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < bytes.len() && (bytes[j] == b'"' || bytes[j] == b'\'') {
                    let quote = bytes[j];
                    let val_start = j + 1;
                    if let Some(rel_end) = bytes[val_start..].iter().position(|&b| b == quote) {
                        return Some(tag[val_start..val_start + rel_end].to_string());
                    }
                }
            }
        }
        i += 1;
    }
    None
}

fn unescape_xml(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

fn collapse_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_search_urls_with_placeholder_or_param() {
        assert_eq!(
            build_search_url("http://127.0.0.1:8000/api/books?q={query}", "dune messiah", Some("q")),
            "http://127.0.0.1:8000/api/books?q=dune%20messiah"
        );
        assert_eq!(
            build_search_url("https://example.com/search?s={searchTerms}", "gogol", Some("q")),
            "https://example.com/search?s=gogol"
        );
        assert_eq!(
            build_search_url("https://example.com/api/books", "rust", Some("q")),
            "https://example.com/api/books?q=rust"
        );
        assert_eq!(
            build_search_url("https://example.com/api/books?lang=ru", "рим", Some("q")),
            "https://example.com/api/books?lang=ru&q=%D1%80%D0%B8%D0%BC"
        );
    }

    #[test]
    fn builds_bearer_custom_header_and_basic_auth() {
        let bearer = BookSourceConfig {
            name: "s1".into(),
            kind: BookSourceKind::Json,
            url: "https://example.com".into(),
            download_url_template: None,
            token: Some("secret123".into()),
            username: None,
            password: None,
            enabled: true,
        };
        assert_eq!(
            build_auth_headers(&bearer),
            vec![("Authorization".into(), "Bearer secret123".into())]
        );

        let custom = BookSourceConfig {
            token: Some("X-Api-Key: abc".into()),
            ..bearer.clone()
        };
        assert_eq!(
            build_auth_headers(&custom),
            vec![("X-Api-Key".into(), "abc".into())]
        );

        let basic = BookSourceConfig {
            token: None,
            username: Some("u".into()),
            password: Some("p".into()),
            ..bearer
        };
        let hdrs = build_auth_headers(&basic);
        assert_eq!(hdrs.len(), 1);
        assert_eq!(hdrs[0].0, "Authorization");
        assert!(hdrs[0].1.starts_with("Basic "));
    }

    #[test]
    fn parses_custom_json_array_results_and_id_template() {
        let raw_arr: Value = serde_json::json!([
            {
                "title": "Dead Souls",
                "authors": ["Nikolai Gogol"],
                "format": "epub",
                "download_url": "/files/dead-souls.epub",
                "cover_url": "/covers/dead.jpg",
                "year": 1842
            }
        ]);
        let items = parse_json_book_response(
            &raw_arr,
            "https://lib.example.com/api/search?q=gogol",
            "My Lib",
            None,
            &[],
            5,
        );
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "Dead Souls");
        assert_eq!(items[0].author, "Nikolai Gogol");
        assert_eq!(items[0].download_url, "https://lib.example.com/files/dead-souls.epub");
        assert_eq!(items[0].cover_url.as_deref(), Some("https://lib.example.com/covers/dead.jpg"));
        assert_eq!(items[0].year.as_deref(), Some("1842"));

        let wrapped: Value = serde_json::json!({
            "results": [
                {
                    "id": "book 42",
                    "name": "The Rust Book",
                    "author": "Steve Klabnik",
                    "ext": "pdf"
                }
            ]
        });
        let items2 = parse_json_book_response(
            &wrapped,
            "http://127.0.0.1:8000/api/books?q=rust",
            "Local API",
            Some("http://127.0.0.1:8000/api/books/{id}/download"),
            &[],
            5,
        );
        assert_eq!(items2.len(), 1);
        assert_eq!(items2[0].format, "pdf");
        assert_eq!(
            items2[0].download_url,
            "http://127.0.0.1:8000/api/books/book%2042/download"
        );
    }

    #[test]
    fn parses_opds_atom_and_opds2_json_preferring_epub() {
        let atom = r#"
<feed xmlns="http://www.w3.org/2005/Atom">
  <entry>
    <title>Война и мир</title>
    <author><name>Лев Толстой</name></author>
    <link rel="http://opds-spec.org/image" href="/img/cover.jpg" type="image/jpeg"/>
    <link rel="http://opds-spec.org/acquisition" href="/dl/war.pdf" type="application/pdf"/>
    <link rel="http://opds-spec.org/acquisition" href="/dl/war.epub" type="application/epub+zip"/>
  </entry>
</feed>"#;
        let entries = parse_opds_atom_entries(
            atom,
            "https://opds.example.com/catalog",
            "Home OPDS",
            Some("война"),
            &[],
            5,
        );
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].title, "Война и мир");
        assert_eq!(entries[0].author, "Лев Толстой");
        assert_eq!(entries[0].format, "epub");
        assert_eq!(entries[0].download_url, "https://opds.example.com/dl/war.epub");
        assert_eq!(entries[0].cover_url.as_deref(), Some("https://opds.example.com/img/cover.jpg"));

        let opds2: Value = serde_json::json!({
            "publications": [
                {
                    "metadata": { "title": "1984", "author": { "name": "George Orwell" } },
                    "links": [
                        { "rel": "http://opds-spec.org/acquisition", "href": "/1984.fb2", "type": "application/fb2+xml" },
                        { "rel": "http://opds-spec.org/acquisition", "href": "/1984.epub", "type": "application/epub+zip" }
                    ],
                    "images": [{ "href": "/1984.jpg" }]
                }
            ]
        });
        let parsed2 = parse_opds2_json(&opds2, "https://opds2.example.com/feed", "OPDS2", &[], 5);
        assert_eq!(parsed2.len(), 1);
        assert_eq!(parsed2[0].format, "epub");
        assert_eq!(parsed2[0].download_url, "https://opds2.example.com/1984.epub");
    }

    #[test]
    fn picks_archive_org_epub_and_pdf_files() {
        let meta: Value = serde_json::json!({
            "result": [
                { "name": "book_images.zip", "format": "Images ZIP" },
                { "name": "Гоголь Николай Мертвые души.epub", "format": "EPUB" },
                { "name": "sub/book.pdf", "format": "Text PDF" }
            ]
        });
        let (epub, pdf) = pick_archive_files(&meta);
        assert_eq!(epub.as_deref(), Some("Гоголь Николай Мертвые души.epub"));
        assert_eq!(pdf.as_deref(), Some("sub/book.pdf"));
        assert_eq!(
            encode_path_segments("sub/my book.pdf"),
            "sub/my%20book.pdf"
        );
    }

    #[test]
    fn parses_wikisource_hits_skipping_subpages_and_stubs() {
        let data: Value = serde_json::json!({
            "query": {
                "search": [
                    { "title": "Мёртвые души (Гоголь)", "size": 4957 },
                    { "title": "Мёртвые души/Глава 1", "size": 12000 },
                    { "title": "Короткая страница", "size": 120 }
                ]
            }
        });
        let hits = parse_wikisource_hits(&data, "ru", 5);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].title, "Мёртвые души (Гоголь)");
        assert_eq!(hits[0].source_name, "Wikisource RU");
        assert_eq!(hits[0].format, "epub");
        assert!(hits[0].download_url.starts_with("https://ws-export.wmcloud.org/?format=epub&lang=ru&page="));
        assert!(hits[0].download_url.contains("%D0%9C%D1%91%D1%80%D1%82%D0%B2%D1%8B%D0%B5_%D0%B4%D1%83%D1%88%D0%B8"));
    }

    #[test]
    fn parses_arxiv_atom_feed_into_https_pdf_candidates() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <entry>
    <title>Attention Is All You Need</title>
    <published>2017-06-12T17:57:34Z</published>
    <author><name>Ashish Vaswani</name></author>
    <author><name>Noam Shazeer</name></author>
    <author><name>Niki Parmar</name></author>
    <link href="http://arxiv.org/pdf/1706.03762v7" rel="related" type="application/pdf" title="pdf"/>
  </entry>
</feed>"#;
        let hits = parse_arxiv_atom(xml, 3);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].title, "Attention Is All You Need");
        assert_eq!(hits[0].author, "Ashish Vaswani, Noam Shazeer");
        assert_eq!(hits[0].year.as_deref(), Some("2017"));
        assert_eq!(hits[0].format, "pdf");
        assert_eq!(hits[0].source_name, "arXiv");
        assert_eq!(hits[0].download_url, "https://arxiv.org/pdf/1706.03762v7.pdf");
    }
}
