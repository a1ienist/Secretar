use crate::config::{AppLanguage, EnrichmentConfig};
use crate::domain::{EnrichedMetadata, ExtractedItem};
use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;
use tracing::{debug, info, warn};

const USER_AGENT: &str = "Secretar/0.1 (https://github.com/a1ienist/Secretar; personal-assistant)";

/// Optional metadata/cover enrichment contract.
/// Implementations MUST never fail card creation when offline or rate-limited.
#[async_trait]
pub trait Enricher: Send + Sync {
    async fn enrich(&self, item: &ExtractedItem, lang: AppLanguage) -> EnrichedMetadata;

    /// Download a remote cover image locally into `dest_dir`, returning the saved filename.
    async fn download_cover(&self, url: &str, dest_dir: &Path, stem: &str) -> Option<String>;
}

/// Hybrid enricher supporting YouTube oEmbed, generic HTML OpenGraph + full-text reader,
/// keyless Russian article search (CyberLeninka), keyless English article search (OpenAlex + DOAJ),
/// bilingual Wikipedia (summaries + full analytical text), OpenLibrary, and optional TMDB.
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
    #[serde(default)]
    snippet: String,
}

#[derive(Deserialize)]
struct WikiLanglinksResponse {
    query: Option<WikiLanglinksQuery>,
}

#[derive(Deserialize)]
struct WikiLanglinksQuery {
    #[serde(default)]
    pages: HashMap<String, WikiLanglinksPage>,
}

#[derive(Deserialize)]
struct WikiLanglinksPage {
    #[serde(default)]
    langlinks: Vec<WikiLanglink>,
}

#[derive(Deserialize)]
struct WikiLanglink {
    #[serde(rename = "*")]
    title: String,
}

#[derive(Deserialize)]
struct WikiSummaryResponse {
    #[serde(rename = "type", default)]
    page_type: Option<String>,
    title: Option<String>,
    description: Option<String>,
    extract: Option<String>,
    originalimage: Option<WikiImage>,
    thumbnail: Option<WikiImage>,
    content_urls: Option<WikiContentUrls>,
}

#[derive(Clone, Deserialize)]
struct ShikimoriAnimeHit {
    id: u64,
    #[serde(default)]
    name: String,
    russian: Option<String>,
    #[serde(default)]
    url: String,
    aired_on: Option<String>,
    kind: Option<String>,
    image: Option<ShikimoriImage>,
}

#[derive(Deserialize)]
struct ShikimoriAnimeDetail {
    #[serde(default)]
    name: String,
    russian: Option<String>,
    #[serde(default)]
    english: Vec<Option<String>>,
    #[serde(default)]
    url: String,
    aired_on: Option<String>,
    kind: Option<String>,
    description: Option<String>,
    image: Option<ShikimoriImage>,
    #[serde(default)]
    studios: Vec<ShikimoriStudio>,
}

#[derive(Clone, Deserialize)]
struct ShikimoriImage {
    original: Option<String>,
}

#[derive(Deserialize)]
struct ShikimoriStudio {
    name: String,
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
struct WikiFullExtractResponse {
    query: Option<WikiFullExtractQuery>,
}

#[derive(Deserialize)]
struct WikiFullExtractQuery {
    #[serde(default)]
    pages: HashMap<String, WikiFullExtractPage>,
}

#[derive(Deserialize)]
struct WikiFullExtractPage {
    extract: Option<String>,
}

#[derive(Serialize)]
struct CyberLeninkaSearchRequest<'a> {
    mode: &'a str,
    q: &'a str,
    size: u32,
    from: u32,
}

#[derive(Deserialize)]
struct CyberLeninkaSearchResponse {
    #[serde(default)]
    articles: Vec<CyberLeninkaHit>,
}

#[derive(Deserialize)]
struct CyberLeninkaHit {
    #[serde(default)]
    name: String,
    #[serde(default)]
    link: String,
    #[serde(default)]
    annotation: String,
    #[serde(default)]
    authors: Vec<String>,
    year: Option<u16>,
}

#[derive(Deserialize)]
struct OpenAlexResponse {
    #[serde(default)]
    results: Vec<OpenAlexWork>,
}

#[derive(Deserialize)]
struct OpenAlexWork {
    title: Option<String>,
    publication_year: Option<u16>,
    doi: Option<String>,
    #[serde(default)]
    authorships: Vec<OpenAlexAuthorship>,
    open_access: Option<OpenAlexOa>,
    primary_location: Option<OpenAlexLocation>,
    abstract_inverted_index: Option<HashMap<String, Vec<usize>>>,
}

#[derive(Deserialize)]
struct OpenAlexAuthorship {
    author: Option<OpenAlexAuthor>,
}

#[derive(Deserialize)]
struct OpenAlexAuthor {
    display_name: Option<String>,
}

#[derive(Deserialize)]
struct OpenAlexOa {
    oa_url: Option<String>,
}

#[derive(Deserialize)]
struct OpenAlexLocation {
    landing_page_url: Option<String>,
}

#[derive(Deserialize)]
struct DoajResponse {
    #[serde(default)]
    results: Vec<DoajResult>,
}

#[derive(Deserialize)]
struct DoajResult {
    #[serde(default)]
    bibjson: DoajBibJson,
}

#[derive(Default, Deserialize)]
struct DoajBibJson {
    title: Option<String>,
    year: Option<String>,
    #[serde(rename = "abstract")]
    summary: Option<String>,
    #[serde(default)]
    author: Vec<DoajAuthor>,
    #[serde(default)]
    link: Vec<DoajLink>,
}

#[derive(Deserialize)]
struct DoajAuthor {
    name: Option<String>,
}

