use crate::error::CoreResult;
use serde_json::Value;
use std::path::Path;

pub const PLUGIN_ID: &str = "secretar-reader";
pub const PLUGIN_VERSION_MARKER: &str = "/* secretar-reader-v2 */";

const PLUGIN_MANIFEST_JSON: &str = r#"{
  "id": "secretar-reader",
  "name": "Secretar Reader",
  "version": "1.1.0",
  "minAppVersion": "1.9.0",
  "description": "Editorial Liquid Glass reader & drag-and-drop importer for EPUB, FB2, TXT, DOCX, and PDF directly inside Obsidian.",
  "author": "Secretar",
  "isDesktopOnly": false
}
"#;

const PLUGIN_STYLES_CSS: &str = r#"/* secretar-reader-v2 */
.sr-root {
  display: flex;
  flex-direction: column;
  height: 100%;
  min-height: 0;
  color: var(--text-normal);
  background: transparent;
  padding: 0 !important;
  overflow: hidden;
  position: relative;
}

/* Reset Obsidian's default gray <button> chrome inside Reader */
.sr-root button.sr-icon-btn,
.sr-root button.sr-seg-btn,
.sr-root button.sr-nav-card {
  background: transparent;
  border: none;
  box-shadow: none !important;
  color: var(--text-muted);
  cursor: pointer;
  margin: 0;
  font-family: var(--font-interface);
  outline: none;
}

/* =========================================================
   Flush Editorial Top Bar (44px) + 2px Progress Hairline
   ========================================================= */
.sr-topbar {
  position: relative;
  display: flex;
  align-items: center;
  gap: 8px;
  height: 44px;
  min-height: 44px;
  padding: 0 14px;
  background: var(--sg-glass-sidebar, rgba(10, 15, 28, 0.55));
  backdrop-filter: blur(22px) saturate(160%);
  -webkit-backdrop-filter: blur(22px) saturate(160%);
  border-bottom: 1px solid var(--sg-glass-border, var(--background-modifier-border));
  z-index: 10;
  box-sizing: border-box;
}

.sr-progress-track {
  position: absolute;
  left: 0;
  right: 0;
  bottom: -1px;
  height: 2px;
  background: transparent;
  pointer-events: none;
}

.sr-progress-fill {
  height: 100%;
  width: 0%;
  background: var(--interactive-accent, #58a6ff);
  transition: width 260ms cubic-bezier(0.22, 1, 0.36, 1);
  border-radius: 0 2px 2px 0;
  opacity: 0.9;
}

.sr-topbar-left {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
  flex: 1 1 auto;
}

.sr-topbar-title {
  font-size: 0.85rem;
  font-weight: 560;
  color: var(--text-normal);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  opacity: 0.9;
}

.sr-topbar-counter {
  font-size: 0.76rem;
  color: var(--text-faint);
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
  flex-shrink: 0;
}

.sr-topbar-right {
  display: flex;
  align-items: center;
  gap: 4px;
  flex-shrink: 0;
}

.sr-icon-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 30px;
  height: 30px;
  padding: 0 6px;
  border-radius: 8px;
  color: var(--text-muted);
  transition: background 140ms ease, color 140ms ease;
}

.sr-icon-btn:hover {
  background: rgba(255, 255, 255, 0.09) !important;
  color: var(--text-normal) !important;
}

body.theme-light .sr-icon-btn:hover {
  background: rgba(15, 23, 42, 0.07) !important;
}

.sr-icon-btn.is-active {
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.18) !important;
  color: var(--interactive-accent) !important;
}

.sr-icon-btn svg {
  width: 16px;
  height: 16px;
}

.sr-aa-label {
  font-family: Georgia, "Times New Roman", serif;
  font-size: 0.92rem;
  font-weight: 600;
  letter-spacing: -0.02em;
  line-height: 1;
}

.sr-search-input {
  width: 170px;
  height: 28px;
  padding: 0 10px;
  border-radius: 8px;
  font-size: 0.82rem;
  color: var(--text-normal);
  background: rgba(255, 255, 255, 0.07);
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
  outline: none;
  transition: width 180ms ease, border-color 150ms ease;
}

.sr-search-input:focus {
  border-color: var(--interactive-accent);
}

.sr-search-input.is-hidden {
  display: none;
}

/* =========================================================
   Typography Popover (Aa)
   ========================================================= */
