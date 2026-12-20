use crate::enrich::{extract_html_article_text, extract_year_from_text, parse_html_metadata};
use base64::Engine;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use tracing::{debug, warn};
use zip::ZipArchive;

/// Best-effort extracted metadata, opening text, and embedded cover from an uploaded file.
#[derive(Debug, Clone, Default)]
pub struct ParsedDocument {
    pub title: Option<String>,
    pub author: Option<String>,
    pub year: Option<u16>,
    pub description: Option<String>,
    pub suggested_shelf: Option<String>,
    pub item_type: Option<String>,
    pub extracted_text: String,
    pub cover_bytes: Option<Vec<u8>>,
    pub cover_ext: Option<String>,
    pub page_count: Option<usize>,
}

/// Parse an incoming document file (best-effort — never panics on malformed inputs).
pub fn parse_document(path: &Path, original_filename: &str) -> ParsedDocument {
    let lower_name = original_filename.to_lowercase();
    let fallback_title = clean_filename_title(original_filename);

    let mut doc = if lower_name.ends_with(".epub") {
        parse_epub(path).unwrap_or_else(|err| {
            warn!(file = %original_filename, error = %err, "EPUB parse failed; falling back to filename");
            ParsedDocument {
                suggested_shelf: Some("Книги".to_string()),
                item_type: Some("book".to_string()),
                ..Default::default()
            }
        })
    } else if lower_name.ends_with(".fb2.zip") {
        parse_fb2_zip(path).unwrap_or_else(|err| {
            warn!(file = %original_filename, error = %err, "FB2.ZIP parse failed; falling back to filename");
            ParsedDocument {
                suggested_shelf: Some("Книги".to_string()),
                item_type: Some("book".to_string()),
                ..Default::default()
            }
        })
    } else if lower_name.ends_with(".fb2") {
        parse_fb2_file(path).unwrap_or_else(|err| {
            warn!(file = %original_filename, error = %err, "FB2 parse failed; falling back to filename");
            ParsedDocument {
                suggested_shelf: Some("Книги".to_string()),
                item_type: Some("book".to_string()),
                ..Default::default()
            }
        })
    } else if lower_name.ends_with(".pdf") {
        parse_pdf(path).unwrap_or_else(|err| {
            warn!(file = %original_filename, error = %err, "PDF parse failed; falling back to filename");
            ParsedDocument {
                suggested_shelf: Some("Статьи".to_string()),
                item_type: Some("article".to_string()),
                ..Default::default()
            }
        })
    } else if lower_name.ends_with(".docx") {
        parse_docx(path).unwrap_or_else(|err| {
            warn!(file = %original_filename, error = %err, "DOCX parse failed; falling back to filename");
            ParsedDocument {
                suggested_shelf: Some("Статьи".to_string()),
                item_type: Some("article".to_string()),
                ..Default::default()
            }
        })
    } else if lower_name.ends_with(".odt") {
        parse_odt(path).unwrap_or_else(|err| {
            warn!(file = %original_filename, error = %err, "ODT parse failed; falling back to filename");
            ParsedDocument {
                suggested_shelf: Some("Статьи".to_string()),
                item_type: Some("article".to_string()),
                ..Default::default()
            }
        })
    } else if lower_name.ends_with(".rtf") {
        parse_rtf(path).unwrap_or_else(|err| {
            warn!(file = %original_filename, error = %err, "RTF parse failed; falling back to filename");
            ParsedDocument {
                suggested_shelf: Some("Книги".to_string()),
                item_type: Some("book".to_string()),
                ..Default::default()
            }
        })
    } else if lower_name.ends_with(".cbz") {
        parse_cbz(path).unwrap_or_else(|err| {
            warn!(file = %original_filename, error = %err, "CBZ parse failed; falling back to filename");
            ParsedDocument {
                suggested_shelf: Some("Книги".to_string()),
                item_type: Some("book".to_string()),
                ..Default::default()
            }
        })
    } else if lower_name.ends_with(".html") || lower_name.ends_with(".htm") {
        parse_html_file(path)
    } else if lower_name.ends_with(".txt")
        || lower_name.ends_with(".md")
        || lower_name.ends_with(".markdown")
        || lower_name.ends_with(".log")
        || lower_name.ends_with(".csv")
        || lower_name.ends_with(".tsv")
        || lower_name.ends_with(".json")
        || lower_name.ends_with(".xml")
        || lower_name.ends_with(".yaml")
        || lower_name.ends_with(".yml")
        || lower_name.ends_with(".toml")
        || lower_name.ends_with(".ini")
        || lower_name.ends_with(".cfg")
        || lower_name.ends_with(".srt")
        || lower_name.ends_with(".vtt")
        || lower_name.ends_with(".tex")
    {
        parse_text_file(path)
    } else if lower_name.ends_with(".mobi")
        || lower_name.ends_with(".azw")
        || lower_name.ends_with(".azw3")
        || lower_name.ends_with(".prc")
        || lower_name.ends_with(".djvu")
    {
        ParsedDocument {
            suggested_shelf: Some("Книги".to_string()),
            item_type: Some("book".to_string()),
            ..Default::default()
        }
    } else {
        ParsedDocument::default()
    };

    if doc
        .title
        .as_deref()
        .map(|t| t.trim().is_empty())
        .unwrap_or(true)
        && !fallback_title.is_empty()
    {
        doc.title = Some(fallback_title);
    }

    debug!(
        file = %original_filename,
        title = ?doc.title,
        author = ?doc.author,
        has_cover = doc.cover_bytes.is_some(),
        text_chars = doc.extracted_text.chars().count(),
        "parsed incoming document"
    );
    doc
}