#[derive(Deserialize)]
struct DoajLink {
    #[serde(rename = "type")]
    kind: Option<String>,
    url: Option<String>,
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
        let full_text = extract_html_article_text(&html, 12_000);
        Some(EnrichedMetadata {
            title: parsed.title,
            description: parsed.description,
            full_text: if full_text.is_empty() {
                None
            } else {
                Some(full_text)
            },
            cover_url: parsed.image,
            source_url: Some(url.to_string()),
            ..Default::default()
        })
    }

    async fn try_fetch_html_body(&self, url: &str) -> Option<(String, Option<String>)> {
        let lower = url.to_lowercase();
        if !lower.starts_with("http") || lower.split('?').next().unwrap_or("").ends_with(".pdf") {
            return None;
        }
        let resp = self.client.get(url).send().await.ok()?;
        if !resp.status().is_success() {
            return None;
        }
        let ctype = resp
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_lowercase();
        if !ctype.is_empty() && !ctype.contains("html") {
            return None;
        }
        let html = resp.text().await.ok()?;
        let meta = parse_html_metadata(&html);
        let body = extract_html_article_text(&html, 10_000);
        Some((body, meta.image))
    }

    async fn enrich_openalex(&self, raw_query: &str) -> Option<EnrichedMetadata> {
        let cleaned = clean_search_query(raw_query);
        if cleaned.is_empty() {
            return None;
        }
        let url = format!(
            "https://api.openalex.org/works?search={}&filter=language:en&per-page=6",
            percent_encode(&cleaned)
        );
        let resp = self.client.get(&url).send().await.ok()?;
        if !resp.status().is_success() {
            return None;
        }
        let parsed: OpenAlexResponse = resp.json().await.ok()?;
        let best = parsed
            .results
            .into_iter()
            .filter_map(|w| {
                let title = w.title.as_deref()?.trim().to_string();
                if title.is_empty() {
                    return None;
                }
                let abstract_text = w
                    .abstract_inverted_index
                    .as_ref()
                    .map(reconstruct_openalex_abstract)
                    .unwrap_or_default();
                let word_count = abstract_text.split_whitespace().count();
                let oa_url = w.open_access.as_ref().and_then(|oa| oa.oa_url.clone());
                let landing = w
                    .primary_location
                    .as_ref()
                    .and_then(|l| l.landing_page_url.clone());
                let source_url = oa_url.clone().or(landing).or_else(|| w.doi.clone());
                let mut score: i32 = 0;
                let title_rel = query_relevance_score(&title, &cleaned);
                let abs_rel = query_relevance_score(&abstract_text, &cleaned);
                if title_rel == 0 && abs_rel == 0 {
                    return None;
                }
                score += (title_rel as i32) * 15 + (abs_rel as i32) * 5;
                if word_count >= 40 {
                    score += 20;
                } else if word_count >= 15 {
                    score += 10;
                }
                if oa_url.is_some() {
                    score += 10;
                }
                if source_url.is_some() {
                    score += 8;
                }
                if let Some(y) = w.publication_year {
                    if y >= 2015 {
                        score += 4;
                    }
                }
                Some((score, w, title, abstract_text, source_url))
            })
            .max_by_key(|(s, ..)| *s)?;

        let (_, work, title, abstract_text, source_url) = best;
        let authors = work
            .authorships
            .into_iter()
            .filter_map(|a| a.author.and_then(|au| au.display_name))
            .take(4)
            .collect::<Vec<_>>()
            .join(", ");

        let short_desc = match (work.publication_year, authors.is_empty()) {
            (Some(y), false) => format!("Research article ({y}), {authors}"),
            (Some(y), true) => format!("Research article ({y})"),
            (None, false) => format!("Research article, {authors}"),
            (None, true) => "Research article (OpenAlex)".to_string(),
        };

        let mut full_text = abstract_text.clone();
        let mut cover_url = None;
        if let Some(ref link) = source_url {
            if let Some((body, img)) = self.try_fetch_html_body(link).await {
                if cover_url.is_none() {
                    cover_url = img;
                }
                if body.chars().count() > 200 {
                    full_text = if full_text.is_empty() {
                        body
                    } else {
                        format!("{full_text}\n\n{body}")
                    };
                }
            }
        }

        if full_text.is_empty() && source_url.is_none() {
            return None;
        }

        info!(title = %title, chars = full_text.chars().count(), "found OpenAlex English article");
        Some(EnrichedMetadata {
            title: Some(title),
            description: Some(short_desc.clone()),
            short_description: Some(short_desc),
            extract: if abstract_text.is_empty() {
                None
            } else {
                Some(abstract_text)
            },
            full_text: if full_text.is_empty() {
                None
            } else {
                Some(full_text)
            },
            cover_url,
            author_or_creator: if authors.is_empty() {
                None
            } else {
                Some(authors)
            },
            year: work.publication_year,
            source_url,
            aliases: Vec::new(),
        })
    }

    async fn enrich_doaj(&self, raw_query: &str) -> Option<EnrichedMetadata> {
        let cleaned = clean_search_query(raw_query);
        if cleaned.is_empty() {
            return None;
        }
        let url = format!(
            "https://doaj.org/api/search/articles/{}?pageSize=4",
            percent_encode(&cleaned)
        );
        let resp = self.client.get(&url).send().await.ok()?;
        if !resp.status().is_success() {
            return None;
        }
        let parsed: DoajResponse = resp.json().await.ok()?;
        let best = parsed
            .results
            .into_iter()
            .map(|r| r.bibjson)
            .filter_map(|b| {
                let title = b.title.as_deref()?.trim().to_string();
                if title.is_empty() {
                    return None;
                }
                let abs = b.summary.as_deref().unwrap_or("");
                let title_rel = query_relevance_score(&title, &cleaned);
                let abs_rel = query_relevance_score(abs, &cleaned);
                if title_rel == 0 && abs_rel == 0 {
                    return None;
                }
                let score = title_rel * 15 + abs_rel * 5 + usize::from(abs.len() > 120) * 6;
                Some((score, b))
            })
            .max_by_key(|(score, _)| *score)
            .map(|(_, b)| b)?;

        let title = best.title?.trim().to_string();
        let abstract_text = best
            .summary
            .map(|s| clean_inline_html(&s))
            .unwrap_or_default();
        let year = best.year.and_then(|y| y.trim().parse::<u16>().ok());
        let authors = best
            .author
            .into_iter()
            .filter_map(|a| a.name)
            .take(4)
            .collect::<Vec<_>>()
            .join(", ");
        let source_url = best
            .link
            .into_iter()
            .find(|l| l.kind.as_deref() == Some("fulltext"))
            .and_then(|l| l.url);

        let short_desc = match (year, authors.is_empty()) {
            (Some(y), false) => format!("Open-access article ({y}), {authors}"),
            (Some(y), true) => format!("Open-access article ({y})"),
            (None, false) => format!("Open-access article, {authors}"),
            (None, true) => "Open-access article (DOAJ)".to_string(),
        };

        let mut full_text = abstract_text.clone();
        let mut cover_url = None;
        if let Some(ref link) = source_url {
            if let Some((body, img)) = self.try_fetch_html_body(link).await {
                cover_url = img;
                if body.chars().count() > 200 {
                    full_text = if full_text.is_empty() {
                        body
                    } else {
                        format!("{full_text}\n\n{body}")
                    };
                }
            }
        }

        info!(title = %title, chars = full_text.chars().count(), "found DOAJ English article");
        Some(EnrichedMetadata {
            title: Some(title),
            description: Some(short_desc.clone()),
            short_description: Some(short_desc),
            extract: if abstract_text.is_empty() {
                None
            } else {
                Some(abstract_text)
            },
            full_text: if full_text.is_empty() {
                None
            } else {
                Some(full_text)
            },
            cover_url,
            author_or_creator: if authors.is_empty() {
                None
            } else {
                Some(authors)
            },
            year,
            source_url,
            aliases: Vec::new(),
        })
    }

    async fn enrich_cyberleninka(&self, raw_query: &str) -> Option<EnrichedMetadata> {
        let cleaned = clean_search_query(raw_query);
        if cleaned.is_empty() {
            return None;
        }

        let mut candidates = vec![cleaned.clone()];
        let words: Vec<&str> = cleaned.split_whitespace().collect();
        if words.len() > 3 {
            candidates.push(words[words.len() - 3..].join(" "));
            candidates.push(words[..3].join(" "));
        } else if words.len() > 2 {
            candidates.push(words[words.len() - 2..].join(" "));
        }

        let mut hits = Vec::new();
        for q in candidates {
            let body = CyberLeninkaSearchRequest {
                mode: "articles",
                q: &q,
                size: 6,
                from: 0,
            };
            let Ok(resp) = self
                .client
                .post("https://cyberleninka.ru/api/search")
                .json(&body)
                .send()
                .await
            else {
                continue;
            };
            if !resp.status().is_success() {
                continue;
            }
            if let Ok(parsed) = resp.json::<CyberLeninkaSearchResponse>().await {
                if !parsed.articles.is_empty() {
                    hits = parsed.articles;
                    break;
                }
            }
        }

        if hits.is_empty() {
            return None;
        }

        let best = pick_best_cyberleninka_hit(hits, &cleaned)?;
        let title = normalize_all_caps_title(&clean_inline_html(&best.name));
        let annotation = clean_inline_html(&best.annotation);
        let url = format!("https://cyberleninka.ru{}", best.link);
        let authors = best
            .authors
            .into_iter()
            .map(|a| a.trim().to_string())
            .filter(|a| !a.is_empty())
            .collect::<Vec<_>>()
            .join(", ");

        let short_desc = match (best.year, authors.is_empty()) {
            (Some(y), false) => format!("Научная статья ({y}), {authors}"),
            (Some(y), true) => format!("Научная статья ({y})"),
            (None, false) => format!("Научная статья, {authors}"),
            (None, true) => "Научная статья (CyberLeninka)".to_string(),
        };

        let mut full_text = annotation.clone();
        let mut cover_url = None;
        if let Ok(page_resp) = self.client.get(&url).send().await {
            if page_resp.status().is_success() {
                if let Ok(html) = page_resp.text().await {
                    let meta = parse_html_metadata(&html);
                    if let Some(img) = meta.image {
                        if !img.contains("/og") {
                            cover_url = Some(img);
                        }
                    }
                    let body_text = extract_html_article_text(&html, 12_000);
                    if !body_text.is_empty() {
                        let prefix: String = annotation.chars().take(40).collect();
                        full_text = if annotation.is_empty() || body_text.contains(&prefix) {
                            body_text
                        } else {
                            format!("{annotation}\n\n{body_text}")
                        };
                    }
                }
            }
        }

        info!(title = %title, url = %url, chars = full_text.chars().count(), "found CyberLeninka article");
        Some(EnrichedMetadata {
            title: if title.is_empty() { None } else { Some(title) },
            description: Some(short_desc.clone()),
            short_description: Some(short_desc),
            extract: if annotation.is_empty() {
                None
            } else {
                Some(annotation)
            },
            full_text: if full_text.is_empty() {
                None
            } else {
                Some(full_text)
            },
            cover_url,
            author_or_creator: if authors.is_empty() {
                None
            } else {
                Some(authors)
            },
            year: best.year,
            source_url: Some(url),
            aliases: Vec::new(),
        })
    }

    async fn enrich_wikipedia_article(
        &self,
        raw_query: &str,
        lang: AppLanguage,
    ) -> Option<EnrichedMetadata> {
        let cleaned = clean_search_query(raw_query);
        if cleaned.is_empty() {
            return None;
        }
        let (primary, secondary) = match lang {
            AppLanguage::Ru => ("ru", "en"),
            AppLanguage::En => ("en", "ru"),
        };
        let (wiki_lang, page_title) = match self
            .wiki_search_titles(primary, std::slice::from_ref(&cleaned))
            .await
            .into_iter()
            .next()
        {
            Some(hit) => (primary, hit.title),
            None => (
                secondary,
                self.wiki_search_titles(secondary, std::slice::from_ref(&cleaned))
                    .await
                    .into_iter()
                    .next()?
                    .title,
            ),
        };
        let mut meta = self
            .wiki_fetch_summary(wiki_lang, &page_title, &cleaned)
            .await?;

        let extract_url = format!(
            "https://{wiki_lang}.wikipedia.org/w/api.php?action=query&prop=extracts&explaintext=1&titles={}&format=json",
            percent_encode(&page_title)
        );
        if let Ok(resp) = self.client.get(&extract_url).send().await {
            if resp.status().is_success() {
                if let Ok(parsed) = resp.json::<WikiFullExtractResponse>().await {
                    if let Some(full) = parsed
                        .query
                        .and_then(|q| q.pages.into_values().next())
                        .and_then(|p| p.extract)
                    {
                        let focused = pick_analytical_wiki_text(&full, 10_000);
                        if !focused.is_empty() {
                            meta.full_text = Some(focused);
                        }
                    }
                }
            }
        }
        Some(meta)
    }

    async fn wiki_langlink(
        &self,
        from_lang: &str,
        page_title: &str,
        to_lang: &str,
    ) -> Option<String> {
        let url = format!(
            "https://{from_lang}.wikipedia.org/w/api.php?action=query&prop=langlinks&lllang={to_lang}&titles={}&format=json",
            percent_encode(&page_title.replace(' ', "_"))
        );
        let resp = self.client.get(&url).send().await.ok()?;
        if !resp.status().is_success() {
            return None;
        }
        let parsed: WikiLanglinksResponse = resp.json().await.ok()?;
        parsed
            .query?
            .pages
            .into_values()
            .next()?
            .langlinks
            .into_iter()
            .next()
            .map(|l| l.title)
            .filter(|t| !t.trim().is_empty())
    }

    async fn wiki_search_titles(&self, lang: &str, queries: &[String]) -> Vec<WikiSearchHit> {
        let mut out: Vec<WikiSearchHit> = Vec::new();
        for q in queries {
            if q.trim().is_empty() {
                continue;
            }
            let search_url = format!(
                "https://{lang}.wikipedia.org/w/api.php?action=query&list=search&srsearch={}&srlimit=5&format=json",
                percent_encode(q)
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
            if let Some(hits) = parsed.query.map(|q| q.search) {
                for h in hits {
                    if !is_wiki_list_title(&h.title)
                        && !out.iter().any(|existing| existing.title == h.title)
                    {
                        out.push(h);
                        if out.len() >= 8 {
                            return out;
                        }
                    }
                }
            }
            if out.len() >= 6 {
                return out;
            }
        }
        out
    }

    async fn wiki_fetch_summary(
        &self,
        lang: &str,
        page_title: &str,
        user_query: &str,
    ) -> Option<EnrichedMetadata> {
        let slug = page_title.replace(' ', "_");
        let summary_url = format!(
            "https://{lang}.wikipedia.org/api/rest_v1/page/summary/{}",
            percent_encode(&slug)
        );
        let resp = self.client.get(&summary_url).send().await.ok()?;
        if !resp.status().is_success() {
            return None;
        }
        let summary: WikiSummaryResponse = resp.json().await.ok()?;
        if summary.page_type.as_deref() == Some("disambiguation")
            || summary
                .description
                .as_deref()
                .map(is_disambiguation_desc)
                .unwrap_or(false)
        {
            return None;
        }
        Some(parse_wiki_summary(summary, user_query))
    }

    async fn wiki_lookup_lang(
        &self,
        lang: &str,
        target_title: &str,
        author_hint: Option<&str>,
        search_queries: &[String],
        mode: WikiLookupMode,
    ) -> Option<(String, EnrichedMetadata)> {
        let hits = self.wiki_search_titles(lang, search_queries).await;
        if mode == WikiLookupMode::General {
            for hit in hits.into_iter().take(4) {
                if let Some(meta) = self.wiki_fetch_summary(lang, &hit.title, target_title).await {
                    return Some((hit.title, meta));
                }
            }
            return None;
        }

        let norm_target = normalize_match_text(target_title);
        let author_stem = author_hint
            .map(extract_surname_stem)
            .filter(|s| !s.is_empty());

        let mut candidates = Vec::new();
        for hit in hits {
            if mode == WikiLookupMode::Book && is_screen_adaptation_desc(&hit.title) {
                continue;
            }
            let snippet_clean = clean_inline_html(&hit.snippet);
            if is_person_biography_desc(&hit.title, &snippet_clean) {
                continue;
            }
            candidates.push(hit);
            if candidates.len() >= 4 {
                break;
            }
        }

        let mut best: Option<(i32, usize, String, EnrichedMetadata)> = None;
        let mut runner_covers: Vec<(String, String)> = Vec::new();
        for (rank, hit) in candidates.into_iter().enumerate() {
            let title = hit.title;
            let Some(meta) = self.wiki_fetch_summary(lang, &title, target_title).await else {
                continue;
            };
            let desc = meta
                .short_description
                .as_deref()
                .or(meta.description.as_deref())
                .unwrap_or("");
            if mode == WikiLookupMode::Book && is_screen_adaptation_desc(desc) {
                continue;
            }
            let extract = meta.extract.as_deref().unwrap_or("");
            let extract_prefix: String = extract.chars().take(240).collect();
            let bio_check_text = format!("{desc} {extract_prefix}");
            if is_person_biography_desc(&title, &bio_check_text) {
                continue;
            }
            let extract_lead: String = extract.chars().take(160).collect();
            if !title_matches_target(&title, &extract_lead, target_title) {
                continue;
            }

            let combined_text = format!("{title} {desc} {extract}")
                .to_lowercase()
                .replace('ё', "е");
            let clean_t = normalize_match_text(&clean_wiki_title(&title));

            let mut score: i32 = 0;
            if !norm_target.is_empty() && clean_t == norm_target {
                score += 50;
            } else if norm_target.chars().count() >= 3 && clean_t.contains(&norm_target) {
                score += 25;
            }
            score += (query_relevance_score(&title, target_title) as i32) * 15;

            match mode {
                WikiLookupMode::Book => {
                    if !has_literary_work_keyword(&combined_text) {
                        continue;
                    }
                    score += 25;
                    if let Some(ref stem) = author_stem {
                        let stem_lat = cyrillic_to_latin(stem);
                        if combined_text.contains(stem.as_str())
                            || (!stem_lat.is_empty() && combined_text.contains(&stem_lat))
                        {
                            score += 30;
                        }
                    }
                }
                WikiLookupMode::Movie => {
                    if !has_screen_work_keyword(&combined_text) {
                        continue;
                    }
                    score += 25;
                }
                WikiLookupMode::General => {}
            }

            if let Some(ref img) = meta.cover_url {
                runner_covers.push((clean_wiki_title(&title), img.clone()));
            }

            let is_better = match &best {
                None => true,
                Some((best_score, best_rank, _, _)) => {
                    score > *best_score || (score == *best_score && rank < *best_rank)
                }
            };
            if is_better {
                best = Some((score, rank, title, meta));
            }
        }

        best.map(|(_, _, t, mut m)| {
            if m.cover_url.is_none() {
                let win_clean = clean_wiki_title(&t);
                let win_norm = normalize_match_text(&win_clean);
                for (runner_clean, img) in runner_covers {
                    let runner_norm = normalize_match_text(&runner_clean);
                    if runner_norm == win_norm
                        || query_relevance_score(&runner_clean, &win_clean) >= 2
                    {
                        m.cover_url = Some(img);
                        break;
                    }
                }
            }
            (t, m)
        })
    }

    async fn enrich_anime_shikimori(
        &self,
        title: &str,
        original_title: Option<&str>,
        is_explicit_anime: bool,
        lang: AppLanguage,
    ) -> Option<EnrichedMetadata> {
        let mut queries = vec![title.trim().to_string()];
        if let Some(orig) = original_title.map(str::trim).filter(|t| !t.is_empty()) {
            if !queries.iter().any(|q| q.eq_ignore_ascii_case(orig)) {
                queries.push(orig.to_string());
            }
        }

        let mut matched: Option<ShikimoriAnimeHit> = None;
        let mut matched_query = String::new();
        for q in queries {
            if q.is_empty() {
                continue;
            }
            let api = format!(
                "https://shikimori.one/api/animes?search={}&limit=5",
                percent_encode(&q)
            );
            let Ok(resp) = self.client.get(&api).send().await else {
                continue;
            };
            if !resp.status().is_success() {
                continue;
            }
            let Ok(hits) = resp.json::<Vec<ShikimoriAnimeHit>>().await else {
                continue;
            };
            if let Some(hit) = pick_matching_shikimori_anime(hits, &q, is_explicit_anime) {
                matched_query = q;
                matched = Some(hit);
                break;
            }
        }

        let hit = matched?;
        let detail_url = format!("https://shikimori.one/api/animes/{}", hit.id);
        let detail: Option<ShikimoriAnimeDetail> = match self.client.get(&detail_url).send().await {
            Ok(resp) if resp.status().is_success() => resp.json().await.ok(),
            _ => None,
        };

        let (name, russian, english, url_path, aired_on, kind, desc_raw, img_rel, studios) =
            if let Some(d) = detail {
                (
                    d.name,
                    d.russian,
                    d.english,
                    d.url,
                    d.aired_on,
                    d.kind,
                    d.description,
                    d.image.and_then(|i| i.original),
                    d.studios.into_iter().map(|s| s.name).collect::<Vec<_>>(),
                )
            } else {
                (
                    hit.name,
                    hit.russian,
                    Vec::new(),
                    hit.url,
                    hit.aired_on,
                    hit.kind,
                    None,
                    hit.image.and_then(|i| i.original),
                    Vec::new(),
                )
            };

        let ru_title = russian
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let en_title = english
            .iter()
            .flatten()
            .map(|s| s.trim())
            .find(|s| !s.is_empty());
        let display_title = match lang {
            AppLanguage::Ru => ru_title
                .or(en_title)
                .or_else(|| (!name.trim().is_empty()).then_some(name.trim())),
            AppLanguage::En => en_title
                .or_else(|| (!name.trim().is_empty()).then_some(name.trim()))
                .or(ru_title),
        }
        .map(str::to_string)?;

        let year = aired_on
            .as_deref()
            .and_then(|d| d.get(0..4))
            .and_then(|y| y.parse::<u16>().ok());
        let kind_label = match (kind.as_deref(), lang) {
            (Some("movie"), AppLanguage::Ru) => "аниме-фильм",
            (Some("ova") | Some("ona"), AppLanguage::Ru) => "аниме (OVA/ONA)",
            (_, AppLanguage::Ru) => "аниме-сериал",
            (Some("movie"), AppLanguage::En) => "Anime film",
            (Some("ova") | Some("ona"), AppLanguage::En) => "Anime (OVA/ONA)",
            (_, AppLanguage::En) => "Anime series",
        };
        let short_desc = match year {
            Some(y) => format!("{kind_label} ({y})"),
            None => kind_label.to_string(),
        };

        let extract = desc_raw
            .as_deref()
            .map(strip_shikimori_bbcode)
            .filter(|s| !s.is_empty());
        let cover_url = img_rel.map(|rel| {
            let clean = strip_tracking_query(&rel);
            if clean.starts_with("http://") || clean.starts_with("https://") {
                clean
            } else {
                format!("https://shikimori.one{clean}")
            }
        });
        let source_url = if url_path.trim().is_empty() {
            None
        } else if url_path.starts_with("http") {
            Some(url_path)
        } else {
            Some(format!("https://shikimori.one{url_path}"))
        };
        let author_or_creator = (!studios.is_empty()).then(|| studios.join(", "));

        let mut aliases = Vec::new();
        for cand in [
            Some(title.trim()),
            original_title.map(str::trim),
            Some(matched_query.trim()),
            ru_title,
            en_title,
            Some(name.trim()),
        ]
        .into_iter()
        .flatten()
        {
            if !cand.is_empty()
                && !cand.eq_ignore_ascii_case(&display_title)
                && !aliases.iter().any(|a: &String| a.eq_ignore_ascii_case(cand))
            {
                aliases.push(cand.to_string());
            }
        }

        info!(title = %display_title, year = ?year, "found Shikimori anime match");
        Some(EnrichedMetadata {
            title: Some(display_title),
            description: Some(short_desc.clone()),
            short_description: Some(short_desc),
            extract,
            full_text: None,
            cover_url,
            author_or_creator,
            year,
            source_url,
            aliases,
        })
    }

    async fn enrich_wikipedia(
        &self,
        query: &str,
        lang: AppLanguage,
        hint_ru: Option<&str>,
        hint_en: Option<&str>,
    ) -> Option<EnrichedMetadata> {
        self.enrich_wikipedia_opts(
            query,
            None,
            None,
            lang,
            hint_ru,
            hint_en,
            WikiLookupMode::General,
        )
        .await
    }

    #[allow(clippy::too_many_arguments)]
    async fn enrich_wikipedia_opts(
        &self,
        target_title: &str,
        original_title: Option<&str>,
        author_hint: Option<&str>,
        lang: AppLanguage,
        hint_ru: Option<&str>,
        hint_en: Option<&str>,
        mode: WikiLookupMode,
    ) -> Option<EnrichedMetadata> {
        let build_queries = |base_title: &str, hint: Option<&str>| -> Vec<String> {
            let mut qs = Vec::new();
            let title = base_title.trim();
            if title.is_empty() {
                return qs;
            }
            if let Some(author) = author_hint.map(str::trim).filter(|a| !a.is_empty()) {
                let with_author = if title.to_lowercase().contains(&author.to_lowercase()) {
                    title.to_string()
                } else {
                    format!("{title} {author}")
                };
                if let Some(h) = hint.filter(|h| !h.trim().is_empty()) {
                    qs.push(format!("{with_author} {h}"));
                }
                qs.push(with_author);
            } else if let Some(h) = hint.filter(|h| !h.trim().is_empty()) {
                qs.push(format!("{title} {h}"));
            }
            if !qs.iter().any(|q| q.eq_ignore_ascii_case(title)) {
                qs.push(title.to_string());
            }
            qs
        };

        let (first, first_hint, second, second_hint) = match lang {
            AppLanguage::Ru => ("ru", hint_ru, "en", hint_en),
            AppLanguage::En => ("en", hint_en, "ru", hint_ru),
        };
        let alt_target = original_title
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .unwrap_or(target_title);
        let first_queries = build_queries(target_title, first_hint);
        let second_queries = build_queries(alt_target, second_hint);

        if let Some((_, mut meta)) = self
            .wiki_lookup_lang(first, target_title, author_hint, &first_queries, mode)
            .await
        {
            // Only borrow a missing cover image from the alternate language so descriptions never mix languages.
            if meta.cover_url.is_none() {
                if let Some((_, alt)) = self
                    .wiki_lookup_lang(second, alt_target, author_hint, &second_queries, mode)
                    .await
                {
                    meta.cover_url = alt.cover_url;
                }
            }
            return Some(meta);
        }

        if let Some((alt_raw_title, mut alt_meta)) = self
            .wiki_lookup_lang(second, alt_target, author_hint, &second_queries, mode)
            .await
        {
            // Bridge alternate-language Wikipedia match back to the user's active language via official langlinks
            // (e.g. EN "Silo (TV series)" -> RU "Укрытие (сериал)").
            if let Some(linked_title) = self.wiki_langlink(second, &alt_raw_title, first).await {
                if let Some(mut first_meta) = self
                    .wiki_fetch_summary(first, &linked_title, target_title)
                    .await
                {
                    if first_meta.cover_url.is_none() {
                        first_meta.cover_url = alt_meta.cover_url;
                    }
                    if let Some(orig) = original_title.map(str::trim).filter(|t| !t.is_empty()) {
                        if !first_meta.aliases.iter().any(|a| a.eq_ignore_ascii_case(orig)) {
                            first_meta.aliases.push(orig.to_string());
                        }
                    }
                    return Some(first_meta);
                }
            }
            if !alt_meta
                .aliases
                .iter()
                .any(|a| a.eq_ignore_ascii_case(target_title))
            {
                alt_meta.aliases.push(target_title.to_string());
            }
            return Some(alt_meta);
        }
        None
    }

    async fn enrich_book_openlibrary(
        &self,
        title: &str,
        author: Option<&str>,
    ) -> Option<EnrichedMetadata> {
        let mut api = format!(
            "https://openlibrary.org/search.json?title={}&limit=5",
            percent_encode(title)
        );
        if let Some(a) = author.map(str::trim).filter(|a| !a.is_empty()) {
            api.push_str(&format!("&author={}", percent_encode(a)));
        }
        let resp = self.client.get(&api).send().await.ok()?;
        if !resp.status().is_success() {
            return None;
        }
        let data: OpenLibraryResponse = resp.json().await.ok()?;
        let doc = pick_matching_openlibrary_doc(data.docs, title, author)?;
        let cover_url = doc
            .cover_i
            .map(|id| format!("https://covers.openlibrary.org/b/id/{id}-L.jpg"));
        let author_name = doc.author_name.and_then(|list| list.into_iter().next());
        Some(EnrichedMetadata {
            title: doc.title,
            cover_url,
            author_or_creator: author_name,
            year: doc.first_publish_year,
            ..Default::default()
        })
    }

    async fn enrich_movie_tmdb(
        &self,
        title: &str,
        api_key: &str,
        lang: AppLanguage,
    ) -> Option<EnrichedMetadata> {
        let tmdb_lang = match lang {
            AppLanguage::Ru => "ru-RU",
            AppLanguage::En => "en-US",
        };
        let api = format!(
            "https://api.themoviedb.org/3/search/movie?api_key={}&language={tmdb_lang}&query={}",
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

/// Reconstruct an OpenAlex abstract string from its inverted token index.
pub fn reconstruct_openalex_abstract(index: &HashMap<String, Vec<usize>>) -> String {
    let mut positions: Vec<(usize, &str)> = Vec::new();
    for (word, idxs) in index {
        for &pos in idxs {
            positions.push((pos, word.as_str()));
        }
    }
    positions.sort_by_key(|(pos, _)| *pos);
    positions
        .into_iter()
        .map(|(_, w)| w)
        .collect::<Vec<_>>()
        .join(" ")
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum WikiLookupMode {
    General,
    Movie,
    Book,
}

fn is_wiki_list_title(title: &str) -> bool {
    let lower = title.trim().to_lowercase();
    lower.starts_with("list of ")
        || lower.starts_with("список ")
        || lower.starts_with("category:")
        || lower.starts_with("категория:")
        || lower.starts_with("библиография ")
        || lower.starts_with("фильмография ")
        || lower.starts_with("дискография ")
        || lower.starts_with("bibliography of ")
        || lower.starts_with("filmography of ")
        || lower.starts_with("discography of ")
        || lower.starts_with("works of ")
        || lower.starts_with("list of works")
}

fn has_literary_work_keyword(lower: &str) -> bool {
    [
        "книга",
        "роман",
        "повесть",
        "рассказ",
        "поэма",
        "пьеса",
        "произведение",
        "сборник",
        "novel",
        "book",
        "novella",
        "short story",
        "poem",
        "play",
        "work by",
    ]
    .iter()
    .any(|kw| lower.contains(kw))
}

fn has_screen_work_keyword(lower: &str) -> bool {
    [
        "фильм",
        "мультфильм",
        "аниме",
        "сериал",
        "кинолент",
        "картина",
        "film",
        "movie",
        "anime",
        "television series",
        "tv series",
        "miniseries",
    ]
    .iter()
    .any(|kw| lower.contains(kw))
}

fn has_creative_work_keyword(lower: &str) -> bool {
    has_literary_work_keyword(lower) || has_screen_work_keyword(lower)
}

fn has_life_span_range(desc: &str) -> bool {
    let chars: Vec<char> = desc.chars().collect();
    if chars.len() < 9 {
        return false;
    }
    for i in 0..=chars.len() - 9 {
        let is_y1 = chars[i..i + 4].iter().all(|c| c.is_ascii_digit());
        let sep = chars[i + 4];
        let is_y2 = chars[i + 5..i + 9].iter().all(|c| c.is_ascii_digit());
        if is_y1 && matches!(sep, '—' | '–' | '-') && is_y2 {
            return true;
        }
    }
    false
}

fn looks_like_russian_person_title(title: &str) -> bool {
    let base = title
        .trim()
        .split(" (")
        .next()
        .unwrap_or(title.trim())
        .trim();
    let Some((_, after)) = base.split_once(", ") else {
        return false;
    };
    let words: Vec<&str> = after.split_whitespace().collect();
    (1..=3).contains(&words.len())
        && words.iter().all(|w| {
            w.chars()
                .next()
                .map(|c| c.is_uppercase())
                .unwrap_or(false)
                && w.chars().all(|c| c.is_alphabetic() || c == '-')
        })
}

/// Returns true when a Wikipedia title or short description refers to a person biography.
pub fn is_person_biography_desc(title: &str, desc: &str) -> bool {
    let tl = title.trim().to_lowercase();
    let bio_disambigs = [
        "(писатель)",
        "(поэт)",
        "(режиссёр)",
        "(режиссер)",
        "(актёр)",
        "(актер)",
        "(актриса)",
        "(драматург)",
        "(художник)",
        "(композитор)",
        "(writer)",
        "(author)",
        "(director)",
        "(actor)",
        "(actress)",
        "(poet)",
    ];
    if bio_disambigs.iter().any(|d| tl.contains(d)) {
        return true;
    }

    let dl = desc.trim().to_lowercase();
    let is_work = has_creative_work_keyword(&dl);
    if is_work {
        return false;
    }

    if looks_like_russian_person_title(title) {
        return true;
    }

    if dl.is_empty() {
        return false;
    }

    if dl.contains("(род. ") || dl.contains("(born ") {
        return true;
    }

    let occupations = [
        "писатель",
        "поэт",
        "драматург",
        "прозаик",
        "литератор",
        "кинорежиссёр",
        "кинорежиссер",
        "режиссёр",
        "режиссер",
        "актёр",
        "актер",
        "актриса",
        "художник",
        "композитор",
        "скульптор",
        "архитектор",
        "политик",
        "учёный",
        "ученый",
        "философ",
        "музыкант",
        "певец",
        "певица",
        "спортсмен",
        "футболист",
        "журналист",
        "writer",
        "author",
        "novelist",
        "poet",
        "playwright",
        "director",
        "actor",
        "actress",
        "painter",
        "sculptor",
        "architect",
        "politician",
        "scientist",
        "musician",
        "singer",
        "journalist",
    ];
    if occupations.iter().any(|occ| dl.contains(occ)) {
        return true;
    }

    has_life_span_range(&dl)
}

fn normalize_match_text(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .replace('ё', "е")
        .replace(['«', '»', '"', '\'', '.', ',', ':', ';', '!', '?'], "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn extract_surname_stem(author: &str) -> String {
    let words: Vec<String> = author
        .split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase()
                .replace('ё', "е")
        })
        .filter(|w| w.chars().count() >= 3)
        .collect();
    let surname = words.last().cloned().unwrap_or_default();
    let len = surname.chars().count();
    if len >= 5 {
        surname.chars().take(len - 1).collect()
    } else {
        surname
    }
}

/// Pure-Rust Cyrillic-to-Latin transliteration for matching Russian author surnames in OpenLibrary.
pub fn cyrillic_to_latin(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.to_lowercase().chars() {
        match ch {
            'а' => out.push('a'),
            'б' => out.push('b'),
            'в' => out.push('v'),
            'г' => out.push('g'),
            'д' => out.push('d'),
            'е' | 'ё' => out.push('e'),
            'ж' => out.push_str("zh"),
            'з' => out.push('z'),
            'и' | 'й' => out.push('i'),
            'к' => out.push('k'),
            'л' => out.push('l'),
            'м' => out.push('m'),
            'н' => out.push('n'),
            'о' => out.push('o'),
            'п' => out.push('p'),
            'р' => out.push('r'),
            'с' => out.push('s'),
            'т' => out.push('t'),
            'у' => out.push('u'),
            'ф' => out.push('f'),
            'х' => out.push_str("kh"),
            'ц' => out.push_str("ts"),
            'ч' => out.push_str("ch"),
            'ш' => out.push_str("sh"),
            'щ' => out.push_str("shch"),
            'ъ' | 'ь' => {}
            'ы' => out.push('y'),
            'э' => out.push('e'),
            'ю' => out.push_str("yu"),
            'я' => out.push_str("ya"),
            c if c.is_alphanumeric() || c.is_whitespace() => out.push(c),
            _ => {}
        }
    }
    out
}

fn pick_matching_openlibrary_doc(
    docs: Vec<OpenLibraryDoc>,
    title: &str,
    author: Option<&str>,
) -> Option<OpenLibraryDoc> {
    let norm_title = normalize_match_text(title);
    let author_stem = author.map(extract_surname_stem).filter(|s| !s.is_empty());
    let author_lat = author_stem.as_deref().map(cyrillic_to_latin);

    for doc in docs {
        let Some(doc_title) = doc.title.as_deref().filter(|t| !t.trim().is_empty()) else {
            continue;
        };
        let norm_doc_title = normalize_match_text(doc_title);
        let title_matches = (!norm_title.is_empty()
            && (norm_doc_title == norm_title
                || norm_doc_title.contains(&norm_title)
                || norm_title.contains(&norm_doc_title)))
            || query_relevance_score(doc_title, title) >= 1;
        if !title_matches {
            continue;
        }
        if let Some(ref stem) = author_stem {
            let authors = doc.author_name.as_deref().unwrap_or(&[]);
            let lat_stem = author_lat.as_deref().unwrap_or("");
            let matched_author = authors.iter().any(|a| {
                let al = a.to_lowercase().replace('ё', "е");
                al.contains(stem.as_str()) || (!lat_stem.is_empty() && al.contains(lat_stem))
            });
            if !matched_author {
                continue;
            }
        }
        return Some(doc);
    }
    None
}

/// Returns true when a Wikipedia title or short description refers to a TV series or film adaptation.
pub fn is_screen_adaptation_desc(text: &str) -> bool {
    let lower = text.trim().to_lowercase();
    [
        "телесериал",
        "мини-сериал",
        "сериал",
        "телефильм",
        "художественный фильм",
        "(фильм",
        "фильм ",
        "television series",
        "tv series",
        "miniseries",
        "(film",
        " film",
        "movie",
    ]
    .iter()
    .any(|kw| lower.contains(kw))
}

fn meaningful_stems(query: &str) -> Vec<String> {
    let mut stems: Vec<String> = Vec::new();
    for raw in query.split_whitespace() {
        let cleaned: String = raw
            .to_lowercase()
            .replace('ё', "е")
            .chars()
            .filter(|c| c.is_alphanumeric())
            .collect();
        if cleaned.chars().count() < 4 {
            continue;
        }
        let stem: String = cleaned.chars().take(5).collect();
        if !stems.contains(&stem) {
            stems.push(stem);
        }
    }
    stems
}

fn meaningful_stem_count(query: &str) -> usize {
    meaningful_stems(query).len()
}

/// Hard title-relevance gate ensuring a Wikipedia page actually matches the requested work title
/// (e.g. preventing "Атака тиранов" from matching "Голодные игры: Сойка-пересмешница. Часть 2" or "Атака клонов").
pub fn title_matches_target(wiki_title: &str, extract_lead: &str, target_title: &str) -> bool {
    let norm_target = normalize_match_text(target_title);
    if norm_target.is_empty() {
        return false;
    }
    let clean_raw = clean_wiki_title(wiki_title);
    let clean_t = normalize_match_text(&clean_raw);
    if clean_t == norm_target {
        return true;
    }
    if norm_target.chars().count() >= 3
        && !clean_t.is_empty()
        && (clean_t.contains(&norm_target) || norm_target.contains(&clean_t))
    {
        return true;
    }
    let total_stems = meaningful_stem_count(target_title);
    let title_stems = query_relevance_score(&clean_raw, target_title);
    let lead_stems = query_relevance_score(extract_lead, target_title);
    let best_stems = title_stems.max(lead_stems);
    let required = if total_stems == 0 {
        1
    } else if total_stems <= 2 {
        total_stems
    } else {
        (total_stems * 2).div_ceil(3)
    };
    best_stems >= required
}

/// Count unique meaningful query stems (`>= 4` chars, 5-char stem prefix) found in `text`.
pub fn query_relevance_score(text: &str, query: &str) -> usize {
    let text_lower = text.to_lowercase().replace('ё', "е");
    meaningful_stems(query)
        .into_iter()
        .filter(|stem| text_lower.contains(stem.as_str()))
        .count()
}

fn pick_best_cyberleninka_hit(
    hits: Vec<CyberLeninkaHit>,
    query: &str,
) -> Option<CyberLeninkaHit> {
    let q_lower = query.to_lowercase();
    let wants_culture = q_lower.contains("культур")
        || q_lower.contains("анализ")
        || q_lower.contains("смысл")
        || q_lower.contains("философ")
        || q_lower.contains("разбор")
        || q_lower.contains("антиутоп");
    let wants_translation = q_lower.contains("перевод") || q_lower.contains("сленг");

    hits.into_iter()
        .filter(|h| !h.link.trim().is_empty() && !h.name.trim().is_empty())
        .filter_map(|h| {
            let clean_name = clean_inline_html(&h.name);
            let clean_ann = clean_inline_html(&h.annotation);
            let title_rel = query_relevance_score(&clean_name, query);
            let ann_rel = query_relevance_score(&clean_ann, query);
            if title_rel == 0 && ann_rel == 0 {
                return None;
            }
            let text = format!("{clean_name} {clean_ann}").to_lowercase();
            let mut score: i32 = (title_rel as i32) * 15 + (ann_rel as i32) * 5;
            if !clean_ann.is_empty() {
                score += 15;
            }
            if wants_culture {
                for kw in [
                    "антиутоп",
                    "насили",
                    "свобод",
                    "культур",
                    "обществ",
                    "эстетик",
                    "мораль",
                    "образ",
                    "символ",
                    "художествен",
                ] {
                    if text.contains(kw) {
                        score += 6;
                    }
                }
                if !wants_translation && text.contains("перевод") {
                    score -= 10;
                }
            }
            if let Some(y) = h.year {
                if y >= 2018 {
                    score += 4;
                }
            }
            Some((score, h))
        })
        .max_by_key(|(score, _)| *score)
        .map(|(_, h)| h)
}

fn pick_analytical_wiki_text(full: &str, max_chars: usize) -> String {
    let mut intro = String::new();
    let mut analytical = String::new();
    let mut current_heading = String::new();
    let mut current_body = String::new();

    let flush = |heading: &str, body: &str, intro: &mut String, analytical: &mut String| {
        let trimmed = body.trim();
        if trimmed.is_empty() {
            return;
        }
        if heading.is_empty() {
            intro.push_str(trimmed);
            intro.push_str("\n\n");
            return;
        }
        let hl = heading.to_lowercase();
        let interesting = hl.contains("темы")
            || hl.contains("смысл")
            || hl.contains("анализ")
            || hl.contains("художествен")
            || hl.contains("критик")
            || hl.contains("культур")
            || hl.contains("влияни")
            || hl.contains("философ")
            || hl.contains("музык")
            || hl.contains("эстетик")
            || hl.contains("восприяти")
            || hl.contains("themes")
            || hl.contains("morality")
            || hl.contains("psychology")
            || hl.contains("society")
            || hl.contains("analysis")
            || hl.contains("cultural")
            || hl.contains("reception")
            || hl.contains("legacy");
        if interesting {
            analytical.push_str(&format!("## {heading}\n\n{trimmed}\n\n"));
        }
    };

    for line in full.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("==") && trimmed.ends_with("==") {
            flush(&current_heading, &current_body, &mut intro, &mut analytical);
            current_heading = trimmed.trim_matches('=').trim().to_string();
            current_body.clear();
        } else {
            current_body.push_str(line);
            current_body.push('\n');
        }
    }
    flush(&current_heading, &current_body, &mut intro, &mut analytical);

    let combined = if analytical.trim().is_empty() {
        full.trim().to_string()
    } else {
        format!("{intro}{analytical}").trim().to_string()
    };
    combined.chars().take(max_chars).collect()
}

/// Remove Russian & English boilerplate request phrases from an article search query.
pub fn clean_search_query(raw: &str) -> String {
    const STOP: &[&str] = &[
        // Russian
        "найди",
        "поищи",
        "добавь",
        "сохрани",
        "положи",
        "скинь",
        "пожалуйста",
        "какую-нибудь",
        "какой-нибудь",
        "какие-нибудь",
        "какую",
        "нибудь",
        "статью",
        "статья",
        "статьи",
        "статье",
        "полку",
        "полка",
        "полке",
        "на",
        "в",
        "по",
        "о",
        "об",
        "про",
        "и",
        "для",
        // English
        "find",
        "search",
        "lookup",
        "me",
        "some",
        "any",
        "please",
        "add",
        "save",
        "put",
        "article",
        "articles",
        "paper",
        "essay",
        "shelf",
        "about",
        "on",
        "of",
        "for",
        "to",
        "the",
        "an",
        "a",
        "and",
    ];
    let tokens: Vec<String> = raw
        .split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| {
                matches!(c, ',' | '.' | '!' | '?' | '"' | '\'' | '«' | '»' | ':' | ';')
            })
            .to_string()
        })
        .filter(|w| !w.is_empty() && !STOP.contains(&w.to_lowercase().as_str()))
        .collect();
    tokens.join(" ")
}