.sr-popover {
  position: absolute;
  top: 48px;
  right: 14px;
  width: 248px;
  padding: 14px;
  border-radius: 14px;
  background: var(--sg-glass-elevated, var(--background-secondary));
  backdrop-filter: blur(28px) saturate(180%);
  -webkit-backdrop-filter: blur(28px) saturate(180%);
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
  box-shadow: 0 18px 46px rgba(0, 0, 0, 0.45);
  z-index: 30;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.sr-popover.is-hidden {
  display: none;
}

.sr-pop-row {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.sr-pop-label {
  font-size: 0.72rem;
  font-weight: 650;
  text-transform: uppercase;
  letter-spacing: 0.06em;
  color: var(--text-faint);
}

.sr-seg {
  display: flex;
  gap: 4px;
  padding: 3px;
  border-radius: 10px;
  background: rgba(0, 0, 0, 0.2);
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
}

body.theme-light .sr-seg {
  background: rgba(15, 23, 42, 0.06);
}

.sr-seg-btn {
  flex: 1 1 0;
  padding: 5px 8px !important;
  border-radius: 7px !important;
  font-size: 0.79rem;
  font-weight: 560;
  color: var(--text-muted);
  transition: background 140ms ease, color 140ms ease;
}

.sr-seg-btn:hover {
  color: var(--text-normal) !important;
}

.sr-seg-btn.is-active {
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.22) !important;
  color: var(--text-normal) !important;
}

.sr-size-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.sr-size-val {
  font-size: 0.85rem;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
  color: var(--text-normal);
}

/* =========================================================
   Main Split Body: Flush TOC Drawer + Full-Bleed Canvas
   ========================================================= */
.sr-body {
  display: flex;
  flex: 1 1 auto;
  min-height: 0;
  overflow: hidden;
}

.sr-toc {
  flex: 0 0 276px;
  display: flex;
  flex-direction: column;
  min-height: 0;
  background: var(--sg-glass-sidebar, rgba(10, 15, 28, 0.45));
  backdrop-filter: blur(20px) saturate(150%);
  -webkit-backdrop-filter: blur(20px) saturate(150%);
  border-right: 1px solid var(--sg-glass-border, var(--background-modifier-border));
}

.sr-toc.is-hidden {
  display: none;
}

.sr-toc-header {
  padding: 16px 16px 12px;
  border-bottom: 1px solid var(--sg-glass-border, var(--background-modifier-border));
}

.sr-toc-book-title {
  font-size: 0.94rem;
  font-weight: 680;
  line-height: 1.3;
  color: var(--text-normal);
  margin: 0;
}

.sr-toc-book-author {
  font-size: 0.78rem;
  color: var(--text-muted);
  margin-top: 3px;
}

.sr-toc-count {
  font-size: 0.72rem;
  color: var(--text-faint);
  margin-top: 6px;
  text-transform: uppercase;
  letter-spacing: 0.05em;
}

.sr-toc-list {
  flex: 1 1 auto;
  overflow-y: auto;
  padding: 8px 0 24px;
}

.sr-toc-item {
  position: relative;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
  padding: 8px 16px 8px 18px;
  font-size: 0.84rem;
  line-height: 1.38;
  color: var(--text-muted);
  cursor: pointer;
  user-select: none;
  border-left: 2.5px solid transparent;
  transition: background 130ms ease, color 130ms ease, border-color 130ms ease;
}

.sr-toc-item:hover {
  background: rgba(255, 255, 255, 0.05);
  color: var(--text-normal);
}

body.theme-light .sr-toc-item:hover {
  background: rgba(15, 23, 42, 0.05);
}

.sr-toc-item.is-active {
  color: var(--text-normal);
  font-weight: 620;
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.12);
  border-left-color: var(--interactive-accent, #58a6ff);
}

/* =========================================================
   Full-Bleed Distraction-Free Reading Stage
   ========================================================= */
.sr-stage {
  flex: 1 1 auto;
  overflow-y: auto;
  padding: 40px 44px 88px;
  background: transparent;
}

.sr-article {
  max-width: 68ch;
  margin: 0 auto;
  font-family: Georgia, "Cambria", "Charter", "Times New Roman", serif;
  font-size: 19px;
  line-height: 1.78;
  color: var(--text-normal);
  word-wrap: break-word;
  letter-spacing: 0.002em;
}

.sr-article.is-sans {
  font-family: var(--font-text);
  line-height: 1.72;
}

.sr-article.width-narrow {
  max-width: 58ch;
}

.sr-article.width-normal {
  max-width: 68ch;
}

.sr-article.width-wide {
  max-width: 92ch;
}

.sr-article h1,
.sr-article h2,
.sr-article h3,
.sr-article h4,
.sr-article .title,
.sr-article .title1 {
  color: var(--text-normal) !important;
  line-height: 1.32;
  margin: 1.4em 0 0.65em;
  font-weight: 700;
}

.sr-article .title1,
.sr-article .title {
  text-align: center;
  margin-top: 0.6em;
  margin-bottom: 1.6em;
  padding-bottom: 0.9em;
  border-bottom: 1px solid var(--sg-glass-border, var(--background-modifier-border));
}

.sr-article .title1 p,
.sr-article .title p {
  text-align: center !important;
  text-indent: 0 !important;
  margin: 0.25em 0 !important;
}

.sr-article p {
  margin: 0 0 0.92em;
  text-align: justify;
  hyphens: auto;
}

.sr-article blockquote,
.sr-article .epigraph,
.sr-article .cite {
  margin: 1.2em 0;
  padding: 10px 18px;
  border-left: 2.5px solid var(--interactive-accent);
  background: rgba(255, 255, 255, 0.03);
  border-radius: 0 10px 10px 0;
  font-style: italic;
  color: var(--text-muted);
}

.sr-article img {
  display: block;
  max-width: 100%;
  height: auto;
  margin: 22px auto;
  border-radius: 10px;
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
  box-shadow: 0 12px 32px rgba(0, 0, 0, 0.35);
}

.sr-article img.sr-cover-img {
  max-height: 76vh;
  width: auto;
  margin: 10px auto 24px;
  border-radius: 14px;
  box-shadow: 0 22px 60px rgba(0, 0, 0, 0.5);
}

.sr-article a {
  color: var(--interactive-accent);
  text-decoration: none;
  border-bottom: 1px solid rgba(var(--sg-accent-rgb, 88, 166, 255), 0.35);
}

.sr-article a:hover {
  border-bottom-color: var(--interactive-accent);
}

.sr-article mark.sg-hl {
  background: rgba(251, 191, 36, 0.42);
  color: inherit;
  border-radius: 3px;
  padding: 0 2px;
}

.sr-book-meta {
  text-align: center;
  padding: 6px 0 22px;
  margin-bottom: 24px;
  border-bottom: 1px solid var(--sg-glass-border, var(--background-modifier-border));
}

.sr-book-meta h1 {
  margin: 0 0 6px !important;
  font-size: 1.9em;
}

.sr-book-meta p {
  text-align: center !important;
  color: var(--text-muted);
  margin: 0 !important;
  font-size: 0.95rem;
}

.sr-section-sep {
  border: none;
  height: 1px;
  background: var(--sg-glass-border, var(--background-modifier-border));
  margin: 2em 0;
  opacity: 0.6;
}

.sr-empty-state {
  text-align: center;
  padding: 60px 20px;
  color: var(--text-muted);
  font-family: var(--font-interface);
}

/* Bottom Chapter Navigation Cards */
.sr-footer-nav {
  display: flex;
  justify-content: space-between;
  gap: 14px;
  margin: 48px auto 0;
  padding-top: 24px;
  border-top: 1px solid var(--sg-glass-border, var(--background-modifier-border));
}

.sr-nav-card {
  flex: 1 1 0;
  max-width: 48%;
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 12px 16px !important;
  border-radius: 12px !important;
  background: rgba(255, 255, 255, 0.04) !important;
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border)) !important;
  text-align: left;
  transition: background 160ms ease, border-color 160ms ease, transform 160ms ease;
}

