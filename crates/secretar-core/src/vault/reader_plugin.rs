use crate::error::CoreResult;
use serde_json::Value;
use std::path::Path;

pub const PLUGIN_ID: &str = "secretar-reader";
pub const PLUGIN_VERSION_MARKER: &str = "/* secretar-reader-v5 */";

const PLUGIN_MANIFEST_JSON: &str = r#"{
  "id": "secretar-reader",
  "name": "Secretar Reader",
  "version": "1.4.0",
  "minAppVersion": "1.9.0",
  "description": "Editorial Liquid Glass reader with highlights-to-article sync, universal formats, open-access catalogs (Wikisource RU/EN, Internet Archive, Gutenberg, OpenLibrary, arXiv), and custom Book/Video library APIs (OPDS, Jellyfin/Emby, Plex, Custom JSON).",
  "author": "Secretar",
  "isDesktopOnly": false
}
"#;

const PLUGIN_STYLES_CSS: &str = r#"/* secretar-reader-v5 */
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
.sr-root button.sr-nav-card,
.sr-root button.sr-sel-btn,
.sr-root button.sr-note-action,
.secretar-import-modal button.sr-seg-btn,
.secretar-import-modal button.sr-lib-dl {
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
   Main Split Body: Flush Drawer (TOC | Notes) + Canvas
   ========================================================= */
.sr-body {
  display: flex;
  flex: 1 1 auto;
  min-height: 0;
  overflow: hidden;
}

.sr-toc {
  flex: 0 0 284px;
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
  padding: 14px 14px 10px;
  border-bottom: 1px solid var(--sg-glass-border, var(--background-modifier-border));
  display: flex;
  flex-direction: column;
  gap: 8px;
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
  margin-top: -4px;
}

.sr-toc-list {
  flex: 1 1 auto;
  overflow-y: auto;
  padding: 8px 0 24px;
}

.sr-toc-list.is-hidden {
  display: none;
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

/* Highlights / Notes panel in Drawer */
.sr-notes-list {
  flex: 1 1 auto;
  overflow-y: auto;
  padding: 10px 12px 24px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.sr-notes-list.is-hidden {
  display: none;
}

.sr-note-card {
  padding: 10px 12px;
  border-radius: 12px;
  background: rgba(255, 255, 255, 0.04);
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
  border-left: 2.5px solid var(--interactive-accent, #58a6ff);
  cursor: pointer;
  transition: background 140ms ease, border-color 140ms ease;
}

.sr-note-card:hover {
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.10);
}

.sr-note-quote {
  font-family: Georgia, "Times New Roman", serif;
  font-size: 0.82rem;
  line-height: 1.42;
  color: var(--text-normal);
  display: -webkit-box;
  -webkit-line-clamp: 3;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

.sr-note-body {
  font-size: 0.78rem;
  color: var(--text-muted);
  margin-top: 6px;
  line-height: 1.38;
}

.sr-note-meta {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
  margin-top: 6px;
  font-size: 0.7rem;
  color: var(--text-faint);
}

.sr-note-action {
  font-size: 0.72rem;
  padding: 2px 6px !important;
  border-radius: 6px !important;
  color: var(--text-faint);
}

.sr-note-action:hover {
  color: #f87171 !important;
  background: rgba(248, 113, 113, 0.12) !important;
}

.sr-open-article-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  width: 100%;
  padding: 7px 10px !important;
  border-radius: 10px !important;
  font-size: 0.78rem;
  font-weight: 600;
  color: var(--text-normal) !important;
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.14) !important;
  border: 1px solid rgba(var(--sg-accent-rgb, 88, 166, 255), 0.34) !important;
  margin-bottom: 4px;
}

.sr-open-article-btn:hover {
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.24) !important;
}

.sr-open-article-btn svg {
  width: 14px;
  height: 14px;
}

/* =========================================================
   Floating Selection Popover (Highlight + Note)
   ========================================================= */
.sr-sel-bar {
  position: absolute;
  z-index: 40;
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 6px;
  border-radius: 12px;
  background: var(--sg-glass-elevated, var(--background-secondary));
  backdrop-filter: blur(28px) saturate(185%);
  -webkit-backdrop-filter: blur(28px) saturate(185%);
  border: 1px solid var(--sg-glass-border-hover, var(--interactive-accent));
  box-shadow: 0 14px 36px rgba(0, 0, 0, 0.48);
  max-width: 310px;
}

.sr-sel-bar.is-hidden {
  display: none;
}

.sr-sel-actions {
  display: flex;
  align-items: center;
  gap: 4px;
}

.sr-sel-btn {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 5px 10px !important;
  border-radius: 8px !important;
  font-size: 0.79rem;
  font-weight: 600;
  color: var(--text-normal) !important;
  transition: background 130ms ease;
  white-space: nowrap;
}

.sr-sel-btn:hover {
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.20) !important;
}

.sr-sel-btn.is-primary {
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.26) !important;
}

.sr-sel-btn svg {
  width: 14px;
  height: 14px;
}

.sr-sel-note-input {
  width: 280px;
  min-height: 64px;
  padding: 8px 10px;
  border-radius: 8px;
  resize: vertical;
  font-size: 0.82rem;
  line-height: 1.4;
  color: var(--text-normal);
  background: rgba(0, 0, 0, 0.22);
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
  outline: none;
}

body.theme-light .sr-sel-note-input {
  background: rgba(255, 255, 255, 0.85);
}

.sr-sel-note-input:focus {
  border-color: var(--interactive-accent);
}

.sr-sel-view-quote {
  font-family: Georgia, "Times New Roman", serif;
  font-size: 0.78rem;
  color: var(--text-muted);
  font-style: italic;
  max-height: 64px;
  overflow: hidden;
  padding: 2px 4px;
}

.sr-sel-view-note {
  font-size: 0.82rem;
  color: var(--text-normal);
  padding: 2px 4px;
  line-height: 1.4;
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

.sr-article img.sr-cbz-page {
  margin: 12px auto;
  max-width: 100%;
  border-radius: 6px;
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

.sr-article mark.sr-hl-saved {
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.24);
  border-bottom: 1.5px solid var(--interactive-accent);
  color: inherit;
  border-radius: 3px;
  padding: 0 1px;
  cursor: pointer;
  transition: background 140ms ease;
}

.sr-article mark.sr-hl-saved.has-note {
  background: rgba(251, 191, 36, 0.26);
  border-bottom-color: #f59e0b;
}

.sr-article mark.sr-hl-saved:hover {
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.38);
}

/* Structured data tables (CSV/TSV/DOCX) and monospace views */
.sr-table-wrap {
  overflow-x: auto;
  border-radius: 12px;
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
  background: var(--sg-glass-card, transparent);
  margin: 16px 0;
}

.sr-table {
  width: 100%;
  border-collapse: collapse;
  font-family: var(--font-interface);
  font-size: 0.82rem;
  line-height: 1.45;
}

.sr-table th,
.sr-table td {
  padding: 7px 10px;
  text-align: left;
  border-bottom: 1px solid var(--sg-glass-border, var(--background-modifier-border));
}

.sr-table th {
  font-weight: 650;
  color: var(--text-normal);
  background: rgba(255, 255, 255, 0.05);
}

.sr-pre {
  font-family: var(--font-monospace);
  font-size: 0.84rem;
  line-height: 1.55;
  white-space: pre-wrap;
  word-break: break-word;
  padding: 18px 20px;
  border-radius: 14px;
  background: rgba(0, 0, 0, 0.2);
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
  overflow-x: auto;
}

body.theme-light .sr-pre {
  background: rgba(255, 255, 255, 0.65);
}

.sr-zip-list {
  list-style: none;
  padding: 0;
  margin: 16px 0;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.sr-zip-list li {
  display: flex;
  justify-content: space-between;
  padding: 6px 12px;
  border-radius: 8px;
  font-family: var(--font-interface);
  font-size: 0.84rem;
  background: rgba(255, 255, 255, 0.03);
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
   Three-Tab Import & Custom Library API Modal + Settings
   ========================================================= */
.secretar-import-modal {
  padding: 4px 2px;
}

.sr-modal-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  margin-bottom: 4px;
}

.sr-modal-head h2 {
  margin: 0;
  font-size: 1.22rem;
}

.secretar-import-modal h2 {
  margin-top: 0;
  font-size: 1.25rem;
}

.sr-modal-tabs {
  margin: 10px 0 14px;
}

.secretar-import-dropzone {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  text-align: center;
  gap: 8px;
  padding: 36px 24px;
  margin: 14px 0 12px;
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

.sr-lib-search-row {
  display: flex;
  gap: 8px;
  margin: 8px 0 10px;
}

.sr-lib-input {
  flex: 1 1 auto;
  padding: 7px 12px;
  border-radius: 10px;
  font-size: 0.88rem;
  color: var(--text-normal);
  background: rgba(0, 0, 0, 0.18);
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
}

.sr-lib-results {
  max-height: 320px;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin-top: 8px;
}

.sr-lib-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 10px 12px;
  border-radius: 12px;
  background: rgba(255, 255, 255, 0.04);
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
}

.sr-lib-info {
  min-width: 0;
  flex: 1 1 auto;
}

.sr-lib-title {
  font-size: 0.88rem;
  font-weight: 620;
  color: var(--text-normal);
  line-height: 1.3;
}

.sr-lib-sub {
  font-size: 0.77rem;
  color: var(--text-muted);
  margin-top: 2px;
}

.sr-lib-dl {
  flex-shrink: 0;
  padding: 6px 11px !important;
  border-radius: 9px !important;
  font-size: 0.78rem;
  font-weight: 600;
  color: var(--text-normal) !important;
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.18) !important;
  border: 1px solid rgba(var(--sg-accent-rgb, 88, 166, 255), 0.40) !important;
  white-space: nowrap;
}

.sr-lib-dl:hover {
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.28) !important;
}

.sr-lib-dl.is-ghost {
  background: rgba(255, 255, 255, 0.06) !important;
  border-color: var(--sg-glass-border, var(--background-modifier-border)) !important;
  color: var(--text-muted) !important;
}

.sr-lib-dl.is-ghost:hover {
  background: rgba(255, 255, 255, 0.12) !important;
  color: var(--text-normal) !important;
}

.sr-lib-actions {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
}

.sr-lib-hint {
  font-size: 0.76rem;
  color: var(--text-faint);
  line-height: 1.38;
}

.sr-cfg-card {
  margin: 10px 0;
  padding: 12px 14px;
  border-radius: 14px;
  background: rgba(255, 255, 255, 0.04);
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
}

body.theme-light .sr-cfg-card {
  background: rgba(15, 23, 42, 0.03);
}

.sr-cfg-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 8px 10px;
  margin-top: 8px;
}

.sr-cfg-field {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.sr-cfg-field.is-full {
  grid-column: 1 / -1;
}

.sr-cfg-label {
  font-size: 0.74rem;
  font-weight: 600;
  color: var(--text-muted);
}

.sr-cfg-input,
.sr-cfg-select {
  width: 100%;
  box-sizing: border-box;
  padding: 6px 10px;
  border-radius: 9px;
  font-size: 0.84rem;
  color: var(--text-normal);
  background: rgba(0, 0, 0, 0.18);
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
}

body.theme-light .sr-cfg-input,
body.theme-light .sr-cfg-select {
  background: rgba(255, 255, 255, 0.88);
}

.sr-cfg-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.sr-cfg-toggle {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-size: 0.82rem;
  color: var(--text-normal);
  cursor: pointer;
}

.sr-cfg-actions {
  display: flex;
  align-items: center;
  gap: 8px;
}

.sr-cfg-btn {
  padding: 5px 10px;
  border-radius: 8px;
  font-size: 0.78rem;
  font-weight: 600;
  cursor: pointer;
  color: var(--text-normal);
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.16);
  border: 1px solid rgba(var(--sg-accent-rgb, 88, 166, 255), 0.36);
}

.sr-cfg-btn.is-danger {
  color: #f87171;
  background: rgba(248, 113, 113, 0.12);
  border-color: rgba(248, 113, 113, 0.32);
}

.sr-cfg-code {
  margin: 8px 0 0;
  padding: 10px 12px;
  border-radius: 10px;
  font-family: var(--font-monospace);
  font-size: 0.76rem;
  line-height: 1.45;
  overflow-x: auto;
  color: var(--text-muted);
  background: rgba(0, 0, 0, 0.22);
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
}

body.theme-light .sr-cfg-code {
  background: rgba(255, 255, 255, 0.72);
}

.sr-empty-api {
  padding: 18px 14px;
  border-radius: 12px;
  text-align: center;
  border: 1px dashed var(--sg-glass-border, var(--background-modifier-border));
  color: var(--text-muted);
  font-size: 0.85rem;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 10px;
}

.secretar-import-status {
  font-size: 0.84rem;
  color: var(--text-muted);
  margin-top: 10px;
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

const PLUGIN_MAIN_JS: &str = r###"/* secretar-reader-v5 */
"use strict";

const { Plugin, PluginSettingTab, Setting, FileView, Modal, Notice, setIcon, requestUrl } = require("obsidian");

const PLUGIN_ID = "secretar-reader";
const VIEW_TYPE = "secretar-reader-view";
const SUPPORTED_EXTS = [
  "epub", "fb2", "mobi", "azw", "prc", "cbz",
  "docx", "odt", "rtf", "html", "htm", "zip",
  "txt", "log", "csv", "tsv", "json", "xml",
  "yaml", "yml", "toml", "ini", "cfg", "srt", "vtt", "tex"
];

const EDITABLE_TEXT_EXTS = new Set([
  "txt", "log", "csv", "tsv", "json", "xml",
  "yaml", "yml", "toml", "ini", "cfg", "srt", "vtt", "tex"
]);

const MONOSPACE_EXTS = new Set([
  "log", "json", "xml", "yaml", "yml", "toml", "ini", "cfg", "tex"
]);

/* -------------------- Binary & ZIP Helpers -------------------- */

function readU16(bytes, off) {
  return bytes[off] | (bytes[off + 1] << 8);
}

function readU16BE(bytes, off) {
  return (bytes[off] << 8) | bytes[off + 1];
}

function readU32(bytes, off) {
  return (bytes[off] | (bytes[off + 1] << 8) | (bytes[off + 2] << 16) | (bytes[off + 3] << 24)) >>> 0;
}

function readU32BE(bytes, off) {
  return ((bytes[off] << 24) | (bytes[off + 1] << 16) | (bytes[off + 2] << 8) | bytes[off + 3]) >>> 0;
}

function decodeUtf8(bytes) {
  return new TextDecoder("utf-8", { fatal: false }).decode(bytes);
}

function decodeCp1251(bytes) {
  return new TextDecoder("windows-1251", { fatal: false }).decode(bytes);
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

function isImageName(name) {
  return /\.(jpe?g|png|gif|webp|bmp)$/i.test(name || "");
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

function formatBytes(n) {
  if (!n || n < 1024) return (n || 0) + " B";
  if (n < 1024 * 1024) return (n / 1024).toFixed(1) + " KB";
  return (n / (1024 * 1024)).toFixed(1) + " MB";
}

/* -------------------- XHTML & Format Parsers -------------------- */

function parseXml(str) {
  return new DOMParser().parseFromString(str, "application/xml");
}

function parseXhtmlDocument(rawText) {
  const parser = new DOMParser();
  const cleanedXml = String(rawText || "").replace(/^\uFEFF/, "");

  try {
    const xdoc = parser.parseFromString(cleanedXml, "application/xhtml+xml");
    if (!xdoc.querySelector("parsererror")) {
      const body = xdoc.getElementsByTagName("body")[0];
      if (body) return body;
    }
  } catch (_) {}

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
  if (enc.includes("1251") || enc.includes("cp1251")) return decodeCp1251(bytes);
  return decodeUtf8(bytes);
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
      chapters.push({ label: t || ("Раздел " + (idx + 1)), html: renderFb2Node(sec, binaries) });
    });
  } else if (body) {
    chapters.push({ label: title || "Книга", html: renderFb2Node(body, binaries) });
  }

  return { kind: "fb2", title, author, chapters, coverBytes, coverExt };
}