fn clean_inline_html(s: &str) -> String {
    let stripped = strip_html_tags(s);
    decode_html_entities(&stripped)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn normalize_all_caps_title(title: &str) -> String {
    let alpha: Vec<char> = title.chars().filter(|c| c.is_alphabetic()).collect();
    let upper_count = alpha.iter().filter(|c| c.is_uppercase()).count();
    if alpha.len() >= 10 && upper_count * 100 / alpha.len() > 80 {
        let lower = title.to_lowercase();
        let mut chars = lower.chars();
        match chars.next() {
            Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            None => lower,
        }
    } else {
        title.to_string()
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

    let source_url = summary
        .content_urls
        .and_then(|u| u.desktop)
        .and_then(|d| d.page);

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
        full_text: None,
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
    if target.full_text.is_none() {
        target.full_text = extra.full_text;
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
                || inside.contains("повесть")
                || inside.contains("рассказ")
                || inside.contains("пьеса")
                || inside.contains("поэма")
                || inside.contains("книга")
                || inside.contains("book")
                || inside.contains("игра")
                || inside.contains("game")
                || inside.contains("мультфильм")
                || inside.contains("аниме")
                || inside.contains("манга")
                || inside.contains("manga");
            if is_disambig {
                return trimmed[..open].trim().to_string();
            }
        }
    }
    trimmed.to_string()
}

/// Extract the first plausible release/publication year (1400..=2035) from free text.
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
                    if (1400..=2035).contains(&year) {
                        return Some(year);
                    }
                }
            }
        }
        i += 1;
    }
    None
}