.sr-nav-card.is-next {
  margin-left: auto;
  text-align: right;
  align-items: flex-end;
}

.sr-nav-card:hover {
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.12) !important;
  border-color: var(--sg-glass-border-hover, var(--interactive-accent)) !important;
  transform: translateY(-2px);
}

.sr-nav-dir {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  font-size: 0.72rem;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.06em;
  color: var(--text-faint);
}

.sr-nav-dir svg {
  width: 13px;
  height: 13px;
}

.sr-nav-title {
  font-size: 0.88rem;
  font-weight: 600;
  color: var(--text-normal);
  line-height: 1.3;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

/* Editable TXT Surface */
.sr-editor {
  display: block;
  width: 100%;
  max-width: 78ch;
  min-height: calc(100vh - 180px);
  margin: 0 auto;
  resize: none;
  border: none;
  outline: none;
  background: transparent;
  color: var(--text-normal);
  font-family: var(--font-text);
  font-size: 18px;
  line-height: 1.72;
  padding: 0;
}

/* =========================================================
   Drag & Drop Import Modal
   ========================================================= */
.secretar-import-modal {
  padding: 4px 2px;
}

.secretar-import-modal h2 {
  margin-top: 0;
  font-size: 1.25rem;
}

.secretar-import-dropzone {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  text-align: center;
  gap: 8px;
  padding: 36px 24px;
  margin: 16px 0 12px;
  border-radius: 16px;
  border: 1.5px dashed rgba(var(--sg-accent-rgb, 88, 166, 255), 0.45);
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.07);
  cursor: pointer;
  transition: background 180ms ease, border-color 180ms ease, transform 180ms ease;
}

.secretar-import-dropzone svg {
  width: 30px;
  height: 30px;
  color: var(--interactive-accent);
  opacity: 0.9;
}

.secretar-import-dropzone:hover,
.secretar-import-dropzone.is-dragover {
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.16);
  border-color: var(--interactive-accent);
  transform: scale(1.01);
}

.secretar-import-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin: 10px 0;
  font-size: 0.9rem;
}

.secretar-import-row select {
  padding: 5px 10px;
  border-radius: 9px;
  background: var(--sg-glass-card, var(--background-secondary));
  color: var(--text-normal);
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
}

.secretar-import-status {
  font-size: 0.84rem;
  color: var(--text-muted);
  margin-top: 8px;
}

@media (max-width: 780px) {
  .sr-toc {
    position: absolute;
    left: 0;
    top: 44px;
    bottom: 0;
    z-index: 20;
    box-shadow: 12px 0 40px rgba(0, 0, 0, 0.45);
  }
  .sr-stage {
    padding: 26px 20px 64px;
  }
  .sr-footer-nav {
    flex-direction: column;
  }
  .sr-nav-card {
    max-width: 100%;
  }
}
"#;

const PLUGIN_MAIN_JS: &str = r##"/* secretar-reader-v2 */
"use strict";

const { Plugin, FileView, Modal, Notice, setIcon } = require("obsidian");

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

/* -------------------- XHTML & Format Parsers -------------------- */

function parseXml(str) {
  return new DOMParser().parseFromString(str, "application/xml");
}

/**
 * Safely parse EPUB XHTML files.
 * Crucial fix for FB2EPUB / Flibusta books that emit self-closing `<title/>` inside `<head>`:
 * in HTML5 parsing mode `<title/>` swallows the entire `<body>` and renders a blank page!
 */
function parseXhtmlDocument(rawText) {
  const parser = new DOMParser();
  const cleanedXml = String(rawText || "").replace(/^\uFEFF/, "");

  // 1. Strict XHTML parsing handles `<title/>` and XML namespaces natively.
  try {
    const xdoc = parser.parseFromString(cleanedXml, "application/xhtml+xml");
    if (!xdoc.querySelector("parsererror")) {
      const body = xdoc.getElementsByTagName("body")[0];
      if (body) return body;
    }
  } catch (_) {}

  // 2. Fallback to HTML5 after expanding self-closing rawtext tags (`<title/>`, `<style/>`, `<script/>`).
  const safeHtml = cleanedXml
    .replace(/<\?xml[\s\S]*?\?>/gi, "")
    .replace(/<(title|style|script|textarea)(\s[^>]*?)?\/>/gi, "<$1$2></$1>");
  const hdoc = parser.parseFromString(safeHtml, "text/html");
  return hdoc.body || hdoc.documentElement;
}