fn parse_epub(path: &Path) -> Result<ParsedDocument, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut zip = ZipArchive::new(file).map_err(|e| e.to_string())?;

    // Locate OPF path via META-INF/container.xml, else find first `.opf`.
    let opf_path = read_zip_text(&mut zip, "META-INF/container.xml")
        .and_then(|xml| extract_xml_attr(&xml, "full-path"))
        .or_else(|| find_zip_entry_by_ext(&mut zip, ".opf"))
        .ok_or_else(|| "no OPF manifest found in EPUB".to_string())?;

    let opf_dir = match opf_path.rfind('/') {
        Some(pos) => &opf_path[..=pos],
        None => "",
    };

    let opf_xml = read_zip_text(&mut zip, &opf_path)
        .ok_or_else(|| format!("failed to read OPF '{opf_path}'"))?;

    let title = extract_xml_tag_text(&opf_xml, "dc:title")
        .or_else(|| extract_xml_tag_text(&opf_xml, "title"));
    let authors = extract_all_xml_tag_texts(&opf_xml, "dc:creator");
    let author = if authors.is_empty() {
        None
    } else {
        Some(authors.join(", "))
    };
    let description = extract_xml_tag_text(&opf_xml, "dc:description")
        .map(|d| strip_tags_and_entities(&d))
        .filter(|d| !d.is_empty());
    let year = extract_xml_tag_text(&opf_xml, "dc:date")
        .as_deref()
        .and_then(extract_year_from_text);

    // Find cover image via manifest metadata or fallback entry name containing `cover`.
    let cover_href = find_epub_cover_href(&opf_xml);
    let mut cover_bytes = None;
    let mut cover_ext = None;
    if let Some(href) = cover_href {
        let full_cover = normalize_zip_path(opf_dir, &href);
        if let Some(bytes) = read_zip_bytes(&mut zip, &full_cover)
            .or_else(|| read_zip_bytes(&mut zip, &href))
        {
            cover_ext = Some(image_ext_from_name(&href).to_string());
            cover_bytes = Some(bytes);
        }
    }
    if cover_bytes.is_none() {
        if let Some(fallback_name) = find_epub_fallback_cover(&mut zip) {
            if let Some(bytes) = read_zip_bytes(&mut zip, &fallback_name) {
                cover_ext = Some(image_ext_from_name(&fallback_name).to_string());
                cover_bytes = Some(bytes);
            }
        }
    }

    // Grab opening text from first 1-3 XHTML/HTML chapters if description is absent/short.
    let mut extracted_text = description.clone().unwrap_or_default();
    if extracted_text.chars().count() < 400 {
        let html_entries: Vec<String> = (0..zip.len())
            .filter_map(|i| {
                let name = zip.by_index(i).ok()?.name().ok()?.into_owned();
                let lower = name.to_lowercase();
                if (lower.ends_with(".xhtml") || lower.ends_with(".html") || lower.ends_with(".htm"))
                    && !lower.contains("toc")
                    && !lower.contains("nav")
                    && !lower.contains("cover")
                {
                    Some(name)
                } else {
                    None
                }
            })
            .take(3)
            .collect();

        let mut chunks = Vec::new();
        for entry in html_entries {
            if let Some(html) = read_zip_text(&mut zip, &entry) {
                let body = extract_html_article_text(&html, 3000);
                if !body.is_empty() {
                    chunks.push(body);
                }
            }
        }
        if !chunks.is_empty() {
            let joined = chunks.join("\n\n");
            extracted_text = if extracted_text.is_empty() {
                joined
            } else {
                format!("{extracted_text}\n\n{joined}")
            };
        }
    }

    Ok(ParsedDocument {
        title,
        author,
        year,
        description,
        suggested_shelf: Some("Книги".to_string()),
        item_type: Some("book".to_string()),
        extracted_text: extracted_text.chars().take(6000).collect(),
        cover_bytes,
        cover_ext,
        page_count: None,
    })
}

