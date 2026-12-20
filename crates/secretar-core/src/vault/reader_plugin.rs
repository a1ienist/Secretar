use crate::error::CoreResult;
use serde_json::Value;
use std::path::Path;

pub const PLUGIN_ID: &str = "secretar-reader";
pub const PLUGIN_VERSION_MARKER: &str = "/* secretar-reader-v1 */";

const PLUGIN_MANIFEST_JSON: &str = r#"{
  "id": "secretar-reader",
  "name": "Secretar Reader",
  "version": "1.0.0",
  "minAppVersion": "1.9.0",
  "description": "Built-in Liquid Glass reader & drag-and-drop importer for EPUB, FB2, TXT, DOCX, and PDF directly inside Obsidian.",
  "author": "Secretar",
  "isDesktopOnly": false
}
"#;

const PLUGIN_STYLES_CSS: &str = r#"/* secretar-reader-v1 */
.secretar-reader-root {
  display: flex;
  flex-direction: column;
  height: 100%;
  min-height: 0;
  color: var(--text-normal);
  background: transparent;
}

.secretar-reader-toolbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  padding: 8px 14px;
  margin: 8px 14px 0;
  border-radius: 14px;
  background: var(--sg-glass-card, var(--background-secondary));
  backdrop-filter: blur(20px) saturate(160%);
  -webkit-backdrop-filter: blur(20px) saturate(160%);
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
  box-shadow: var(--sg-card-shadow, none);
  z-index: 4;
}

.secretar-reader-btn {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  padding: 4px 10px;
  border-radius: 10px;
  font-size: 0.82rem;
  font-weight: 560;
  color: var(--text-normal);
  background: rgba(255, 255, 255, 0.06);
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
  cursor: pointer;
  transition: background 150ms ease, border-color 150ms ease, transform 150ms ease;
}

.secretar-reader-btn:hover {
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.18);
  border-color: var(--sg-glass-border-hover, var(--interactive-accent));
}

.secretar-reader-btn.is-active {
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.24);
  border-color: var(--interactive-accent);
}

.secretar-reader-btn:disabled {
  opacity: 0.42;
  cursor: default;
}

.secretar-reader-chapter-info {
  font-size: 0.8rem;
  color: var(--text-muted);
  padding: 0 4px;
  white-space: nowrap;
}

.secretar-reader-spacer {
  flex: 1 1 auto;
}

.secretar-reader-search {
  width: 150px;
  padding: 4px 10px;
  border-radius: 10px;
  font-size: 0.82rem;
  color: var(--text-normal);
  background: rgba(0, 0, 0, 0.16);
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
}

.secretar-reader-body {
  display: flex;
  flex: 1 1 auto;
  min-height: 0;
  gap: 14px;
  padding: 12px 14px 18px;
}

.secretar-reader-toc {
  flex: 0 0 260px;
  overflow-y: auto;
  border-radius: 16px;
  padding: 12px;
  background: var(--sg-glass-card, var(--background-secondary));
  backdrop-filter: blur(22px) saturate(160%);
  -webkit-backdrop-filter: blur(22px) saturate(160%);
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
  box-shadow: var(--sg-card-shadow, none);
}

.secretar-reader-toc.is-hidden {
  display: none;
}

.secretar-reader-toc-title {
  font-size: 0.82rem;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.06em;
  color: var(--text-muted);
  margin: 0 0 10px 6px;
}

.secretar-reader-toc-item {
  display: block;
  width: 100%;
  text-align: left;
  padding: 6px 10px;
  margin-bottom: 3px;
  border-radius: 9px;
  border: 1px solid transparent;
  background: transparent;
  color: var(--text-normal);
  font-size: 0.84rem;
  line-height: 1.32;
  cursor: pointer;
}

.secretar-reader-toc-item:hover {
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.14);
}

.secretar-reader-toc-item.is-active {
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.22);
  border-color: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.42);
  font-weight: 650;
}

.secretar-reader-scroll {
  flex: 1 1 auto;
  overflow-y: auto;
  border-radius: 18px;
  padding: 28px 34px 48px;
  background: var(--sg-glass-card, var(--background-primary));
  backdrop-filter: blur(22px) saturate(155%);
  -webkit-backdrop-filter: blur(22px) saturate(155%);
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
  box-shadow: var(--sg-card-shadow, none);
}

.secretar-reader-content {
  max-width: 72ch;
  margin: 0 auto;
  line-height: 1.72;
  font-size: 18px;
  color: var(--text-normal);
  word-wrap: break-word;
}

.secretar-reader-content.is-wide {
  max-width: 112ch;
}

.secretar-reader-content h1,
.secretar-reader-content h2,
.secretar-reader-content h3,
.secretar-reader-content h4 {
  color: var(--text-normal) !important;
  line-height: 1.3;
  margin: 1.3em 0 0.55em;
}

.secretar-reader-content p {
  margin: 0 0 0.9em;
  text-align: justify;
  hyphens: auto;
}

.secretar-reader-content img {
  display: block;
  max-width: 100%;
  height: auto;
  margin: 18px auto;
  border-radius: 12px;
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
  box-shadow: var(--sg-card-shadow, none);
}

.secretar-reader-content blockquote {
  margin: 1em 0;
  padding: 10px 16px;
  border-left: 3px solid var(--interactive-accent);
  background: rgba(255, 255, 255, 0.04);
  border-radius: 0 10px 10px 0;
}

.secretar-reader-content mark.sg-hl {
  background: rgba(251, 191, 36, 0.42);
  color: inherit;
  border-radius: 4px;
  padding: 0 2px;
}

.secretar-reader-editor {
  width: 100%;
  height: 100%;
  min-height: 460px;
  resize: none;
  border: none;
  outline: none;
  background: transparent;
  color: var(--text-normal);
  font-family: var(--font-text);
  line-height: 1.68;
  padding: 6px 4px;
}

.secretar-reader-book-meta {
  text-align: center;
  padding: 12px 16px 24px;
  margin-bottom: 24px;
  border-bottom: 1px solid var(--sg-glass-border, var(--background-modifier-border));
}

.secretar-reader-book-meta h1 {
  margin: 8px 0 4px;
}

.secretar-reader-book-meta p {
  color: var(--text-muted);
  text-align: center;
  margin: 0;
}

/* Import Modal */
.secretar-import-modal {
  padding: 6px 4px;
}