fn strip_parentheticals(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut depth = 0usize;
    for ch in s.chars() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth = depth.saturating_sub(1);
            }
            _ if depth == 0 => out.push(ch),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Extract director/author name from common Russian Wikidata/Wikipedia descriptions.
pub fn extract_creator_from_ru_desc(desc: &str) -> Option<String> {
    let cleaned = strip_parentheticals(desc);
    for marker in ["режиссёра ", "режиссера ", "режиссёр ", "режиссер "] {
        if let Some(pos) = cleaned.find(marker) {
            let rest = cleaned[pos + marker.len()..].trim();
            let name = take_name_words(rest, 3);
            if !name.is_empty() {
                return Some(name);
            }
        }
    }
    let lower = cleaned.to_lowercase();
    for marker in [
        "роман ",
        "повесть ",
        "рассказ ",
        "поэма ",
        "пьеса ",
        "книга ",
        "произведение ",
        "фильм ",
    ] {
        if let Some(pos) = lower.find(marker) {
            let rest = cleaned[pos + marker.len()..].trim();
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
    async fn enrich(&self, item: &ExtractedItem, lang: AppLanguage) -> EnrichedMetadata {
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
                debug!(url = %url, "enriching web URL via HTML metadata + reader");
                if let Some(meta) = self.enrich_article(url).await {
                    return meta;
                }
                warn!(url = %url, "article enrichment failed; continuing offline");
                return EnrichedMetadata::default();
            }
        }

        let shelf_lower = item.shelf.to_lowercase();
        let type_lower = item.item_type.to_lowercase();

        // Only run external article search when explicitly requested via `search_query`
        // (so forwarded long posts and uploaded documents are never replaced by unrelated search hits).
        if let Some(query) = item
            .search_query
            .as_deref()
            .filter(|q| !q.trim().is_empty())
        {
            let found = match lang {
                AppLanguage::En => {
                    debug!(query = %query, "searching English article via OpenAlex + DOAJ");
                    match self.enrich_openalex(query).await {
                        Some(m) => Some(m),
                        None => self.enrich_doaj(query).await,
                    }
                }
                AppLanguage::Ru => {
                    debug!(query = %query, "searching Russian article via CyberLeninka");
                    self.enrich_cyberleninka(query).await
                }
            };

            if let Some(mut article) = found {
                if article.cover_url.is_none() {
                    let topic = clean_search_query(query);
                    if let Some(wiki) = self.enrich_wikipedia(&topic, lang, None, None).await {
                        article.cover_url = wiki.cover_url;
                    }
                }
                return article;
            }
            if let Some(wiki_full) = self.enrich_wikipedia_article(query, lang).await {
                return wiki_full;
            }
            warn!(query = %query, lang = %lang, "article search found nothing; continuing offline");
            return EnrichedMetadata::default();
        }

        if type_lower == "movie"
            || type_lower == "series"
            || type_lower == "anime"
            || shelf_lower.contains("фильм")
            || shelf_lower.contains("аниме")
            || shelf_lower.contains("anime")
            || shelf_lower.contains("movie")
        {
            let explicit_anime = is_anime_item(item);
            let mut result = EnrichedMetadata::default();
            if explicit_anime {
                debug!(title = %item.title, orig = ?item.original_title, lang = %lang, "enriching anime via Shikimori");
                if let Some(shiki) = self
                    .enrich_anime_shikimori(&item.title, item.original_title.as_deref(), true, lang)
                    .await
                {
                    return shiki;
                }
            }
            if let Some(api_key) = self.tmdb_api_key.as_deref() {
                debug!(title = %item.title, lang = %lang, "enriching movie via TMDB");
                if let Some(tmdb) = self.enrich_movie_tmdb(&item.title, api_key, lang).await {
                    result = tmdb;
                } else if let Some(orig) = item
                    .original_title
                    .as_deref()
                    .filter(|t| !t.trim().is_empty())
                {
                    if let Some(tmdb) = self.enrich_movie_tmdb(orig, api_key, lang).await {
                        result = tmdb;
                    }
                }
            }
            if result.cover_url.is_none() || result.extract.is_none() {
                let (hint_ru, hint_en) = if is_series_item(item) {
                    (Some("сериал"), Some("TV series"))
                } else {
                    (Some("фильм"), Some("film"))
                };
                debug!(title = %item.title, orig = ?item.original_title, series = is_series_item(item), lang = %lang, "enriching movie/series via Wikipedia");
                if let Some(wiki) = self
                    .enrich_wikipedia_opts(
                        &item.title,
                        item.original_title.as_deref(),
                        item.author_or_creator.as_deref(),
                        lang,
                        hint_ru,
                        hint_en,
                        WikiLookupMode::Movie,
                    )
                    .await
                {
                    merge_missing_metadata(&mut result, wiki);
                }
            }
            if result.source_url.is_none() && !explicit_anime {
                debug!(title = %item.title, lang = %lang, "trying Shikimori anime fallback");
                if let Some(shiki) = self
                    .enrich_anime_shikimori(&item.title, item.original_title.as_deref(), false, lang)
                    .await
                {
                    merge_missing_metadata(&mut result, shiki);
                } else if result.cover_url.is_none() {
                    warn!(title = %item.title, "movie/series/anime lookup failed; continuing offline");
                }
            }
            return result;
        }

        if type_lower == "book" || shelf_lower.contains("книг") || shelf_lower.contains("book") {
            let author_hint = item
                .author_or_creator
                .as_deref()
                .map(str::trim)
                .filter(|a| !a.is_empty());
            debug!(title = %item.title, orig = ?item.original_title, author = ?author_hint, lang = %lang, "enriching book via Wikipedia + OpenLibrary");
            let mut result = self
                .enrich_wikipedia_opts(
                    &item.title,
                    item.original_title.as_deref(),
                    author_hint,
                    lang,
                    Some("роман"),
                    Some("novel"),
                    WikiLookupMode::Book,
                )
                .await
                .unwrap_or_default();
            if result.cover_url.is_none()
                || (result.author_or_creator.is_none() && author_hint.is_none())
            {
                let mut ol = self.enrich_book_openlibrary(&item.title, author_hint).await;
                if ol.is_none() {
                    if let Some(orig) = item
                        .original_title
                        .as_deref()
                        .filter(|t| !t.trim().is_empty())
                    {
                        ol = self.enrich_book_openlibrary(orig, author_hint).await;
                    }
                }
                if let Some(ol_meta) = ol {
                    merge_missing_metadata(&mut result, ol_meta);
                } else if result.cover_url.is_none() {
                    warn!(title = %item.title, "book enrichment failed; continuing offline");
                }
            }
            return result;
        }

        if !shelf_lower.contains("дневник")
            && !shelf_lower.contains("diary")
            && type_lower != "article"
            && !shelf_lower.contains("стат")
            && !shelf_lower.contains("article")
        {
            debug!(title = %item.title, shelf = %item.shelf, lang = %lang, "enriching item via Wikipedia");
            if let Some(wiki) = self.enrich_wikipedia(&item.title, lang, None, None).await {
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

/// Returns true when a Wikipedia description marks a disambiguation page.
pub fn is_disambiguation_desc(desc: &str) -> bool {
    let lower = desc.trim().to_lowercase();
    [
        "страница значений",
        "многозначный термин",
        "wikimedia disambiguation",
        "disambiguation page",
        "topics referred to by the same term",
    ]
    .iter()
    .any(|kw| lower.contains(kw))
}

/// Remove Shikimori BBCode tags like `[character=123]Заро[/character]` and `[b]...[/b]`.
pub fn strip_shikimori_bbcode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_tag = false;
    for ch in text.chars() {
        match ch {
            '[' => in_tag = true,
            ']' if in_tag => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.replace("\r\n", "\n")
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Returns true when an extracted item explicitly refers to anime.
pub fn is_anime_item(item: &ExtractedItem) -> bool {
    if item.item_type.trim().eq_ignore_ascii_case("anime") {
        return true;
    }
    let has_kw = |s: &str| {
        let l = s.to_lowercase();
        l.contains("аниме") || l.contains("anime")
    };
    has_kw(&item.shelf)
        || has_kw(&item.title)
        || has_kw(&item.summary)
        || item.tags.iter().any(|t| has_kw(t))
}

fn pick_matching_shikimori_anime(
    hits: Vec<ShikimoriAnimeHit>,
    query: &str,
    is_explicit_anime: bool,
) -> Option<ShikimoriAnimeHit> {
    let norm_q = normalize_match_text(query);
    if norm_q.is_empty() {
        return None;
    }
    let q_stems = meaningful_stem_count(query);
    let q_wants_sequel = {
        let l = query.to_lowercase();
        l.contains(" 2") || l.contains("2nd") || l.contains("season 2") || l.contains("part 2")
    };

    hits.into_iter()
        .filter_map(|h| {
            let ru = h.russian.as_deref().unwrap_or("");
            let en = h.name.as_str();
            let norm_ru = normalize_match_text(ru);
            let norm_en = normalize_match_text(en);

            let matches = if q_stems >= 2 || is_explicit_anime {
                (!ru.is_empty() && title_matches_target(ru, "", query))
                    || (!en.is_empty() && title_matches_target(en, "", query))
            } else {
                let prefix = format!("{norm_q}:");
                norm_ru == norm_q
                    || norm_en == norm_q
                    || ru.to_lowercase().replace('ё', "е").starts_with(&prefix)
                    || en.to_lowercase().starts_with(&prefix)
            };
            if !matches {
                return None;
            }

            let mut score: i32 = 0;
            if norm_ru == norm_q || norm_en == norm_q {
                score += 60;
            } else if norm_ru.starts_with(&norm_q) || norm_en.starts_with(&norm_q) {
                score += 35;
            }
            score += (query_relevance_score(ru, query).max(query_relevance_score(en, query)) as i32)
                * 12;
            if h.aired_on.is_some() {
                score += 15;
            }
            let combined_lower = format!("{ru} {en}").to_lowercase();
            let is_sequel = combined_lower.contains("2nd season")
                || combined_lower.contains("season 2")
                || combined_lower.contains("part 2")
                || combined_lower.trim_end().ends_with(" 2");
            if is_sequel && !q_wants_sequel {
                score -= 25;
            }
            if h.kind.as_deref() == Some("tv") {
                score += 5;
            }
            Some((score, h))
        })
        .max_by_key(|(s, _)| *s)
        .map(|(_, h)| h)
}

/// Returns true when an extracted item represents a TV series or miniseries.
pub fn is_series_item(item: &ExtractedItem) -> bool {
    let ty = item.item_type.trim().to_lowercase();
    if ty == "series" || ty == "tv" {
        return true;
    }
    let has_kw = |s: &str| {
        let l = s.to_lowercase();
        l.contains("сериал")
            || l.contains("телесериал")
            || l.contains("мини-сериал")
            || l.contains("tv series")
            || l == "series"
            || l == "tv"
    };
    has_kw(&item.title)
        || has_kw(&item.summary)
        || item.tags.iter().any(|t| has_kw(t))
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

/// Extract clean readable body paragraphs from an HTML article page (ASCII-safe byte scanning).
pub fn extract_html_article_text(html: &str, max_chars: usize) -> String {
    let mut cleaned = html.to_string();
    for tag in ["script", "style", "nav", "footer", "header", "noscript"] {
        cleaned = remove_html_block(&cleaned, tag);
    }

    let ascii_lower = cleaned.to_ascii_lowercase();
    let mut paragraphs = Vec::new();
    let mut total_chars = 0usize;
    let mut cursor = 0usize;

    while let Some(rel_start) = ascii_lower[cursor..].find("<p") {
        let start = cursor + rel_start;
        let next_byte = ascii_lower.as_bytes().get(start + 2).copied().unwrap_or(b' ');
        if !matches!(next_byte, b'>' | b' ' | b'\t' | b'\n' | b'\r') {
            cursor = start + 2;
            continue;
        }
        let Some(rel_gt) = ascii_lower[start..].find('>') else {
            break;
        };
        let body_start = start + rel_gt + 1;
        let Some(rel_end) = ascii_lower[body_start..].find("</p>") else {
            break;
        };
        let inner = &cleaned[body_start..body_start + rel_end];
        cursor = body_start + rel_end + 4;

        let text = clean_inline_html(inner);
        if text.chars().count() < 60 {
            continue;
        }
        if paragraphs.last().map(|p: &String| p.as_str()) == Some(text.as_str()) {
            continue;
        }
        total_chars += text.chars().count() + 2;
        paragraphs.push(text);
        if total_chars >= max_chars {
            break;
        }
    }

    paragraphs
        .join("\n\n")
        .chars()
        .take(max_chars)
        .collect()
}

fn remove_html_block(html: &str, tag: &str) -> String {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let mut src = html.to_string();
    loop {
        let lower = src.to_ascii_lowercase();
        let Some(start) = lower.find(&open) else {
            break;
        };
        let next_b = lower.as_bytes().get(start + open.len()).copied().unwrap_or(b' ');
        if !matches!(next_b, b'>' | b' ' | b'\t' | b'\n' | b'\r') {
            break;
        }
        if let Some(rel_end) = lower[start..].find(&close) {
            let end = start + rel_end + close.len();
            src.replace_range(start..end, " ");
        } else {
            src.truncate(start);
            break;
        }
    }
    src
}

fn strip_html_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => {
                in_tag = true;
                out.push(' ');
            }
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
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
    let lower = html.to_ascii_lowercase();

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
    let lower = tag.to_ascii_lowercase();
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
        .replace("&nbsp;", " ")
        .replace("&laquo;", "«")
        .replace("&raquo;", "»")
        .replace("&mdash;", "—")
        .replace("&ndash;", "–")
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
            page_type: None,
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

    #[test]
    fn extracts_article_paragraphs_and_cleans_queries() {
        let html = r#"
        <html><body>
          <script>var secret = "ignore me";</script>
          <p>Коротко</p>
          <p>В данной работе анализируется антиутопический роман Энтони Бёрджесса &laquo;Заводной апельсин&raquo; и проблема свободы воли.</p>
          <footer>Права защищены и длинный текст подвала, который нужно обязательно вырезать.</footer>
        </body></html>"#;
        let text = extract_html_article_text(html, 1000);
        assert!(text.contains("«Заводной апельсин»"));
        assert!(!text.contains("ignore me"));
        assert!(!text.contains("Права защищены"));

        assert_eq!(
            clean_search_query("Найди какую-нибудь культурологическую статью по заводному апельсину и добавь на полку статьи"),
            "культурологическую заводному апельсину"
        );
        assert_eq!(
            clean_search_query("Please find an article about A Clockwork Orange culture and add to articles shelf"),
            "Clockwork Orange culture"
        );
    }

    #[test]
    fn reconstructs_openalex_abstract() {
        let mut idx = HashMap::new();
        idx.insert("Free".into(), vec![0]);
        idx.insert("will".into(), vec![1, 4]);
        idx.insert("matters".into(), vec![2]);
        idx.insert("and".into(), vec![3]);
        assert_eq!(
            reconstruct_openalex_abstract(&idx),
            "Free will matters and will"
        );
    }

    #[test]
    fn filters_irrelevant_articles_and_wiki_lists() {
        assert_eq!(
            query_relevance_score("Post-Soviet migrants in Germany", "Clockwork Orange culture"),
            0
        );
        assert!(
            query_relevance_score("A Clockwork Orange in British Culture", "Clockwork Orange culture")
                >= 2
        );
        assert!(is_wiki_list_title("List of Neon Genesis Evangelion films"));
        assert!(is_wiki_list_title("Список фильмов"));
        assert!(is_wiki_list_title("Библиография Александра Куприна"));
        assert!(is_wiki_list_title("Bibliography of Fyodor Dostoevsky"));
        assert!(!is_wiki_list_title("Neon Genesis Evangelion"));
        assert!(is_screen_adaptation_desc("российский драматический телесериал"));
        assert!(is_screen_adaptation_desc("Куприн (телесериал)"));
        assert!(is_screen_adaptation_desc("American television series"));
        assert!(!is_screen_adaptation_desc("повесть Александра Куприна"));
        assert_eq!(clean_wiki_title("Яма (повесть)"), "Яма");
        assert_eq!(clean_wiki_title("Мёртвые души (поэма)"), "Мёртвые души");
    }

    #[test]
    fn rejects_person_biographies_and_matches_book_metadata() {
        assert!(is_person_biography_desc(
            "Куприн, Александр Иванович",
            "русский писатель (1870—1938)"
        ));
        assert!(is_person_biography_desc(
            "Иванов, Алексей Викторович (писатель)",
            "российский писатель и автор сценариев (род. 1969)"
        ));
        assert!(is_person_biography_desc("Куприн, Александр Иванович", ""));
        assert!(!is_person_biography_desc(
            "Яма (повесть)",
            "повесть (роман) Александра Куприна"
        ));

        assert_eq!(
            extract_creator_from_ru_desc("повесть (роман) Александра Куприна").as_deref(),
            Some("Александра Куприна")
        );
        assert_eq!(extract_year_from_text("поэма Николая Гоголя (1842)"), Some(1842));
        assert_eq!(cyrillic_to_latin("Куприн"), "kuprin");

        let wrong_doc = OpenLibraryDoc {
            title: Some("Яма".into()),
            author_name: Some(vec!["Володарский Всеволод Матвееви".into()]),
            first_publish_year: Some(1990),
            cover_i: Some(123),
        };
        let right_doc = OpenLibraryDoc {
            title: Some("Yama (The Pit)".into()),
            author_name: Some(vec!["Aleksandr Ivanovich Kuprin".into()]),
            first_publish_year: Some(1909),
            cover_i: Some(456),
        };
        assert!(pick_matching_openlibrary_doc(vec![wrong_doc], "Яма", Some("Александр Куприн")).is_none());
        let matched = pick_matching_openlibrary_doc(
            vec![right_doc],
            "Yama",
            Some("Александр Куприн"),
        )
        .expect("should match Kuprin via transliteration");
        assert_eq!(matched.first_publish_year, Some(1909));
    }

    #[test]
    fn rejects_sculptor_and_detects_series() {
        assert!(is_person_biography_desc("Сайло, Алпо", ""));
        assert!(is_person_biography_desc(
            "Сайло, Алпо",
            "А́лпо Са́йло — финский скульптор и художник."
        ));
        assert!(!is_person_biography_desc(
            "Укрытие (сериал)",
            "научно-фантастический телесериал"
        ));
        assert!(!has_screen_work_keyword(
            "а́лпо са́йло — финский скульптор и художник"
        ));
        assert!(has_screen_work_keyword(
            "укрытие (сериал) научно-фантастический телесериал"
        ));

        let series_item = ExtractedItem {
            action: crate::domain::CardAction::Create,
            target_card_id: None,
            title: "Бункер".into(),
            original_title: Some("Silo".into()),
            shelf: "Фильмы".into(),
            create_new_shelf: false,
            item_type: "movie".into(),
            status: "хочу посмотреть".into(),
            rating: None,
            summary: String::new(),
            body_markdown: String::new(),
            user_notes: None,
            tags: vec!["сериал".into(), "бункер".into()],
            source_url: None,
            search_query: None,
            author_or_creator: None,
            year: None,
            is_diary: false,
        };
        assert!(is_series_item(&series_item));
    }

    #[test]
    fn rejects_unrelated_title_for_movie_and_matches_attack_on_titan() {
        assert!(!title_matches_target(
            "Голодные игры: Сойка-пересмешница. Часть 2",
            "«Голодные игры: Сойка-пересмешница. Часть 2» — американский боевик-антиутопия 2015 года",
            "Атака тиранов"
        ));
        assert!(!title_matches_target(
            "Звёздные войны. Эпизод II: Атака клонов",
            "«Атака клонов» — фильм Джорджа Лукаса",
            "Атака тиранов"
        ));
        assert!(title_matches_target(
            "Атака титанов (аниме-сериал)",
            "«Атака титанов» — японский аниме-сериал",
            "Атака титанов"
        ));
        assert!(title_matches_target(
            "Атака на титанов (манга)",
            "«Атака на титанов», также возможен вариант «Атака титанов»",
            "Атака титанов"
        ));
        assert!(title_matches_target(
            "L.A. Confidential (film)",
            "L.A. Confidential is a 1997 film",
            "LA Confidential"
        ));
    }

    #[test]
    fn rejects_disambiguation_and_cleans_shikimori_bbcode() {
        assert!(is_disambiguation_desc(
            "страница значений в проекте Викимедиа"
        ));
        assert!(is_disambiguation_desc("Wikimedia disambiguation page"));
        assert!(!is_disambiguation_desc("фильм 1997 года"));
        assert_eq!(
            strip_shikimori_bbcode("[character=123]Заро[/character] — [b]герой[/b]"),
            "Заро — герой"
        );

        let s1 = ShikimoriAnimeHit {
            id: 56009,
            name: "Yuusha-kei ni Shosu".into(),
            russian: Some(
                "Приговорённый быть героем: Тюремные записи девять тысяч четвёртого штрафного отряда героев"
                    .into(),
            ),
            url: "/animes/56009".into(),
            aired_on: Some("2026-01-03".into()),
            kind: Some("tv".into()),
            image: None,
        };
        let s2 = ShikimoriAnimeHit {
            id: 63820,
            name: "Yuusha-kei ni Shosu 2nd Season".into(),
            russian: Some(
                "Приговорённый быть героем: Тюремные записи девять тысяч четвёртого штрафного отряда героев 2"
                    .into(),
            ),
            url: "/animes/63820".into(),
            aired_on: None,
            kind: Some("tv".into()),
            image: None,
        };
        let picked = pick_matching_shikimori_anime(
            vec![s2.clone(), s1.clone()],
            "Приговорённый быть героем",
            false,
        )
        .expect("should match season 1");
        assert_eq!(picked.id, 56009);
        assert!(pick_matching_shikimori_anime(vec![s1, s2], "Гражданин Кейн", false).is_none());
    }
}