fn find_epub_cover_href(opf_xml: &str) -> Option<String> {
    let lower = opf_xml.to_ascii_lowercase();

    // 1. `<item ... properties="cover-image" ... href="...">`
    let mut cursor = 0usize;
    while let Some(rel) = lower[cursor..].find("<item") {
        let start = cursor + rel;
        let next = lower.as_bytes().get(start + 5).copied().unwrap_or(b' ');
        if !matches!(next, b' ' | b'\t' | b'\n' | b'\r') {
            cursor = start + 5;
            continue;
        }
        let Some(rel_end) = lower[start..].find('>') else {
            break;
        };
        let tag = &opf_xml[start..start + rel_end + 1];
        cursor = start + rel_end + 1;

        if let Some(props) = extract_xml_attr(tag, "properties") {
            if props.to_lowercase().contains("cover-image") {
                if let Some(href) = extract_xml_attr(tag, "href") {
                    return Some(href);
                }
            }
        }
    }

    // 2. `<meta name="cover" content="cover-id" />` -> `<item id="cover-id" href="...">`
    let mut cover_id = None;
    cursor = 0;
    while let Some(rel) = lower[cursor..].find("<meta") {
        let start = cursor + rel;
        let Some(rel_end) = lower[start..].find('>') else {
            break;
        };
        let tag = &opf_xml[start..start + rel_end + 1];
        cursor = start + rel_end + 1;

        if extract_xml_attr(tag, "name")
            .map(|n| n.eq_ignore_ascii_case("cover"))
            .unwrap_or(false)
        {
            if let Some(cid) = extract_xml_attr(tag, "content") {
                cover_id = Some(cid);
                break;
            }
        }
    }

    if let Some(cid) = cover_id {
        cursor = 0;
        while let Some(rel) = lower[cursor..].find("<item") {
            let start = cursor + rel;
            let next = lower.as_bytes().get(start + 5).copied().unwrap_or(b' ');
            if !matches!(next, b' ' | b'\t' | b'\n' | b'\r') {
                cursor = start + 5;
                continue;
            }
            let Some(rel_end) = lower[start..].find('>') else {
                break;
            };
            let tag = &opf_xml[start..start + rel_end + 1];
            cursor = start + rel_end + 1;

            if extract_xml_attr(tag, "id")
                .map(|id| id == cid)
                .unwrap_or(false)
            {
                if let Some(href) = extract_xml_attr(tag, "href") {
                    return Some(href);
                }
            }
        }
    }

    None
}

fn find_epub_fallback_cover(zip: &mut ZipArchive<File>) -> Option<String> {
    for i in 0..zip.len() {
        let name = zip.by_index(i).ok()?.name().ok()?.into_owned();
        let lower = name.to_lowercase();
        let is_img = lower.ends_with(".jpg")
            || lower.ends_with(".jpeg")
            || lower.ends_with(".png")
            || lower.ends_with(".webp");
        if is_img && lower.contains("cover") {
            return Some(name);
        }
    }
    None
}

fn parse_fb2_zip(path: &Path) -> Result<ParsedDocument, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut zip = ZipArchive::new(file).map_err(|e| e.to_string())?;
    let entry_name = find_zip_entry_by_ext(&mut zip, ".fb2")
        .ok_or_else(|| "no .fb2 file inside archive".to_string())?;
    let bytes = read_zip_bytes(&mut zip, &entry_name)
        .ok_or_else(|| "failed to read .fb2 entry".to_string())?;
    Ok(parse_fb2_bytes(&bytes))
}

fn parse_fb2_file(path: &Path) -> Result<ParsedDocument, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    Ok(parse_fb2_bytes(&bytes))
}

fn parse_fb2_bytes(bytes: &[u8]) -> ParsedDocument {
    let xml = decode_xml_or_text_bytes(bytes);
    let title_info = extract_xml_tag_raw(&xml, "title-info").unwrap_or(xml.as_str());

    let title = extract_xml_tag_text(title_info, "book-title");
    let author = extract_xml_tag_raw(title_info, "author").and_then(|a| {
        let parts = [
            extract_xml_tag_text(a, "first-name"),
            extract_xml_tag_text(a, "middle-name"),
            extract_xml_tag_text(a, "last-name"),
        ]
        .into_iter()
        .flatten()
        .filter(|s| !s.trim().is_empty())
        .collect::<Vec<_>>();
        if parts.is_empty() {
            None
        } else {
            Some(parts.join(" "))
        }
    });

    let description = extract_xml_tag_raw(title_info, "annotation")
        .map(strip_tags_and_entities)
        .filter(|s| !s.is_empty());
    let year = extract_xml_tag_text(title_info, "date")
        .as_deref()
        .and_then(extract_year_from_text);

    // Extract cover binary referenced by `<coverpage><image l:href="#cover.jpg"/></coverpage>`.
    let mut cover_bytes = None;
    let mut cover_ext = None;
    if let Some(coverpage) = extract_xml_tag_raw(title_info, "coverpage") {
        let ref_id = extract_xml_attr(coverpage, "l:href")
            .or_else(|| extract_xml_attr(coverpage, "xlink:href"))
            .or_else(|| extract_xml_attr(coverpage, "href"))
            .map(|h| h.trim_start_matches('#').to_string());
        if let Some(id) = ref_id {
            if let Some((b64, ctype)) = find_fb2_binary(&xml, &id) {
                let compact: String = b64.chars().filter(|c| !c.is_whitespace()).collect();
                if let Ok(decoded) = base64::engine::general_purpose::STANDARD.decode(compact) {
                    if !decoded.is_empty() {
                        cover_ext = Some(image_ext_from_content_type_or_name(
                            ctype.as_deref(),
                            &id,
                        ));
                        cover_bytes = Some(decoded);
                    }
                }
            }
        }
    }

    let extracted_text = description.clone().unwrap_or_default();
    ParsedDocument {
        title,
        author,
        year,
        description,
        suggested_shelf: Some("Книги".to_string()),
        item_type: Some("book".to_string()),
        extracted_text,
        cover_bytes,
        cover_ext,
        page_count: None,
    }
}