/* PalmDOC LZ77 decompressor for uncompressed/PalmDOC MOBI & AZW files */
function palmDocDecompress(src) {
  const out = [];
  let i = 0;
  while (i < src.length) {
    const c = src[i++];
    if (c === 0x00 || (c >= 0x09 && c <= 0x7f)) {
      out.push(c);
    } else if (c >= 0x01 && c <= 0x08) {
      for (let j = 0; j < c && i < src.length; j++) out.push(src[i++]);
    } else if (c >= 0x80 && c <= 0xbf) {
      if (i >= src.length) break;
      const next = src[i++];
      const combined = (c << 8) | next;
      const dist = (combined >> 3) & 0x07ff;
      const len = (combined & 0x07) + 3;
      for (let j = 0; j < len; j++) {
        const idx = out.length - dist;
        out.push(idx >= 0 ? out[idx] : 0x20);
      }
    } else {
      out.push(0x20);
      out.push(c ^ 0x80);
    }
  }
  return new Uint8Array(out);
}

function parseMobi(bytes) {
  if (bytes.length < 86) throw new Error("Файл слишком мал для MOBI/AZW");
  const numRecords = readU16BE(bytes, 76);
  if (numRecords < 2 || 78 + numRecords * 8 > bytes.length) {
    throw new Error("Повреждённая таблица записей PalmDB");
  }
  const offsets = [];
  for (let i = 0; i < numRecords; i++) {
    offsets.push(readU32BE(bytes, 78 + i * 8));
  }
  const rec0Start = offsets[0];
  const rec0End = offsets[1] || bytes.length;
  const rec0 = bytes.subarray(rec0Start, rec0End);
  if (rec0.length < 16) throw new Error("Отсутствует заголовок PalmDOC");

  const compression = readU16BE(rec0, 0);
  const textRecCount = readU16BE(rec0, 8);
  const encryption = readU16BE(rec0, 12);
  if (encryption !== 0) {
    throw new Error("Этот файл MOBI/AZW защищён DRM — открой его в системной читалке (Calibre / Kindle).");
  }
  if (compression !== 1 && compression !== 2) {
    throw new Error("Сжатие HUFF/CDIC пока не поддерживается — используй кнопку «Открыть в системе».");
  }

  let encoding = 65001;
  let title = "";
  if (rec0.length >= 100 && decodeUtf8(rec0.subarray(16, 20)) === "MOBI") {
    encoding = readU32BE(rec0, 28) || 65001;
    const fullNameOff = readU32BE(rec0, 84);
    const fullNameLen = readU32BE(rec0, 88);
    if (fullNameOff > 0 && fullNameLen > 0 && fullNameOff + fullNameLen <= rec0.length) {
      title = decodeUtf8(rec0.subarray(fullNameOff, fullNameOff + fullNameLen)).trim();
    }
  }

  const chunks = [];
  let totalLen = 0;
  const limit = Math.min(textRecCount, numRecords - 1);
  for (let r = 1; r <= limit; r++) {
    const start = offsets[r];
    const end = r + 1 < offsets.length ? offsets[r + 1] : bytes.length;
    if (start >= end || start >= bytes.length) continue;
    let slice = bytes.subarray(start, Math.min(end, bytes.length));
    if (compression === 2) slice = palmDocDecompress(slice);
    chunks.push(slice);
    totalLen += slice.length;
  }

  const combined = new Uint8Array(totalLen);
  let p = 0;
  for (const ch of chunks) {
    combined.set(ch, p);
    p += ch.length;
  }
  const rawText = encoding === 1251
    ? decodeCp1251(combined)
    : encoding === 1252
      ? new TextDecoder("windows-1252", { fatal: false }).decode(combined)
      : decodeUtf8(combined);

  const parts = rawText.split(/<mbp:pagebreak\s*\/?>/i).filter((s) => s.trim().length > 0);
  const chapters = [];
  if (parts.length <= 1) {
    const body = parseXhtmlDocument(rawText);
    sanitizeChapterFragment(body);
    chapters.push({ label: title || "Книга", html: body.innerHTML });
  } else {
    parts.slice(0, 120).forEach((part, idx) => {
      const body = parseXhtmlDocument(part);
      sanitizeChapterFragment(body);
      const heading = body.querySelector("h1, h2, h3");
      const label = normalizeChapterLabel(heading ? heading.textContent : "") || ("Раздел " + (idx + 1));
      if (body.textContent.trim().length > 0) {
        chapters.push({ label, html: body.innerHTML });
      }
    });
  }
  return { kind: "mobi", title, author: "", chapters: chapters.length ? chapters : [{ label: "Книга", html: "<p>(Пусто)</p>" }] };
}

async function parseDocx(bytes) {
  const zip = parseZipDirectory(bytes);
  const docEntry = findZipEntryCI(zip, "word/document.xml");
  if (!docEntry) throw new Error("Missing word/document.xml in DOCX");

  const relMap = new Map();
  const relsEntry = findZipEntryCI(zip, "word/_rels/document.xml.rels");
  if (relsEntry) {
    try {
      const relXml = parseXml(decodeUtf8(await extractZipEntry(zip, relsEntry)));
      relXml.querySelectorAll("Relationship").forEach((r) => {
        const id = r.getAttribute("Id");
        const target = r.getAttribute("Target");
        if (id && target) relMap.set(id, resolveRelPath("word/document.xml", target));
      });
    } catch (_) {}
  }

  const xml = parseXml(decodeUtf8(await extractZipEntry(zip, docEntry)));
  const parts = [];
  const body = xml.getElementsByTagName("w:body")[0] || xml.documentElement;
  for (const child of Array.from(body.children)) {
    const tag = child.tagName.toLowerCase();
    if (tag === "w:tbl") {
      let tbl = '<div class="sr-table-wrap"><table class="sr-table">';
      for (const tr of Array.from(child.getElementsByTagName("w:tr"))) {
        tbl += "<tr>";
        for (const tc of Array.from(tr.getElementsByTagName("w:tc"))) {
          const cellText = Array.from(tc.getElementsByTagName("w:t")).map((t) => t.textContent || "").join("");
          tbl += "<td>" + escapeHtml(cellText) + "</td>";
        }
        tbl += "</tr>";
      }
      tbl += "</table></div>";
      parts.push(tbl);
    } else if (tag === "w:p") {
      const styleEl = child.getElementsByTagName("w:pStyle")[0];
      const styleVal = styleEl ? (styleEl.getAttribute("w:val") || "") : "";
      let lineHtml = "";
      for (const run of Array.from(child.getElementsByTagName("w:r"))) {
        const rPr = run.getElementsByTagName("w:rPr")[0];
        const isBold = rPr && rPr.getElementsByTagName("w:b").length > 0;
        const isItalic = rPr && rPr.getElementsByTagName("w:i").length > 0;
        const blips = Array.from(run.getElementsByTagName("a:blip"));
        for (const blip of blips) {
          const rid = blip.getAttribute("r:embed");
          if (rid && relMap.has(rid)) {
            lineHtml += '<img data-zip-src="' + escapeHtml(relMap.get(rid)) + '" alt=""/>';
          }
        }
        const texts = Array.from(run.getElementsByTagName("w:t")).map((t) => t.textContent || "").join("");
        if (texts) {
          let seg = escapeHtml(texts);
          if (isBold) seg = "<strong>" + seg + "</strong>";
          if (isItalic) seg = "<em>" + seg + "</em>";
          lineHtml += seg;
        }
      }
      if (!lineHtml.trim()) continue;
      if (/^Heading1/i.test(styleVal) || /^Title/i.test(styleVal)) parts.push("<h1>" + lineHtml + "</h1>");
      else if (/^Heading2/i.test(styleVal)) parts.push("<h2>" + lineHtml + "</h2>");
      else if (/^Heading3/i.test(styleVal)) parts.push("<h3>" + lineHtml + "</h3>");
      else parts.push("<p>" + lineHtml + "</p>");
    }
  }
  return {
    kind: "docx",
    title: "",
    author: "",
    zip,
    chapters: [{ label: "Документ", html: parts.join("\n") || "<p>(Пустой документ)</p>" }],
  };
}

async function parseOdt(bytes) {
  const zip = parseZipDirectory(bytes);
  const entry = findZipEntryCI(zip, "content.xml");
  if (!entry) throw new Error("Missing content.xml in ODT");
  const xml = parseXml(decodeUtf8(await extractZipEntry(zip, entry)));
  const parts = [];
  Array.from(xml.getElementsByTagName("*")).forEach((el) => {
    const tag = el.tagName.toLowerCase();
    if (tag === "text:h") {
      const txt = (el.textContent || "").trim();
      if (txt) parts.push("<h2>" + escapeHtml(txt) + "</h2>");
    } else if (tag === "text:p") {
      const txt = (el.textContent || "").trim();
      if (txt) parts.push("<p>" + escapeHtml(txt) + "</p>");
    }
  });
  return { kind: "odt", title: "", author: "", chapters: [{ label: "Документ ODT", html: parts.join("\n") || "<p>(Пусто)</p>" }] };
}

function parseRtfToText(bytes) {
  const raw = new TextDecoder("latin1", { fatal: false }).decode(bytes);
  const out = [];
  let cpBuf = [];
  let depth = 0;
  let skipDepth = -1;
  const flushCp = () => {
    if (cpBuf.length > 0) {
      out.push(decodeCp1251(new Uint8Array(cpBuf)));
      cpBuf = [];
    }
  };
  let i = 0;
  while (i < raw.length) {
    const ch = raw[i];
    if (ch === "{") {
      flushCp();
      depth++;
      i++;
      if (skipDepth < 0) {
        const ahead = raw.slice(i, i + 18).toLowerCase();
        if (/^\\(fonttbl|colortbl|stylesheet|info|pict|\*)/.test(ahead)) skipDepth = depth;
      }
    } else if (ch === "}") {
      flushCp();
      if (depth === skipDepth) skipDepth = -1;
      depth = Math.max(0, depth - 1);
      i++;
    } else if (ch === "\\") {
      i++;
      if (i >= raw.length) break;
      const nx = raw[i];
      if (skipDepth >= 0) { i++; continue; }
      if (nx === "'" && i + 2 < raw.length) {
        const val = parseInt(raw.slice(i + 1, i + 3), 16);
        if (!Number.isNaN(val)) cpBuf.push(val);
        i += 3;
      } else if (nx === "\\" || nx === "{" || nx === "}") {
        flushCp();
        out.push(nx);
        i++;
      } else if (nx === "\n" || nx === "\r") {
        flushCp();
        out.push("\n");
        i++;
      } else if (/[a-zA-Z]/.test(nx)) {
        flushCp();
        const s = i;
        while (i < raw.length && /[a-zA-Z]/.test(raw[i])) i++;
        const word = raw.slice(s, i);
        const ns = i;
        if (raw[i] === "-") i++;
        while (i < raw.length && /[0-9]/.test(raw[i])) i++;
        const num = raw.slice(ns, i);
        if (raw[i] === " ") i++;
        if (word === "par" || word === "line") out.push("\n");
        else if (word === "tab") out.push("  ");
        else if (word === "u") {
          let code = parseInt(num, 10);
          if (!Number.isNaN(code)) {
            if (code < 0) code += 65536;
            out.push(String.fromCharCode(code));
          }
          if (raw[i] === "?") i++;
        }
      } else {
        i++;
      }
    } else if (ch === "\r" || ch === "\n") {
      i++;
    } else {
      if (skipDepth < 0) {
        flushCp();
        out.push(ch);
      }
      i++;
    }
  }
  flushCp();
  return out.join("");
}

function parseRtf(bytes) {
  const txt = parseRtfToText(bytes);
  const paras = txt.split(/\n+/).map((l) => l.trim()).filter(Boolean);
  const html = paras.map((p) => "<p>" + escapeHtml(p) + "</p>").join("\n");
  return { kind: "rtf", title: "", author: "", chapters: [{ label: "Документ RTF", html: html || "<p>(Пусто)</p>" }] };
}

function parseCbz(zip) {
  const names = Array.from(zip.entries.keys())
    .filter(isImageName)
    .sort((a, b) => a.localeCompare(b, undefined, { numeric: true, sensitivity: "base" }));
  return { kind: "cbz", title: "", author: "", zip, images: names, chapters: [{ label: "Комикс (" + names.length + " стр.)" }] };
}

function renderCsvTable(text, delim) {
  const lines = text.split(/\r?\n/).filter((l) => l.trim().length > 0).slice(0, 500);
  if (lines.length === 0) return "<p>(Пустой файл)</p>";
  const parseRow = (line) => {
    const cells = [];
    let cur = "";
    let inQ = false;
    for (let i = 0; i < line.length; i++) {
      const ch = line[i];
      if (ch === '"') {
        if (inQ && line[i + 1] === '"') { cur += '"'; i++; }
        else inQ = !inQ;
      } else if (ch === delim && !inQ) {
        cells.push(cur);
        cur = "";
      } else {
        cur += ch;
      }
    }
    cells.push(cur);
    return cells;
  };
  const header = parseRow(lines[0]);
  let html = '<div class="sr-table-wrap"><table class="sr-table"><thead><tr>';
  for (const h of header) html += "<th>" + escapeHtml(h) + "</th>";
  html += "</tr></thead><tbody>";
  for (let i = 1; i < lines.length; i++) {
    html += "<tr>";
    for (const c of parseRow(lines[i])) html += "<td>" + escapeHtml(c) + "</td>";
    html += "</tr>";
  }
  html += "</tbody></table></div>";
  return html;
}

/* -------------------- Highlight -> Main Card Sync -------------------- */