.secretar-import-dropzone {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  text-align: center;
  gap: 8px;
  padding: 34px 24px;
  margin: 14px 0;
  border-radius: 18px;
  border: 2px dashed rgba(var(--sg-accent-rgb, 88, 166, 255), 0.45);
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.08);
  cursor: pointer;
  transition: background 180ms ease, border-color 180ms ease, transform 180ms ease;
}

.secretar-import-dropzone:hover,
.secretar-import-dropzone.is-dragover {
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.18);
  border-color: var(--interactive-accent);
  transform: scale(1.01);
}

.secretar-import-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin: 10px 0;
}

.secretar-import-row select {
  padding: 6px 10px;
  border-radius: 10px;
  background: var(--sg-glass-card, var(--background-secondary));
  color: var(--text-normal);
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
}

.secretar-import-status {
  font-size: 0.85rem;
  color: var(--text-muted);
  margin-top: 8px;
}
"#;

const PLUGIN_MAIN_JS: &str = r##"/* secretar-reader-v1 */
"use strict";

const { Plugin, FileView, Modal, Notice } = require("obsidian");

const VIEW_TYPE = "secretar-reader-view";
const SUPPORTED_EXTS = ["epub", "fb2", "txt", "docx"];

/* -------------------- Pure-JS ZIP Reader -------------------- */

function readU16(bytes, off) {
  return bytes[off] | (bytes[off + 1] << 8);
}

function readU32(bytes, off) {
  return (bytes[off] | (bytes[off + 1] << 8) | (bytes[off + 2] << 16) | (bytes[off + 3] << 24)) >>> 0;
}

function decodeUtf8(bytes) {
  return new TextDecoder("utf-8", { fatal: false }).decode(bytes);
}

function parseZipDirectory(bytes) {
  const minEocd = Math.max(0, bytes.length - 65557);
  let eocdOffset = -1;
  for (let i = bytes.length - 22; i >= minEocd; i--) {
    if (readU32(bytes, i) === 0x06054b50) {
      eocdOffset = i;
      break;
    }
  }
  if (eocdOffset < 0) throw new Error("ZIP end-of-central-directory not found");
  const totalEntries = readU16(bytes, eocdOffset + 10);
  const cdOffset = readU32(bytes, eocdOffset + 16);
  const entries = new Map();
  let pos = cdOffset;
  for (let i = 0; i < totalEntries && pos + 46 <= bytes.length; i++) {
    if (readU32(bytes, pos) !== 0x02014b50) break;
    const method = readU16(bytes, pos + 10);
    const compSize = readU32(bytes, pos + 20);
    const uncompSize = readU32(bytes, pos + 24);
    const nameLen = readU16(bytes, pos + 28);
    const extraLen = readU16(bytes, pos + 30);
    const commentLen = readU16(bytes, pos + 32);
    const localOffset = readU32(bytes, pos + 42);
    const name = decodeUtf8(bytes.subarray(pos + 46, pos + 46 + nameLen)).replace(/\\/g, "/");
    entries.set(name, { name, method, compSize, uncompSize, localOffset });
    pos += 46 + nameLen + extraLen + commentLen;
  }
  return { bytes, entries };
}

async function inflateRawBytes(comp) {
  try {
    const zlib = require("zlib");
    if (zlib && typeof zlib.inflateRawSync === "function") {
      const buf = zlib.inflateRawSync(comp);
      return new Uint8Array(buf.buffer, buf.byteOffset, buf.byteLength);
    }
  } catch (_) {}

  if (typeof DecompressionStream === "function") {
    const ds = new DecompressionStream("deflate-raw");
    const writer = ds.writable.getWriter();
    writer.write(comp);
    writer.close();
    const res = new Response(ds.readable);
    const ab = await res.arrayBuffer();
    return new Uint8Array(ab);
  }
  throw new Error("No deflate-raw decompressor available");
}

async function extractZipEntry(zip, entry) {
  const { bytes } = zip;
  const off = entry.localOffset;
  if (off + 30 > bytes.length || readU32(bytes, off) !== 0x04034b50) {
    throw new Error("Invalid ZIP local header for " + entry.name);
  }
  const nameLen = readU16(bytes, off + 26);
  const extraLen = readU16(bytes, off + 28);
  const dataStart = off + 30 + nameLen + extraLen;
  const comp = bytes.subarray(dataStart, dataStart + entry.compSize);
  if (entry.method === 0) return comp.slice();
  if (entry.method === 8) return await inflateRawBytes(comp);
  throw new Error("Unsupported ZIP compression method: " + entry.method);
}

function findZipEntryCI(zip, targetPath) {
  const norm = decodeSafeUri(targetPath).replace(/\\/g, "/").replace(/^\/+/, "");
  if (zip.entries.has(norm)) return zip.entries.get(norm);
  const lower = norm.toLowerCase();
  for (const [k, v] of zip.entries.entries()) {
    if (k.toLowerCase() === lower) return v;
  }
  return null;
}

function decodeSafeUri(str) {
  try {
    return decodeURIComponent(str);
  } catch (_) {
    return str;
  }
}

function resolveRelPath(baseFile, relRef) {
  const cleanRef = (relRef || "").split("#")[0].split("?")[0].trim();
  if (!cleanRef) return "";
  if (/^(https?:|data:|blob:|mailto:)/i.test(cleanRef)) return cleanRef;
  if (cleanRef.startsWith("/")) return cleanRef.replace(/^\/+/, "");
  const parts = baseFile.replace(/\\/g, "/").split("/");
  parts.pop();
  for (const seg of cleanRef.split("/")) {
    if (!seg || seg === ".") continue;
    if (seg === "..") parts.pop();
    else parts.push(seg);
  }
  return parts.join("/");
}

function mimeFromName(name) {
  const ext = (name.split(".").pop() || "").toLowerCase();
  const map = {
    jpg: "image/jpeg",
    jpeg: "image/jpeg",
    png: "image/png",
    gif: "image/gif",
    webp: "image/webp",
    svg: "image/svg+xml",
    bmp: "image/bmp",
  };
  return map[ext] || "application/octet-stream";
}