fn find_fb2_binary(xml: &str, target_id: &str) -> Option<(String, Option<String>)> {
    let lower = xml.to_ascii_lowercase();
    let mut cursor = 0usize;
    while let Some(rel) = lower[cursor..].find("<binary") {
        let start = cursor + rel;
        let Some(rel_gt) = lower[start..].find('>') else {
            break;
        };
        let open_tag = &xml[start..start + rel_gt + 1];
        let body_start = start + rel_gt + 1;
        let Some(rel_close) = lower[body_start..].find("</binary>") else {
            break;
        };
        cursor = body_start + rel_close + 9;
        if extract_xml_attr(open_tag, "id")
            .map(|id| id == target_id)
            .unwrap_or(false)
        {
            let content_type = extract_xml_attr(open_tag, "content-type");
            let b64 = xml[body_start..body_start + rel_close].to_string();
            return Some((b64, content_type));
        }
    }
    None
}

fn parse_pdf(path: &Path) -> Result<ParsedDocument, String> {
    let doc = lopdf::Document::load(path).map_err(|e| e.to_string())?;
    let mut page_nums: Vec<u32> = doc.get_pages().keys().copied().collect();
    page_nums.sort_unstable();
    let total_pages = page_nums.len();
    let sample_pages: Vec<u32> = page_nums.into_iter().take(15).collect();

    let raw_text = doc.extract_text(&sample_pages).unwrap_or_default();
    let normalized = raw_text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(10_000)
        .collect::<String>();

    let is_book = total_pages >= 80;
    Ok(ParsedDocument {
        title: None,
        author: None,
        year: extract_year_from_text(&normalized),
        description: None,
        suggested_shelf: Some(if is_book { "Книги" } else { "Статьи" }.to_string()),
        item_type: Some(if is_book { "book" } else { "article" }.to_string()),
        extracted_text: normalized,
        cover_bytes: None,
        cover_ext: None,
        page_count: Some(total_pages),
    })
}

fn parse_docx(path: &Path) -> Result<ParsedDocument, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut zip = ZipArchive::new(file).map_err(|e| e.to_string())?;
    let xml = read_zip_text(&mut zip, "word/document.xml")
        .ok_or_else(|| "missing word/document.xml".to_string())?;

    let mut paragraphs = Vec::new();
    let lower = xml.to_ascii_lowercase();
    let mut cursor = 0usize;
    while let Some(rel_p) = lower[cursor..].find("</w:p>") {
        let end = cursor + rel_p;
        let slice = &xml[cursor..end];
        cursor = end + 6;
        let text = extract_all_xml_tag_texts(slice, "w:t").join("");
        let clean = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if !clean.is_empty() {
            paragraphs.push(clean);
        }
    }
    let full: String = paragraphs.join("\n\n").chars().take(10_000).collect();

    Ok(ParsedDocument {
        suggested_shelf: Some("Статьи".to_string()),
        item_type: Some("article".to_string()),
        extracted_text: full,
        ..Default::default()
    })
}

fn parse_html_file(path: &Path) -> ParsedDocument {
    let bytes = std::fs::read(path).unwrap_or_default();
    let html = decode_xml_or_text_bytes(&bytes);
    let meta = parse_html_metadata(&html);
    let body = extract_html_article_text(&html, 10_000);
    ParsedDocument {
        title: meta.title,
        description: meta.description,
        suggested_shelf: Some("Статьи".to_string()),
        item_type: Some("article".to_string()),
        extracted_text: body,
        ..Default::default()
    }
}