function findLinkedCardFile(app, bookFile) {
  const mdFiles = app.vault.getMarkdownFiles();
  const bookPathLower = bookFile.path.toLowerCase();
  const bookNameLower = bookFile.name.toLowerCase();

  // 1. Exact frontmatter `file:` match.
  for (const md of mdFiles) {
    const cache = app.metadataCache.getFileCache(md);
    const fmFile = cache?.frontmatter?.file;
    if (typeof fmFile === "string") {
      const norm = fmFile.replace(/^\[\[/, "").replace(/\]\]$/, "").split("|")[0].trim().toLowerCase();
      if (norm === bookPathLower || norm.endsWith("/" + bookNameLower) || norm === bookNameLower) {
        return md;
      }
    }
  }
  // 2. Backlink via resolvedLinks.
  const links = app.metadataCache.resolvedLinks || {};
  for (const [srcPath, targets] of Object.entries(links)) {
    if (targets && targets[bookFile.path] && srcPath.toLowerCase().endsWith(".md")) {
      const af = app.vault.getAbstractFileByPath(srcPath);
      if (af && af.extension === "md") return af;
    }
  }
  // 3. Basename match.
  const baseLower = bookFile.basename.toLowerCase();
  for (const md of mdFiles) {
    if (md.basename.toLowerCase() === baseLower) return md;
  }
  return null;
}

function buildHighlightCallout(hl) {
  const dateStr = (hl.createdAt || new Date().toISOString()).slice(0, 10);
  const headLabel = (hl.chapterLabel ? (hl.chapterLabel + " · ") : "") + dateStr;
  const quoteLines = String(hl.quote || "").trim().split(/\r?\n/).map((l) => "> " + l).join("\n");
  let block = "> [!note] " + headLabel + "\n" + quoteLines;
  if (hl.note && hl.note.trim()) {
    const noteLines = hl.note.trim().split(/\r?\n/).map((l, idx) => idx === 0 ? "> **Заметка:** " + l : "> " + l).join("\n");
    block += "\n>\n" + noteLines;
  }
  return block;
}