function sanitizeChapterFragment(rootEl) {
  rootEl.querySelectorAll("script, style, iframe, object, embed, link").forEach((el) => el.remove());
  rootEl.querySelectorAll("*").forEach((el) => {
    if (el.hasAttribute("style")) {
      const style = el.getAttribute("style") || "";
      const cleaned = style
        .replace(/(?:^|;)\s*(color|background|background-color|font-family|font-size|line-height|width|max-width)\s*:[^;]*/gi, "")
        .trim();
      if (cleaned) el.setAttribute("style", cleaned);
      else el.removeAttribute("style");
    }
    el.removeAttribute("color");
    el.removeAttribute("bgcolor");
    el.removeAttribute("onclick");
  });
}

function normalizeChapterLabel(label) {
  return String(label || "").replace(/\s+/g, " ").trim();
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
  const authorEls = Array.from(opfXml.getElementsByTagName("dc:creator"));
  const title = normalizeChapterLabel(titleEl ? titleEl.textContent : "");
  const author = authorEls
    .map((el) => normalizeChapterLabel(el.textContent))
    .filter(Boolean)
    .slice(0, 3)
    .join(", ");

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

  // Collect logical chapter labels from EPUB3 nav.xhtml or EPUB2 toc.ncx.
  const tocLabels = new Map();
  for (const item of manifest.values()) {
    if (item.props.includes("nav")) {
      const e = findZipEntryCI(zip, item.href);
      if (e) {
        try {
          const navBody = parseXhtmlDocument(decodeUtf8(await extractZipEntry(zip, e)));
          navBody.querySelectorAll("a[href]").forEach((a) => {
            const target = resolveRelPath(item.href, a.getAttribute("href") || "").toLowerCase();
            const label = normalizeChapterLabel(a.textContent);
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
            const lbl = normalizeChapterLabel(np.querySelector("navLabel > text")?.textContent || "");
            const src = np.querySelector("content")?.getAttribute("src") || "";
            const target = resolveRelPath(item.href, src).toLowerCase();
            if (target && lbl && !tocLabels.has(target)) tocLabels.set(target, lbl);
          });
        } catch (_) {}
      }
    }
  }

  // Group consecutive continuation spine files into their parent TOC chapter!
  const chapters = [];
  const hrefToChapterIdx = new Map();
  let seenTocChapter = false;

  Array.from(opfXml.querySelectorAll("spine > itemref")).forEach((ref, idx) => {
    const idref = ref.getAttribute("idref");
    const item = manifest.get(idref);
    if (!item) return;
    const key = item.href.toLowerCase();
    const tocLabel = tocLabels.get(key);

    if (tocLabel) {
      seenTocChapter = true;
      const chIdx = chapters.length;
      chapters.push({ label: tocLabel, hrefs: [item.href], isCover: false });
      hrefToChapterIdx.set(key, chIdx);
    } else if (seenTocChapter && chapters.length > 0) {
      // Continuation chunk of the current logical chapter (e.g. ch1-3.xhtml after ch1-2.xhtml).
      const prevIdx = chapters.length - 1;
      chapters[prevIdx].hrefs.push(item.href);
      hrefToChapterIdx.set(key, prevIdx);
    } else {
      const isCover = key.includes("cover");
      const label = isCover ? "Обложка" : idx <= 1 ? (title || "Титул") : ("Раздел " + (idx + 1));
      const chIdx = chapters.length;
      chapters.push({ label, hrefs: [item.href], isCover });
      hrefToChapterIdx.set(key, chIdx);
    }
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

  return { kind: "epub", title, author, zip, chapters, hrefToChapterIdx, coverBytes, coverExt };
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
  const title = normalizeChapterLabel(titleInfo?.querySelector("book-title")?.textContent || "");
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
      const t = normalizeChapterLabel(sec.querySelector(":scope > title")?.textContent || "");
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

/* -------------------- Editorial Reader View -------------------- */

class SecretarReaderView extends FileView {
  constructor(leaf, plugin) {
    super(leaf);
    this.plugin = plugin;
    this.book = null;
    this.chapterIdx = 0;
    this.objectUrls = [];
    this.isEditingTxt = false;
    this.tocVisible = false;
    this.popoverOpen = false;
    this.searchOpen = false;
    this.txtContent = "";
    this.keyHandler = null;
    this.outsideClickHandler = null;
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
    this.cleanupListeners();
    this.revokeUrls();
    this.book = null;
    this.isEditingTxt = false;
    this.popoverOpen = false;
    this.searchOpen = false;
    this.contentEl.empty();
    this.contentEl.addClass("sr-root");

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
      const box = this.contentEl.createDiv({ cls: "sr-stage" });
      const empty = box.createDiv({ cls: "sr-empty-state" });
      empty.createEl("h3", { text: "Не удалось открыть файл" });
      empty.createEl("p", { text: String(err && err.message ? err.message : err) });
      const openBtn = empty.createEl("button", { cls: "sr-nav-card", text: "Открыть системной программой" });
      openBtn.addEventListener("click", () => this.app.openWithDefaultApp(file.path));
      return;
    }

    if (this.chapterIdx >= this.book.chapters.length) this.chapterIdx = 0;
    this.tocVisible = this.book.chapters.length > 1;
    this.buildUi();
    await this.renderCurrentChapter(saved ? saved.scroll || 0 : 0, null);

    this.keyHandler = (ev) => {
      if (!this.contentEl.isShown()) return;
      if (ev.key === "Escape") {
        if (this.popoverOpen) this.togglePopover(false);
        if (this.searchOpen) this.toggleSearch(false);
        return;
      }
      if (this.isEditingTxt) return;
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

    this.outsideClickHandler = (ev) => {
      if (!this.popoverOpen || !this.popoverEl || !this.aaBtn) return;
      if (!this.popoverEl.contains(ev.target) && !this.aaBtn.contains(ev.target)) {
        this.togglePopover(false);
      }
    };
    document.addEventListener("mousedown", this.outsideClickHandler);
  }

  cleanupListeners() {
    if (this.keyHandler) {
      document.removeEventListener("keydown", this.keyHandler);
      this.keyHandler = null;
    }
    if (this.outsideClickHandler) {
      document.removeEventListener("mousedown", this.outsideClickHandler);
      this.outsideClickHandler = null;
    }
  }

  async onUnloadFile(file) {
    this.cleanupListeners();
    this.revokeUrls();
    this.contentEl.empty();
    return super.onUnloadFile(file);
  }

  makeIconBtn(parent, iconName, title, onClick) {
    const btn = parent.createEl("button", { cls: "sr-icon-btn" });
    btn.setAttribute("aria-label", title);
    btn.setAttribute("title", title);
    setIcon(btn, iconName);
    btn.addEventListener("click", onClick);
    return btn;
  }

  buildUi() {
    this.contentEl.empty();

    /* --- Top Bar --- */
    const bar = this.contentEl.createDiv({ cls: "sr-topbar" });
    const left = bar.createDiv({ cls: "sr-topbar-left" });

    if (this.book.chapters.length > 1) {
      this.tocBtn = this.makeIconBtn(left, "panel-left", "Оглавление", () => {
        this.tocVisible = !this.tocVisible;
        this.tocBtn.toggleClass("is-active", this.tocVisible);
        this.tocEl.toggleClass("is-hidden", !this.tocVisible);
      });
      this.tocBtn.toggleClass("is-active", this.tocVisible);
    }

    this.topTitleEl = left.createSpan({ cls: "sr-topbar-title" });
    this.topCounterEl = left.createSpan({ cls: "sr-topbar-counter" });

    const right = bar.createDiv({ cls: "sr-topbar-right" });

    this.searchInput = right.createEl("input", {
      cls: "sr-search-input is-hidden",
      type: "search",
      placeholder: "Поиск в главе…",
    });
    this.searchInput.addEventListener("input", () => this.highlightText(this.searchInput.value));

    this.searchBtn = this.makeIconBtn(right, "search", "Поиск", () => {
      this.toggleSearch(!this.searchOpen);
    });

    if (this.book.kind === "txt") {
      this.editBtn = this.makeIconBtn(right, "pencil", "Редактировать", () => this.toggleTxtEdit());
      this.saveBtn = this.makeIconBtn(right, "save", "Сохранить (Ctrl+S)", () => this.saveTxtEdits());
      this.saveBtn.style.display = "none";
    }

    this.aaBtn = right.createEl("button", { cls: "sr-icon-btn" });
    this.aaBtn.setAttribute("title", "Оформление текста");
    this.aaBtn.createSpan({ cls: "sr-aa-label", text: "Aa" });
    this.aaBtn.addEventListener("click", () => this.togglePopover(!this.popoverOpen));

    this.makeIconBtn(right, "external-link", "Открыть в системе", () => {
      if (this.file) this.app.openWithDefaultApp(this.file.path);
    });

    /* Reading progress hairline */
    const progTrack = bar.createDiv({ cls: "sr-progress-track" });
    this.progressFillEl = progTrack.createDiv({ cls: "sr-progress-fill" });

    /* --- Aa Typography Popover --- */
    this.popoverEl = this.contentEl.createDiv({ cls: "sr-popover is-hidden" });
    this.buildTypographyPopover();

    /* --- Split Body --- */
    const body = this.contentEl.createDiv({ cls: "sr-body" });

    this.tocEl = body.createDiv({ cls: "sr-toc" });
    if (!this.tocVisible) this.tocEl.addClass("is-hidden");

    const tocHead = this.tocEl.createDiv({ cls: "sr-toc-header" });
    tocHead.createDiv({
      cls: "sr-toc-book-title",
      text: this.book.title || (this.file ? this.file.basename : "Книга"),
    });
    if (this.book.author) {
      tocHead.createDiv({ cls: "sr-toc-book-author", text: this.book.author });
    }
    if (this.book.chapters.length > 1) {
      tocHead.createDiv({
        cls: "sr-toc-count",
        text: this.book.chapters.length + " разд.",
      });
    }

    const tocList = this.tocEl.createDiv({ cls: "sr-toc-list" });
    this.tocItems = this.book.chapters.map((ch, idx) => {
      const item = tocList.createDiv({ cls: "sr-toc-item", text: ch.label });
      item.setAttribute("role", "button");
      item.setAttribute("tabindex", "0");
      item.setAttribute("title", ch.label);
      item.addEventListener("click", () => this.goChapter(idx));
      item.addEventListener("keydown", (ev) => {
        if (ev.key === "Enter" || ev.key === " ") {
          ev.preventDefault();
          this.goChapter(idx);
        }
      });
      return item;
    });

    this.stageEl = body.createDiv({ cls: "sr-stage" });
    let scrollTimer = null;
    this.stageEl.addEventListener("scroll", () => {
      if (this.isEditingTxt || !this.file) return;
      if (scrollTimer) clearTimeout(scrollTimer);
      scrollTimer = setTimeout(() => {
        this.plugin.setProgress(this.file.path, this.chapterIdx, this.stageEl.scrollTop);
      }, 450);
    });
  }

  buildTypographyPopover() {
    this.popoverEl.empty();

    // Font family
    const fontRow = this.popoverEl.createDiv({ cls: "sr-pop-row" });
    fontRow.createDiv({ cls: "sr-pop-label", text: "Шрифт" });
    const fontSeg = fontRow.createDiv({ cls: "sr-seg" });
    const serifBtn = fontSeg.createEl("button", { cls: "sr-seg-btn", text: "Книжный" });
    const sansBtn = fontSeg.createEl("button", { cls: "sr-seg-btn", text: "Без засечек" });

    const syncFont = () => {
      const isSans = this.plugin.data.fontFamily === "sans";
      serifBtn.toggleClass("is-active", !isSans);
      sansBtn.toggleClass("is-active", isSans);
      if (this.articleEl) this.articleEl.toggleClass("is-sans", isSans);
    };
    serifBtn.addEventListener("click", () => {
      this.plugin.data.fontFamily = "serif";
      this.plugin.saveSettings();
      syncFont();
    });
    sansBtn.addEventListener("click", () => {
      this.plugin.data.fontFamily = "sans";
      this.plugin.saveSettings();
      syncFont();
    });
    syncFont();

    // Font size
    const sizeRow = this.popoverEl.createDiv({ cls: "sr-pop-row" });
    sizeRow.createDiv({ cls: "sr-pop-label", text: "Размер" });
    const sizeCtrl = sizeRow.createDiv({ cls: "sr-size-row" });
    const minusBtn = sizeCtrl.createEl("button", { cls: "sr-icon-btn", text: "A−" });
    const sizeVal = sizeCtrl.createSpan({ cls: "sr-size-val" });
    const plusBtn = sizeCtrl.createEl("button", { cls: "sr-icon-btn", text: "A+" });

    const syncSize = () => {
      const sz = this.plugin.data.fontSize || 19;
      sizeVal.setText(sz + " px");
      if (this.articleEl) this.articleEl.style.fontSize = sz + "px";
      if (this.editorEl) this.editorEl.style.fontSize = sz + "px";
    };
    minusBtn.addEventListener("click", () => {
      this.plugin.data.fontSize = Math.max(14, (this.plugin.data.fontSize || 19) - 1);
      this.plugin.saveSettings();
      syncSize();
    });
    plusBtn.addEventListener("click", () => {
      this.plugin.data.fontSize = Math.min(28, (this.plugin.data.fontSize || 19) + 1);
      this.plugin.saveSettings();
      syncSize();
    });
    syncSize();

    // Reading width
    const widthRow = this.popoverEl.createDiv({ cls: "sr-pop-row" });
    widthRow.createDiv({ cls: "sr-pop-label", text: "Ширина" });
    const widthSeg = widthRow.createDiv({ cls: "sr-seg" });
    const opts = [
      { key: "narrow", label: "Узкая" },
      { key: "normal", label: "Средняя" },
      { key: "wide", label: "Широкая" },
    ];
    const widthBtns = opts.map((opt) => {
      const b = widthSeg.createEl("button", { cls: "sr-seg-btn", text: opt.label });
      b.addEventListener("click", () => {
        this.plugin.data.width = opt.key;
        this.plugin.saveSettings();
        syncWidth();
      });
      return { key: opt.key, el: b };
    });
    const syncWidth = () => {
      const cur = this.plugin.data.width || "normal";
      widthBtns.forEach((b) => b.el.toggleClass("is-active", b.key === cur));
      if (this.articleEl) {
        this.articleEl.removeClass("width-narrow", "width-normal", "width-wide");
        this.articleEl.addClass("width-" + cur);
      }
    };
    syncWidth();
  }

  togglePopover(open) {
    this.popoverOpen = open;
    this.popoverEl.toggleClass("is-hidden", !open);
    this.aaBtn.toggleClass("is-active", open);
  }

  toggleSearch(open) {
    this.searchOpen = open;
    this.searchInput.toggleClass("is-hidden", !open);
    this.searchBtn.toggleClass("is-active", open);
    if (open) {
      this.searchInput.focus();
      this.searchInput.select();
    } else {
      this.searchInput.value = "";
      this.highlightText("");
    }
  }

  toggleTxtEdit() {
    this.isEditingTxt = !this.isEditingTxt;
    setIcon(this.editBtn, this.isEditingTxt ? "book-open" : "pencil");
    this.editBtn.setAttribute("title", this.isEditingTxt ? "Режим чтения" : "Редактировать");
    this.editBtn.toggleClass("is-active", this.isEditingTxt);
    this.saveBtn.style.display = this.isEditingTxt ? "" : "none";
    this.renderCurrentChapter(0, null);
  }

  async saveTxtEdits() {
    if (!this.file || !this.editorEl) return;
    this.txtContent = this.editorEl.value;
    await this.app.vault.modify(this.file, this.txtContent);
    new Notice("Сохранено: " + this.file.name);
  }

  async goChapter(idx, anchorId) {
    if (!this.book || idx < 0 || idx >= this.book.chapters.length) return;
    this.chapterIdx = idx;
    if (this.file) this.plugin.setProgress(this.file.path, idx, 0);
    await this.renderCurrentChapter(0, anchorId || null);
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

  applyArticlePrefs() {
    if (!this.articleEl) return;
    const sz = this.plugin.data.fontSize || 19;
    const width = this.plugin.data.width || "normal";
    const isSans = this.plugin.data.fontFamily === "sans";
    this.articleEl.style.fontSize = sz + "px";
    this.articleEl.toggleClass("is-sans", isSans);
    this.articleEl.removeClass("width-narrow", "width-normal", "width-wide");
    this.articleEl.addClass("width-" + width);
  }

  async resolveEpubImages(container, baseHref, isCoverChapter) {
    // 1. Replace SVG cover/image wrappers with real <img> tags.
    const svgs = Array.from(container.querySelectorAll("svg"));
    for (const svg of svgs) {
      const svgImg = svg.querySelector("image");
      if (!svgImg) continue;
      const href = svgImg.getAttribute("xlink:href") || svgImg.getAttribute("href") || "";
      if (!href || /^(https?:|data:|blob:)/i.test(href)) continue;
      const resolved = resolveRelPath(baseHref, href);
      const imgEntry = findZipEntryCI(this.book.zip, resolved);
      if (!imgEntry) continue;
      try {
        const imgBytes = await extractZipEntry(this.book.zip, imgEntry);
        const blobUrl = URL.createObjectURL(new Blob([imgBytes], { type: mimeFromName(resolved) }));
        this.objectUrls.push(blobUrl);
        const imgEl = document.createElement("img");
        imgEl.setAttribute("src", blobUrl);
        imgEl.setAttribute("alt", this.book.title || "");
        if (isCoverChapter) imgEl.className = "sr-cover-img";
        svg.parentNode?.replaceChild(imgEl, svg);
      } catch (_) {}
    }

    // 2. Resolve regular <img> tags.
    const imgs = Array.from(container.querySelectorAll("img"));
    for (const img of imgs) {
      const src = img.getAttribute("src") || "";
      if (!src || /^(https?:|data:|blob:)/i.test(src)) continue;
      const resolved = resolveRelPath(baseHref, src);
      const imgEntry = findZipEntryCI(this.book.zip, resolved);
      if (!imgEntry) continue;
      try {
        const imgBytes = await extractZipEntry(this.book.zip, imgEntry);
        const blobUrl = URL.createObjectURL(new Blob([imgBytes], { type: mimeFromName(resolved) }));
        this.objectUrls.push(blobUrl);
        img.setAttribute("src", blobUrl);
        if (isCoverChapter) img.className = "sr-cover-img";
      } catch (_) {}
    }
  }

  wireInternalLinks(container, baseHref) {
    container.querySelectorAll("a[href]").forEach((a) => {
      const rawHref = (a.getAttribute("href") || "").trim();
      if (!rawHref || /^(https?:|mailto:)/i.test(rawHref)) return;
      a.addEventListener("click", (ev) => {
        ev.preventDefault();
        if (rawHref.startsWith("#")) {
          const id = rawHref.slice(1);
          const el = container.querySelector('[id="' + CSS.escape(id) + '"]');
          if (el) el.scrollIntoView({ behavior: "smooth", block: "start" });
          return;
        }
        const [filePart, anchor] = rawHref.split("#");
        const resolved = resolveRelPath(baseHref, filePart).toLowerCase();
        if (this.book.hrefToChapterIdx && this.book.hrefToChapterIdx.has(resolved)) {
          const targetIdx = this.book.hrefToChapterIdx.get(resolved);
          this.goChapter(targetIdx, anchor || null);
        }
      });
    });
  }

  async renderCurrentChapter(restoreScroll, anchorId) {
    this.revokeUrls();
    this.stageEl.empty();

    const ch = this.book.chapters[this.chapterIdx];
    const total = this.book.chapters.length;
    if (this.topTitleEl) this.topTitleEl.setText(ch ? ch.label : (this.book.title || ""));
    if (this.topCounterEl) {
      this.topCounterEl.setText(total > 1 ? ((this.chapterIdx + 1) + " / " + total) : "");
    }
    if (this.progressFillEl) {
      const pct = total > 1 ? Math.round(((this.chapterIdx + 1) / total) * 100) : 100;
      this.progressFillEl.style.width = pct + "%";
    }
    if (this.tocItems) {
      this.tocItems.forEach((el, i) => {
        el.toggleClass("is-active", i === this.chapterIdx);
        if (i === this.chapterIdx) {
          el.scrollIntoView({ block: "nearest" });
        }
      });
    }

    // Editable TXT mode
    if (this.book.kind === "txt" && this.isEditingTxt) {
      this.articleEl = null;
      this.editorEl = this.stageEl.createEl("textarea", { cls: "sr-editor" });
      this.editorEl.style.fontSize = (this.plugin.data.fontSize || 19) + "px";
      this.editorEl.value = this.txtContent;
      this.editorEl.addEventListener("keydown", (ev) => {
        if ((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === "s") {
          ev.preventDefault();
          this.saveTxtEdits();
        }
      });
      this.editorEl.focus();
      return;
    }

    this.editorEl = null;
    this.articleEl = this.stageEl.createDiv({ cls: "sr-article" });
    this.applyArticlePrefs();

    if (this.book.kind === "txt") {
      const meta = this.articleEl.createDiv({ cls: "sr-book-meta" });
      meta.createEl("h1", { text: this.book.title || "Документ" });
      const paras = this.txtContent.split(/\r?\n\r?\n/);
      for (const p of paras) {
        const trimmed = p.trim();
        if (!trimmed) continue;
        this.articleEl.createEl("p", { text: trimmed });
      }
    } else if (this.book.kind === "epub") {
      const hrefs = ch.hrefs || [];
      let renderedAny = false;
      for (let i = 0; i < hrefs.length; i++) {
        const href = hrefs[i];
        const entry = findZipEntryCI(this.book.zip, href);
        if (!entry) continue;
        const rawHtml = decodeUtf8(await extractZipEntry(this.book.zip, entry));
        const body = parseXhtmlDocument(rawHtml);
        if (!body) continue;
        sanitizeChapterFragment(body);

        const chunkWrap = this.articleEl.createDiv();
        chunkWrap.innerHTML = body.innerHTML;
        await this.resolveEpubImages(chunkWrap, href, !!ch.isCover);
        this.wireInternalLinks(chunkWrap, href);
        renderedAny = renderedAny || chunkWrap.textContent.trim().length > 0 || chunkWrap.querySelector("img") !== null;
      }
      if (!renderedAny) {
        const empty = this.articleEl.createDiv({ cls: "sr-empty-state" });
        empty.setText("Эта страница пуста в файле EPUB.");
      }
    } else {
      if (this.chapterIdx === 0 && (this.book.title || this.book.author)) {
        const meta = this.articleEl.createDiv({ cls: "sr-book-meta" });
        if (this.book.title) meta.createEl("h1", { text: this.book.title });
        if (this.book.author) meta.createEl("p", { text: this.book.author });
      }
      const wrapper = this.articleEl.createDiv();
      wrapper.innerHTML = ch.html || "";
    }

    // Bottom prev/next chapter navigation cards with real chapter titles
    if (total > 1) {
      const nav = this.articleEl.createDiv({ cls: "sr-footer-nav" });
      if (this.chapterIdx > 0) {
        const prevCh = this.book.chapters[this.chapterIdx - 1];
        const btn = nav.createEl("button", { cls: "sr-nav-card" });
        const dir = btn.createSpan({ cls: "sr-nav-dir" });
        setIcon(dir.createSpan(), "arrow-left");
        dir.createSpan({ text: "Назад" });
        btn.createSpan({ cls: "sr-nav-title", text: prevCh.label });
        btn.addEventListener("click", () => this.goChapter(this.chapterIdx - 1));
      }
      if (this.chapterIdx < total - 1) {
        const nextCh = this.book.chapters[this.chapterIdx + 1];
        const btn = nav.createEl("button", { cls: "sr-nav-card is-next" });
        const dir = btn.createSpan({ cls: "sr-nav-dir" });
        dir.createSpan({ text: "Далее" });
        setIcon(dir.createSpan(), "arrow-right");
        btn.createSpan({ cls: "sr-nav-title", text: nextCh.label });
        btn.addEventListener("click", () => this.goChapter(this.chapterIdx + 1));
      }
    }

    if (anchorId) {
      requestAnimationFrame(() => {
        const el = this.articleEl.querySelector('[id="' + CSS.escape(anchorId) + '"]');
        if (el) el.scrollIntoView({ behavior: "auto", block: "start" });
      });
    } else if (restoreScroll > 0) {
      requestAnimationFrame(() => {
        this.stageEl.scrollTop = restoreScroll;
      });
    } else {
      this.stageEl.scrollTop = 0;
    }

    if (this.searchOpen && this.searchInput && this.searchInput.value.trim().length >= 2) {
      this.highlightText(this.searchInput.value);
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
    contentEl.createEl("h2", { text: "Импорт книги или файла" });

    const shelfRow = contentEl.createDiv({ cls: "secretar-import-row" });
    shelfRow.createSpan({ text: "Полка для карточки" });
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
    const iconWrap = drop.createDiv();
    setIcon(iconWrap, "upload-cloud");
    drop.createEl("div", { text: "Перетащи файл сюда или нажми для выбора" });
    drop.createEl("small", { text: "EPUB, FB2, FB2.ZIP, PDF, DOCX, TXT, MD" });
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
      this.statusEl.setText("Импортирую «" + file.name + "»…");
      const ab = await file.arrayBuffer();
      let bytes = new Uint8Array(ab);
      let lowerName = file.name.toLowerCase();
      let ext = lowerName.endsWith(".fb2.zip")
        ? "fb2.zip"
        : (lowerName.split(".").pop() || "bin");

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

      new Notice("Добавлено: " + metaTitle);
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
      this.statusEl.setText("Ошибка импорта: " + String(err && err.message ? err.message : err));
    }
  }
}

/* -------------------- Plugin Entry Point -------------------- */

class SecretarReaderPlugin extends Plugin {
  async onload() {
    this.data = Object.assign(
      { fontSize: 19, fontFamily: "serif", width: "normal", progress: {} },
      (await this.loadData()) || {}
    );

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
        assert_eq!(manifest["version"].as_str(), Some("1.1.0"));

        let main_js = std::fs::read_to_string(pdir.join("main.js")).unwrap();
        assert!(main_js.starts_with(PLUGIN_VERSION_MARKER));
        assert!(main_js.contains("parseXhtmlDocument"));
        assert!(main_js.contains("SecretarReaderView"));
        assert!(main_js.contains("SecretarImportModal"));

        let list: Vec<String> = serde_json::from_str(
            &std::fs::read_to_string(obsidian.join("community-plugins.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(list, vec!["dataview", "secretar-reader"]);

        ensure_reader_plugin(&root).expect("re-run install");
        let list2: Vec<String> = serde_json::from_str(
            &std::fs::read_to_string(obsidian.join("community-plugins.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(list2.len(), 2);

        let _ = std::fs::remove_dir_all(&root);
    }
}