fn parse_text_file(path: &Path) -> ParsedDocument {
    let bytes = std::fs::read(path).unwrap_or_default();
    let text = decode_xml_or_text_bytes(&bytes)
        .trim()
        .chars()
        .take(10_000)
        .collect::<String>();
    ParsedDocument {
        suggested_shelf: Some("Статьи".to_string()),
        item_type: Some("article".to_string()),
        extracted_text: text,
        ..Default::default()
    }
}

fn read_zip_text(zip: &mut ZipArchive<File>, name: &str) -> Option<String> {
    let bytes = read_zip_bytes(zip, name)?;
    Some(decode_xml_or_text_bytes(&bytes))
}

fn read_zip_bytes(zip: &mut ZipArchive<File>, name: &str) -> Option<Vec<u8>> {
    let mut entry = zip.by_name(name).ok()?;
    // Guard against zip bombs (cap single internal entry read at 16 MB).
    let mut buf = Vec::new();
    entry.by_ref().take(16 * 1024 * 1024).read_to_end(&mut buf).ok()?;
    Some(buf)
}

fn find_zip_entry_by_ext(zip: &mut ZipArchive<File>, ext: &str) -> Option<String> {
    for i in 0..zip.len() {
        let name = zip.by_index(i).ok()?.name().ok()?.into_owned();
        if name.to_lowercase().ends_with(ext) {
            return Some(name);
        }
    }
    None
}

fn normalize_zip_path(dir: &str, href: &str) -> String {
    let clean_href = href.trim_start_matches("./");
    if dir.is_empty() || clean_href.starts_with('/') {
        clean_href.trim_start_matches('/').to_string()
    } else {
        format!("{dir}{clean_href}")
    }
}

fn extract_xml_tag_raw<'a>(xml: &'a str, tag: &str) -> Option<&'a str> {
    let lower = xml.to_ascii_lowercase();
    let open = format!("<{}", tag.to_ascii_lowercase());
    let close = format!("</{}>", tag.to_ascii_lowercase());
    let start = lower.find(&open)?;
    let next_b = lower.as_bytes().get(start + open.len()).copied().unwrap_or(b' ');
    if !matches!(next_b, b'>' | b' ' | b'\t' | b'\n' | b'\r') {
        return None;
    }
    let rel_gt = lower[start..].find('>')?;
    let body_start = start + rel_gt + 1;
    let rel_end = lower[body_start..].find(&close)?;
    Some(&xml[body_start..body_start + rel_end])
}

fn extract_xml_tag_text(xml: &str, tag: &str) -> Option<String> {
    let raw = extract_xml_tag_raw(xml, tag)?;
    let clean = strip_tags_and_entities(raw);
    if clean.is_empty() {
        None
    } else {
        Some(clean)
    }
}

fn extract_all_xml_tag_texts(xml: &str, tag: &str) -> Vec<String> {
    let lower = xml.to_ascii_lowercase();
    let open = format!("<{}", tag.to_ascii_lowercase());
    let close = format!("</{}>", tag.to_ascii_lowercase());
    let mut results = Vec::new();
    let mut cursor = 0usize;
    while let Some(rel) = lower[cursor..].find(&open) {
        let start = cursor + rel;
        let next_b = lower.as_bytes().get(start + open.len()).copied().unwrap_or(b' ');
        if !matches!(next_b, b'>' | b' ' | b'\t' | b'\n' | b'\r') {
            cursor = start + open.len();
            continue;
        }
        let Some(rel_gt) = lower[start..].find('>') else {
            break;
        };
        let body_start = start + rel_gt + 1;
        let Some(rel_end) = lower[body_start..].find(&close) else {
            break;
        };
        let text = strip_tags_and_entities(&xml[body_start..body_start + rel_end]);
        if !text.is_empty() {
            results.push(text);
        }
        cursor = body_start + rel_end + close.len();
    }
    results
}

fn extract_xml_attr(tag: &str, attr: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let needle = format!("{}=", attr.to_ascii_lowercase());
    let mut from = 0usize;
    while let Some(rel) = lower[from..].find(&needle) {
        let pos = from + rel;
        if pos > 0 && !tag.as_bytes()[pos - 1].is_ascii_whitespace() {
            from = pos + needle.len();
            continue;
        }
        let val_start = pos + needle.len();
        let bytes = tag.as_bytes();
        let quote = *bytes.get(val_start)?;
        if quote == b'"' || quote == b'\'' {
            let inner = &tag[val_start + 1..];
            let end = inner.find(quote as char)?;
            return Some(decode_basic_entities(&inner[..end]));
        }
        return None;
    }
    None
}