function appendHighlightSection(markdown, calloutBlock) {
  const isEn = markdown.includes("> [!info] Card") && !markdown.includes("> [!info] Карточка");
  const heading = isEn ? "## Highlights & Notes" : "## Цитаты и заметки";
  const norm = markdown.replace(/\r\n/g, "\n");

  const existingHeading = norm.includes("## Цитаты и заметки")
    ? "## Цитаты и заметки"
    : norm.includes("## Highlights & Notes")
      ? "## Highlights & Notes"
      : null;

  if (existingHeading) {
    const pos = norm.indexOf(existingHeading);
    const afterHead = pos + existingHeading.length;
    const rest = norm.slice(afterHead);
    const nextSec = rest.search(/\n(## |> \[!quote\]-)/);
    if (nextSec >= 0) {
      const before = norm.slice(0, afterHead + nextSec).trimEnd();
      const after = rest.slice(nextSec).trimStart();
      return before + "\n\n" + calloutBlock + "\n\n" + after;
    }
    return norm.trimEnd() + "\n\n" + calloutBlock + "\n";
  }

  // Insert right before `## Связанные заметки` / `## Related Notes` / `> [!quote]-`.
  const insertRe = /\n(## Связанные заметки|## Related Notes|> \[!quote\]-)/;
  const m = norm.match(insertRe);
  if (m && typeof m.index === "number") {
    const before = norm.slice(0, m.index).trimEnd();
    const after = norm.slice(m.index).trimStart();
    return before + "\n\n" + heading + "\n\n" + calloutBlock + "\n\n" + after;
  }
  return norm.trimEnd() + "\n\n" + heading + "\n\n" + calloutBlock + "\n";
}

function removeHighlightFromMarkdown(markdown, quote) {
  const norm = markdown.replace(/\r\n/g, "\n");
  const needle = String(quote || "").trim().slice(0, 60);
  if (!needle || !norm.includes(needle)) return null;
  const blocks = norm.split(/\n\n+/);
  const filtered = blocks.filter((b) => !(b.trimStart().startsWith("> [!note]") && b.includes(needle)));
  if (filtered.length === blocks.length) return null;
  return filtered.join("\n\n").trimEnd() + "\n";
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
    this.drawerTab = "toc";
    this.popoverOpen = false;
    this.searchOpen = false;
    this.txtContent = "";
    this.pendingSelectionText = "";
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
      try { URL.revokeObjectURL(u); } catch (_) {}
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
    this.drawerTab = "toc";
    this.contentEl.empty();
    this.contentEl.addClass("sr-root");

    const ext = file.extension.toLowerCase();
    const saved = this.plugin.getProgress(file.path);
    this.chapterIdx = saved ? saved.chapter || 0 : 0;

    try {
      if (EDITABLE_TEXT_EXTS.has(ext)) {
        this.txtContent = await this.app.vault.read(file);
        this.book = { kind: ext, title: file.basename, author: "", chapters: [{ label: file.basename }] };
      } else {
        const ab = await this.app.vault.adapter.readBinary(file.path);
        const bytes = new Uint8Array(ab);
        if (ext === "epub") this.book = await parseEpub(bytes);
        else if (ext === "fb2") this.book = parseFb2(bytes);
        else if (ext === "mobi" || ext === "azw" || ext === "prc") this.book = parseMobi(bytes);
        else if (ext === "docx") this.book = await parseDocx(bytes);
        else if (ext === "odt") this.book = await parseOdt(bytes);
        else if (ext === "rtf") this.book = parseRtf(bytes);
        else if (ext === "html" || ext === "htm") {
          const body = parseXhtmlDocument(decodeUtf8(bytes));
          sanitizeChapterFragment(body);
          this.book = { kind: "html", title: file.basename, author: "", chapters: [{ label: file.basename, html: body.innerHTML }] };
        } else if (ext === "cbz") {
          this.book = parseCbz(parseZipDirectory(bytes));
        } else if (ext === "zip") {
          const zip = parseZipDirectory(bytes);
          const keys = Array.from(zip.entries.keys());
          const fb2Entry = keys.find((k) => k.toLowerCase().endsWith(".fb2"));
          if (fb2Entry) {
            this.book = parseFb2(await extractZipEntry(zip, zip.entries.get(fb2Entry)));
          } else if (findZipEntryCI(zip, "META-INF/container.xml")) {
            this.book = await parseEpub(bytes);
          } else if (keys.filter(isImageName).length >= Math.max(2, keys.length / 2)) {
            this.book = parseCbz(zip);
          } else {
            const listHtml = '<ul class="sr-zip-list">' + keys.slice(0, 120).map((k) => {
              const e = zip.entries.get(k);
              return "<li><span>" + escapeHtml(k) + "</span><span>" + formatBytes(e.uncompSize) + "</span></li>";
            }).join("") + "</ul>";
            this.book = { kind: "zip", title: file.name, author: keys.length + " файлов в архиве", chapters: [{ label: "Содержимое архива", html: listHtml }] };
          }
        }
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
    this.tocVisible = this.book.chapters.length > 1 || this.plugin.getHighlights(file.path).length > 0;
    this.buildUi();
    await this.renderCurrentChapter(saved ? saved.scroll || 0 : 0, null);

    this.keyHandler = (ev) => {
      if (!this.contentEl.isShown()) return;
      if (ev.key === "Escape") {
        if (this.popoverOpen) this.togglePopover(false);
        if (this.searchOpen) this.toggleSearch(false);
        this.hideSelectionBar();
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
      if (this.popoverOpen && this.popoverEl && this.aaBtn) {
        if (!this.popoverEl.contains(ev.target) && !this.aaBtn.contains(ev.target)) {
          this.togglePopover(false);
        }
      }
      if (this.selBarEl && !this.selBarEl.hasClass("is-hidden") && !this.selBarEl.contains(ev.target)) {
        if (!ev.target.closest || !ev.target.closest("mark.sr-hl-saved")) {
          const sel = window.getSelection();
          if (!sel || !sel.toString().trim()) this.hideSelectionBar();
        }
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

    this.tocBtn = this.makeIconBtn(left, "panel-left", "Оглавление и заметки", () => {
      this.tocVisible = !this.tocVisible;
      this.tocBtn.toggleClass("is-active", this.tocVisible);
      this.tocEl.toggleClass("is-hidden", !this.tocVisible);
    });
    this.tocBtn.toggleClass("is-active", this.tocVisible);

    this.topTitleEl = left.createSpan({ cls: "sr-topbar-title" });
    this.topCounterEl = left.createSpan({ cls: "sr-topbar-counter" });

    const right = bar.createDiv({ cls: "sr-topbar-right" });

    this.searchInput = right.createEl("input", {
      cls: "sr-search-input is-hidden",
      type: "search",
      placeholder: "Поиск в главе…",
    });
    this.searchInput.addEventListener("input", () => this.highlightSearch(this.searchInput.value));

    this.searchBtn = this.makeIconBtn(right, "search", "Поиск", () => {
      this.toggleSearch(!this.searchOpen);
    });

    if (EDITABLE_TEXT_EXTS.has(this.book.kind)) {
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

    const progTrack = bar.createDiv({ cls: "sr-progress-track" });
    this.progressFillEl = progTrack.createDiv({ cls: "sr-progress-fill" });

    /* --- Aa Typography Popover --- */
    this.popoverEl = this.contentEl.createDiv({ cls: "sr-popover is-hidden" });
    this.buildTypographyPopover();

    /* --- Floating Selection / Highlight Bar --- */
    this.selBarEl = this.contentEl.createDiv({ cls: "sr-sel-bar is-hidden" });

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

    const tabSeg = tocHead.createDiv({ cls: "sr-seg" });
    this.tabTocBtn = tabSeg.createEl("button", { cls: "sr-seg-btn is-active", text: "Оглавление" });
    this.tabNotesBtn = tabSeg.createEl("button", { cls: "sr-seg-btn", text: "Заметки" });
    this.tabTocBtn.addEventListener("click", () => this.switchDrawerTab("toc"));
    this.tabNotesBtn.addEventListener("click", () => this.switchDrawerTab("notes"));

    this.tocListEl = this.tocEl.createDiv({ cls: "sr-toc-list" });
    this.tocItems = this.book.chapters.map((ch, idx) => {
      const item = this.tocListEl.createDiv({ cls: "sr-toc-item", text: ch.label });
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

    this.notesListEl = this.tocEl.createDiv({ cls: "sr-notes-list is-hidden" });
    this.renderNotesSidebar();

    this.stageEl = body.createDiv({ cls: "sr-stage" });
    let scrollTimer = null;
    this.stageEl.addEventListener("scroll", () => {
      this.hideSelectionBar();
      if (this.isEditingTxt || !this.file) return;
      if (scrollTimer) clearTimeout(scrollTimer);
      scrollTimer = setTimeout(() => {
        this.plugin.setProgress(this.file.path, this.chapterIdx, this.stageEl.scrollTop);
      }, 450);
    });

    // Show floating Highlight / Note toolbar when selecting text inside the book.
    this.stageEl.addEventListener("mouseup", () => {
      setTimeout(() => this.handleSelectionChange(), 10);
    });
  }

  switchDrawerTab(tab) {
    this.drawerTab = tab;
    const isToc = tab === "toc";
    this.tabTocBtn.toggleClass("is-active", isToc);
    this.tabNotesBtn.toggleClass("is-active", !isToc);
    this.tocListEl.toggleClass("is-hidden", !isToc);
    this.notesListEl.toggleClass("is-hidden", isToc);
    if (!isToc) this.renderNotesSidebar();
  }

  renderNotesSidebar() {
    if (!this.notesListEl || !this.file) return;
    const highlights = this.plugin.getHighlights(this.file.path);
    this.tabNotesBtn.setText(highlights.length > 0 ? ("Заметки (" + highlights.length + ")") : "Заметки");
    this.notesListEl.empty();

    const openCardBtn = this.notesListEl.createEl("button", { cls: "sr-open-article-btn" });
    setIcon(openCardBtn.createSpan(), "file-text");
    openCardBtn.createSpan({ text: "Открыть статью" });
    openCardBtn.addEventListener("click", () => this.openLinkedCard());

    if (highlights.length === 0) {
      const hint = this.notesListEl.createDiv({ cls: "sr-lib-hint" });
      hint.style.padding = "14px 4px";
      hint.setText("Выдели любой фрагмент текста в книге, чтобы сохранить цитату или памятку — она сразу появится в основной статье произведения.");
      return;
    }

    for (const hl of highlights) {
      const card = this.notesListEl.createDiv({ cls: "sr-note-card" });
      card.createDiv({ cls: "sr-note-quote", text: "«" + hl.quote + "»" });
      if (hl.note) card.createDiv({ cls: "sr-note-body", text: hl.note });
      const meta = card.createDiv({ cls: "sr-note-meta" });
      meta.createSpan({ text: (hl.chapterLabel || "").slice(0, 26) });
      const delBtn = meta.createEl("button", { cls: "sr-note-action", text: "Удалить" });
      delBtn.addEventListener("click", async (ev) => {
        ev.stopPropagation();
        await this.deleteHighlight(hl);
      });
      card.addEventListener("click", async () => {
        if (hl.chapterIdx !== this.chapterIdx) {
          await this.goChapter(hl.chapterIdx || 0);
        }
        requestAnimationFrame(() => {
          const mark = this.articleEl?.querySelector('mark.sr-hl-saved[data-hl-id="' + CSS.escape(hl.id) + '"]');
          if (mark) mark.scrollIntoView({ behavior: "smooth", block: "center" });
        });
      });
    }
  }

  handleSelectionChange() {
    if (this.isEditingTxt || !this.articleEl) return;
    const sel = window.getSelection();
    if (!sel || sel.isCollapsed) return;
    const text = sel.toString().replace(/\s+/g, " ").trim();
    if (text.length < 3) return;
    if (!this.articleEl.contains(sel.anchorNode) && !this.articleEl.contains(sel.focusNode)) return;

    const range = sel.getRangeAt(0);
    const rect = range.getBoundingClientRect();
    const rootRect = this.contentEl.getBoundingClientRect();
    this.pendingSelectionText = text;
    this.showSelectionActionBar(rect.left - rootRect.left, rect.top - rootRect.top, rect.width);
  }

  positionPopover(relX, relY, width) {
    const barW = 290;
    const maxLeft = Math.max(12, this.contentEl.clientWidth - barW - 12);
    const left = Math.max(12, Math.min(maxLeft, relX + (width / 2) - 100));
    const top = relY > 70 ? (relY - 52) : (relY + 34);
    this.selBarEl.style.left = left + "px";
    this.selBarEl.style.top = Math.max(50, top) + "px";
  }

  showSelectionActionBar(relX, relY, width) {
    this.selBarEl.empty();
    this.selBarEl.removeClass("is-hidden");
    const actions = this.selBarEl.createDiv({ cls: "sr-sel-actions" });

    const hlBtn = actions.createEl("button", { cls: "sr-sel-btn" });
    setIcon(hlBtn.createSpan(), "highlighter");
    hlBtn.createSpan({ text: "Выделить" });
    hlBtn.addEventListener("click", async () => {
      const q = this.pendingSelectionText;
      this.hideSelectionBar();
      window.getSelection()?.removeAllRanges();
      await this.saveHighlight(q, "");
    });

    const noteBtn = actions.createEl("button", { cls: "sr-sel-btn is-primary" });
    setIcon(noteBtn.createSpan(), "message-square-plus");
    noteBtn.createSpan({ text: "Заметка" });
    noteBtn.addEventListener("click", () => {
      this.expandNoteInput(relX, relY, width);
    });

    this.positionPopover(relX, relY, width);
  }

  expandNoteInput(relX, relY, width) {
    this.selBarEl.empty();
    const ta = this.selBarEl.createEl("textarea", {
      cls: "sr-sel-note-input",
      placeholder: "Памятка или мысль к этой цитате…",
    });
    const actions = this.selBarEl.createDiv({ cls: "sr-sel-actions" });
    const saveBtn = actions.createEl("button", { cls: "sr-sel-btn is-primary", text: "Сохранить в статью" });
    const cancelBtn = actions.createEl("button", { cls: "sr-sel-btn", text: "Отмена" });

    const commit = async () => {
      const q = this.pendingSelectionText;
      const n = ta.value.trim();
      this.hideSelectionBar();
      window.getSelection()?.removeAllRanges();
      await this.saveHighlight(q, n);
    };

    saveBtn.addEventListener("click", commit);
    cancelBtn.addEventListener("click", () => this.hideSelectionBar());
    ta.addEventListener("keydown", (ev) => {
      if ((ev.ctrlKey || ev.metaKey) && ev.key === "Enter") {
        ev.preventDefault();
        commit();
      }
    });
    this.positionPopover(relX, relY, width);
    ta.focus();
  }

  showExistingHighlightPopover(hl, targetEl) {
    const rect = targetEl.getBoundingClientRect();
    const rootRect = this.contentEl.getBoundingClientRect();
    this.selBarEl.empty();
    this.selBarEl.removeClass("is-hidden");
    this.selBarEl.createDiv({ cls: "sr-sel-view-quote", text: "«" + hl.quote + "»" });
    if (hl.note) this.selBarEl.createDiv({ cls: "sr-sel-view-note", text: hl.note });
    const actions = this.selBarEl.createDiv({ cls: "sr-sel-actions" });
    const openBtn = actions.createEl("button", { cls: "sr-sel-btn is-primary", text: "В статью" });
    const delBtn = actions.createEl("button", { cls: "sr-sel-btn", text: "Удалить" });
    openBtn.addEventListener("click", () => {
      this.hideSelectionBar();
      this.openLinkedCard();
    });
    delBtn.addEventListener("click", async () => {
      this.hideSelectionBar();
      await this.deleteHighlight(hl);
    });
    this.positionPopover(rect.left - rootRect.left, rect.top - rootRect.top, rect.width);
  }

  hideSelectionBar() {
    if (this.selBarEl) this.selBarEl.addClass("is-hidden");
  }

  async saveHighlight(quote, note) {
    if (!this.file || !quote) return;
    const ch = this.book.chapters[this.chapterIdx];
    const hl = {
      id: "hl-" + Math.random().toString(16).slice(2, 10),
      chapterIdx: this.chapterIdx,
      chapterLabel: ch ? ch.label : this.book.title,
      quote,
      note: note || "",
      createdAt: new Date().toISOString(),
    };
    this.plugin.addHighlight(this.file.path, hl);
    this.renderNotesSidebar();
    this.applySavedHighlights();
    await this.syncHighlightToCard(hl);
  }

  async deleteHighlight(hl) {
    if (!this.file) return;
    this.plugin.removeHighlight(this.file.path, hl.id);
    this.renderNotesSidebar();
    // Clear mark visually and re-apply remaining highlights.
    if (this.articleEl) {
      this.articleEl.querySelectorAll('mark.sr-hl-saved[data-hl-id="' + CSS.escape(hl.id) + '"]').forEach((m) => {
        const parent = m.parentNode;
        parent.replaceChild(document.createTextNode(m.textContent || ""), m);
        parent.normalize();
      });
    }
    const card = findLinkedCardFile(this.app, this.file);
    if (card) {
      const content = await this.app.vault.read(card);
      const updated = removeHighlightFromMarkdown(content, hl.quote);
      if (updated) await this.app.vault.modify(card, updated);
    }
    new Notice("Цитата удалена");
  }

  async syncHighlightToCard(hl) {
    let card = findLinkedCardFile(this.app, this.file);
    if (!card) {
      const adapter = this.app.vault.adapter;
      if (!(await adapter.exists("Книги"))) await adapter.mkdir("Книги");
      const title = this.book.title || this.file.basename;
      const stem = sanitizeFilename(title);
      let path = "Книги/" + stem + ".md";
      let n = 2;
      while (await adapter.exists(path)) { path = "Книги/" + stem + " (" + n + ").md"; n++; }
      const today = new Date().toISOString().slice(0, 10);
      const md =
        '---\nid: "' + Math.random().toString(16).slice(2, 10) + '"\n' +
        'title: "' + title.replace(/"/g, '\\"') + '"\n' +
        'shelf: "Книги"\ntype: "book"\nstatus: "хочу прочитать"\n' +
        "created: " + today + '\nsource_url: ""\ncover: ""\n' +
        'file: "' + this.file.path + '"\ntags: []\naliases: []\n---\n\n' +
        "# " + title + "\n\n> [!info] Карточка\n> - **Полка:** Книги\n> - **Файл:** [[" + this.file.path + "]]\n\n";
      card = await this.app.vault.create(path, md);
    }
    const existing = await this.app.vault.read(card);
    const updated = appendHighlightSection(existing, buildHighlightCallout(hl));
    await this.app.vault.modify(card, updated);
    new Notice("Цитата добавлена в «" + card.basename + "»");
  }

  async openLinkedCard() {
    if (!this.file) return;
    const card = findLinkedCardFile(this.app, this.file);
    if (!card) {
      new Notice("Связанная статья ещё не создана — выдели цитату, и она появится автоматически.");
      return;
    }
    await this.app.workspace.getLeaf("tab").openFile(card);
  }

  applySavedHighlights() {
    if (!this.articleEl || !this.file) return;
    const list = this.plugin.getHighlights(this.file.path).filter((h) => (h.chapterIdx || 0) === this.chapterIdx);
    for (const hl of list) {
      if (this.articleEl.querySelector('mark.sr-hl-saved[data-hl-id="' + CSS.escape(hl.id) + '"]')) continue;
      const needle = String(hl.quote || "").trim().slice(0, 64).toLowerCase();
      if (needle.length < 3) continue;
      const walker = document.createTreeWalker(this.articleEl, NodeFilter.SHOW_TEXT);
      let node;
      while ((node = walker.nextNode())) {
        if (!node.nodeValue || node.parentElement?.tagName === "MARK") continue;
        const lower = node.nodeValue.toLowerCase();
        const idx = lower.indexOf(needle);
        if (idx >= 0) {
          const matchLen = Math.min(hl.quote.length, node.nodeValue.length - idx);
          const before = document.createTextNode(node.nodeValue.slice(0, idx));
          const mark = document.createElement("mark");
          mark.className = "sr-hl-saved" + (hl.note ? " has-note" : "");
          mark.setAttribute("data-hl-id", hl.id);
          mark.textContent = node.nodeValue.slice(idx, idx + matchLen);
          mark.addEventListener("click", (ev) => {
            ev.stopPropagation();
            this.showExistingHighlightPopover(hl, mark);
          });
          const after = document.createTextNode(node.nodeValue.slice(idx + matchLen));
          const parent = node.parentNode;
          parent.insertBefore(before, node);
          parent.insertBefore(mark, node);
          parent.insertBefore(after, node);
          parent.removeChild(node);
          break;
        }
      }
    }
  }

  buildTypographyPopover() {
    this.popoverEl.empty();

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
    serifBtn.addEventListener("click", () => { this.plugin.data.fontFamily = "serif"; this.plugin.saveSettings(); syncFont(); });
    sansBtn.addEventListener("click", () => { this.plugin.data.fontFamily = "sans"; this.plugin.saveSettings(); syncFont(); });
    syncFont();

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
    minusBtn.addEventListener("click", () => { this.plugin.data.fontSize = Math.max(14, (this.plugin.data.fontSize || 19) - 1); this.plugin.saveSettings(); syncSize(); });
    plusBtn.addEventListener("click", () => { this.plugin.data.fontSize = Math.min(28, (this.plugin.data.fontSize || 19) + 1); this.plugin.saveSettings(); syncSize(); });
    syncSize();

    const widthRow = this.popoverEl.createDiv({ cls: "sr-pop-row" });
    widthRow.createDiv({ cls: "sr-pop-label", text: "Ширина" });
    const widthSeg = widthRow.createDiv({ cls: "sr-seg" });
    const widthBtns = [
      { key: "narrow", label: "Узкая" },
      { key: "normal", label: "Средняя" },
      { key: "wide", label: "Широкая" },
    ].map((opt) => {
      const b = widthSeg.createEl("button", { cls: "sr-seg-btn", text: opt.label });
      b.addEventListener("click", () => { this.plugin.data.width = opt.key; this.plugin.saveSettings(); syncWidth(); });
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
    if (open) { this.searchInput.focus(); this.searchInput.select(); }
    else { this.searchInput.value = ""; this.highlightSearch(""); }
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

  highlightSearch(query) {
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
      const idx = text.toLowerCase().indexOf(lowerQ);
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

  async resolveZipImages(container, baseHref, isCoverChapter) {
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

    const imgs = Array.from(container.querySelectorAll("img"));
    for (const img of imgs) {
      const zipSrc = img.getAttribute("data-zip-src");
      const src = zipSrc || img.getAttribute("src") || "";
      if (!src || /^(https?:|data:|blob:)/i.test(src)) continue;
      const resolved = zipSrc ? src : resolveRelPath(baseHref, src);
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
          const el = container.querySelector('[id="' + CSS.escape(rawHref.slice(1)) + '"]');
          if (el) el.scrollIntoView({ behavior: "smooth", block: "start" });
          return;
        }
        const [filePart, anchor] = rawHref.split("#");
        const resolved = resolveRelPath(baseHref, filePart).toLowerCase();
        if (this.book.hrefToChapterIdx && this.book.hrefToChapterIdx.has(resolved)) {
          this.goChapter(this.book.hrefToChapterIdx.get(resolved), anchor || null);
        }
      });
    });
  }

  async renderCurrentChapter(restoreScroll, anchorId) {
    this.hideSelectionBar();
    this.revokeUrls();
    this.stageEl.empty();

    const ch = this.book.chapters[this.chapterIdx];
    const total = this.book.chapters.length;
    if (this.topTitleEl) this.topTitleEl.setText(ch ? ch.label : (this.book.title || ""));
    if (this.topCounterEl) this.topCounterEl.setText(total > 1 ? ((this.chapterIdx + 1) + " / " + total) : "");
    if (this.progressFillEl) {
      this.progressFillEl.style.width = (total > 1 ? Math.round(((this.chapterIdx + 1) / total) * 100) : 100) + "%";
    }
    if (this.tocItems) {
      this.tocItems.forEach((el, i) => {
        el.toggleClass("is-active", i === this.chapterIdx);
        if (i === this.chapterIdx) el.scrollIntoView({ block: "nearest" });
      });
    }

    if (EDITABLE_TEXT_EXTS.has(this.book.kind) && this.isEditingTxt) {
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

    if (this.book.kind === "csv" || this.book.kind === "tsv") {
      const meta = this.articleEl.createDiv({ cls: "sr-book-meta" });
      meta.createEl("h1", { text: this.book.title });
      const wrap = this.articleEl.createDiv();
      wrap.innerHTML = renderCsvTable(this.txtContent, this.book.kind === "tsv" ? "\t" : ",");
    } else if (MONOSPACE_EXTS.has(this.book.kind)) {
      const meta = this.articleEl.createDiv({ cls: "sr-book-meta" });
      meta.createEl("h1", { text: this.book.title });
      this.articleEl.createEl("pre", { cls: "sr-pre", text: this.txtContent });
    } else if (EDITABLE_TEXT_EXTS.has(this.book.kind)) {
      const meta = this.articleEl.createDiv({ cls: "sr-book-meta" });
      meta.createEl("h1", { text: this.book.title || "Документ" });
      for (const p of this.txtContent.split(/\r?\n\r?\n/)) {
        const trimmed = p.trim();
        if (trimmed) this.articleEl.createEl("p", { text: trimmed });
      }
    } else if (this.book.kind === "cbz") {
      const meta = this.articleEl.createDiv({ cls: "sr-book-meta" });
      meta.createEl("h1", { text: this.file ? this.file.basename : "Комикс" });
      meta.createEl("p", { text: this.book.images.length + " стр." });
      for (const name of this.book.images) {
        const entry = this.book.zip.entries.get(name);
        if (!entry) continue;
        try {
          const imgBytes = await extractZipEntry(this.book.zip, entry);
          const url = URL.createObjectURL(new Blob([imgBytes], { type: mimeFromName(name) }));
          this.objectUrls.push(url);
          const img = this.articleEl.createEl("img", { cls: "sr-cbz-page" });
          img.setAttribute("src", url);
          img.setAttribute("loading", "lazy");
        } catch (_) {}
      }
    } else if (this.book.kind === "epub") {
      let renderedAny = false;
      for (const href of (ch.hrefs || [])) {
        const entry = findZipEntryCI(this.book.zip, href);
        if (!entry) continue;
        const body = parseXhtmlDocument(decodeUtf8(await extractZipEntry(this.book.zip, entry)));
        if (!body) continue;
        sanitizeChapterFragment(body);
        const chunkWrap = this.articleEl.createDiv();
        chunkWrap.innerHTML = body.innerHTML;
        await this.resolveZipImages(chunkWrap, href, !!ch.isCover);
        this.wireInternalLinks(chunkWrap, href);
        renderedAny = renderedAny || chunkWrap.textContent.trim().length > 0 || chunkWrap.querySelector("img") !== null;
      }
      if (!renderedAny) {
        this.articleEl.createDiv({ cls: "sr-empty-state", text: "Эта страница пуста в файле EPUB." });
      }
    } else {
      if (this.chapterIdx === 0 && (this.book.title || this.book.author)) {
        const meta = this.articleEl.createDiv({ cls: "sr-book-meta" });
        if (this.book.title) meta.createEl("h1", { text: this.book.title });
        if (this.book.author) meta.createEl("p", { text: this.book.author });
      }
      const wrapper = this.articleEl.createDiv();
      wrapper.innerHTML = ch.html || "";
      if (this.book.kind === "docx" && this.book.zip) {
        await this.resolveZipImages(wrapper, "word/document.xml", false);
      }
    }

    this.applySavedHighlights();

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
      requestAnimationFrame(() => { this.stageEl.scrollTop = restoreScroll; });
    } else {
      this.stageEl.scrollTop = 0;
    }

    if (this.searchOpen && this.searchInput && this.searchInput.value.trim().length >= 2) {
      this.highlightSearch(this.searchInput.value);
    }
  }
}

/* -------------------- Custom Book & Video Library API Connectors -------------------- */

function normalizeBaseUrl(raw) {
  return String(raw || "").trim().replace(/\/+$/, "");
}

function buildAuthHeaders(source) {
  const headers = {};
  if (!source) return headers;
  const user = String(source.username || "").trim();
  const pass = String(source.password || "");
  if (user) {
    try {
      const encoded = btoa(unescape(encodeURIComponent(user + ":" + pass)));
      headers["Authorization"] = "Basic " + encoded;
    } catch (_) {
      headers["Authorization"] = "Basic " + btoa(user + ":" + pass);
    }
  }
  const token = String(source.token || "").trim();
  if (token) {
    const colon = token.indexOf(":");
    if (colon > 0 && /^[A-Za-z0-9-]+$/.test(token.slice(0, colon).trim())) {
      headers[token.slice(0, colon).trim()] = token.slice(colon + 1).trim();
    } else if (!headers["Authorization"]) {
      headers["Authorization"] = /^bearer\s+/i.test(token) ? token : ("Bearer " + token);
    }
  }
  return headers;
}

function buildSearchUrl(templateUrl, query, defaultQueryParam) {
  const raw = String(templateUrl || "").trim();
  if (!raw) return "";
  const encoded = encodeURIComponent(String(query || "").trim());
  if (raw.includes("{query}")) return raw.replace(/\{query\}/g, encoded);
  if (raw.includes("{searchTerms}")) return raw.replace(/\{searchTerms\}/g, encoded);
  if (!defaultQueryParam || !encoded) return raw;
  return raw + (raw.includes("?") ? "&" : "?") + encodeURIComponent(defaultQueryParam) + "=" + encoded;
}

function resolveHttpUrl(baseUrl, href) {
  const raw = String(href || "").trim();
  if (!raw) return "";
  if (/^https?:\/\//i.test(raw)) return raw;
  try {
    return new URL(raw, baseUrl).toString();
  } catch (_) {
    return raw;
  }
}

function guessExtFromMimeOrUrl(mime, url) {
  const m = String(mime || "").toLowerCase();
  if (m.includes("epub")) return "epub";
  if (m.includes("fb2") || m.includes("fictionbook")) return "fb2";
  if (m.includes("pdf")) return "pdf";
  if (m.includes("mobi") || m.includes("x-mobipocket")) return "mobi";
  if (m.includes("cbz") || m.includes("comicbook+zip")) return "cbz";
  if (m.includes("text/plain")) return "txt";
  const u = String(url || "").split("?")[0].split("#")[0].toLowerCase();
  for (const ext of ["epub", "fb2.zip", "fb2", "pdf", "mobi", "azw", "cbz", "docx", "odt", "rtf", "txt"]) {
    if (u.endsWith("." + ext)) return ext;
  }
  return "epub";
}

function pickBestOpdsFormatRank(ext) {
  const ranks = { epub: 1, fb2: 2, "fb2.zip": 2, pdf: 3, mobi: 4, azw: 4, cbz: 5, txt: 6 };
  return ranks[ext] || 99;
}

function parseOpds2Json(data, feedUrl, sourceName, authHeaders) {
  const pubs = Array.isArray(data && data.publications) ? data.publications : [];
  const items = [];
  for (const pub of pubs.slice(0, 12)) {
    const meta = pub.metadata || {};
    const links = Array.isArray(pub.links) ? pub.links : [];
    const images = Array.isArray(pub.images) ? pub.images : [];
    let best = null;
    for (const l of links) {
      const rel = String(l.rel || "").toLowerCase();
      if (!l.href) continue;
      if (rel && !rel.includes("acquisition") && rel !== "enclosure" && rel !== "alternate") continue;
      const ext = guessExtFromMimeOrUrl(l.type, l.href);
      const rank = pickBestOpdsFormatRank(ext);
      if (!best || rank < best.rank) best = { url: resolveHttpUrl(feedUrl, l.href), ext, rank };
    }
    if (!best) continue;
    const rawAuthors = Array.isArray(meta.author) ? meta.author : (meta.author ? [meta.author] : []);
    const author = rawAuthors
      .map((a) => (typeof a === "string" ? a : (a && a.name ? a.name : "")))
      .filter(Boolean)
      .slice(0, 2)
      .join(", ");
    const coverHref = images[0] && images[0].href ? resolveHttpUrl(feedUrl, images[0].href) : null;
    items.push({
      title: meta.title || "Untitled",
      author,
      meta: (sourceName || "OPDS 2.0") + " · " + best.ext.toUpperCase(),
      dlUrl: best.url,
      ext: best.ext,
      coverUrl: coverHref,
      authHeaders,
    });
  }
  return items;
}

async function searchOpdsSource(source, query) {
  const rawUrl = String(source.url || "").trim();
  if (!rawUrl) return [];
  const authHeaders = buildAuthHeaders(source);
  const srcName = source.name || "OPDS";

  let searchUrl = buildSearchUrl(rawUrl, query, "");
  let usedTemplate = rawUrl.includes("{query}") || rawUrl.includes("{searchTerms}");

  // Fetch initial URL (for OpenSearch auto-discovery or direct feed / OPDS 2.0 JSON).
  let res = await requestUrl({ url: searchUrl, headers: authHeaders });
  const ctype = String((res.headers && (res.headers["content-type"] || res.headers["Content-Type"])) || "").toLowerCase();
  const text = String(res.text || "");

  if (ctype.includes("json") || text.trimStart().startsWith("{")) {
    let data = res.json || JSON.parse(text);
    if (!usedTemplate && data && Array.isArray(data.links)) {
      const sLink = data.links.find((l) => l && l.rel === "search" && l.href);
      if (sLink && sLink.href) {
        const nextUrl = buildSearchUrl(resolveHttpUrl(searchUrl, sLink.href), query, "q");
        if (nextUrl && nextUrl !== searchUrl) {
          searchUrl = nextUrl;
          usedTemplate = true;
          res = await requestUrl({ url: searchUrl, headers: authHeaders });
          data = res.json || JSON.parse(String(res.text || "{}"));
        }
      }
    }
    return parseOpds2Json(data, searchUrl, srcName, authHeaders);
  }

  // OPDS 1.2 Atom XML with optional OpenSearch auto-discovery.
  let xml = parseXml(text);
  if (!usedTemplate) {
    const searchLink = Array.from(xml.querySelectorAll("link")).find((el) => {
      const rel = (el.getAttribute("rel") || "").toLowerCase();
      return rel === "search" && el.getAttribute("href");
    });
    if (searchLink) {
      const sType = (searchLink.getAttribute("type") || "").toLowerCase();
      const sHref = resolveHttpUrl(searchUrl, searchLink.getAttribute("href"));
      if (sType.includes("opensearchdescription")) {
        try {
          const osRes = await requestUrl({ url: sHref, headers: authHeaders });
          const osXml = parseXml(String(osRes.text || ""));
          const urlEl = Array.from(osXml.querySelectorAll("Url")).find((u) => {
            const t = (u.getAttribute("type") || "").toLowerCase();
            return t.includes("atom") || t.includes("opds") || !t;
          });
          const tpl = urlEl && urlEl.getAttribute("template");
          if (tpl) {
            searchUrl = buildSearchUrl(resolveHttpUrl(sHref, tpl), query, "q");
            usedTemplate = true;
            res = await requestUrl({ url: searchUrl, headers: authHeaders });
            xml = parseXml(String(res.text || ""));
          }
        } catch (_) {}
      } else if (sHref.includes("{searchTerms}") || sHref.includes("{query}")) {
        searchUrl = buildSearchUrl(sHref, query, "q");
        usedTemplate = true;
        res = await requestUrl({ url: searchUrl, headers: authHeaders });
        xml = parseXml(String(res.text || ""));
      }
    }
  }

  const entries = Array.from(xml.querySelectorAll("entry"));
  const qLower = String(query || "").trim().toLowerCase();
  const items = [];
  for (const entry of entries) {
    const title = normalizeChapterLabel(entry.querySelector("title")?.textContent || "Untitled");
    const authors = Array.from(entry.querySelectorAll("author > name"))
      .map((el) => normalizeChapterLabel(el.textContent || ""))
      .filter(Boolean)
      .slice(0, 2)
      .join(", ");
    if (!usedTemplate && qLower) {
      const hay = (title + " " + authors).toLowerCase();
      if (!hay.includes(qLower)) continue;
    }

    let best = null;
    let coverUrl = null;
    Array.from(entry.querySelectorAll("link")).forEach((l) => {
      const rel = (l.getAttribute("rel") || "").toLowerCase();
      const type = (l.getAttribute("type") || "").toLowerCase();
      const href = l.getAttribute("href") || "";
      if (!href) return;
      const abs = resolveHttpUrl(searchUrl, href);
      if (rel.includes("image") && !rel.includes("thumbnail") && !coverUrl) {
        coverUrl = abs;
      } else if (rel.includes("thumbnail") && !coverUrl) {
        coverUrl = abs;
      }
      if (rel.includes("acquisition") || rel === "enclosure") {
        const ext = guessExtFromMimeOrUrl(type, abs);
        const rank = pickBestOpdsFormatRank(ext);
        if (!best || rank < best.rank) best = { url: abs, ext, rank };
      }
    });
    if (!best) continue;
    items.push({
      title,
      author: authors,
      meta: srcName + " · " + best.ext.toUpperCase(),
      dlUrl: best.url,
      ext: best.ext,
      coverUrl,
      authHeaders,
    });
    if (items.length >= 12) break;
  }
  return items;
}

async function searchJsonBookSource(source, query) {
  const url = buildSearchUrl(source.url, query, "q");
  if (!url) return [];
  const authHeaders = buildAuthHeaders(source);
  const res = await requestUrl({ url, headers: Object.assign({ Accept: "application/json" }, authHeaders) });
  const data = res.json || JSON.parse(String(res.text || "{}"));
  const list = Array.isArray(data)
    ? data
    : (data.items || data.results || data.books || data.data || []);
  const srcName = source.name || "JSON API";
  const items = [];
  for (const row of list.slice(0, 12)) {
    if (!row || typeof row !== "object") continue;
    const rawDl = row.download_url || row.file_url || row.epub_url || row.url || row.link || "";
    if (!rawDl) continue;
    const dlUrl = resolveHttpUrl(url, rawDl);
    const ext = row.format
      ? String(row.format).replace(/^\./, "").toLowerCase()
      : guessExtFromMimeOrUrl(row.mime_type || row.content_type, dlUrl);
    const rawAuthors = row.authors || row.author || row.creator || "";
    const author = Array.isArray(rawAuthors) ? rawAuthors.slice(0, 2).join(", ") : String(rawAuthors);
    const rawCover = row.cover_url || row.cover || row.image || row.thumbnail || "";
    const year = row.year ? (" · " + row.year) : "";
    items.push({
      title: String(row.title || row.name || "Untitled"),
      author,
      meta: srcName + year + " · " + ext.toUpperCase(),
      dlUrl,
      ext,
      coverUrl: rawCover ? resolveHttpUrl(url, rawCover) : null,
      authHeaders,
    });
  }
  return items;
}

async function searchJellyfinSource(source, query) {
  const base = normalizeBaseUrl(source.url);
  if (!base) return [];
  const rawToken = String(source.token || "").trim();
  const headers = buildAuthHeaders(source);
  if (rawToken && !rawToken.includes(":")) {
    headers["X-Emby-Token"] = rawToken;
    delete headers["Authorization"];
  }
  headers["Accept"] = "application/json";
  const url = base + "/Items?SearchTerm=" + encodeURIComponent(String(query || "").trim())
    + "&Recursive=true&IncludeItemTypes=Movie,Series,Video,Episode&Limit=12&Fields=Overview,ProductionYear,Genres";
  const res = await requestUrl({ url, headers });
  const data = res.json || JSON.parse(String(res.text || "{}"));
  const rows = Array.isArray(data && data.Items) ? data.Items : [];
  const srcName = source.name || "Jellyfin";
  return rows.map((it) => {
    const id = it.Id || "";
    const isSeries = it.Type === "Series";
    const coverUrl = id ? (base + "/Items/" + encodeURIComponent(id) + "/Images/Primary?maxWidth=600") : null;
    const watchUrl = id ? (base + "/web/index.html#!/details?id=" + encodeURIComponent(id)) : base;
    const tokenQ = rawToken && !rawToken.includes(":") ? ("&api_key=" + encodeURIComponent(rawToken)) : "";
    const streamUrl = id && !isSeries ? (base + "/Videos/" + encodeURIComponent(id) + "/stream?static=true" + tokenQ) : watchUrl;
    const genres = Array.isArray(it.Genres) ? it.Genres.slice(0, 3) : [];
    return {
      title: String(it.Name || "Untitled"),
      creator: "",
      year: it.ProductionYear || null,
      summary: String(it.Overview || ""),
      tags: genres,
      meta: srcName + (it.ProductionYear ? " · " + it.ProductionYear : "") + (it.Type ? " · " + it.Type : ""),
      coverUrl,
      watchUrl,
      streamUrl,
      shelf: "Фильмы",
      authHeaders: headers,
    };
  });
}

async function searchPlexSource(source, query) {
  const base = normalizeBaseUrl(source.url);
  if (!base) return [];
  const rawToken = String(source.token || "").trim();
  const headers = buildAuthHeaders(source);
  if (rawToken && !rawToken.includes(":")) {
    headers["X-Plex-Token"] = rawToken;
    delete headers["Authorization"];
  }
  headers["Accept"] = "application/json";
  const url = base + "/search?query=" + encodeURIComponent(String(query || "").trim());
  const res = await requestUrl({ url, headers });
  const data = res.json || JSON.parse(String(res.text || "{}"));
  const metaList = (data && data.MediaContainer && Array.isArray(data.MediaContainer.Metadata))
    ? data.MediaContainer.Metadata
    : [];
  const srcName = source.name || "Plex";
  const tokenQ = rawToken && !rawToken.includes(":") ? ("?X-Plex-Token=" + encodeURIComponent(rawToken)) : "";
  return metaList.slice(0, 12).map((it) => {
    const thumb = it.thumb ? (resolveHttpUrl(base, it.thumb) + tokenQ) : null;
    const director = Array.isArray(it.Director) && it.Director[0] ? String(it.Director[0].tag || "") : "";
    const genres = Array.isArray(it.Genre) ? it.Genre.map((g) => g && g.tag).filter(Boolean).slice(0, 3) : [];
    const watchUrl = it.key ? resolveHttpUrl(base, it.key) : base;
    return {
      title: String(it.title || "Untitled"),
      creator: director,
      year: it.year || null,
      summary: String(it.summary || ""),
      tags: genres,
      meta: srcName + (it.year ? " · " + it.year : "") + (it.type ? " · " + it.type : ""),
      coverUrl: thumb,
      watchUrl,
      streamUrl: watchUrl,
      shelf: "Фильмы",
      authHeaders: headers,
    };
  });
}

async function searchJsonVideoSource(source, query) {
  const url = buildSearchUrl(source.url, query, "q");
  if (!url) return [];
  const authHeaders = buildAuthHeaders(source);
  const res = await requestUrl({ url, headers: Object.assign({ Accept: "application/json" }, authHeaders) });
  const data = res.json || JSON.parse(String(res.text || "{}"));
  const list = Array.isArray(data)
    ? data
    : (data.items || data.results || data.movies || data.videos || data.data || []);
  const srcName = source.name || "Video API";
  const items = [];
  for (const row of list.slice(0, 12)) {
    if (!row || typeof row !== "object") continue;
    const title = String(row.title || row.name || "");
    if (!title) continue;
    const rawCover = row.cover_url || row.poster || row.poster_url || row.thumbnail || row.image || "";
    const rawWatch = row.watch_url || row.url || row.link || row.page_url || "";
    const rawStream = row.stream_url || rawWatch;
    const year = row.year || null;
    const creator = String(row.director || row.author || row.channel || row.creator || "");
    const summary = String(row.summary || row.description || row.overview || "");
    const tags = Array.isArray(row.genres || row.tags) ? (row.genres || row.tags).map(String).slice(0, 4) : [];
    const shelf = row.shelf === "Видео" ? "Видео" : "Фильмы";
    items.push({
      title,
      creator,
      year,
      summary,
      tags,
      meta: srcName + (year ? " · " + year : "") + (creator ? " · " + creator : ""),
      coverUrl: rawCover ? resolveHttpUrl(url, rawCover) : null,
      watchUrl: rawWatch ? resolveHttpUrl(url, rawWatch) : "",
      streamUrl: rawStream ? resolveHttpUrl(url, rawStream) : "",
      shelf,
      authHeaders,
    });
  }
  return items;
}

function hasCyrillicText(s) {
  return /[\u0400-\u04FF\u0500-\u052F]/.test(String(s || ""));
}

function encodePathSegments(path) {
  return String(path || "").split("/").map(encodeURIComponent).join("/");
}

async function searchWikisourceCatalog(query, limit = 3) {
  const langCode = hasCyrillicText(query) ? "ru" : "en";
  const url = "https://" + langCode + ".wikisource.org/w/api.php?action=query&list=search&srsearch="
    + encodeURIComponent(query) + "&srnamespace=0&srlimit=6&format=json";
  const res = await requestUrl({ url });
  const data = res.json || JSON.parse(String(res.text || "{}"));
  const hits = (data && data.query && Array.isArray(data.query.search)) ? data.query.search : [];
  const items = [];
  for (const h of hits) {
    const title = String(h.title || "").trim();
    if (!title || title.includes("/") || (h.size && h.size < 400)) continue;
    const page = title.replace(/ /g, "_");
    items.push({
      title,
      author: "",
      meta: "Wikisource " + langCode.toUpperCase() + " · EPUB",
      dlUrl: "https://ws-export.wmcloud.org/?format=epub&lang=" + langCode + "&page=" + encodeURIComponent(page),
      ext: "epub",
      coverUrl: null,
    });
    if (items.length >= limit) break;
  }
  return items;
}

async function searchArchiveOrgCatalog(query, limit = 3) {
  const searchUrl = "https://archive.org/advancedsearch.php?q=mediatype:texts+AND+NOT+access-restricted-item:true+AND+format:EPUB+AND+("
    + encodeURIComponent(query) + ")&fl[]=identifier&fl[]=title&fl[]=creator&fl[]=year&rows=5&output=json";
  const res = await requestUrl({ url: searchUrl });
  const data = res.json || JSON.parse(String(res.text || "{}"));
  const docs = (data && data.response && Array.isArray(data.response.docs)) ? data.response.docs : [];
  const items = [];
  for (const d of docs) {
    if (items.length >= limit) break;
    const id = String(d.identifier || "").trim();
    if (!id) continue;
    try {
      const mRes = await requestUrl({ url: "https://archive.org/metadata/" + encodeURIComponent(id) + "/files" });
      const mData = mRes.json || JSON.parse(String(mRes.text || "{}"));
      const files = Array.isArray(mData && mData.result) ? mData.result : [];
      let epub = null;
      let pdf = null;
      for (const f of files) {
        const name = String((f && f.name) || "");
        const lower = name.toLowerCase();
        if (lower.endsWith(".epub") && !epub) epub = name;
        else if (lower.endsWith(".pdf") && !lower.endsWith("_text.pdf") && !pdf) pdf = name;
      }
      if (!pdf) {
        const anyPdf = files.find((f) => String((f && f.name) || "").toLowerCase().endsWith(".pdf"));
        if (anyPdf) pdf = anyPdf.name;
      }
      const primary = epub || pdf;
      if (!primary) continue;
      const ext = epub ? "epub" : "pdf";
      const dlUrl = "https://archive.org/download/" + encodeURIComponent(id) + "/" + encodePathSegments(primary);
      const fallbackPdf = epub && pdf
        ? ("https://archive.org/download/" + encodeURIComponent(id) + "/" + encodePathSegments(pdf))
        : null;
      const title = Array.isArray(d.title) ? String(d.title[0] || id) : String(d.title || id);
      const author = Array.isArray(d.creator) ? d.creator.slice(0, 2).join(", ") : String(d.creator || "");
      items.push({
        title,
        author,
        meta: "Archive.org" + (d.year ? " · " + d.year : "") + " · " + ext.toUpperCase(),
        dlUrl,
        fallbackPdf,
        ext,
        coverUrl: "https://archive.org/services/img/" + encodeURIComponent(id),
      });
    } catch (_) {}
  }
  return items;
}

async function searchArxivCatalog(query, limit = 3) {
  const url = "https://export.arxiv.org/api/query?search_query=all:"
    + encodeURIComponent(query) + "&start=0&max_results=" + Math.max(1, Math.min(5, limit));
  const res = await requestUrl({ url });
  const xml = parseXml(String(res.text || ""));
  const entries = Array.from(xml.querySelectorAll("entry"));
  const items = [];
  for (const entry of entries) {
    if (items.length >= limit) break;
    const title = normalizeChapterLabel(entry.querySelector("title")?.textContent || "");
    if (!title) continue;
    const authors = Array.from(entry.querySelectorAll("author > name"))
      .map((el) => normalizeChapterLabel(el.textContent || ""))
      .filter(Boolean)
      .slice(0, 2)
      .join(", ");
    const published = (entry.querySelector("published")?.textContent || "").trim().slice(0, 4);
    let pdfUrl = "";
    Array.from(entry.querySelectorAll("link")).forEach((l) => {
      const mime = (l.getAttribute("type") || "").toLowerCase();
      const lTitle = (l.getAttribute("title") || "").toLowerCase();
      if (!pdfUrl && (mime.includes("application/pdf") || lTitle === "pdf")) {
        pdfUrl = l.getAttribute("href") || "";
      }
    });
    if (!pdfUrl) continue;
    if (pdfUrl.startsWith("http://")) pdfUrl = "https://" + pdfUrl.slice(7);
    if (!pdfUrl.toLowerCase().endsWith(".pdf")) pdfUrl += ".pdf";
    items.push({
      title,
      author: authors,
      meta: "arXiv" + (published ? " · " + published : "") + " · PDF",
      dlUrl: pdfUrl,
      ext: "pdf",
      coverUrl: null,
    });
  }
  return items;
}

async function testLibrarySource(source, kind) {
  const rawUrl = String(source.url || "").trim();
  if (!rawUrl) throw new Error("Укажи URL источника.");
  let pingUrl = rawUrl;
  const headers = buildAuthHeaders(source);
  const rawToken = String(source.token || "").trim();

  if (kind === "video" && source.type === "jellyfin") {
    if (rawToken && !rawToken.includes(":")) {
      headers["X-Emby-Token"] = rawToken;
      delete headers["Authorization"];
    }
    headers["Accept"] = "application/json";
    pingUrl = normalizeBaseUrl(rawUrl) + "/System/Info/Public";
  } else if (kind === "video" && source.type === "plex") {
    if (rawToken && !rawToken.includes(":")) {
      headers["X-Plex-Token"] = rawToken;
      delete headers["Authorization"];
    }
    headers["Accept"] = "application/json";
    pingUrl = normalizeBaseUrl(rawUrl) + "/identity";
  } else {
    pingUrl = buildSearchUrl(rawUrl, "test", source.type === "json" ? "q" : "");
  }

  const res = await requestUrl({ url: pingUrl, headers, throw: false });
  if (res.status < 200 || res.status >= 400) {
    throw new Error("HTTP " + res.status + " при обращении к " + pingUrl);
  }
  return res.status;
}

/* -------------------- Settings Tab (Custom Book & Video APIs) -------------------- */

class SecretarReaderSettingTab extends PluginSettingTab {
  constructor(app, plugin) {
    super(app, plugin);
    this.plugin = plugin;
  }

  display() {
    const { containerEl } = this;
    containerEl.empty();
    containerEl.createEl("h2", { text: "Secretar Reader — Библиотеки и API" });
    containerEl.createDiv({
      cls: "sr-lib-hint",
      text: "Все адреса, ключи и токены хранятся строго локально в .obsidian/plugins/secretar-reader/data.json (не попадают в Git и не отправляются никуда, кроме указанных тобой серверов).",
    });

    new Setting(containerEl)
      .setName("Викитека / Wikisource (RU & EN EPUB)")
      .setDesc("Классика и исторические тексты на русском и английском с официальным экспортом в EPUB.")
      .addToggle((t) =>
        t.setValue(this.plugin.data.enableWikisource !== false).onChange(async (v) => {
          this.plugin.data.enableWikisource = v;
          await this.plugin.saveSettings();
        })
      );

    new Setting(containerEl)
      .setName("Internet Archive (открытые EPUB/PDF)")
      .setDesc("Прямой поиск по открытым оцифрованным книгам и точному списку файлов Archive.org.")
      .addToggle((t) =>
        t.setValue(this.plugin.data.enableArchiveOrg !== false).onChange(async (v) => {
          this.plugin.data.enableArchiveOrg = v;
          await this.plugin.saveSettings();
        })
      );

    new Setting(containerEl)
      .setName("Project Gutenberg (Gutendex)")
      .setDesc("Встроенный поиск и скачивание классики из общественного достояния.")
      .addToggle((t) =>
        t.setValue(this.plugin.data.enableGutenberg !== false).onChange(async (v) => {
          this.plugin.data.enableGutenberg = v;
          await this.plugin.saveSettings();
        })
      );

    new Setting(containerEl)
      .setName("OpenLibrary / Internet Archive")
      .setDesc("Встроенный поиск открытых изданий (public domain).")
      .addToggle((t) =>
        t.setValue(this.plugin.data.enableOpenLibrary !== false).onChange(async (v) => {
          this.plugin.data.enableOpenLibrary = v;
          await this.plugin.saveSettings();
        })
      );

    new Setting(containerEl)
      .setName("arXiv (научные PDF)")
      .setDesc("Бесплатные научные статьи и учебные материалы по математике, физике, CS и ИИ.")
      .addToggle((t) =>
        t.setValue(this.plugin.data.enableArxiv !== false).onChange(async (v) => {
          this.plugin.data.enableArxiv = v;
          await this.plugin.saveSettings();
        })
      );

    this.renderSourceSection(containerEl, {
      heading: "Мои книжные библиотеки (API)",
      desc: "Подключи свой Calibre / Kavita / Komga / OPDS-сервер или собственный JSON API с книгами.",
      addLabel: "+ Добавить книжную библиотеку",
      key: "bookSources",
      kind: "book",
      types: [
        { value: "opds", label: "OPDS 1.2 / 2.0" },
        { value: "json", label: "Custom JSON API" },
      ],
      defaultType: "opds",
      urlPlaceholder: "https://books.example.com/opds или https://api.example.com/search?q={query}",
    });

    this.renderSourceSection(containerEl, {
      heading: "Мои видеобиблиотеки (API)",
      desc: "Подключи Jellyfin / Emby, Plex или собственный JSON API для поиска фильмов и сохранения постеров на полку.",
      addLabel: "+ Добавить видеобиблиотеку",
      key: "videoSources",
      kind: "video",
      types: [
        { value: "jellyfin", label: "Jellyfin / Emby" },
        { value: "plex", label: "Plex" },
        { value: "json", label: "Custom JSON API" },
      ],
      defaultType: "jellyfin",
      urlPlaceholder: "http://192.168.1.10:8096 или https://video.example.com/api/search?q={query}",
    });

    containerEl.createEl("h3", { text: "Формат ответа для Custom JSON API" });
    containerEl.createDiv({
      cls: "sr-lib-hint",
      text: "Эндпоинт должен возвращать JSON-массив или объект с полем items / results / books / movies / videos / data. В URL можно использовать плейсхолдер {query}.",
    });
    containerEl.createEl("pre", {
      cls: "sr-cfg-code",
      text:
        '// Книги (GET .../search?q={query})\n'
        + '{ "items": [{ "title": "Book", "author": "Author", "format": "epub", "download_url": "https://.../book.epub", "cover_url": "https://.../cover.jpg" }] }\n\n'
        + '// Видео (GET .../search?q={query})\n'
        + '{ "items": [{ "title": "Movie", "director": "Name", "year": 1997, "summary": "...", "cover_url": "https://.../poster.jpg", "watch_url": "https://.../watch/1", "shelf": "Фильмы" }] }',
    });
  }

  renderSourceSection(containerEl, cfg) {
    new Setting(containerEl).setName(cfg.heading).setDesc(cfg.desc).setHeading();
    if (!Array.isArray(this.plugin.data[cfg.key])) this.plugin.data[cfg.key] = [];
    const list = this.plugin.data[cfg.key];

    list.forEach((src, idx) => {
      const card = containerEl.createDiv({ cls: "sr-cfg-card" });
      const head = card.createDiv({ cls: "sr-cfg-head" });
      const toggleLabel = head.createEl("label", { cls: "sr-cfg-toggle" });
      const enabledChk = toggleLabel.createEl("input", { type: "checkbox" });
      enabledChk.checked = src.enabled !== false;
      toggleLabel.createSpan({ text: src.name || (cfg.kind === "book" ? "Книжный источник" : "Видеоисточник") });
      enabledChk.addEventListener("change", () => {
        src.enabled = enabledChk.checked;
        this.plugin.saveSettings();
      });

      const actions = head.createDiv({ cls: "sr-cfg-actions" });
      const testBtn = actions.createEl("button", { cls: "sr-cfg-btn", text: "Проверить" });
      testBtn.addEventListener("click", async () => {
        testBtn.disabled = true;
        testBtn.setText("Проверка…");
        try {
          const status = await testLibrarySource(src, cfg.kind);
          new Notice("OK (" + status + "): " + (src.name || src.url));
        } catch (err) {
          new Notice("Ошибка: " + String(err && err.message ? err.message : err), 6000);
        } finally {
          testBtn.disabled = false;
          testBtn.setText("Проверить");
        }
      });

      const delBtn = actions.createEl("button", { cls: "sr-cfg-btn is-danger", text: "Удалить" });
      delBtn.addEventListener("click", async () => {
        list.splice(idx, 1);
        await this.plugin.saveSettings();
        this.display();
      });

      const grid = card.createDiv({ cls: "sr-cfg-grid" });

      const addInput = (label, value, placeholder, onChange, full = false, type = "text") => {
        const f = grid.createDiv({ cls: "sr-cfg-field" + (full ? " is-full" : "") });
        f.createDiv({ cls: "sr-cfg-label", text: label });
        const inp = f.createEl("input", { cls: "sr-cfg-input", type, placeholder });
        inp.value = value || "";
        inp.addEventListener("change", () => {
          onChange(inp.value.trim());
          this.plugin.saveSettings();
        });
        return inp;
      };

      addInput("Название", src.name, "Моя библиотека", (v) => { src.name = v; });

      const typeField = grid.createDiv({ cls: "sr-cfg-field" });
      typeField.createDiv({ cls: "sr-cfg-label", text: "Протокол" });
      const sel = typeField.createEl("select", { cls: "sr-cfg-select" });
      cfg.types.forEach((t) => {
        const opt = sel.createEl("option", { text: t.label, value: t.value });
        if ((src.type || cfg.defaultType) === t.value) opt.selected = true;
      });
      sel.addEventListener("change", () => {
        src.type = sel.value;
        this.plugin.saveSettings();
      });

      addInput("URL / шаблон поиска", src.url, cfg.urlPlaceholder, (v) => { src.url = v; }, true);
      addInput(
        "API Key / Token (или Header-Name: value)",
        src.token,
        "Опционально",
        (v) => { src.token = v; },
        true,
        "password"
      );

      if (cfg.kind === "book") {
        addInput("Логин (Basic Auth)", src.username, "Опционально", (v) => { src.username = v; });
        addInput("Пароль (Basic Auth)", src.password, "Опционально", (v) => { src.password = v; }, false, "password");
      }
    });

    const addSetting = new Setting(containerEl).addButton((btn) =>
      btn.setButtonText(cfg.addLabel).setCta().onClick(async () => {
        list.push({
          id: "src-" + Math.random().toString(16).slice(2, 10),
          name: "",
          type: cfg.defaultType,
          url: "",
          token: "",
          username: "",
          password: "",
          enabled: true,
        });
        await this.plugin.saveSettings();
        this.display();
      })
    );
    if (cfg.kind === "book") {
      addSetting.addButton((btn) =>
        btn.setButtonText("+ Calibre-Web / Kavita / Komga (OPDS)").onClick(async () => {
          list.push({
            id: "src-" + Math.random().toString(16).slice(2, 10),
            name: "Calibre / Kavita (OPDS)",
            type: "opds",
            url: "http://127.0.0.1:8083/opds",
            token: "",
            username: "",
            password: "",
            enabled: true,
          });
          await this.plugin.saveSettings();
          this.display();
        })
      );
    }
  }
}

/* -------------------- Three-Tab Import & Custom Library Modal -------------------- */

class SecretarImportModal extends Modal {
  constructor(app, plugin, initialTab = "local") {
    super(app);
    this.plugin = plugin;
    this.selectedShelf = "Книги";
    this.openAfter = true;
    this.activeTab = initialTab || "local";
  }

  openApiSettings() {
    this.close();
    if (this.app.setting && typeof this.app.setting.open === "function") {
      this.app.setting.open();
      this.app.setting.openTabById(PLUGIN_ID);
    } else {
      new Notice("Открой Настройки → Secretar Reader для подключения API.");
    }
  }

  onOpen() {
    const { contentEl } = this;
    contentEl.empty();
    contentEl.addClass("secretar-import-modal");

    const head = contentEl.createDiv({ cls: "sr-modal-head" });
    head.createEl("h2", { text: "Библиотека и импорт" });
    const cfgBtn = head.createEl("button", { cls: "sr-lib-dl is-ghost", text: "Настроить API" });
    cfgBtn.addEventListener("click", () => this.openApiSettings());

    const tabs = contentEl.createDiv({ cls: "sr-seg sr-modal-tabs" });
    this.tabLocal = tabs.createEl("button", { cls: "sr-seg-btn", text: "С диска" });
    this.tabBooks = tabs.createEl("button", { cls: "sr-seg-btn", text: "Книги (API)" });
    this.tabVideo = tabs.createEl("button", { cls: "sr-seg-btn", text: "Видео (API)" });

    this.bodyEl = contentEl.createDiv();
    this.statusEl = contentEl.createDiv({ cls: "secretar-import-status" });

    this.tabLocal.addEventListener("click", () => this.renderTab("local"));
    this.tabBooks.addEventListener("click", () => this.renderTab("books"));
    this.tabVideo.addEventListener("click", () => this.renderTab("video"));
    this.renderTab(this.activeTab);
  }

  renderTab(tab) {
    this.activeTab = tab;
    this.tabLocal.toggleClass("is-active", tab === "local");
    this.tabBooks.toggleClass("is-active", tab === "books");
    this.tabVideo.toggleClass("is-active", tab === "video");
    this.bodyEl.empty();
    this.statusEl.setText("");

    if (tab === "local") {
      this.renderLocalTab();
    } else if (tab === "video") {
      this.renderVideoApiTab();
    } else {
      this.renderLibraryTab();
    }
  }

  renderLocalTab() {
    const shelfRow = this.bodyEl.createDiv({ cls: "secretar-import-row" });
    shelfRow.createSpan({ text: "Полка для карточки" });
    const select = shelfRow.createEl("select");
    ["Книги", "Статьи", "Дневник"].forEach((name) => {
      const opt = select.createEl("option", { text: name, value: name });
      if (name === this.selectedShelf) opt.selected = true;
    });
    select.addEventListener("change", () => (this.selectedShelf = select.value));

    const openRow = this.bodyEl.createDiv({ cls: "secretar-import-row" });
    const lbl = openRow.createEl("label", { text: "Открыть сразу после добавления" });
    const chk = openRow.createEl("input", { type: "checkbox" });
    chk.checked = this.openAfter;
    chk.addEventListener("change", () => (this.openAfter = chk.checked));
    lbl.addEventListener("click", () => { chk.checked = !chk.checked; this.openAfter = chk.checked; });

    const input = this.bodyEl.createEl("input", { type: "file" });
    input.style.display = "none";
    input.accept = ".epub,.fb2,.fb2.zip,.zip,.mobi,.azw,.prc,.cbz,.pdf,.docx,.odt,.rtf,.html,.htm,.txt,.md,.csv,.tsv,.json,.xml,.yaml,.yml,.toml,.log,.srt,.vtt,.tex";
    input.addEventListener("change", async () => {
      if (input.files && input.files[0]) await this.importFile(input.files[0]);
    });

    const drop = this.bodyEl.createDiv({ cls: "secretar-import-dropzone" });
    setIcon(drop.createDiv(), "upload-cloud");
    drop.createEl("div", { text: "Перетащи файл сюда или нажми для выбора" });
    drop.createEl("small", { text: "EPUB, FB2, MOBI/AZW, CBZ, PDF, DOCX, ODT, RTF, HTML, TXT, CSV, JSON…" });
    drop.addEventListener("click", () => input.click());
    drop.addEventListener("dragover", (e) => { e.preventDefault(); drop.addClass("is-dragover"); });
    drop.addEventListener("dragleave", () => drop.removeClass("is-dragover"));
    drop.addEventListener("drop", async (e) => {
      e.preventDefault();
      drop.removeClass("is-dragover");
      const file = e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files[0];
      if (file) await this.importFile(file);
    });
  }

  renderLibraryTab() {
    const customBooks = (this.plugin.data.bookSources || []).filter((s) => s && s.enabled !== false && s.url);
    const activeNames = [];
    customBooks.forEach((s) => activeNames.push(s.name || (s.type === "json" ? "JSON API" : "OPDS")));
    if (this.plugin.data.enableWikisource !== false) activeNames.push("Wikisource");
    if (this.plugin.data.enableArchiveOrg !== false) activeNames.push("Archive.org");
    if (this.plugin.data.enableGutenberg !== false) activeNames.push("Gutenberg");
    if (this.plugin.data.enableOpenLibrary !== false) activeNames.push("OpenLibrary");
    if (this.plugin.data.enableArxiv !== false) activeNames.push("arXiv");

    this.bodyEl.createDiv({
      cls: "sr-lib-hint",
      text: activeNames.length
        ? ("Источники: " + activeNames.join(", ") + ". Свои OPDS/JSON серверы можно добавить через «Настроить API».")
        : "Все источники книг выключены. Включи их или добавь свой сервер в «Настроить API».",
    });

    const row = this.bodyEl.createDiv({ cls: "sr-lib-search-row" });
    const queryInput = row.createEl("input", {
      cls: "sr-lib-input",
      type: "search",
      placeholder: "Название, автор или тема (например: Мёртвые души, Gogol, transformer)…",
    });
    const searchBtn = row.createEl("button", { cls: "sr-lib-dl", text: "Найти" });
    const resultsEl = this.bodyEl.createDiv({ cls: "sr-lib-results" });

    const doSearch = async () => {
      const q = queryInput.value.trim();
      if (!q) return;
      resultsEl.empty();
      this.statusEl.setText("Ищу книги в подключённых библиотеках…");
      const items = [];
      const seen = new Set();
      const pushUnique = (list) => {
        for (const it of list) {
          if (!it || !it.dlUrl) continue;
          const key = it.dlUrl.toLowerCase();
          if (seen.has(key)) continue;
          seen.add(key);
          items.push(it);
        }
      };

      // 1. User-configured OPDS / Custom JSON book sources
      for (const src of customBooks) {
        try {
          const found = src.type === "json"
            ? await searchJsonBookSource(src, q)
            : await searchOpdsSource(src, q);
          pushUnique(found);
        } catch (err) {
          new Notice("Ошибка " + (src.name || "API") + ": " + String(err && err.message ? err.message : err), 4500);
        }
      }

      const builtinTasks = [];
      if (this.plugin.data.enableWikisource !== false) {
        builtinTasks.push(async () => pushUnique(await searchWikisourceCatalog(q, 3)));
      }
      if (this.plugin.data.enableArchiveOrg !== false) {
        builtinTasks.push(async () => pushUnique(await searchArchiveOrgCatalog(q, 3)));
      }
      if (this.plugin.data.enableGutenberg !== false) {
        builtinTasks.push(async () => {
          const res = await requestUrl({ url: "https://gutendex.com/books/?search=" + encodeURIComponent(q) });
          const data = res.json || JSON.parse(res.text);
          const found = [];
          for (const b of (data.results || []).slice(0, 4)) {
            const fmts = b.formats || {};
            const dlUrl = fmts["application/epub+zip"] || fmts["text/plain; charset=utf-8"] || fmts["text/plain"];
            const ext = fmts["application/epub+zip"] ? "epub" : "txt";
            if (!dlUrl) continue;
            const authors = (b.authors || []).map((a) => a.name).slice(0, 2).join(", ");
            const langs = (b.languages || []).join(", ").toUpperCase();
            found.push({
              title: b.title || "Untitled",
              author: authors,
              meta: "Gutenberg" + (langs ? " · " + langs : "") + " · " + ext.toUpperCase(),
              dlUrl,
              ext,
              coverUrl: fmts["image/jpeg"] || null,
            });
          }
          pushUnique(found);
        });
      }
      if (this.plugin.data.enableOpenLibrary !== false) {
        builtinTasks.push(async () => {
          const url = "https://openlibrary.org/search.json?q=" + encodeURIComponent(q)
            + "&limit=6&fields=title,author_name,first_publish_year,ia,ebook_access,cover_i";
          const res = await requestUrl({ url });
          const data = res.json || JSON.parse(res.text);
          const found = [];
          for (const d of (data.docs || [])) {
            if (d.ebook_access !== "public" || !Array.isArray(d.ia) || d.ia.length === 0) continue;
            const ia = d.ia[0];
            const authors = Array.isArray(d.author_name) ? d.author_name.slice(0, 2).join(", ") : "";
            found.push({
              title: d.title || "Untitled",
              author: authors,
              meta: "OpenLibrary" + (d.first_publish_year ? " · " + d.first_publish_year : "") + " · EPUB",
              dlUrl: "https://archive.org/download/" + encodeURIComponent(ia) + "/" + encodeURIComponent(ia) + ".epub",
              fallbackPdf: "https://archive.org/download/" + encodeURIComponent(ia) + "/" + encodeURIComponent(ia) + ".pdf",
              ext: "epub",
              coverUrl: d.cover_i ? ("https://covers.openlibrary.org/b/id/" + d.cover_i + "-L.jpg") : null,
            });
            if (found.length >= 4) break;
          }
          pushUnique(found);
        });
      }
      if (this.plugin.data.enableArxiv !== false) {
        builtinTasks.push(async () => pushUnique(await searchArxivCatalog(q, 3)));
      }

      for (const task of builtinTasks) {
        try { await task(); } catch (_) {}
      }

      if (items.length === 0) {
        this.statusEl.setText("Ничего не найдено. Проверь запрос или настройки источников в «Настроить API».");
        return;
      }

      this.statusEl.setText("Найдено книг: " + items.length);
      for (const item of items) {
        const card = resultsEl.createDiv({ cls: "sr-lib-item" });
        const info = card.createDiv({ cls: "sr-lib-info" });
        info.createDiv({ cls: "sr-lib-title", text: item.title });
        info.createDiv({ cls: "sr-lib-sub", text: (item.author ? item.author + " · " : "") + item.meta });
        const dlBtn = card.createEl("button", { cls: "sr-lib-dl", text: "Скачать" });
        dlBtn.addEventListener("click", async () => {
          await this.downloadAndOpenBook(item, dlBtn);
        });
      }
    };

    searchBtn.addEventListener("click", doSearch);
    queryInput.addEventListener("keydown", (ev) => {
      if (ev.key === "Enter") doSearch();
    });
    queryInput.focus();
  }

  renderVideoApiTab() {
    const customVideos = (this.plugin.data.videoSources || []).filter((s) => s && s.enabled !== false && s.url);
    if (customVideos.length === 0) {
      const box = this.bodyEl.createDiv({ cls: "sr-empty-api" });
      box.createDiv({
        text: "Видеобиблиотеки ещё не подключены. Добавь Jellyfin / Emby, Plex или свой JSON API в настройках плагина.",
      });
      const btn = box.createEl("button", { cls: "sr-lib-dl", text: "Открыть настройки API" });
      btn.addEventListener("click", () => this.openApiSettings());
      return;
    }

    const activeNames = customVideos.map((s) => s.name || s.type || "Video API");
    this.bodyEl.createDiv({
      cls: "sr-lib-hint",
      text: "Источники видео: " + activeNames.join(", ") + ". Можно сохранить постер и описание на полку или открыть просмотр.",
    });

    const row = this.bodyEl.createDiv({ cls: "sr-lib-search-row" });
    const queryInput = row.createEl("input", {
      cls: "sr-lib-input",
      type: "search",
      placeholder: "Название фильма, сериала или видео…",
    });
    const searchBtn = row.createEl("button", { cls: "sr-lib-dl", text: "Найти" });
    const resultsEl = this.bodyEl.createDiv({ cls: "sr-lib-results" });

    const doSearch = async () => {
      const q = queryInput.value.trim();
      if (!q) return;
      resultsEl.empty();
      this.statusEl.setText("Ищу видео в подключённых библиотеках…");
      const items = [];
      for (const src of customVideos) {
        try {
          let found = [];
          if (src.type === "jellyfin") found = await searchJellyfinSource(src, q);
          else if (src.type === "plex") found = await searchPlexSource(src, q);
          else found = await searchJsonVideoSource(src, q);
          items.push(...found);
        } catch (err) {
          new Notice("Ошибка " + (src.name || "API") + ": " + String(err && err.message ? err.message : err), 4500);
        }
      }

      if (items.length === 0) {
        this.statusEl.setText("Ничего не найдено в подключённых видеобиблиотеках.");
        return;
      }

      this.statusEl.setText("Найдено записей: " + items.length);
      for (const item of items) {
        const card = resultsEl.createDiv({ cls: "sr-lib-item" });
        const info = card.createDiv({ cls: "sr-lib-info" });
        info.createDiv({ cls: "sr-lib-title", text: item.title });
        info.createDiv({ cls: "sr-lib-sub", text: item.meta || "" });

        const actions = card.createDiv({ cls: "sr-lib-actions" });
        const saveBtn = actions.createEl("button", { cls: "sr-lib-dl", text: "На полку" });
        saveBtn.addEventListener("click", async () => {
          await this.saveVideoToShelf(item, saveBtn);
        });
        const openUrl = item.watchUrl || item.streamUrl;
        if (openUrl) {
          const watchBtn = actions.createEl("button", { cls: "sr-lib-dl is-ghost", text: "Смотреть" });
          watchBtn.addEventListener("click", () => window.open(openUrl, "_blank"));
        }
      }
    };

    searchBtn.addEventListener("click", doSearch);
    queryInput.addEventListener("keydown", (ev) => {
      if (ev.key === "Enter") doSearch();
    });
    queryInput.focus();
  }

  async saveVideoToShelf(item, btn) {
    try {
      btn.disabled = true;
      btn.setText("Сохраняю…");
      const shelf = item.shelf || "Фильмы";
      const stem = sanitizeFilename(item.title);
      const adapter = this.app.vault.adapter;
      await this.ensureFolder("assets");
      await this.ensureFolder(shelf);

      let coverRel = "";
      if (item.coverUrl) {
        try {
          const cRes = await requestUrl({ url: item.coverUrl, headers: item.authHeaders || {} });
          if (cRes.status >= 200 && cRes.status < 300 && cRes.arrayBuffer && cRes.arrayBuffer.byteLength > 400) {
            const ctype = String((cRes.headers && (cRes.headers["content-type"] || cRes.headers["Content-Type"])) || "").toLowerCase();
            const ext = ctype.includes("png") ? "png" : ctype.includes("webp") ? "webp" : "jpg";
            const rand = Math.random().toString(16).slice(2, 8);
            coverRel = "assets/" + stem + "-" + rand + "." + ext;
            await adapter.writeBinary(coverRel, cRes.arrayBuffer);
          }
        } catch (_) {}
      }

      const cardId = Math.random().toString(16).slice(2, 10);
      const today = new Date().toISOString().slice(0, 10);
      const itemType = shelf === "Видео" ? "video" : "movie";
      const status = "хочу посмотреть";
      const esc = (s) => String(s || "").replace(/\\/g, "\\\\").replace(/"/g, '\\"');
      const tags = Array.isArray(item.tags) && item.tags.length ? item.tags : ["imported"];

      let md = "---\n";
      md += 'id: "' + cardId + '"\n';
      md += 'title: "' + esc(item.title) + '"\n';
      md += 'shelf: "' + shelf + '"\n';
      md += 'type: "' + itemType + '"\n';
      md += 'status: "' + status + '"\n';
      md += "created: " + today + "\n";
      md += 'source_url: "' + esc(item.watchUrl || item.streamUrl || "") + '"\n';
      md += 'cover: "' + esc(coverRel) + '"\n';
      if (item.creator) md += 'author_or_creator: "' + esc(item.creator) + '"\n';
      if (item.year) md += "year: " + Number(item.year) + "\n";
      if (item.summary) md += 'summary: "' + esc(item.summary.replace(/\s+/g, " ").slice(0, 220)) + '"\n';
      md += "tags:\n" + tags.map((t) => "  - " + String(t).toLowerCase().replace(/\s+/g, "-")).join("\n") + "\n";
      md += "aliases: []\n---\n\n";
      md += "# " + item.title + "\n\n";
      if (coverRel) md += "![[" + coverRel + "|280]]\n\n";
      md += "> [!info] Карточка\n";
      md += "> - **Полка:** " + shelf + "\n";
      md += "> - **Статус:** 📌 " + status + "\n";
      if (item.creator) md += "> - **Автор / Режиссёр:** " + item.creator + "\n";
      if (item.year) md += "> - **Год:** " + item.year + "\n";
      if (item.watchUrl || item.streamUrl) md += "> - **Смотреть:** [Открыть](" + (item.watchUrl || item.streamUrl) + ")\n";
      md += "\n";
      if (item.summary) md += "## Описание\n\n" + item.summary + "\n";

      const cardPath = await this.uniquePath(shelf, stem, "md");
      const created = await this.app.vault.create(cardPath, md);
      new Notice("Добавлено на полку «" + shelf + "»: " + item.title);
      this.close();
      await this.app.workspace.getLeaf("tab").openFile(created);
    } catch (err) {
      btn.disabled = false;
      btn.setText("На полку");
      this.statusEl.setText("Ошибка сохранения: " + String(err && err.message ? err.message : err));
    }
  }

  async downloadAndOpenBook(item, btn) {
    try {
      btn.disabled = true;
      btn.setText("Загрузка…");
      this.statusEl.setText("Скачиваю «" + item.title + "»…");

      const reqHeaders = item.authHeaders || {};
      let ext = item.ext;
      let bytes = null;
      try {
        const res = await requestUrl({ url: item.dlUrl, headers: reqHeaders });
        if (res.status >= 200 && res.status < 300 && res.arrayBuffer && res.arrayBuffer.byteLength > 500) {
          bytes = new Uint8Array(res.arrayBuffer);
        }
      } catch (_) {}

      if (!bytes && item.fallbackPdf) {
        const res2 = await requestUrl({ url: item.fallbackPdf, headers: reqHeaders });
        if (res2.status >= 200 && res2.status < 300 && res2.arrayBuffer && res2.arrayBuffer.byteLength > 500) {
          bytes = new Uint8Array(res2.arrayBuffer);
          ext = "pdf";
        }
      }
      if (!bytes) throw new Error("Файл недоступен для прямого скачивания.");

      let coverBytes = null;
      let coverExt = "jpg";
      if (item.coverUrl) {
        try {
          const cRes = await requestUrl({ url: item.coverUrl, headers: reqHeaders });
          if (cRes.status >= 200 && cRes.status < 300 && cRes.arrayBuffer && cRes.arrayBuffer.byteLength > 400) {
            coverBytes = new Uint8Array(cRes.arrayBuffer);
          }
        } catch (_) {}
      }

      await this.saveImportedBook({
        title: item.title,
        author: item.author,
        ext,
        bytes,
        coverBytes,
        coverExt,
        shelf: "Книги",
        sourceUrl: item.dlUrl,
      });
    } catch (err) {
      btn.disabled = false;
      btn.setText("Скачать");
      this.statusEl.setText("Ошибка скачивания: " + String(err && err.message ? err.message : err));
    }
  }

  async ensureFolder(folder) {
    const adapter = this.app.vault.adapter;
    if (!(await adapter.exists(folder))) await adapter.mkdir(folder);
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
      const lowerName = file.name.toLowerCase();
      let ext = lowerName.endsWith(".fb2.zip") ? "fb2.zip" : (lowerName.split(".").pop() || "bin");

      if (ext === "fb2.zip") {
        const zip = parseZipDirectory(bytes);
        const fb2Entry = Array.from(zip.entries.values()).find((e) => e.name.toLowerCase().endsWith(".fb2"));
        if (fb2Entry) { bytes = await extractZipEntry(zip, fb2Entry); ext = "fb2"; }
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

      await this.saveImportedBook({
        title: metaTitle,
        author: metaAuthor,
        ext,
        bytes,
        coverBytes,
        coverExt,
        shelf: this.selectedShelf,
        sourceUrl: "",
      });
    } catch (err) {
      this.statusEl.setText("Ошибка импорта: " + String(err && err.message ? err.message : err));
    }
  }

  async saveImportedBook({ title, author, ext, bytes, coverBytes, coverExt, shelf, sourceUrl }) {
    const stem = sanitizeFilename(title);
    const adapter = this.app.vault.adapter;
    await this.ensureFolder("files");
    await this.ensureFolder("assets");
    await this.ensureFolder(shelf);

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
    const itemType = shelf === "Книги" ? "book" : shelf === "Статьи" ? "article" : "note";
    const status = shelf === "Дневник" ? "записано" : "хочу прочитать";

    let md = "---\n";
    md += 'id: "' + cardId + '"\n';
    md += 'title: "' + String(title).replace(/"/g, '\\"') + '"\n';
    md += 'shelf: "' + shelf + '"\n';
    md += 'type: "' + itemType + '"\n';
    md += 'status: "' + status + '"\n';
    md += "created: " + today + "\n";
    md += 'source_url: "' + (sourceUrl || "") + '"\n';
    md += 'cover: "' + coverRel + '"\n';
    md += 'file: "' + fileRel + '"\n';
    if (author) md += 'author_or_creator: "' + String(author).replace(/"/g, '\\"') + '"\n';
    md += "tags:\n  - imported\naliases: []\n---\n\n";
    md += "# " + title + "\n\n";
    if (coverRel) md += "![[" + coverRel + "|280]]\n\n";
    md += "> [!info] Карточка\n";
    md += "> - **Полка:** " + shelf + "\n";
    md += "> - **Статус:** 📌 " + status + "\n";
    if (author) md += "> - **Автор:** " + author + "\n";
    md += "> - **Файл:** [[" + fileRel + "]]\n\n";

    const cardPath = await this.uniquePath(shelf, stem, "md");
    await this.app.vault.create(cardPath, md);

    new Notice("Добавлено: " + title);
    this.close();

    if (this.openAfter) {
      const target = this.app.vault.getAbstractFileByPath(fileRel);
      if (target) await this.app.workspace.getLeaf("tab").openFile(target);
      else await this.app.workspace.openLinkText(fileRel, "", true);
    }
  }
}

/* -------------------- Plugin Entry Point -------------------- */

class SecretarReaderPlugin extends Plugin {
  async onload() {
    this.data = Object.assign(
      {
        fontSize: 19,
        fontFamily: "serif",
        width: "normal",
        progress: {},
        highlights: {},
        enableGutenberg: true,
        enableOpenLibrary: true,
        enableArchiveOrg: true,
        enableWikisource: true,
        enableArxiv: true,
        bookSources: [],
        videoSources: [],
      },
      (await this.loadData()) || {}
    );
    if (!this.data.highlights) this.data.highlights = {};
    if (!Array.isArray(this.data.bookSources)) this.data.bookSources = [];
    if (!Array.isArray(this.data.videoSources)) this.data.videoSources = [];

    this.registerView(VIEW_TYPE, (leaf) => new SecretarReaderView(leaf, this));
    this.registerExtensions(SUPPORTED_EXTS, VIEW_TYPE);
    this.addSettingTab(new SecretarReaderSettingTab(this.app, this));

    this.addRibbonIcon("book-open", "Secretar: Закинуть книгу или файл", () => {
      new SecretarImportModal(this.app, this, "local").open();
    });

    this.addCommand({
      id: "secretar-import-file",
      name: "Закинуть книгу или открыть библиотеку",
      callback: () => new SecretarImportModal(this.app, this, "local").open(),
    });

    this.addCommand({
      id: "secretar-search-video",
      name: "Поиск по видеобиблиотеке (API)",
      callback: () => new SecretarImportModal(this.app, this, "video").open(),
    });

    this.registerDomEvent(document, "click", (ev) => {
      const link = ev.target && ev.target.closest ? ev.target.closest('a[href="#secretar-import"]') : null;
      if (link) {
        ev.preventDefault();
        ev.stopPropagation();
        new SecretarImportModal(this.app, this, "local").open();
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

  getHighlights(path) {
    return (this.data.highlights && this.data.highlights[path]) || [];
  }

  addHighlight(path, hl) {
    if (!this.data.highlights) this.data.highlights = {};
    if (!this.data.highlights[path]) this.data.highlights[path] = [];
    this.data.highlights[path].push(hl);
    this.saveSettings();
  }

  removeHighlight(path, id) {
    if (!this.data.highlights || !this.data.highlights[path]) return;
    this.data.highlights[path] = this.data.highlights[path].filter((h) => h.id !== id);
    this.saveSettings();
  }

  saveSettings() {
    this.saveData(this.data);
  }
}

module.exports = SecretarReaderPlugin;
"###;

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
        assert_eq!(manifest["version"].as_str(), Some("1.4.0"));

        let main_js = std::fs::read_to_string(pdir.join("main.js")).unwrap();
        assert!(main_js.starts_with("/* secretar-reader-v5 */"));
        assert!(main_js.starts_with(PLUGIN_VERSION_MARKER));
        assert!(main_js.contains("parseMobi"));
        assert!(main_js.contains("parseRtf"));
        assert!(main_js.contains("parseOdt"));
        assert!(main_js.contains("syncHighlightToCard"));
        assert!(main_js.contains("gutendex.com"));
        assert!(main_js.contains("openlibrary.org"));
        assert!(main_js.contains("SecretarReaderSettingTab"));
        assert!(main_js.contains("searchOpdsSource"));
        assert!(main_js.contains("searchJellyfinSource"));
        assert!(main_js.contains("searchJsonVideoSource"));
        assert!(main_js.contains("searchWikisourceCatalog"));
        assert!(main_js.contains("searchArchiveOrgCatalog"));
        assert!(main_js.contains("searchArxivCatalog"));

        let list: Vec<String> = serde_json::from_str(
            &std::fs::read_to_string(obsidian.join("community-plugins.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(list, vec!["dataview", "secretar-reader"]);

        let _ = std::fs::remove_dir_all(&root);
    }
}