function sanitizeFilename(raw) {
  const reserved = /^(CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])$/i;
  let s = (raw || "Book")
    .replace(/[<>:"/\\|?*\x00-\x1f]/g, " ")
    .replace(/\s+/g, " ")
    .replace(/^[.\s]+|[.\s]+$/g, "");
  if (!s) s = "Book";
  if (s.length > 76) s = s.slice(0, 76).replace(/[.\s]+$/g, "");
  if (reserved.test(s)) s = "_" + s;
  return s;
}

function escapeHtml(s) {
  return String(s || "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

/* -------------------- Format Parsers -------------------- */

function parseXml(str) {
  return new DOMParser().parseFromString(str, "application/xml");
}

function sanitizeChapterFragment(rootEl) {
  rootEl.querySelectorAll("script, style, iframe, object, embed, link").forEach((el) => el.remove());
  rootEl.querySelectorAll("*").forEach((el) => {
    // Strip hardcoded light/dark colors so text stays crisp in every Glass theme.
    if (el.hasAttribute("style")) {
      const style = el.getAttribute("style") || "";
      const cleaned = style
        .replace(/(?:^|;)\s*(color|background|background-color|font-family|font-size)\s*:[^;]*/gi, "")
        .trim();
      if (cleaned) el.setAttribute("style", cleaned);
      else el.removeAttribute("style");
    }
    el.removeAttribute("color");
    el.removeAttribute("bgcolor");
    el.removeAttribute("onclick");
  });
}

async function parseEpub(bytes) {
  const zip = parseZipDirectory(bytes);
  const contEntry = findZipEntryCI(zip, "META-INF/container.xml");
  if (!contEntry) throw new Error("Missing META-INF/container.xml in EPUB");
  const contXml = parseXml(decodeUtf8(await extractZipEntry(zip, contEntry)));
  const rootfile = contXml.querySelector("rootfile");
  const opfPath = rootfile ? rootfile.getAttribute("full-path") : null;
  if (!opfPath) throw new Error("Missing OPF rootfile path in EPUB");

  const opfEntry = findZipEntryCI(zip, opfPath);
  if (!opfEntry) throw new Error("Missing OPF package: " + opfPath);
  const opfXml = parseXml(decodeUtf8(await extractZipEntry(zip, opfEntry)));

  const titleEl = opfXml.getElementsByTagName("dc:title")[0] || opfXml.querySelector("title");
  const authorEl = opfXml.getElementsByTagName("dc:creator")[0] || opfXml.querySelector("creator");
  const title = titleEl ? (titleEl.textContent || "").trim() : "";
  const author = authorEl ? (authorEl.textContent || "").trim() : "";

  const manifest = new Map();
  let coverHref = null;
  let coverMetaId = null;
  Array.from(opfXml.querySelectorAll("meta")).forEach((m) => {
    if ((m.getAttribute("name") || "").toLowerCase() === "cover") {
      coverMetaId = m.getAttribute("content");
    }
  });

  Array.from(opfXml.querySelectorAll("manifest > item")).forEach((item) => {
    const id = item.getAttribute("id");
    const href = item.getAttribute("href");
    const mediaType = item.getAttribute("media-type") || "";
    const props = item.getAttribute("properties") || "";
    if (!id || !href) return;
    const full = resolveRelPath(opfPath, href);
    manifest.set(id, { id, href: full, mediaType, props });
    if (props.includes("cover-image") || (coverMetaId && id === coverMetaId)) {
      coverHref = full;
    }
  });

  // Extract optional TOC labels from nav.xhtml or toc.ncx.
  const tocLabels = new Map();
  for (const item of manifest.values()) {
    if (item.props.includes("nav")) {
      const e = findZipEntryCI(zip, item.href);
      if (e) {
        try {
          const navDoc = new DOMParser().parseFromString(decodeUtf8(await extractZipEntry(zip, e)), "text/html");
          navDoc.querySelectorAll("nav a[href]").forEach((a) => {
            const target = resolveRelPath(item.href, a.getAttribute("href") || "").toLowerCase();
            const label = (a.textContent || "").trim();
            if (target && label && !tocLabels.has(target)) tocLabels.set(target, label);
          });
        } catch (_) {}
      }
    } else if (item.mediaType.includes("ncx") || item.href.toLowerCase().endsWith(".ncx")) {
      const e = findZipEntryCI(zip, item.href);
      if (e) {
        try {
          const ncx = parseXml(decodeUtf8(await extractZipEntry(zip, e)));
          ncx.querySelectorAll("navPoint").forEach((np) => {
            const lbl = (np.querySelector("navLabel > text")?.textContent || "").trim();
            const src = np.querySelector("content")?.getAttribute("src") || "";
            const target = resolveRelPath(item.href, src).toLowerCase();
            if (target && lbl && !tocLabels.has(target)) tocLabels.set(target, lbl);
          });
        } catch (_) {}
      }
    }
  }

  const chapters = [];
  Array.from(opfXml.querySelectorAll("spine > itemref")).forEach((ref, idx) => {
    const idref = ref.getAttribute("idref");
    const item = manifest.get(idref);
    if (!item) return;
    const label = tocLabels.get(item.href.toLowerCase()) || ("Глава " + (idx + 1));
    chapters.push({ label, href: item.href });
  });

  let coverBytes = null;
  let coverExt = "jpg";
  if (coverHref) {
    const ce = findZipEntryCI(zip, coverHref);
    if (ce) {
      try {
        coverBytes = await extractZipEntry(zip, ce);
        coverExt = (coverHref.split(".").pop() || "jpg").toLowerCase();
      } catch (_) {}
    }
  }

  return { kind: "epub", title, author, zip, chapters, coverBytes, coverExt };
}

function decodeFb2Bytes(bytes) {
  const head = new TextDecoder("ascii", { fatal: false }).decode(bytes.subarray(0, 220));
  const m = head.match(/encoding=["']([^"']+)["']/i);
  const enc = (m ? m[1] : "utf-8").toLowerCase();
  if (enc.includes("1251") || enc.includes("cp1251")) {
    return new TextDecoder("windows-1251", { fatal: false }).decode(bytes);
  }
  return new TextDecoder("utf-8", { fatal: false }).decode(bytes);
}

function renderFb2Node(node, binaries) {
  if (node.nodeType === 3) return escapeHtml(node.nodeValue || "");
  if (node.nodeType !== 1) return "";
  const tag = node.tagName.toLowerCase();
  const inner = () => Array.from(node.childNodes).map((c) => renderFb2Node(c, binaries)).join("");
  if (tag === "p") return "<p>" + inner() + "</p>";
  if (tag === "empty-line") return "<br/>";
  if (tag === "strong") return "<strong>" + inner() + "</strong>";
  if (tag === "emphasis") return "<em>" + inner() + "</em>";
  if (tag === "strikethrough") return "<del>" + inner() + "</del>";
  if (tag === "title") return "<h2>" + inner() + "</h2>";
  if (tag === "subtitle") return "<h3>" + inner() + "</h3>";
  if (tag === "epigraph" || tag === "cite" || tag === "poem") return "<blockquote>" + inner() + "</blockquote>";
  if (tag === "stanza") return "<p>" + inner() + "</p>";
  if (tag === "v") return inner() + "<br/>";
  if (tag === "image") {
    const href = node.getAttribute("l:href") || node.getAttribute("xlink:href") || node.getAttribute("href") || "";
    const id = href.replace(/^#/, "");
    const bin = binaries.get(id);
    if (bin) return '<img src="data:' + bin.type + ";base64," + bin.data + '" alt=""/>';
    return "";
  }
  if (tag === "a") return "<span>" + inner() + "</span>";
  return inner();
}

function parseFb2(bytes) {
  const xmlText = decodeFb2Bytes(bytes);
  const doc = parseXml(xmlText);
  const titleInfo = doc.querySelector("title-info");
  const title = (titleInfo?.querySelector("book-title")?.textContent || "").trim();
  const authorEl = titleInfo?.querySelector("author");
  const authorParts = authorEl
    ? [
        authorEl.querySelector("first-name")?.textContent,
        authorEl.querySelector("middle-name")?.textContent,
        authorEl.querySelector("last-name")?.textContent,
      ]
        .filter(Boolean)
        .map((s) => s.trim())
    : [];
  const author = authorParts.join(" ");

  const binaries = new Map();
  doc.querySelectorAll("binary").forEach((b) => {
    const id = b.getAttribute("id");
    const type = b.getAttribute("content-type") || "image/jpeg";
    const data = (b.textContent || "").replace(/\s+/g, "");
    if (id && data) binaries.set(id, { type, data });
  });

  let coverBytes = null;
  let coverExt = "jpg";
  const coverHref = titleInfo?.querySelector("coverpage image")?.getAttribute("l:href")
    || titleInfo?.querySelector("coverpage image")?.getAttribute("xlink:href")
    || "";
  const coverId = coverHref.replace(/^#/, "");
  if (coverId && binaries.has(coverId)) {
    try {
      const bin = binaries.get(coverId);
      const raw = atob(bin.data);
      const arr = new Uint8Array(raw.length);
      for (let i = 0; i < raw.length; i++) arr[i] = raw.charCodeAt(i);
      coverBytes = arr;
      coverExt = bin.type.includes("png") ? "png" : "jpg";
    } catch (_) {}
  }

  const body = doc.querySelector("body");
  const sections = body ? Array.from(body.children).filter((el) => el.tagName.toLowerCase() === "section") : [];
  const chapters = [];
  if (sections.length > 0) {
    sections.forEach((sec, idx) => {
      const t = (sec.querySelector(":scope > title")?.textContent || "").replace(/\s+/g, " ").trim();
      chapters.push({
        label: t || ("Раздел " + (idx + 1)),
        html: renderFb2Node(sec, binaries),
      });
    });
  } else if (body) {
    chapters.push({ label: title || "Книга", html: renderFb2Node(body, binaries) });
  }

  return { kind: "fb2", title, author, chapters, coverBytes, coverExt };
}

async function parseDocx(bytes) {
  const zip = parseZipDirectory(bytes);
  const docEntry = findZipEntryCI(zip, "word/document.xml");
  if (!docEntry) throw new Error("Missing word/document.xml in DOCX");
  const xml = parseXml(decodeUtf8(await extractZipEntry(zip, docEntry)));
  const parts = [];
  const paras = Array.from(xml.getElementsByTagName("w:p"));
  for (const p of paras) {
    const styleEl = p.getElementsByTagName("w:pStyle")[0];
    const styleVal = styleEl ? (styleEl.getAttribute("w:val") || "") : "";
    const texts = Array.from(p.getElementsByTagName("w:t")).map((t) => t.textContent || "");
    const line = texts.join("").trim();
    if (!line) continue;
    if (/^Heading1/i.test(styleVal) || /^Title/i.test(styleVal)) parts.push("<h1>" + escapeHtml(line) + "</h1>");
    else if (/^Heading2/i.test(styleVal)) parts.push("<h2>" + escapeHtml(line) + "</h2>");
    else if (/^Heading3/i.test(styleVal)) parts.push("<h3>" + escapeHtml(line) + "</h3>");
    else parts.push("<p>" + escapeHtml(line) + "</p>");
  }
  return {
    kind: "docx",
    title: "",
    author: "",
    chapters: [{ label: "Документ", html: parts.join("\n") || "<p>(Пустой документ)</p>" }],
  };
}

/* -------------------- Secretar Reader View -------------------- */

class SecretarReaderView extends FileView {
  constructor(leaf, plugin) {
    super(leaf);
    this.plugin = plugin;
    this.book = null;
    this.chapterIdx = 0;
    this.objectUrls = [];
    this.isEditingTxt = false;
    this.isWide = false;
    this.tocVisible = false;
    this.txtContent = "";
    this.keyHandler = null;
  }

  getViewType() {
    return VIEW_TYPE;
  }

  getDisplayText() {
    return this.file ? this.file.basename : "Secretar Reader";
  }

  getIcon() {
    return "book-open";
  }

  revokeUrls() {
    for (const u of this.objectUrls) {
      try {
        URL.revokeObjectURL(u);
      } catch (_) {}
    }
    this.objectUrls = [];
  }

  async onLoadFile(file) {
    await super.onLoadFile(file);
    this.revokeUrls();
    this.book = null;
    this.isEditingTxt = false;
    this.contentEl.empty();
    this.contentEl.addClass("secretar-reader-root");

    const ext = file.extension.toLowerCase();
    const saved = this.plugin.getProgress(file.path);
    this.chapterIdx = saved ? saved.chapter || 0 : 0;

    try {
      if (ext === "txt") {
        this.txtContent = await this.app.vault.read(file);
        this.book = { kind: "txt", title: file.basename, author: "", chapters: [{ label: file.basename }] };
      } else {
        const ab = await this.app.vault.adapter.readBinary(file.path);
        const bytes = new Uint8Array(ab);
        if (ext === "epub") this.book = await parseEpub(bytes);
        else if (ext === "fb2") this.book = parseFb2(bytes);
        else if (ext === "docx") this.book = await parseDocx(bytes);
      }
    } catch (err) {
      const box = this.contentEl.createDiv({ cls: "secretar-reader-scroll" });
      box.createEl("h3", { text: "Не удалось открыть файл внутри Obsidian" });
      box.createEl("p", { text: String(err && err.message ? err.message : err) });
      const openBtn = box.createEl("button", { cls: "secretar-reader-btn", text: "📂 Открыть системной программой" });
      openBtn.addEventListener("click", () => this.app.openWithDefaultApp(file.path));
      return;
    }

    if (this.chapterIdx >= this.book.chapters.length) this.chapterIdx = 0;
    this.tocVisible = this.book.chapters.length > 1;
    this.buildUi();
    await this.renderCurrentChapter(saved ? saved.scroll || 0 : 0);

    this.keyHandler = (ev) => {
      if (this.isEditingTxt || !this.contentEl.isShown()) return;
      const tag = (ev.target && ev.target.tagName) || "";
      if (tag === "INPUT" || tag === "TEXTAREA") return;
      if (this.book && this.book.chapters.length > 1) {
        if (ev.key === "ArrowLeft" && this.chapterIdx > 0) {
          ev.preventDefault();
          this.goChapter(this.chapterIdx - 1);
        } else if (ev.key === "ArrowRight" && this.chapterIdx < this.book.chapters.length - 1) {
          ev.preventDefault();
          this.goChapter(this.chapterIdx + 1);
        }
      }
    };
    document.addEventListener("keydown", this.keyHandler);
  }

  async onUnloadFile(file) {
    if (this.keyHandler) {
      document.removeEventListener("keydown", this.keyHandler);
      this.keyHandler = null;
    }
    this.revokeUrls();
    this.contentEl.empty();
    return super.onUnloadFile(file);
  }

  buildUi() {
    this.contentEl.empty();
    const toolbar = this.contentEl.createDiv({ cls: "secretar-reader-toolbar" });

    if (this.book.chapters.length > 1) {
      const tocBtn = toolbar.createEl("button", { cls: "secretar-reader-btn", text: "☰ Оглавление" });
      if (this.tocVisible) tocBtn.addClass("is-active");
      tocBtn.addEventListener("click", () => {
        this.tocVisible = !this.tocVisible;
        tocBtn.toggleClass("is-active", this.tocVisible);
        this.tocEl.toggleClass("is-hidden", !this.tocVisible);
      });

      this.prevBtn = toolbar.createEl("button", { cls: "secretar-reader-btn", text: "←" });
      this.prevBtn.addEventListener("click", () => this.goChapter(this.chapterIdx - 1));
      this.infoEl = toolbar.createSpan({ cls: "secretar-reader-chapter-info" });
      this.nextBtn = toolbar.createEl("button", { cls: "secretar-reader-btn", text: "→" });
      this.nextBtn.addEventListener("click", () => this.goChapter(this.chapterIdx + 1));
    }

    if (this.book.kind === "txt") {
      this.editBtn = toolbar.createEl("button", { cls: "secretar-reader-btn", text: "✏️ Редактировать" });
      this.saveBtn = toolbar.createEl("button", { cls: "secretar-reader-btn", text: "💾 Сохранить" });
      this.saveBtn.style.display = "none";
      this.editBtn.addEventListener("click", () => this.toggleTxtEdit());
      this.saveBtn.addEventListener("click", () => this.saveTxtEdits());
    }

    toolbar.createDiv({ cls: "secretar-reader-spacer" });

    const searchInput = toolbar.createEl("input", {
      cls: "secretar-reader-search",
      type: "search",
      placeholder: "🔎 Поиск…",
    });
    searchInput.addEventListener("input", () => this.highlightText(searchInput.value));

    const fontDown = toolbar.createEl("button", { cls: "secretar-reader-btn", text: "A−" });
    const fontUp = toolbar.createEl("button", { cls: "secretar-reader-btn", text: "A+" });
    fontDown.addEventListener("click", () => this.adjustFont(-2));
    fontUp.addEventListener("click", () => this.adjustFont(2));

    const widthBtn = toolbar.createEl("button", { cls: "secretar-reader-btn", text: "↔" });
    widthBtn.setAttribute("title", "Ширина страницы");
    widthBtn.addEventListener("click", () => {
      this.isWide = !this.isWide;
      widthBtn.toggleClass("is-active", this.isWide);
      if (this.articleEl) this.articleEl.toggleClass("is-wide", this.isWide);
    });

    const extBtn = toolbar.createEl("button", { cls: "secretar-reader-btn", text: "📂 В системе" });
    extBtn.addEventListener("click", () => {
      if (this.file) this.app.openWithDefaultApp(this.file.path);
    });

    const body = this.contentEl.createDiv({ cls: "secretar-reader-body" });
    this.tocEl = body.createDiv({ cls: "secretar-reader-toc" });
    if (!this.tocVisible) this.tocEl.addClass("is-hidden");
    this.tocEl.createDiv({ cls: "secretar-reader-toc-title", text: "Оглавление" });
    this.tocButtons = this.book.chapters.map((ch, idx) => {
      const btn = this.tocEl.createEl("button", { cls: "secretar-reader-toc-item", text: ch.label });
      btn.addEventListener("click", () => this.goChapter(idx));
      return btn;
    });

    this.scrollEl = body.createDiv({ cls: "secretar-reader-scroll" });
    let scrollTimer = null;
    this.scrollEl.addEventListener("scroll", () => {
      if (this.isEditingTxt || !this.file) return;
      if (scrollTimer) clearTimeout(scrollTimer);
      scrollTimer = setTimeout(() => {
        this.plugin.setProgress(this.file.path, this.chapterIdx, this.scrollEl.scrollTop);
      }, 450);
    });
  }

  adjustFont(delta) {
    const next = Math.max(14, Math.min(28, (this.plugin.data.fontSize || 18) + delta));
    this.plugin.data.fontSize = next;
    this.plugin.saveSettings();
    if (this.articleEl) this.articleEl.style.fontSize = next + "px";
    if (this.editorEl) this.editorEl.style.fontSize = next + "px";
  }

  toggleTxtEdit() {
    this.isEditingTxt = !this.isEditingTxt;
    this.editBtn.setText(this.isEditingTxt ? "📖 Чтение" : "✏️ Редактировать");
    this.editBtn.toggleClass("is-active", this.isEditingTxt);
    this.saveBtn.style.display = this.isEditingTxt ? "" : "none";
    this.renderCurrentChapter(0);
  }

  async saveTxtEdits() {
    if (!this.file || !this.editorEl) return;
    this.txtContent = this.editorEl.value;
    await this.app.vault.modify(this.file, this.txtContent);
    new Notice("💾 Файл сохранён: " + this.file.name);
  }

  async goChapter(idx) {
    if (!this.book || idx < 0 || idx >= this.book.chapters.length) return;
    this.chapterIdx = idx;
    if (this.file) this.plugin.setProgress(this.file.path, idx, 0);
    await this.renderCurrentChapter(0);
  }

  highlightText(query) {
    if (!this.articleEl) return;
    this.articleEl.querySelectorAll("mark.sg-hl").forEach((m) => {
      const parent = m.parentNode;
      parent.replaceChild(document.createTextNode(m.textContent || ""), m);
      parent.normalize();
    });
    const q = (query || "").trim();
    if (q.length < 2) return;
    const lowerQ = q.toLowerCase();
    const walker = document.createTreeWalker(this.articleEl, NodeFilter.SHOW_TEXT);
    const hits = [];
    let node;
    while ((node = walker.nextNode())) {
      if (node.nodeValue && node.nodeValue.toLowerCase().includes(lowerQ)) hits.push(node);
    }
    let firstMark = null;
    for (const tn of hits) {
      const text = tn.nodeValue;
      const lower = text.toLowerCase();
      const idx = lower.indexOf(lowerQ);
      if (idx < 0) continue;
      const before = document.createTextNode(text.slice(0, idx));
      const mark = document.createElement("mark");
      mark.className = "sg-hl";
      mark.textContent = text.slice(idx, idx + q.length);
      const after = document.createTextNode(text.slice(idx + q.length));
      const parent = tn.parentNode;
      parent.insertBefore(before, tn);
      parent.insertBefore(mark, tn);
      parent.insertBefore(after, tn);
      parent.removeChild(tn);
      if (!firstMark) firstMark = mark;
    }
    if (firstMark) firstMark.scrollIntoView({ behavior: "smooth", block: "center" });
  }

  async renderCurrentChapter(restoreScroll) {
    this.revokeUrls();
    this.scrollEl.empty();
    const fontSize = this.plugin.data.fontSize || 18;

    if (this.infoEl) {
      this.infoEl.setText("Глава " + (this.chapterIdx + 1) + " / " + this.book.chapters.length);
    }
    if (this.prevBtn) this.prevBtn.disabled = this.chapterIdx <= 0;
    if (this.nextBtn) this.nextBtn.disabled = this.chapterIdx >= this.book.chapters.length - 1;
    if (this.tocButtons) {
      this.tocButtons.forEach((b, i) => b.toggleClass("is-active", i === this.chapterIdx));
    }

    if (this.book.kind === "txt" && this.isEditingTxt) {
      this.editorEl = this.scrollEl.createEl("textarea", { cls: "secretar-reader-editor" });
      this.editorEl.style.fontSize = fontSize + "px";
      this.editorEl.value = this.txtContent;
      this.editorEl.addEventListener("keydown", (ev) => {
        if ((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === "s") {
          ev.preventDefault();
          this.saveTxtEdits();
        }
      });
      return;
    }

    this.editorEl = null;
    this.articleEl = this.scrollEl.createDiv({ cls: "secretar-reader-content" });
    this.articleEl.style.fontSize = fontSize + "px";
    if (this.isWide) this.articleEl.addClass("is-wide");

    if (this.chapterIdx === 0 && (this.book.title || this.book.author)) {
      const meta = this.articleEl.createDiv({ cls: "secretar-reader-book-meta" });
      if (this.book.title) meta.createEl("h1", { text: this.book.title });
      if (this.book.author) meta.createEl("p", { text: this.book.author });
    }

    if (this.book.kind === "txt") {
      const paras = this.txtContent.split(/\r?\n\r?\n/);
      for (const p of paras) {
        const trimmed = p.trim();
        if (!trimmed) continue;
        const el = this.articleEl.createEl("p");
        el.setText(trimmed);
      }
    } else if (this.book.kind === "epub") {
      const ch = this.book.chapters[this.chapterIdx];
      const entry = findZipEntryCI(this.book.zip, ch.href);
      if (!entry) {
        this.articleEl.createEl("p", { text: "Глава не найдена в архиве EPUB." });
        return;
      }
      const rawHtml = decodeUtf8(await extractZipEntry(this.book.zip, entry));
      const doc = new DOMParser().parseFromString(rawHtml, "text/html");
      const body = doc.body || doc.documentElement;
      sanitizeChapterFragment(body);

      const imgs = Array.from(body.querySelectorAll("img, image"));
      for (const img of imgs) {
        const src = img.getAttribute("src") || img.getAttribute("xlink:href") || img.getAttribute("href");
        if (!src || /^(https?:|data:|blob:)/i.test(src)) continue;
        const resolved = resolveRelPath(ch.href, src);
        const imgEntry = findZipEntryCI(this.book.zip, resolved);
        if (imgEntry) {
          try {
            const imgBytes = await extractZipEntry(this.book.zip, imgEntry);
            const blobUrl = URL.createObjectURL(new Blob([imgBytes], { type: mimeFromName(resolved) }));
            this.objectUrls.push(blobUrl);
            if (img.tagName.toLowerCase() === "image") {
              const replacement = doc.createElement("img");
              replacement.setAttribute("src", blobUrl);
              img.parentNode?.replaceChild(replacement, img);
            } else {
              img.setAttribute("src", blobUrl);
            }
          } catch (_) {}
        }
      }

      const wrapper = this.articleEl.createDiv();
      wrapper.innerHTML = body.innerHTML;
    } else {
      const ch = this.book.chapters[this.chapterIdx];
      const wrapper = this.articleEl.createDiv();
      wrapper.innerHTML = ch.html || "";
    }

    if (restoreScroll > 0) {
      requestAnimationFrame(() => {
        this.scrollEl.scrollTop = restoreScroll;
      });
    } else {
      this.scrollEl.scrollTop = 0;
    }
  }
}

/* -------------------- Drag-and-Drop Import Modal -------------------- */

class SecretarImportModal extends Modal {
  constructor(app, plugin) {
    super(app);
    this.plugin = plugin;
    this.selectedShelf = "Книги";
    this.openAfter = true;
  }

  onOpen() {
    const { contentEl } = this;
    contentEl.empty();
    contentEl.addClass("secretar-import-modal");
    contentEl.createEl("h2", { text: "📥 Закинуть книгу или текстовый файл" });

    const shelfRow = contentEl.createDiv({ cls: "secretar-import-row" });
    shelfRow.createSpan({ text: "Полка для карточки:" });
    const select = shelfRow.createEl("select");
    ["Книги", "Статьи", "Дневник"].forEach((name) => {
      const opt = select.createEl("option", { text: name, value: name });
      if (name === this.selectedShelf) opt.selected = true;
    });
    select.addEventListener("change", () => (this.selectedShelf = select.value));

    const openRow = contentEl.createDiv({ cls: "secretar-import-row" });
    const lbl = openRow.createEl("label", { text: "Открыть сразу после добавления" });
    const chk = openRow.createEl("input", { type: "checkbox" });
    chk.checked = this.openAfter;
    chk.addEventListener("change", () => (this.openAfter = chk.checked));
    lbl.addEventListener("click", () => {
      chk.checked = !chk.checked;
      this.openAfter = chk.checked;
    });

    const input = contentEl.createEl("input", { type: "file" });
    input.style.display = "none";
    input.accept = ".epub,.fb2,.fb2.zip,.pdf,.docx,.txt,.md";
    input.addEventListener("change", async () => {
      if (input.files && input.files[0]) {
        await this.importFile(input.files[0]);
      }
    });

    const drop = contentEl.createDiv({ cls: "secretar-import-dropzone" });
    drop.createEl("div", { text: "📚 Перетащи файл сюда или нажми для выбора" });
    drop.createEl("small", { text: "Поддерживаются: EPUB, FB2, FB2.ZIP, PDF, DOCX, TXT, MD" });
    drop.addEventListener("click", () => input.click());
    drop.addEventListener("dragover", (e) => {
      e.preventDefault();
      drop.addClass("is-dragover");
    });
    drop.addEventListener("dragleave", () => drop.removeClass("is-dragover"));
    drop.addEventListener("drop", async (e) => {
      e.preventDefault();
      drop.removeClass("is-dragover");
      const file = e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files[0];
      if (file) await this.importFile(file);
    });

    this.statusEl = contentEl.createDiv({ cls: "secretar-import-status" });
  }

  async ensureFolder(folder) {
    const adapter = this.app.vault.adapter;
    if (!(await adapter.exists(folder))) {
      await adapter.mkdir(folder);
    }
  }

  async uniquePath(folder, stem, ext) {
    const adapter = this.app.vault.adapter;
    const suffix = ext ? "." + ext : "";
    let candidate = folder + "/" + stem + suffix;
    let n = 2;
    while (await adapter.exists(candidate)) {
      candidate = folder + "/" + stem + " (" + n + ")" + suffix;
      n++;
    }
    return candidate;
  }

  async importFile(file) {
    try {
      this.statusEl.setText("⏳ Импортирую «" + file.name + "»…");
      const ab = await file.arrayBuffer();
      let bytes = new Uint8Array(ab);
      let lowerName = file.name.toLowerCase();
      let ext = lowerName.endsWith(".fb2.zip")
        ? "fb2.zip"
        : (lowerName.split(".").pop() || "bin");

      // Unzip `.fb2.zip` automatically so the book opens natively inside Secretar Reader!
      if (ext === "fb2.zip") {
        const zip = parseZipDirectory(bytes);
        const fb2Entry = Array.from(zip.entries.values()).find((e) => e.name.toLowerCase().endsWith(".fb2"));
        if (fb2Entry) {
          bytes = await extractZipEntry(zip, fb2Entry);
          ext = "fb2";
        }
      }

      let metaTitle = file.name.replace(/\.fb2\.zip$/i, "").replace(/\.[^.]+$/, "");
      let metaAuthor = "";
      let coverBytes = null;
      let coverExt = "jpg";

      if (ext === "epub") {
        try {
          const parsed = await parseEpub(bytes);
          if (parsed.title) metaTitle = parsed.title;
          if (parsed.author) metaAuthor = parsed.author;
          coverBytes = parsed.coverBytes;
          coverExt = parsed.coverExt || "jpg";
        } catch (_) {}
      } else if (ext === "fb2") {
        try {
          const parsed = parseFb2(bytes);
          if (parsed.title) metaTitle = parsed.title;
          if (parsed.author) metaAuthor = parsed.author;
          coverBytes = parsed.coverBytes;
          coverExt = parsed.coverExt || "jpg";
        } catch (_) {}
      }

      const stem = sanitizeFilename(metaTitle);
      const adapter = this.app.vault.adapter;
      await this.ensureFolder("files");
      await this.ensureFolder("assets");
      await this.ensureFolder(this.selectedShelf);

      let coverRel = "";
      if (coverBytes && coverBytes.length > 0) {
        const rand = Math.random().toString(16).slice(2, 8);
        coverRel = "assets/" + stem + "-" + rand + "." + coverExt;
        await adapter.writeBinary(coverRel, coverBytes.buffer.slice(coverBytes.byteOffset, coverBytes.byteOffset + coverBytes.byteLength));
      }

      const fileRel = await this.uniquePath("files", stem, ext);
      await adapter.writeBinary(fileRel, bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength));

      const cardId = Math.random().toString(16).slice(2, 10);
      const today = new Date().toISOString().slice(0, 10);
      const itemType = this.selectedShelf === "Книги" ? "book" : this.selectedShelf === "Статьи" ? "article" : "note";
      const status = this.selectedShelf === "Дневник" ? "записано" : "хочу прочитать";
      const safeTitle = metaTitle.replace(/"/g, '\\"');
      const safeAuthor = metaAuthor.replace(/"/g, '\\"');

      let md = "---\n";
      md += 'id: "' + cardId + '"\n';
      md += 'title: "' + safeTitle + '"\n';
      md += 'shelf: "' + this.selectedShelf + '"\n';
      md += 'type: "' + itemType + '"\n';
      md += 'status: "' + status + '"\n';
      md += "created: " + today + "\n";
      md += 'source_url: ""\n';
      md += 'cover: "' + coverRel + '"\n';
      md += 'file: "' + fileRel + '"\n';
      if (safeAuthor) md += 'author_or_creator: "' + safeAuthor + '"\n';
      md += "tags:\n  - imported\naliases: []\n---\n\n";
      md += "# " + metaTitle + "\n\n";
      if (coverRel) md += "![[" + coverRel + "|280]]\n\n";
      md += "> [!info] Карточка\n";
      md += "> - **Полка:** " + this.selectedShelf + "\n";
      md += "> - **Статус:** 📌 " + status + "\n";
      if (metaAuthor) md += "> - **Автор:** " + metaAuthor + "\n";
      md += "> - **Файл:** [[" + fileRel + "]]\n\n";

      const cardPath = await this.uniquePath(this.selectedShelf, stem, "md");
      await this.app.vault.create(cardPath, md);

      new Notice("✅ Добавлено: " + metaTitle);
      this.close();

      if (this.openAfter) {
        const target = this.app.vault.getAbstractFileByPath(fileRel);
        if (target) {
          await this.app.workspace.getLeaf("tab").openFile(target);
        } else {
          await this.app.workspace.openLinkText(fileRel, "", true);
        }
      }
    } catch (err) {
      this.statusEl.setText("❌ Ошибка импорта: " + String(err && err.message ? err.message : err));
    }
  }
}

/* -------------------- Plugin Entry Point -------------------- */

class SecretarReaderPlugin extends Plugin {
  async onload() {
    this.data = Object.assign({ fontSize: 18, progress: {} }, (await this.loadData()) || {});

    this.registerView(VIEW_TYPE, (leaf) => new SecretarReaderView(leaf, this));
    this.registerExtensions(SUPPORTED_EXTS, VIEW_TYPE);

    this.addRibbonIcon("book-open", "Secretar: Закинуть книгу или файл", () => {
      new SecretarImportModal(this.app, this).open();
    });

    this.addCommand({
      id: "secretar-import-file",
      name: "Закинуть книгу или текстовый файл",
      callback: () => new SecretarImportModal(this.app, this).open(),
    });

    // Wire clickable `[📥 Закинуть книгу или текстовый файл](#secretar-import)` button on Главная.md.
    this.registerDomEvent(document, "click", (ev) => {
      const link = ev.target && ev.target.closest ? ev.target.closest('a[href="#secretar-import"]') : null;
      if (link) {
        ev.preventDefault();
        ev.stopPropagation();
        new SecretarImportModal(this.app, this).open();
      }
    });
  }

  getProgress(path) {
    return (this.data.progress && this.data.progress[path]) || null;
  }

  setProgress(path, chapter, scroll) {
    if (!this.data.progress) this.data.progress = {};
    this.data.progress[path] = { chapter, scroll };
    this.saveSettings();
  }

  saveSettings() {
    this.saveData(this.data);
  }
}

module.exports = SecretarReaderPlugin;
"##;

/// Install/upgrade the built-in `secretar-reader` Obsidian plugin inside `<Vault>/.obsidian/plugins/`
/// and register it in `community-plugins.json` (preserving any other user plugins).
pub fn ensure_reader_plugin(vault_path: &Path) -> CoreResult<()> {
    let obsidian_dir = vault_path.join(".obsidian");
    let plugin_dir = obsidian_dir.join("plugins").join(PLUGIN_ID);
    std::fs::create_dir_all(&plugin_dir)?;

    write_if_changed(
        &plugin_dir.join("manifest.json"),
        PLUGIN_MANIFEST_JSON,
        "json.tmp",
    )?;
    write_if_changed(&plugin_dir.join("main.js"), PLUGIN_MAIN_JS, "js.tmp")?;
    write_if_changed(
        &plugin_dir.join("styles.css"),
        PLUGIN_STYLES_CSS,
        "css.tmp",
    )?;

    let community_path = obsidian_dir.join("community-plugins.json");
    let mut plugins: Vec<String> = if community_path.exists() {
        std::fs::read_to_string(&community_path)
            .ok()
            .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
            .and_then(|v| {
                v.as_array().map(|arr| {
                    arr.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect()
                })
            })
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    if !plugins.iter().any(|id| id == PLUGIN_ID) {
        plugins.push(PLUGIN_ID.to_string());
        let json = serde_json::to_string_pretty(&plugins)?;
        let tmp = community_path.with_extension("json.tmp");
        std::fs::write(&tmp, json)?;
        std::fs::rename(&tmp, &community_path)?;
    }

    Ok(())
}

fn write_if_changed(path: &Path, desired: &str, tmp_ext: &str) -> CoreResult<()> {
    let needs_write = !path.exists()
        || std::fs::read_to_string(path)
            .map(|existing| existing != desired)
            .unwrap_or(true);
    if needs_write {
        let tmp = path.with_extension(tmp_ext);
        std::fs::write(&tmp, desired)?;
        std::fs::rename(&tmp, path)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn installs_reader_plugin_and_preserves_existing_community_plugins() {
        let root =
            std::env::temp_dir().join(format!("secretar-rplug-{}", Uuid::new_v4().simple()));
        let obsidian = root.join(".obsidian");
        std::fs::create_dir_all(&obsidian).unwrap();
        std::fs::write(
            obsidian.join("community-plugins.json"),
            r#"["dataview"]"#,
        )
        .unwrap();

        ensure_reader_plugin(&root).expect("install plugin");

        let pdir = obsidian.join("plugins").join(PLUGIN_ID);
        assert!(pdir.join("manifest.json").exists());
        assert!(pdir.join("main.js").exists());
        assert!(pdir.join("styles.css").exists());

        let manifest: Value =
            serde_json::from_str(&std::fs::read_to_string(pdir.join("manifest.json")).unwrap())
                .unwrap();
        assert_eq!(manifest["id"].as_str(), Some(PLUGIN_ID));

        let main_js = std::fs::read_to_string(pdir.join("main.js")).unwrap();
        assert!(main_js.starts_with(PLUGIN_VERSION_MARKER));
        assert!(main_js.contains("SecretarReaderView"));
        assert!(main_js.contains("SecretarImportModal"));

        let list: Vec<String> = serde_json::from_str(
            &std::fs::read_to_string(obsidian.join("community-plugins.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(list, vec!["dataview", "secretar-reader"]);

        // Re-running does NOT duplicate the entry.
        ensure_reader_plugin(&root).expect("re-run install");
        let list2: Vec<String> = serde_json::from_str(
            &std::fs::read_to_string(obsidian.join("community-plugins.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(list2.len(), 2);

        let _ = std::fs::remove_dir_all(&root);
    }
}