fn strip_tags_and_entities(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for ch in s.chars() {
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
    decode_basic_entities(&out)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn decode_basic_entities(s: &str) -> String {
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

fn clean_filename_title(filename: &str) -> String {
    let lower = filename.to_lowercase();
    let stem = if lower.ends_with(".fb2.zip") {
        &filename[..filename.len() - 8]
    } else if let Some(dot) = filename.rfind('.') {
        &filename[..dot]
    } else {
        filename
    };
    stem.replace(['_', '-'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn image_ext_from_name(name: &str) -> &'static str {
    let lower = name.to_lowercase();
    if lower.ends_with(".png") {
        "png"
    } else if lower.ends_with(".webp") {
        "webp"
    } else {
        "jpg"
    }
}

fn image_ext_from_content_type_or_name(ctype: Option<&str>, name: &str) -> String {
    if let Some(ct) = ctype {
        let lower = ct.to_lowercase();
        if lower.contains("png") {
            return "png".to_string();
        }
        if lower.contains("webp") {
            return "webp".to_string();
        }
        if lower.contains("jpeg") || lower.contains("jpg") {
            return "jpg".to_string();
        }
    }
    image_ext_from_name(name).to_string()
}

/// Decode UTF-8 bytes, falling back to Windows-1251 when XML declares CP1251 or bytes aren't valid UTF-8.
fn decode_xml_or_text_bytes(bytes: &[u8]) -> String {
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(200)]).to_ascii_lowercase();
    if head.contains("windows-1251") || head.contains("cp1251") {
        return decode_windows_1251(bytes);
    }
    match std::str::from_utf8(bytes) {
        Ok(valid) => valid.trim_start_matches('\u{feff}').to_string(),
        Err(_) => decode_windows_1251(bytes),
    }
}

fn decode_windows_1251(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len());
    for &b in bytes {
        let ch = match b {
            0x00..=0x7F => b as char,
            0xA8 => 'Ё',
            0xB8 => 'ё',
            0xC0..=0xFF => char::from_u32(0x0410 + (b - 0xC0) as u32).unwrap_or('?'),
            0xAB => '«',
            0xBB => '»',
            0x96 => '–',
            0x97 => '—',
            0x85 => '…',
            0x91 => '‘',
            0x92 => '’',
            0x93 => '“',
            0x94 => '”',
            0xA0 => ' ',
            _ => ' ',
        };
        out.push(ch);
    }
    out
}

fn parse_odt(path: &Path) -> Result<ParsedDocument, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut zip = ZipArchive::new(file).map_err(|e| e.to_string())?;
    let mut xml = String::new();
    zip.by_name("content.xml")
        .map_err(|e| e.to_string())?
        .read_to_string(&mut xml)
        .map_err(|e| e.to_string())?;

    let mut text = String::new();
    let mut rest = xml.as_str();
    while let Some(pos) = match (rest.find("<text:p"), rest.find("<text:h")) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    } {
        let p_start = rest[pos..]
            .find('>')
            .map(|i| pos + i + 1)
            .unwrap_or(rest.len());
        let is_heading = rest[pos..].starts_with("<text:h");
        let close_tag = if is_heading { "</text:h>" } else { "</text:p>" };
        let Some(end_rel) = rest[p_start..].find(close_tag) else {
            break;
        };
        let inner = &rest[p_start..p_start + end_rel];
        let clean = strip_xml_tags(inner);
        let trimmed = clean.trim();
        if !trimmed.is_empty() {
            if !text.is_empty() {
                text.push_str("\n\n");
            }
            text.push_str(trimmed);
            if text.chars().count() >= 6500 {
                break;
            }
        }
        rest = &rest[p_start + end_rel + close_tag.len()..];
    }

    Ok(ParsedDocument {
        suggested_shelf: Some("Статьи".to_string()),
        item_type: Some("article".to_string()),
        extracted_text: text.chars().take(6500).collect(),
        ..Default::default()
    })
}

fn strip_xml_tags(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

fn parse_rtf(path: &Path) -> Result<ParsedDocument, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let raw = String::from_utf8_lossy(&bytes);
    let chars: Vec<char> = raw.chars().collect();
    let mut out = String::new();
    let mut skip_depth: Option<usize> = None;
    let mut depth = 0usize;
    let mut i = 0usize;
    let mut pending_cp1251: Vec<u8> = Vec::new();

    let flush_cp1251 = |buf: &mut Vec<u8>, dst: &mut String| {
        if !buf.is_empty() {
            dst.push_str(&decode_windows_1251(buf));
            buf.clear();
        }
    };

    while i < chars.len() {
        match chars[i] {
            '{' => {
                flush_cp1251(&mut pending_cp1251, &mut out);
                depth += 1;
                i += 1;
                if skip_depth.is_none() {
                    let look: String = chars[i..chars.len().min(i + 18)].iter().collect();
                    let lower = look.to_lowercase();
                    if lower.starts_with("\\fonttbl")
                        || lower.starts_with("\\colortbl")
                        || lower.starts_with("\\stylesheet")
                        || lower.starts_with("\\info")
                        || lower.starts_with("\\pict")
                        || lower.starts_with("\\*")
                    {
                        skip_depth = Some(depth);
                    }
                }
            }
            '}' => {
                flush_cp1251(&mut pending_cp1251, &mut out);
                if skip_depth == Some(depth) {
                    skip_depth = None;
                }
                depth = depth.saturating_sub(1);
                i += 1;
            }
            '\\' => {
                i += 1;
                if i >= chars.len() {
                    break;
                }
                let next = chars[i];
                if skip_depth.is_some() {
                    i += 1;
                    continue;
                }
                if next == '\'' && i + 2 < chars.len() {
                    let hex: String = chars[i + 1..i + 3].iter().collect();
                    if let Ok(b) = u8::from_str_radix(&hex, 16) {
                        pending_cp1251.push(b);
                    }
                    i += 3;
                } else if matches!(next, '\\' | '{' | '}') {
                    flush_cp1251(&mut pending_cp1251, &mut out);
                    out.push(next);
                    i += 1;
                } else if next == '\n' || next == '\r' {
                    flush_cp1251(&mut pending_cp1251, &mut out);
                    out.push('\n');
                    i += 1;
                } else if next.is_ascii_alphabetic() {
                    flush_cp1251(&mut pending_cp1251, &mut out);
                    let start = i;
                    while i < chars.len() && chars[i].is_ascii_alphabetic() {
                        i += 1;
                    }
                    let word: String = chars[start..i].iter().collect();
                    let num_start = i;
                    if i < chars.len() && chars[i] == '-' {
                        i += 1;
                    }
                    while i < chars.len() && chars[i].is_ascii_digit() {
                        i += 1;
                    }
                    let num_str: String = chars[num_start..i].iter().collect();
                    if i < chars.len() && chars[i] == ' ' {
                        i += 1;
                    }
                    if word == "par" || word == "line" {
                        out.push('\n');
                    } else if word == "tab" {
                        out.push(' ');
                    } else if word == "u" {
                        if let Ok(n) = num_str.parse::<i32>() {
                            let code = if n < 0 { n + 65536 } else { n } as u32;
                            if let Some(ch) = char::from_u32(code) {
                                out.push(ch);
                            }
                            if i < chars.len() && chars[i] == '?' {
                                i += 1;
                            }
                        }
                    }
                } else {
                    i += 1;
                }
            }
            '\r' | '\n' => {
                i += 1;
            }
            ch => {
                if skip_depth.is_none() {
                    flush_cp1251(&mut pending_cp1251, &mut out);
                    out.push(ch);
                }
                i += 1;
            }
        }
        if out.chars().count() >= 6500 {
            break;
        }
    }
    flush_cp1251(&mut pending_cp1251, &mut out);

    let cleaned = out
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n");

    Ok(ParsedDocument {
        suggested_shelf: Some("Книги".to_string()),
        item_type: Some("book".to_string()),
        extracted_text: cleaned.chars().take(6500).collect(),
        ..Default::default()
    })
}

fn parse_cbz(path: &Path) -> Result<ParsedDocument, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut zip = ZipArchive::new(file).map_err(|e| e.to_string())?;
    let mut img_names: Vec<String> = Vec::new();
    for i in 0..zip.len() {
        if let Ok(entry) = zip.by_index(i) {
            if let Ok(name) = entry.name() {
                let lower = name.to_lowercase();
                if lower.ends_with(".jpg")
                    || lower.ends_with(".jpeg")
                    || lower.ends_with(".png")
                    || lower.ends_with(".webp")
                {
                    img_names.push(name.into_owned());
                }
            }
        }
    }
    img_names.sort();
    let page_count = if img_names.is_empty() {
        None
    } else {
        Some(img_names.len())
    };
    let mut cover_bytes = None;
    let mut cover_ext = None;
    if let Some(first) = img_names.first() {
        if let Ok(mut entry) = zip.by_name(first) {
            let mut buf = Vec::new();
            if entry.read_to_end(&mut buf).is_ok() && !buf.is_empty() {
                cover_ext = first
                    .rsplit('.')
                    .next()
                    .map(|e| e.to_lowercase());
                cover_bytes = Some(buf);
            }
        }
    }

    Ok(ParsedDocument {
        suggested_shelf: Some("Книги".to_string()),
        item_type: Some("book".to_string()),
        page_count,
        cover_bytes,
        cover_ext,
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use uuid::Uuid;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    #[test]
    fn parses_epub_metadata_and_cover() {
        let path = std::env::temp_dir().join(format!("secretar-epub-{}.epub", Uuid::new_v4().simple()));
        {
            let file = File::create(&path).unwrap();
            let mut zip = ZipWriter::new(file);
            let opts = SimpleFileOptions::default();
            zip.start_file("META-INF/container.xml", opts).unwrap();
            zip.write_all(br#"<container><rootfiles><rootfile full-path="OEBPS/content.opf"/></rootfiles></container>"#).unwrap();
            zip.start_file("OEBPS/content.opf", opts).unwrap();
            zip.write_all(
                r#"<package><metadata>
                <dc:title>История Древнего Рима</dc:title>
                <dc:creator>Василий Кузищин</dc:creator>
                <dc:description>Учебник о культуре и истории Рима.</dc:description>
                <dc:date>1993</dc:date>
                <meta name="cover" content="cover-img"/>
            </metadata><manifest>
                <item id="cover-img" href="images/cover.jpg" media-type="image/jpeg"/>
            </manifest></package>"#
                    .as_bytes(),
            )
            .unwrap();
            zip.start_file("OEBPS/images/cover.jpg", opts).unwrap();
            zip.write_all(&[0xFF, 0xD8, 0xFF, 0xE0]).unwrap();
            zip.finish().unwrap();
        }

        let parsed = parse_document(&path, "kuzishin.epub");
        assert_eq!(parsed.title.as_deref(), Some("История Древнего Рима"));
        assert_eq!(parsed.author.as_deref(), Some("Василий Кузищин"));
        assert_eq!(parsed.year, Some(1993));
        assert_eq!(parsed.suggested_shelf.as_deref(), Some("Книги"));
        assert_eq!(parsed.cover_ext.as_deref(), Some("jpg"));
        assert_eq!(parsed.cover_bytes.as_deref(), Some(&[0xFF, 0xD8, 0xFF, 0xE0][..]));

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn parses_fb2_metadata_and_base64_cover() {
        let fb2 = r##"<?xml version="1.0" encoding="utf-8"?>
<FictionBook xmlns:l="http://www.w3.org/1999/xlink">
  <description>
    <title-info>
      <author><first-name>Антон</first-name><last-name>Чехов</last-name></author>
      <book-title>Вишнёвый сад</book-title>
      <annotation><p>Пьеса о переменах.</p></annotation>
      <date>1904</date>
      <coverpage><image l:href="#cover.png"/></coverpage>
    </title-info>
  </description>
  <binary id="cover.png" content-type="image/png">AQIDBA==</binary>
</FictionBook>"##;
        let parsed = parse_fb2_bytes(fb2.as_bytes());
        assert_eq!(parsed.title.as_deref(), Some("Вишнёвый сад"));
        assert_eq!(parsed.author.as_deref(), Some("Антон Чехов"));
        assert_eq!(parsed.year, Some(1904));
        assert_eq!(parsed.cover_ext.as_deref(), Some("png"));
        assert_eq!(parsed.cover_bytes.as_deref(), Some(&[1u8, 2, 3, 4][..]));
    }

    #[test]
    fn parses_docx_paragraphs() {
        let path = std::env::temp_dir().join(format!("secretar-docx-{}.docx", Uuid::new_v4().simple()));
        {
            let file = File::create(&path).unwrap();
            let mut zip = ZipWriter::new(file);
            let opts = SimpleFileOptions::default();
            zip.start_file("word/document.xml", opts).unwrap();
            zip.write_all(br#"<w:document><w:body>
                <w:p><w:r><w:t>First paragraph</w:t></w:r></w:p>
                <w:p><w:r><w:t>Second paragraph</w:t></w:r></w:p>
            </w:body></w:document>"#).unwrap();
            zip.finish().unwrap();
        }
        let parsed = parse_document(&path, "my_notes.docx");
        assert!(parsed.extracted_text.contains("First paragraph"));
        assert!(parsed.extracted_text.contains("Second paragraph"));
        assert_eq!(parsed.suggested_shelf.as_deref(), Some("Статьи"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn parses_odt_paragraphs() {
        let path = std::env::temp_dir().join(format!("secretar-odt-{}.odt", Uuid::new_v4().simple()));
        {
            let file = File::create(&path).unwrap();
            let mut zip = ZipWriter::new(file);
            let opts = SimpleFileOptions::default();
            zip.start_file("content.xml", opts).unwrap();
            zip.write_all(br#"<office:document-content><office:body><office:text><text:h>Title</text:h><text:p>Hello ODT world.</text:p></office:text></office:body></office:document-content>"#).unwrap();
            zip.finish().unwrap();
        }
        let parsed = parse_document(&path, "essay.odt");
        assert!(parsed.extracted_text.contains("Title"));
        assert!(parsed.extracted_text.contains("Hello ODT world."));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn parses_rtf_cp1251_and_unicode() {
        let path = std::env::temp_dir().join(format!("secretar-rtf-{}.rtf", Uuid::new_v4().simple()));
        std::fs::write(
            &path,
            br#"{\rtf1\ansi{\fonttbl{\f0 Arial;}}\'cf\'f0\'e8\'e2\'e5\'f2\par \u1052?\u1080?\u1088?}"#,
        )
        .unwrap();
        let parsed = parse_document(&path, "note.rtf");
        assert!(parsed.extracted_text.contains("Привет"));
        assert!(parsed.extracted_text.contains("Мир"));
        let _ = std::fs::remove_file(&path);
    }
}
