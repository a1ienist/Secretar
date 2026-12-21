use crate::error::CoreResult;
use serde_json::Value;
use std::path::Path;

pub const PLUGIN_ID: &str = "secretar-reader";
pub const PLUGIN_VERSION_MARKER: &str = "/* secretar-reader-v9 */";

const PLUGIN_MANIFEST_JSON: &str = r#"{
  "id": "secretar-reader",
  "name": "Secretar Reader",
  "version": "1.8.0",
  "minAppVersion": "1.9.0",
  "description": "100% local Liquid Glass reader with Chrome-style word-boundary search, 6+ fonts, custom assets/fonts/ loader, Bionic Reading, RSVP speed-reading, Obsidian Mobile polish, highlights («Мои отметки»), universal formats, and Calendar timeline with Anime shelf.",
  "author": "Secretar",
  "isDesktopOnly": false
}
"#;

const PLUGIN_STYLES_CSS: &str = r#"/* secretar-reader-v9 */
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
.secretar-import-modal button.sr-seg-btn {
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

.sr-search-bar {
  position: absolute;
  top: 50px;
  right: 14px;
  z-index: 35;
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 5px 6px 5px 8px;
  border-radius: 12px;
  background: var(--sg-glass-elevated, var(--background-secondary));
  backdrop-filter: blur(28px) saturate(185%);
  -webkit-backdrop-filter: blur(28px) saturate(185%);
  border: 1px solid var(--sg-glass-border-hover, var(--background-modifier-border));
  box-shadow: 0 14px 36px rgba(0, 0, 0, 0.45);
}

.sr-search-bar.is-hidden {
  display: none;
}

.sr-search-input {
  width: 185px;
  height: 28px;
  padding: 0 8px;
  border-radius: 8px;
  font-size: 0.82rem;
  color: var(--text-normal);
  background: rgba(255, 255, 255, 0.06);
  border: 1px solid transparent;
  outline: none;
  transition: border-color 150ms ease, background 150ms ease;
}

body.theme-light .sr-search-input {
  background: rgba(15, 23, 42, 0.06);
}

.sr-search-input:focus {
  border-color: var(--interactive-accent);
}

.sr-search-count {
  min-width: 44px;
  text-align: center;
  font-family: var(--font-interface);
  font-size: 0.74rem;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
  color: var(--text-muted);
  white-space: nowrap;
  padding: 0 4px;
}

.sr-search-count.is-empty {
  color: #f87171;
}

.sr-search-sep {
  width: 1px;
  height: 18px;
  background: var(--sg-glass-border, var(--background-modifier-border));
  opacity: 0.8;
  margin: 0 2px;
}

.sr-search-mode-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  height: 26px;
  padding: 0 7px !important;
  border-radius: 7px !important;
  font-size: 0.72rem;
  font-weight: 620;
  color: var(--text-muted);
  background: transparent;
  white-space: nowrap;
  transition: background 140ms ease, color 140ms ease;
}

.sr-search-mode-btn:hover {
  background: rgba(255, 255, 255, 0.09) !important;
  color: var(--text-normal) !important;
}

body.theme-light .sr-search-mode-btn:hover {
  background: rgba(15, 23, 42, 0.07) !important;
}

.sr-search-mode-btn.is-active {
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.22) !important;
  color: var(--interactive-accent) !important;
}

.sr-search-bar .sr-icon-btn {
  min-width: 26px;
  height: 26px;
  padding: 0;
}

.sr-search-bar .sr-icon-btn:disabled {
  opacity: 0.32;
  cursor: default;
  pointer-events: none;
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
  width: 288px;
  max-height: calc(100% - 64px);
  overflow-y: auto;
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

.sr-pop-select {
  width: 100%;
  height: 32px;
  padding: 0 10px;
  border-radius: 8px;
  font-size: 0.8rem;
  color: var(--text-normal);
  background: rgba(0, 0, 0, 0.24);
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
  outline: none;
}

body.theme-light .sr-pop-select {
  background: rgba(255, 255, 255, 0.88);
}

.sr-pop-select:focus {
  border-color: var(--interactive-accent);
}

.sr-pop-hint {
  font-size: 0.71rem;
  color: var(--text-faint);
  line-height: 1.32;
}

.sr-pop-divider {
  height: 1px;
  background: var(--sg-glass-border, var(--background-modifier-border));
  opacity: 0.7;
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
  display: block;
  padding: 8px 16px 8px 18px;
  font-size: 0.84rem;
  line-height: 1.38;
  color: var(--text-muted);
  cursor: pointer;
  user-select: none;
  border-left: 2.5px solid transparent;
  transition: background 130ms ease, color 130ms ease, border-color 130ms ease;
}

.sr-toc-item-text {
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
  text-overflow: ellipsis;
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

.sr-sel-bar.is-mobile-dock {
  position: fixed;
  left: 12px !important;
  right: 12px !important;
  top: auto !important;
  bottom: max(14px, env(safe-area-inset-bottom));
  max-width: none;
  z-index: 60;
}

.sr-sel-bar.is-mobile-dock .sr-sel-actions {
  justify-content: stretch;
}

.sr-sel-bar.is-mobile-dock .sr-sel-btn {
  flex: 1 1 0;
  justify-content: center;
  min-height: 40px;
}

.sr-sel-bar.is-mobile-dock .sr-sel-note-input {
  width: 100%;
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
  user-select: text !important;
  -webkit-user-select: text !important;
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
  user-select: text !important;
  -webkit-user-select: text !important;
  cursor: text;
}

.sr-article *,
.sr-marks-footnote,
.sr-marks-footnote * {
  user-select: text !important;
  -webkit-user-select: text !important;
}

.sr-article.is-sans {
  font-family: var(--font-text);
  line-height: 1.72;
}

.sr-article.is-bionic {
  color: var(--text-muted);
}

.sr-article.is-bionic b.sr-bio {
  font-weight: 760;
  color: var(--text-normal);
}

.sr-article.lh-tight {
  line-height: 1.48;
}

.sr-article.lh-normal {
  line-height: 1.78;
}

.sr-article.lh-airy {
  line-height: 2.08;
}

/* =========================================================
   RSVP Speed-Reading Overlay
   ========================================================= */
.sr-rsvp-overlay {
  position: fixed;
  inset: 0;
  z-index: 120;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 20px;
  background: rgba(5, 8, 18, 0.72);
  backdrop-filter: blur(22px) saturate(165%);
  -webkit-backdrop-filter: blur(22px) saturate(165%);
}

body.theme-light .sr-rsvp-overlay {
  background: rgba(238, 242, 249, 0.78);
}

.sr-rsvp-overlay.is-hidden {
  display: none;
}

.sr-rsvp-card {
  width: min(560px, 100%);
  border-radius: 22px;
  padding: 22px 24px 20px;
  background: var(--sg-glass-elevated, var(--background-secondary));
  border: 1px solid var(--sg-glass-border-hover, var(--background-modifier-border));
  box-shadow: 0 24px 64px rgba(0, 0, 0, 0.55);
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.sr-rsvp-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.sr-rsvp-title {
  font-family: var(--font-interface);
  font-size: 0.86rem;
  font-weight: 680;
  color: var(--text-normal);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.sr-rsvp-counter {
  font-family: var(--font-interface);
  font-size: 0.76rem;
  color: var(--text-faint);
  font-variant-numeric: tabular-nums;
}

.sr-rsvp-stage {
  position: relative;
  min-height: 112px;
  border-radius: 16px;
  background: rgba(0, 0, 0, 0.28);
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 0 20px;
  cursor: pointer;
  overflow: hidden;
  user-select: none;
}

body.theme-light .sr-rsvp-stage {
  background: rgba(255, 255, 255, 0.82);
}

.sr-rsvp-stage::before,
.sr-rsvp-stage::after {
  content: "";
  position: absolute;
  left: 50%;
  transform: translateX(-50%);
  width: 2px;
  height: 14px;
  background: var(--interactive-accent, #58a6ff);
  opacity: 0.65;
  border-radius: 2px;
}

.sr-rsvp-stage::before {
  top: 0;
}

.sr-rsvp-stage::after {
  bottom: 0;
}

.sr-rsvp-word {
  width: 100%;
  display: grid;
  grid-template-columns: 1fr auto 1fr;
  align-items: baseline;
  font-size: clamp(1.7rem, 4.4vw, 2.55rem);
  font-weight: 620;
  letter-spacing: 0.015em;
  color: var(--text-normal);
  line-height: 1.2;
}

.sr-rsvp-pre {
  text-align: right;
  white-space: pre;
}

.sr-rsvp-orp {
  color: var(--interactive-accent, #58a6ff);
  font-weight: 800;
  text-align: center;
}

.sr-rsvp-post {
  text-align: left;
  white-space: pre;
}

.sr-rsvp-progress {
  height: 4px;
  border-radius: 99px;
  background: rgba(255, 255, 255, 0.09);
  overflow: hidden;
}

body.theme-light .sr-rsvp-progress {
  background: rgba(15, 23, 42, 0.10);
}

.sr-rsvp-progress-fill {
  height: 100%;
  width: 0%;
  border-radius: 99px;
  background: var(--interactive-accent, #58a6ff);
  transition: width 90ms linear;
}

.sr-rsvp-controls {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.sr-rsvp-group {
  display: flex;
  align-items: center;
  gap: 6px;
}

.sr-rsvp-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 5px;
  min-height: 36px;
  padding: 0 12px !important;
  border-radius: 10px !important;
  font-size: 0.8rem;
  font-weight: 620;
  color: var(--text-normal) !important;
  background: rgba(255, 255, 255, 0.06) !important;
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border)) !important;
  cursor: pointer;
}

.sr-rsvp-btn:hover {
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.18) !important;
}

.sr-rsvp-btn.is-primary {
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.28) !important;
  border-color: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.48) !important;
}

.sr-rsvp-wpm {
  min-width: 74px;
  text-align: center;
  font-family: var(--font-interface);
  font-size: 0.82rem;
  font-weight: 680;
  font-variant-numeric: tabular-nums;
  color: var(--text-normal);
}

.sr-rsvp-hint {
  font-family: var(--font-interface);
  font-size: 0.72rem;
  color: var(--text-faint);
  text-align: center;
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
  background: rgba(251, 191, 36, 0.34);
  color: inherit;
  border-radius: 3px;
  padding: 0 1px;
  transition: background 120ms ease, box-shadow 120ms ease;
}

.sr-article mark.sg-hl.is-current {
  background: rgba(249, 115, 22, 0.72);
  color: #fff;
  box-shadow: 0 0 0 2px rgba(249, 115, 22, 0.45);
  border-radius: 3px;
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
   «Мои отметки» Footnote Section Inside Reader Canvas
   ========================================================= */
.sr-marks-footnote {
  margin: 42px auto 0;
  padding: 20px 22px;
  border-radius: 16px;
  background: var(--sg-glass-card, rgba(18, 25, 44, 0.50));
  backdrop-filter: blur(20px) saturate(160%);
  -webkit-backdrop-filter: blur(20px) saturate(160%);
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
  font-family: var(--font-interface);
}

.sr-marks-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  margin-bottom: 14px;
  padding-bottom: 10px;
  border-bottom: 1px solid var(--sg-glass-border, var(--background-modifier-border));
}

.sr-marks-title {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  font-size: 0.96rem;
  font-weight: 700;
  color: var(--text-normal);
}

.sr-marks-title svg {
  width: 16px;
  height: 16px;
  color: var(--interactive-accent);
}

.sr-marks-item {
  padding: 12px 14px;
  margin-bottom: 10px;
  border-radius: 12px;
  background: rgba(255, 255, 255, 0.04);
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
  border-left: 3px solid var(--interactive-accent, #58a6ff);
}

.sr-marks-item:last-child {
  margin-bottom: 0;
}

.sr-marks-quote {
  font-family: Georgia, "Times New Roman", serif;
  font-size: 0.92rem;
  line-height: 1.5;
  color: var(--text-normal);
  cursor: pointer;
}

.sr-marks-comment {
  margin-top: 7px;
  padding-top: 7px;
  border-top: 1px dashed var(--sg-glass-border, var(--background-modifier-border));
  font-size: 0.85rem;
  line-height: 1.45;
  color: var(--text-muted);
}

.sr-marks-meta {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  margin-top: 8px;
  font-size: 0.74rem;
  color: var(--text-faint);
}

/* =========================================================
   Local File Import Modal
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

.secretar-import-hint {
  font-size: 0.78rem;
  color: var(--text-faint);
  line-height: 1.4;
}

.secretar-import-status {
  font-size: 0.84rem;
  color: var(--text-muted);
  margin-top: 10px;
}

/* =========================================================
   Interactive Liquid Glass Calendar View
   ========================================================= */
.sr-cal-root {
  height: 100%;
  overflow-y: auto;
  padding: 20px 24px 36px !important;
  box-sizing: border-box;
  font-family: var(--font-interface);
  color: var(--text-normal);
}

.sr-cal-root button {
  box-shadow: none;
  cursor: pointer;
}

.sr-cal-topbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 18px;
}

.sr-cal-nav {
  display: flex;
  align-items: center;
  gap: 8px;
}

.sr-cal-title {
  font-size: 1.32rem;
  font-weight: 720;
  letter-spacing: -0.02em;
  min-width: 170px;
  text-align: center;
  color: var(--text-normal);
}

.sr-cal-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  height: 32px;
  padding: 0 12px;
  border-radius: 999px;
  font-size: 0.83rem;
  font-weight: 600;
  color: var(--text-normal);
  background: var(--sg-glass-card, rgba(255, 255, 255, 0.06));
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
  transition: background 140ms ease, border-color 140ms ease;
}

.sr-cal-btn:hover {
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.18);
  border-color: var(--sg-glass-border-hover, var(--interactive-accent));
}

.sr-cal-btn.is-primary {
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.22);
  border-color: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.48);
}

.sr-cal-btn.is-icon {
  width: 32px;
  padding: 0;
  font-size: 1.05rem;
}

.sr-cal-filters {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.sr-cal-pill {
  padding: 5px 11px;
  border-radius: 999px;
  font-size: 0.79rem;
  font-weight: 560;
  color: var(--text-muted);
  background: var(--sg-glass-card, rgba(255, 255, 255, 0.04));
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
  transition: background 140ms ease, color 140ms ease, border-color 140ms ease;
}

.sr-cal-pill:hover {
  color: var(--text-normal);
  border-color: var(--sg-glass-border-hover, var(--interactive-accent));
}

.sr-cal-pill.is-active {
  color: var(--text-normal);
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.22);
  border-color: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.48);
}

.sr-cal-wrap {
  display: grid;
  grid-template-columns: minmax(0, 1.45fr) minmax(290px, 1fr);
  gap: 18px;
  align-items: start;
}

.sr-cal-main,
.sr-cal-side {
  padding: 16px;
  border-radius: 18px;
  background: var(--sg-glass-card, rgba(18, 25, 44, 0.54));
  backdrop-filter: blur(22px) saturate(165%);
  -webkit-backdrop-filter: blur(22px) saturate(165%);
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
  box-shadow: var(--sg-card-shadow, 0 12px 30px rgba(0, 0, 0, 0.32));
}

.sr-cal-grid {
  display: grid;
  grid-template-columns: repeat(7, minmax(0, 1fr));
  gap: 6px;
}

.sr-cal-dow {
  text-align: center;
  font-size: 0.72rem;
  font-weight: 680;
  text-transform: uppercase;
  letter-spacing: 0.06em;
  color: var(--text-faint);
  padding: 4px 0 8px;
}

.sr-cal-day {
  position: relative;
  min-height: 76px;
  padding: 8px;
  border-radius: 13px;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  background: rgba(255, 255, 255, 0.03);
  border: 1px solid transparent;
  cursor: pointer;
  transition: background 140ms ease, border-color 140ms ease, transform 140ms ease;
}

body.theme-light .sr-cal-day {
  background: rgba(15, 23, 42, 0.03);
}

.sr-cal-day:hover {
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.11);
  border-color: var(--sg-glass-border, var(--background-modifier-border));
  transform: translateY(-1px);
}

.sr-cal-day.is-other {
  opacity: 0.38;
}

.sr-cal-day.is-today {
  border-color: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.65);
  box-shadow: inset 0 0 0 1px rgba(var(--sg-accent-rgb, 88, 166, 255), 0.25);
}

.sr-cal-day.is-selected {
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.20) !important;
  border-color: var(--interactive-accent, #58a6ff) !important;
}

.sr-cal-day-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.sr-cal-num {
  font-size: 0.86rem;
  font-weight: 650;
  font-variant-numeric: tabular-nums;
  color: var(--text-normal);
}

.sr-cal-count {
  font-size: 0.68rem;
  font-weight: 700;
  padding: 1px 6px;
  border-radius: 999px;
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.20);
  color: var(--text-normal);
}

.sr-cal-dots {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  margin-top: 6px;
}

.sr-cal-dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
}

.sr-cal-side-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding-bottom: 12px;
  margin-bottom: 12px;
  border-bottom: 1px solid var(--sg-glass-border, var(--background-modifier-border));
}

.sr-cal-side-title {
  font-size: 1.02rem;
  font-weight: 700;
  color: var(--text-normal);
}

.sr-cal-side-sub {
  font-size: 0.78rem;
  color: var(--text-faint);
  margin-top: 2px;
}

.sr-cal-composer {
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin-bottom: 14px;
  padding: 12px;
  border-radius: 12px;
  background: rgba(0, 0, 0, 0.16);
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
}

body.theme-light .sr-cal-composer {
  background: rgba(255, 255, 255, 0.7);
}

.sr-cal-composer input,
.sr-cal-composer textarea {
  width: 100%;
  box-sizing: border-box;
  padding: 7px 10px;
  border-radius: 9px;
  font-size: 0.84rem;
  color: var(--text-normal);
  background: rgba(255, 255, 255, 0.05);
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
  outline: none;
}

.sr-cal-composer textarea {
  min-height: 74px;
  resize: vertical;
}

.sr-cal-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
  max-height: 560px;
  overflow-y: auto;
}

.sr-cal-entry {
  display: flex;
  gap: 10px;
  padding: 10px 12px;
  border-radius: 12px;
  background: rgba(255, 255, 255, 0.04);
  border: 1px solid var(--sg-glass-border, var(--background-modifier-border));
  cursor: pointer;
  transition: background 140ms ease, border-color 140ms ease, transform 140ms ease;
}

.sr-cal-entry:hover {
  background: rgba(var(--sg-accent-rgb, 88, 166, 255), 0.12);
  border-color: var(--sg-glass-border-hover, var(--interactive-accent));
  transform: translateX(2px);
}

.sr-cal-entry-time {
  flex-shrink: 0;
  font-size: 0.78rem;
  font-weight: 700;
  font-variant-numeric: tabular-nums;
  color: var(--interactive-accent, #58a6ff);
  min-width: 44px;
  padding-top: 2px;
}

.sr-cal-entry-body {
  min-width: 0;
  flex: 1 1 auto;
}

.sr-cal-entry-head {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-wrap: wrap;
}

.sr-cal-entry-title {
  font-size: 0.88rem;
  font-weight: 650;
  color: var(--text-normal);
  line-height: 1.3;
}

.sr-cal-entry-shelf {
  font-size: 0.69rem;
  font-weight: 620;
  padding: 1px 7px;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.07);
  color: var(--text-muted);
}

.sr-cal-entry-rating {
  font-size: 0.71rem;
  font-weight: 680;
  color: #fcd34d;
}

.sr-cal-entry-snip {
  margin-top: 4px;
  font-size: 0.79rem;
  line-height: 1.38;
  color: var(--text-muted);
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

.sr-cal-empty {
  padding: 28px 14px;
  text-align: center;
  color: var(--text-faint);
  font-size: 0.85rem;
}

@media (max-width: 900px) {
  .sr-cal-wrap {
    grid-template-columns: 1fr;
  }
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
    padding: 24px 18px 88px;
  }
  .sr-icon-btn {
    min-width: 38px;
    min-height: 38px;
  }
  .sr-seg-btn {
    min-height: 36px;
  }
  .sr-popover {
    left: 10px;
    right: 10px;
    width: auto;
  }
  .sr-search-bar {
    left: 10px;
    right: 10px;
  }
  .sr-search-input {
    flex: 1 1 auto;
    width: auto;
    min-width: 90px;
  }
  .sr-footer-nav {
    flex-direction: column;
  }
  .sr-nav-card {
    max-width: 100%;
  }
}

@media (max-width: 640px) {
  .sr-cal-day {
    min-height: 54px;
    padding: 5px;
  }
  .sr-rsvp-card {
    padding: 18px 16px 16px;
  }
}
"#;

const PLUGIN_MAIN_JS: &str = r###"/* secretar-reader-v9 */
"use strict";

const { Plugin, FileView, ItemView, Modal, Notice, Platform, setIcon } = require("obsidian");

const BUILTIN_FONTS = [
  { key: "serif", label: "Книжный", stack: 'Georgia, "Cambria", "Charter", "Times New Roman", serif' },
  { key: "palatino", label: "Классика", stack: '"Palatino Linotype", "Book Antiqua", Palatino, Georgia, serif' },
  { key: "editorial", label: "Журнальный", stack: '"PT Serif", "Noto Serif", Cambria, Georgia, serif' },
  { key: "sans", label: "Современный", stack: 'var(--font-text), Inter, Roboto, "Segoe UI", sans-serif' },
  { key: "legible", label: "Чёткий", stack: '"Atkinson Hyperlegible", Verdana, "Segoe UI", Tahoma, sans-serif' },
  { key: "mono", label: "Моно", stack: 'var(--font-monospace), "JetBrains Mono", Consolas, monospace' },
];

const CUSTOM_FONT_EXTS = new Set(["ttf", "otf", "woff", "woff2"]);

const LINE_HEIGHT_PRESETS = {
  tight: { label: "Плотно", value: 1.48 },
  normal: { label: "Обычно", value: 1.78 },
  airy: { label: "Свободно", value: 2.08 },
};

function isMobileRuntime() {
  return Boolean(Platform && Platform.isMobile);
}

function getFontStack(fontKey, customFonts) {
  const key = String(fontKey || "serif");
  if (key.startsWith("custom:")) {
    const family = key.slice(7);
    if (family) return '"' + family.replace(/"/g, "") + '", Georgia, serif';
  }
  if (Array.isArray(customFonts)) {
    const foundCustom = customFonts.find((f) => f.value === key);
    if (foundCustom) return '"' + foundCustom.family.replace(/"/g, "") + '", Georgia, serif';
  }
  const preset = BUILTIN_FONTS.find((f) => f.key === key);
  return preset ? preset.stack : BUILTIN_FONTS[0].stack;
}

const PLUGIN_ID = "secretar-reader";
const VIEW_TYPE = "secretar-reader-view";
const VIEW_TYPE_CALENDAR = "secretar-calendar-view";

function pad2(n) {
  return String(n).padStart(2, "0");
}

function formatLocalDate(d) {
  const dt = d instanceof Date ? d : new Date(d);
  return dt.getFullYear() + "-" + pad2(dt.getMonth() + 1) + "-" + pad2(dt.getDate());
}

function formatLocalTime(d) {
  const dt = d instanceof Date ? d : new Date(d);
  return pad2(dt.getHours()) + ":" + pad2(dt.getMinutes());
}

function formatLocalDateTime(d) {
  const dt = d instanceof Date ? d : new Date(d);
  return formatLocalDate(dt) + "T" + formatLocalTime(dt) + ":" + pad2(dt.getSeconds());
}

const RU_MONTHS = [
  "Январь", "Февраль", "Март", "Апрель", "Май", "Июнь",
  "Июль", "Август", "Сентябрь", "Октябрь", "Ноябрь", "Декабрь"
];
const RU_MONTHS_GEN = [
  "января", "февраля", "марта", "апреля", "мая", "июня",
  "июля", "августа", "сентября", "октября", "ноября", "декабря"
];

function formatDisplayDateRu(dateStr) {
  const parts = String(dateStr || "").split("-");
  if (parts.length !== 3) return dateStr;
  const y = Number(parts[0]);
  const m = Number(parts[1]) - 1;
  const day = Number(parts[2]);
  return day + " " + (RU_MONTHS_GEN[m] || parts[1]) + " " + y;
}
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
  const dt = hl.createdAt ? new Date(hl.createdAt) : new Date();
  const stamp = formatLocalDate(dt) + ", " + formatLocalTime(dt);
  const headLabel = (hl.chapterLabel ? (hl.chapterLabel + " · ") : "") + stamp;
  const quoteLines = String(hl.quote || "").trim().split(/\r?\n/).map((l) => "> " + l).join("\n");
  let block = "> [!note] " + headLabel + "\n" + quoteLines;
  if (hl.note && hl.note.trim()) {
    const noteLines = hl.note.trim().split(/\r?\n/).map((l, idx) => idx === 0 ? "> **Комментарий:** " + l : "> " + l).join("\n");
    block += "\n>\n" + noteLines;
  }
  return block;
}

function appendHighlightSection(markdown, calloutBlock) {
  const isEn = markdown.includes("> [!info] Card") && !markdown.includes("> [!info] Карточка");
  const heading = isEn ? "## My Highlights" : "## Мои отметки";
  const norm = markdown.replace(/\r\n/g, "\n");

  const existingHeading = norm.includes("## Мои отметки")
    ? "## Мои отметки"
    : norm.includes("## Цитаты и заметки")
      ? "## Цитаты и заметки"
      : norm.includes("## My Highlights")
        ? "## My Highlights"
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
    this.searchMatches = [];
    this.searchIdx = -1;
    this.searchWholeWord = false;
    this.txtContent = "";
    this.pendingSelectionText = "";
    this.keyHandler = null;
    this.outsideClickHandler = null;
    this.mouseUpHandler = null;
    this.touchEndHandler = null;
    this.selectionChangeHandler = null;
    this.selTimer = null;
    this.rsvpOverlayEl = null;
    this.rsvpTimer = null;
    this.rsvpPlaying = false;
    this.rsvpWords = [];
    this.rsvpIdx = 0;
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
      if (!isMobileRuntime() && typeof this.app.openWithDefaultApp === "function") {
        const openBtn = empty.createEl("button", { cls: "sr-nav-card", text: "Открыть системной программой" });
        openBtn.addEventListener("click", () => this.app.openWithDefaultApp(file.path));
      }
      return;
    }

    if (this.chapterIdx >= this.book.chapters.length) this.chapterIdx = 0;
    this.tocVisible = !isMobileRuntime() && (this.book.chapters.length > 1 || this.plugin.getHighlights(file.path).length > 0);
    await this.plugin.loadCustomVaultFonts();
    this.buildUi();
    await this.renderCurrentChapter(saved ? saved.scroll || 0 : 0, null);

    this.keyHandler = (ev) => {
      if (!this.contentEl.isShown()) return;
      if (this.rsvpOverlayEl && !this.rsvpOverlayEl.hasClass("is-hidden")) {
        if ((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === "f") {
        ev.preventDefault();
        this.toggleSearch(true);
        return;
      }
      if (ev.key === "F3" && this.searchOpen) {
        ev.preventDefault();
        this.stepSearch(ev.shiftKey ? -1 : 1);
        return;
      }
      if (ev.key === "Escape") {
          ev.preventDefault();
          this.closeRsvpOverlay();
          return;
        }
        if (ev.key === " ") {
          ev.preventDefault();
          this.toggleRsvpPlay();
          return;
        }
        if (ev.key === "ArrowLeft") {
          ev.preventDefault();
          this.stepRsvp(-15);
          return;
        }
        if (ev.key === "ArrowRight") {
          ev.preventDefault();
          this.stepRsvp(15);
          return;
        }
        return;
      }
      if ((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === "f") {
        ev.preventDefault();
        this.toggleSearch(true);
        return;
      }
      if (ev.key === "F3" && this.searchOpen) {
        ev.preventDefault();
        this.stepSearch(ev.shiftKey ? -1 : 1);
        return;
      }
      if (ev.key === "Escape") {
        if (this.popoverOpen) this.togglePopover(false);
        if (this.searchOpen) this.toggleSearch(false);
        this.hideSelectionBar();
        return;
      }
      if (this.isEditingTxt) return;
      const tag = (ev.target && ev.target.tagName) || "";
      if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") return;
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

    this.mouseUpHandler = (ev) => {
      if (this.selBarEl && this.selBarEl.contains(ev.target)) return;
      setTimeout(() => this.handleSelectionChange(), 15);
    };
    document.addEventListener("mouseup", this.mouseUpHandler);

    this.touchEndHandler = (ev) => {
      if (this.selBarEl && this.selBarEl.contains(ev.target)) return;
      setTimeout(() => this.handleSelectionChange(), 160);
    };
    document.addEventListener("touchend", this.touchEndHandler);

    this.selectionChangeHandler = () => {
      if (this.selTimer) clearTimeout(this.selTimer);
      this.selTimer = setTimeout(() => {
        if (this.selBarEl && !this.selBarEl.hasClass("is-hidden")) {
          if (this.selBarEl.querySelector("textarea")) return;
        }
        this.handleSelectionChange();
      }, 120);
    };
    document.addEventListener("selectionchange", this.selectionChangeHandler);
  }

  cleanupListeners() {
    this.stopRsvpTimer();
    if (this.selTimer) {
      clearTimeout(this.selTimer);
      this.selTimer = null;
    }
    if (this.keyHandler) {
      document.removeEventListener("keydown", this.keyHandler);
      this.keyHandler = null;
    }
    if (this.outsideClickHandler) {
      document.removeEventListener("mousedown", this.outsideClickHandler);
      this.outsideClickHandler = null;
    }
    if (this.mouseUpHandler) {
      document.removeEventListener("mouseup", this.mouseUpHandler);
      this.mouseUpHandler = null;
    }
    if (this.touchEndHandler) {
      document.removeEventListener("touchend", this.touchEndHandler);
      this.touchEndHandler = null;
    }
    if (this.selectionChangeHandler) {
      document.removeEventListener("selectionchange", this.selectionChangeHandler);
      this.selectionChangeHandler = null;
    }
  }

  async onUnloadFile(file) {
    this.closeRsvpOverlay();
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

    this.searchBtn = this.makeIconBtn(right, "search", "Поиск (Ctrl+F)", () => {
      this.toggleSearch(!this.searchOpen);
    });

    if (EDITABLE_TEXT_EXTS.has(this.book.kind)) {
      this.editBtn = this.makeIconBtn(right, "pencil", "Редактировать", () => this.toggleTxtEdit());
      this.saveBtn = this.makeIconBtn(right, "save", "Сохранить (Ctrl+S)", () => this.saveTxtEdits());
      this.saveBtn.style.display = "none";
    }

    this.bionicBtn = this.makeIconBtn(right, "zap", "Бионическое чтение", () => {
      this.plugin.data.bionicReading = !this.plugin.data.bionicReading;
      this.plugin.saveSettings();
      this.syncBionicUi();
    });
    this.bionicBtn.toggleClass("is-active", Boolean(this.plugin.data.bionicReading));

    this.rsvpBtn = this.makeIconBtn(right, "gauge", "Скорочтение (RSVP)", () => {
      this.openRsvpOverlay();
    });

    this.aaBtn = right.createEl("button", { cls: "sr-icon-btn" });
    this.aaBtn.setAttribute("title", "Оформление текста и шрифты");
    this.aaBtn.createSpan({ cls: "sr-aa-label", text: "Aa" });
    this.aaBtn.addEventListener("click", () => this.togglePopover(!this.popoverOpen));

    if (!isMobileRuntime() && typeof this.app.openWithDefaultApp === "function") {
      this.makeIconBtn(right, "external-link", "Открыть в системе", () => {
        if (this.file) this.app.openWithDefaultApp(this.file.path);
      });
    }

    const progTrack = bar.createDiv({ cls: "sr-progress-track" });
    this.progressFillEl = progTrack.createDiv({ cls: "sr-progress-fill" });

    /* --- Floating Chrome-style Find Bar --- */
    this.searchBarEl = this.contentEl.createDiv({ cls: "sr-search-bar is-hidden" });
    this.searchInput = this.searchBarEl.createEl("input", {
      cls: "sr-search-input",
      type: "search",
      placeholder: "Поиск в главе…",
    });
    this.searchInput.addEventListener("input", () => this.highlightSearch(this.searchInput.value));
    this.searchInput.addEventListener("keydown", (ev) => {
      if (ev.key === "Enter") {
        ev.preventDefault();
        this.stepSearch(ev.shiftKey ? -1 : 1);
      } else if (ev.key === "ArrowDown") {
        ev.preventDefault();
        this.stepSearch(1);
      } else if (ev.key === "ArrowUp") {
        ev.preventDefault();
        this.stepSearch(-1);
      } else if (ev.key === "Escape") {
        ev.preventDefault();
        this.toggleSearch(false);
      }
    });
    this.searchCountEl = this.searchBarEl.createSpan({ cls: "sr-search-count" });
    this.searchWordBtn = this.searchBarEl.createEl("button", { cls: "sr-search-mode-btn", text: "Слово" });
    this.searchWordBtn.setAttribute("title", "Только слово целиком");
    this.searchWordBtn.addEventListener("click", () => {
      this.searchWholeWord = !this.searchWholeWord;
      this.searchWordBtn.toggleClass("is-active", this.searchWholeWord);
      this.highlightSearch(this.searchInput.value);
      this.searchInput.focus();
    });
    this.searchBarEl.createDiv({ cls: "sr-search-sep" });
    this.searchPrevBtn = this.makeIconBtn(this.searchBarEl, "chevron-up", "Предыдущее (Shift+Enter / ↑)", () => {
      this.stepSearch(-1);
    });
    this.searchNextBtn = this.makeIconBtn(this.searchBarEl, "chevron-down", "Следующее (Enter / ↓)", () => {
      this.stepSearch(1);
    });
    this.searchCloseBtn = this.makeIconBtn(this.searchBarEl, "x", "Закрыть (Esc)", () => {
      this.toggleSearch(false);
    });
    this.updateSearchControls();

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
    this.tabNotesBtn = tabSeg.createEl("button", { cls: "sr-seg-btn", text: "Мои отметки" });
    this.tabTocBtn.addEventListener("click", () => this.switchDrawerTab("toc"));
    this.tabNotesBtn.addEventListener("click", () => this.switchDrawerTab("notes"));

    this.tocListEl = this.tocEl.createDiv({ cls: "sr-toc-list" });
    this.tocItems = this.book.chapters.map((ch, idx) => {
      const item = this.tocListEl.createDiv({ cls: "sr-toc-item" });
      item.createSpan({ cls: "sr-toc-item-text", text: ch.label });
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
    this.tabNotesBtn.setText(highlights.length > 0 ? ("Мои отметки (" + highlights.length + ")") : "Мои отметки");
    this.notesListEl.empty();

    const openCardBtn = this.notesListEl.createEl("button", { cls: "sr-open-article-btn" });
    setIcon(openCardBtn.createSpan(), "file-text");
    openCardBtn.createSpan({ text: "Открыть карточку" });
    openCardBtn.addEventListener("click", () => this.openLinkedCard());

    if (highlights.length === 0) {
      const hint = this.notesListEl.createDiv({ cls: "secretar-import-hint" });
      hint.style.padding = "14px 4px";
      hint.setText("Выдели любой фрагмент текста в книге и нажми «Цитата» или «Комментарий» — он сразу появится в разделе «Мои отметки» внизу книги и в её карточке.");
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
    if (this.footnoteEl && (this.footnoteEl.contains(sel.anchorNode) || this.footnoteEl.contains(sel.focusNode))) return;

    const range = sel.getRangeAt(0);
    const rect = range.getBoundingClientRect();
    const rootRect = this.contentEl.getBoundingClientRect();
    this.pendingSelectionText = text;
    this.showSelectionActionBar(rect.left - rootRect.left, rect.top - rootRect.top, rect.width);
  }

  positionPopover(relX, relY, width) {
    const mobileDock = isMobileRuntime() || this.contentEl.clientWidth <= 780;
    this.selBarEl.toggleClass("is-mobile-dock", mobileDock);
    if (mobileDock) {
      this.selBarEl.style.left = "";
      this.selBarEl.style.top = "";
      return;
    }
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

    const quoteBtn = actions.createEl("button", { cls: "sr-sel-btn is-primary" });
    setIcon(quoteBtn.createSpan(), "quote");
    quoteBtn.createSpan({ text: "Цитата" });
    quoteBtn.addEventListener("mousedown", (ev) => ev.preventDefault());
    quoteBtn.addEventListener("click", async () => {
      const q = this.pendingSelectionText;
      this.hideSelectionBar();
      window.getSelection()?.removeAllRanges();
      await this.saveHighlight(q, "");
    });

    const noteBtn = actions.createEl("button", { cls: "sr-sel-btn" });
    setIcon(noteBtn.createSpan(), "message-square-plus");
    noteBtn.createSpan({ text: "Комментарий" });
    noteBtn.addEventListener("mousedown", (ev) => ev.preventDefault());
    noteBtn.addEventListener("click", () => {
      this.expandNoteInput(relX, relY, width);
    });

    this.positionPopover(relX, relY, width);
  }

  expandNoteInput(relX, relY, width) {
    this.selBarEl.empty();
    const ta = this.selBarEl.createEl("textarea", {
      cls: "sr-sel-note-input",
      placeholder: "Комментарий к цитате…",
    });
    const actions = this.selBarEl.createDiv({ cls: "sr-sel-actions" });
    const saveBtn = actions.createEl("button", { cls: "sr-sel-btn is-primary", text: "Сохранить в «Мои отметки»" });
    const cancelBtn = actions.createEl("button", { cls: "sr-sel-btn", text: "Отмена" });

    const commit = async () => {
      const q = this.pendingSelectionText;
      const n = ta.value.trim();
      this.hideSelectionBar();
      window.getSelection()?.removeAllRanges();
      await this.saveHighlight(q, n);
    };

    saveBtn.addEventListener("mousedown", (ev) => ev.preventDefault());
    saveBtn.addEventListener("click", commit);
    cancelBtn.addEventListener("mousedown", (ev) => ev.preventDefault());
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
    this.renderMarksFootnote();
    this.applySavedHighlights();
    await this.syncHighlightToCard(hl);
  }

  async deleteHighlight(hl) {
    if (!this.file) return;
    this.plugin.removeHighlight(this.file.path, hl.id);
    this.renderNotesSidebar();
    this.renderMarksFootnote();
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
      const now = new Date();
      const today = formatLocalDate(now);
      const timeStr = formatLocalTime(now);
      const dtStr = formatLocalDateTime(now);
      const md =
        '---\nid: "' + Math.random().toString(16).slice(2, 10) + '"\n' +
        'title: "' + title.replace(/"/g, '\\"') + '"\n' +
        'shelf: "Книги"\ntype: "book"\nstatus: "хочу прочитать"\n' +
        "created: " + today + '\ncreated_time: "' + timeStr + '"\ncreated_at: ' + dtStr + '\nsource_url: ""\ncover: ""\n' +
        'file: "' + this.file.path + '"\ntags: []\naliases: []\n---\n\n' +
        "# " + title + "\n\n> [!info] Карточка\n> - **Полка:** Книги\n> - **Дата:** " + formatDisplayDateRu(today) + ", " + timeStr + "\n> - **Файл:** [[" + this.file.path + "]]\n\n";
      card = await this.app.vault.create(path, md);
    }
    const existing = await this.app.vault.read(card);
    const updated = appendHighlightSection(existing, buildHighlightCallout(hl));
    await this.app.vault.modify(card, updated);
    new Notice("Сохранено в «Мои отметки» (" + card.basename + ")");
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
    const fontSelect = fontRow.createEl("select", { cls: "sr-pop-select" });
    BUILTIN_FONTS.forEach((f) => {
      const opt = fontSelect.createEl("option", { text: f.label });
      opt.value = f.key;
    });
    const customFonts = this.plugin.customFonts || [];
    if (customFonts.length > 0) {
      const grp = fontSelect.createEl("optgroup");
      grp.label = "Свои шрифты (assets/fonts)";
      customFonts.forEach((cf) => {
        const opt = grp.createEl("option", { text: cf.label });
        opt.value = cf.value;
      });
    }
    const syncFont = () => {
      const cur = this.plugin.data.fontFamily || "serif";
      fontSelect.value = cur;
      if (fontSelect.value !== cur) fontSelect.value = "serif";
      if (this.articleEl) {
        this.articleEl.style.fontFamily = getFontStack(cur, this.plugin.customFonts);
        this.articleEl.toggleClass("is-sans", cur === "sans" || cur === "legible");
      }
    };
    fontSelect.addEventListener("change", () => {
      this.plugin.data.fontFamily = fontSelect.value;
      this.plugin.saveSettings();
      syncFont();
    });
    fontRow.createDiv({ cls: "sr-pop-hint", text: "Свои шрифты: assets/fonts/ (.ttf, .otf, .woff, .woff2)" });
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

    const lhRow = this.popoverEl.createDiv({ cls: "sr-pop-row" });
    lhRow.createDiv({ cls: "sr-pop-label", text: "Межстрочный интервал" });
    const lhSeg = lhRow.createDiv({ cls: "sr-seg" });
    const lhBtns = Object.entries(LINE_HEIGHT_PRESETS).map(([key, info]) => {
      const b = lhSeg.createEl("button", { cls: "sr-seg-btn", text: info.label });
      b.addEventListener("click", () => {
        this.plugin.data.lineHeight = key;
        this.plugin.saveSettings();
        syncLineHeight();
      });
      return { key, el: b };
    });
    const syncLineHeight = () => {
      const cur = this.plugin.data.lineHeight || "normal";
      const preset = LINE_HEIGHT_PRESETS[cur] || LINE_HEIGHT_PRESETS.normal;
      lhBtns.forEach((b) => b.el.toggleClass("is-active", b.key === cur));
      if (this.articleEl) {
        this.articleEl.removeClass("lh-tight", "lh-normal", "lh-airy");
        this.articleEl.addClass("lh-" + cur);
        this.articleEl.style.lineHeight = String(preset.value);
      }
    };
    syncLineHeight();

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

    this.popoverEl.createDiv({ cls: "sr-pop-divider" });

    const speedRow = this.popoverEl.createDiv({ cls: "sr-pop-row" });
    speedRow.createDiv({ cls: "sr-pop-label", text: "Скорочтение" });
    const bionicBtn = speedRow.createEl("button", { cls: "sr-rsvp-btn" });
    this.popBionicBtn = bionicBtn;
    const syncBionicLabel = () => {
      const on = Boolean(this.plugin.data.bionicReading);
      bionicBtn.toggleClass("is-primary", on);
      bionicBtn.setText(on ? "Бионическое чтение: Вкл" : "Бионическое чтение: Выкл");
    };
    bionicBtn.addEventListener("click", () => {
      this.plugin.data.bionicReading = !this.plugin.data.bionicReading;
      this.plugin.saveSettings();
      this.syncBionicUi();
      syncBionicLabel();
    });
    syncBionicLabel();

    const rsvpOpenBtn = speedRow.createEl("button", { cls: "sr-rsvp-btn is-primary", text: "Открыть RSVP-режим (" + (this.plugin.data.rsvpWpm || 320) + " сл/мин)" });
    rsvpOpenBtn.addEventListener("click", () => {
      this.togglePopover(false);
      this.openRsvpOverlay();
    });
  }

  syncBionicUi() {
    const on = Boolean(this.plugin.data.bionicReading);
    if (this.bionicBtn) this.bionicBtn.toggleClass("is-active", on);
    if (this.popBionicBtn) {
      this.popBionicBtn.toggleClass("is-primary", on);
      this.popBionicBtn.setText(on ? "Бионическое чтение: Вкл" : "Бионическое чтение: Выкл");
    }
    if (!this.articleEl) return;
    if (on) {
      this.applyBionicReading(this.articleEl);
    } else {
      this.clearBionicReading(this.articleEl);
    }
  }

  clearBionicReading(root) {
    if (!root) return;
    root.removeClass("is-bionic");
    root.querySelectorAll("b.sr-bio").forEach((el) => {
      const parent = el.parentNode;
      if (!parent) return;
      parent.replaceChild(document.createTextNode(el.textContent || ""), el);
      parent.normalize();
    });
  }

  applyBionicReading(root) {
    if (!root) return;
    this.clearBionicReading(root);
    root.addClass("is-bionic");
    const wordRe = /[A-Za-zА-Яа-яЁё0-9]+/g;
    const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT, {
      acceptNode: (node) => {
        if (!node.nodeValue || !node.nodeValue.trim()) return NodeFilter.FILTER_REJECT;
        const p = node.parentElement;
        if (!p) return NodeFilter.FILTER_REJECT;
        if (p.closest("pre, code, script, style, mark.sg-hl, .sr-marks-footnote, .sr-footer-nav, .sr-book-meta, b.sr-bio")) {
          return NodeFilter.FILTER_REJECT;
        }
        return NodeFilter.FILTER_ACCEPT;
      },
    });
    const nodes = [];
    let cur;
    while ((cur = walker.nextNode())) nodes.push(cur);

    for (const tn of nodes) {
      const text = tn.nodeValue;
      wordRe.lastIndex = 0;
      let match;
      let lastIdx = 0;
      let touched = false;
      const frag = document.createDocumentFragment();
      while ((match = wordRe.exec(text)) !== null) {
        const word = match[0];
        if (word.length < 2 || !/[A-Za-zА-Яа-яЁё]/.test(word)) continue;
        touched = true;
        if (match.index > lastIdx) frag.appendChild(document.createTextNode(text.slice(lastIdx, match.index)));
        const boldLen = Math.min(6, Math.max(1, Math.ceil(word.length * 0.45)));
        const b = document.createElement("b");
        b.className = "sr-bio";
        b.textContent = word.slice(0, boldLen);
        frag.appendChild(b);
        if (boldLen < word.length) frag.appendChild(document.createTextNode(word.slice(boldLen)));
        lastIdx = match.index + word.length;
      }
      if (touched) {
        if (lastIdx < text.length) frag.appendChild(document.createTextNode(text.slice(lastIdx)));
        tn.parentNode?.replaceChild(frag, tn);
      }
    }
  }

  extractRsvpWords() {
    if (!this.articleEl) return [];
    const clone = this.articleEl.cloneNode(true);
    clone.querySelectorAll(".sr-marks-footnote, .sr-footer-nav, script, style").forEach((el) => el.remove());
    const text = (clone.textContent || "").replace(/\s+/g, " ").trim();
    return text ? text.split(" ").filter(Boolean) : [];
  }

  rsvpPivotIndex(word) {
    const core = String(word || "").replace(/^[^\p{L}\p{N}]+/u, "");
    const lead = word.length - core.length;
    const len = core.replace(/[^\p{L}\p{N}]+$/u, "").length || word.length;
    const offset = len <= 1 ? 0 : len <= 5 ? 1 : len <= 9 ? 2 : len <= 13 ? 3 : 4;
    return Math.min(word.length - 1, lead + offset);
  }

  rsvpDelayMs(word) {
    const wpm = Math.max(150, Math.min(750, this.plugin.data.rsvpWpm || 320));
    const base = 60000 / wpm;
    if (/[.!?…]$/.test(word)) return base * 2.1;
    if (/[,;:—–-]$/.test(word)) return base * 1.5;
    if (word.length > 10) return base * 1.25;
    return base;
  }

  stopRsvpTimer() {
    this.rsvpPlaying = false;
    if (this.rsvpTimer) {
      clearTimeout(this.rsvpTimer);
      this.rsvpTimer = null;
    }
    if (this.rsvpPlayBtn) this.rsvpPlayBtn.setText("▶ Пуск");
  }

  closeRsvpOverlay() {
    this.stopRsvpTimer();
    if (this.rsvpOverlayEl) {
      this.rsvpOverlayEl.remove();
      this.rsvpOverlayEl = null;
    }
    this.rsvpPlayBtn = null;
    this.rsvpWordPre = null;
    this.rsvpWordOrp = null;
    this.rsvpWordPost = null;
    this.rsvpCounterEl = null;
    this.rsvpProgFillEl = null;
    this.rsvpWpmEl = null;
  }

  renderRsvpWord() {
    if (!this.rsvpWordOrp || !this.rsvpWords.length) return;
    const idx = Math.max(0, Math.min(this.rsvpWords.length - 1, this.rsvpIdx));
    this.rsvpIdx = idx;
    const word = this.rsvpWords[idx];
    const pivot = this.rsvpPivotIndex(word);
    this.rsvpWordPre.setText(word.slice(0, pivot));
    this.rsvpWordOrp.setText(word.charAt(pivot));
    this.rsvpWordPost.setText(word.slice(pivot + 1));
    if (this.rsvpCounterEl) this.rsvpCounterEl.setText((idx + 1) + " / " + this.rsvpWords.length);
    if (this.rsvpProgFillEl) {
      this.rsvpProgFillEl.style.width = Math.round(((idx + 1) / this.rsvpWords.length) * 100) + "%";
    }
  }

  scheduleRsvpTick() {
    if (!this.rsvpPlaying) return;
    if (this.rsvpIdx >= this.rsvpWords.length - 1) {
      this.stopRsvpTimer();
      return;
    }
    const delay = this.rsvpDelayMs(this.rsvpWords[this.rsvpIdx] || "");
    this.rsvpTimer = setTimeout(() => {
      if (!this.rsvpPlaying) return;
      this.rsvpIdx += 1;
      this.renderRsvpWord();
      this.scheduleRsvpTick();
    }, delay);
  }

  toggleRsvpPlay() {
    if (this.rsvpPlaying) {
      this.stopRsvpTimer();
      return;
    }
    if (!this.rsvpWords.length) return;
    if (this.rsvpIdx >= this.rsvpWords.length - 1) this.rsvpIdx = 0;
    this.rsvpPlaying = true;
    if (this.rsvpPlayBtn) this.rsvpPlayBtn.setText("⏸ Пауза");
    this.renderRsvpWord();
    this.scheduleRsvpTick();
  }

  stepRsvp(delta) {
    if (!this.rsvpWords.length) return;
    this.rsvpIdx = Math.max(0, Math.min(this.rsvpWords.length - 1, this.rsvpIdx + delta));
    this.renderRsvpWord();
  }

  openRsvpOverlay() {
    this.closeRsvpOverlay();
    this.rsvpWords = this.extractRsvpWords();
    if (!this.rsvpWords.length) {
      new Notice("В этой главе нет текста для скорочтения.");
      return;
    }
    this.rsvpIdx = 0;

    const overlay = document.body.createDiv({ cls: "sr-rsvp-overlay" });
    this.rsvpOverlayEl = overlay;
    overlay.addEventListener("click", (ev) => {
      if (ev.target === overlay) this.closeRsvpOverlay();
    });

    const card = overlay.createDiv({ cls: "sr-rsvp-card" });
    const head = card.createDiv({ cls: "sr-rsvp-head" });
    const ch = this.book && this.book.chapters[this.chapterIdx];
    head.createDiv({ cls: "sr-rsvp-title", text: (ch ? ch.label : (this.book && this.book.title)) || "Скорочтение" });
    this.rsvpCounterEl = head.createDiv({ cls: "sr-rsvp-counter" });
    const closeBtn = head.createEl("button", { cls: "sr-rsvp-btn", text: "✕" });
    closeBtn.addEventListener("click", () => this.closeRsvpOverlay());

    const stage = card.createDiv({ cls: "sr-rsvp-stage" });
    stage.addEventListener("click", () => this.toggleRsvpPlay());
    const wordEl = stage.createDiv({ cls: "sr-rsvp-word" });
    this.rsvpWordPre = wordEl.createSpan({ cls: "sr-rsvp-pre" });
    this.rsvpWordOrp = wordEl.createSpan({ cls: "sr-rsvp-orp" });
    this.rsvpWordPost = wordEl.createSpan({ cls: "sr-rsvp-post" });

    const prog = card.createDiv({ cls: "sr-rsvp-progress" });
    this.rsvpProgFillEl = prog.createDiv({ cls: "sr-rsvp-progress-fill" });

    const controls = card.createDiv({ cls: "sr-rsvp-controls" });
    const navGrp = controls.createDiv({ cls: "sr-rsvp-group" });
    const backBtn = navGrp.createEl("button", { cls: "sr-rsvp-btn", text: "◀ −15" });
    backBtn.addEventListener("click", () => this.stepRsvp(-15));
    this.rsvpPlayBtn = navGrp.createEl("button", { cls: "sr-rsvp-btn is-primary", text: "▶ Пуск" });
    this.rsvpPlayBtn.addEventListener("click", () => this.toggleRsvpPlay());
    const fwdBtn = navGrp.createEl("button", { cls: "sr-rsvp-btn", text: "+15 ▶" });
    fwdBtn.addEventListener("click", () => this.stepRsvp(15));

    const speedGrp = controls.createDiv({ cls: "sr-rsvp-group" });
    const slowBtn = speedGrp.createEl("button", { cls: "sr-rsvp-btn", text: "−25" });
    this.rsvpWpmEl = speedGrp.createDiv({ cls: "sr-rsvp-wpm" });
    const fastBtn = speedGrp.createEl("button", { cls: "sr-rsvp-btn", text: "+25" });
    const syncWpm = () => {
      const wpm = Math.max(150, Math.min(750, this.plugin.data.rsvpWpm || 320));
      this.plugin.data.rsvpWpm = wpm;
      this.rsvpWpmEl.setText(wpm + " WPM");
    };
    slowBtn.addEventListener("click", () => { this.plugin.data.rsvpWpm = Math.max(150, (this.plugin.data.rsvpWpm || 320) - 25); this.plugin.saveSettings(); syncWpm(); });
    fastBtn.addEventListener("click", () => { this.plugin.data.rsvpWpm = Math.min(750, (this.plugin.data.rsvpWpm || 320) + 25); this.plugin.saveSettings(); syncWpm(); });
    syncWpm();

    card.createDiv({ cls: "sr-rsvp-hint", text: "Пробел или тап — пауза/пуск · ←/→ — шаг ±15 слов · Esc — закрыть" });
    this.renderRsvpWord();
  }

  togglePopover(open) {
    this.popoverOpen = open;
    this.popoverEl.toggleClass("is-hidden", !open);
    this.aaBtn.toggleClass("is-active", open);
  }

  toggleSearch(open) {
    this.searchOpen = open;
    if (this.searchBarEl) this.searchBarEl.toggleClass("is-hidden", !open);
    if (this.searchBtn) this.searchBtn.toggleClass("is-active", open);
    if (open) {
      if (this.searchInput) {
        this.searchInput.focus();
        this.searchInput.select();
        if (this.searchInput.value.trim().length >= 2) {
          this.highlightSearch(this.searchInput.value);
        } else {
          this.updateSearchControls();
        }
      }
    } else {
      if (this.searchInput) this.searchInput.value = "";
      this.highlightSearch("");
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

  updateSearchControls() {
    const q = this.searchInput ? this.searchInput.value.trim() : "";
    const total = this.searchMatches ? this.searchMatches.length : 0;
    if (this.searchCountEl) {
      if (q.length < 2) {
        this.searchCountEl.setText("");
        this.searchCountEl.removeClass("is-empty");
      } else if (total === 0) {
        this.searchCountEl.setText("0 / 0");
        this.searchCountEl.addClass("is-empty");
      } else {
        this.searchCountEl.setText((this.searchIdx + 1) + " / " + total);
        this.searchCountEl.removeClass("is-empty");
      }
    }
    if (this.searchPrevBtn) this.searchPrevBtn.disabled = total === 0;
    if (this.searchNextBtn) this.searchNextBtn.disabled = total === 0;
  }

  focusSearchMatch(idx) {
    if (!this.searchMatches || this.searchMatches.length === 0) {
      this.searchIdx = -1;
      this.updateSearchControls();
      return;
    }
    const len = this.searchMatches.length;
    const clamped = ((idx % len) + len) % len;
    this.searchMatches.forEach((m) => m.removeClass("is-current"));
    const target = this.searchMatches[clamped];
    target.addClass("is-current");
    this.searchIdx = clamped;
    this.updateSearchControls();
    target.scrollIntoView({ behavior: "smooth", block: "center" });
  }

  stepSearch(delta) {
    if (!this.searchMatches || this.searchMatches.length === 0) return;
    const base = this.searchIdx >= 0 ? this.searchIdx : 0;
    this.focusSearchMatch(base + delta);
  }

  highlightSearch(query) {
    if (!this.articleEl) return;
    const hadBionic = Boolean(this.plugin.data.bionicReading && this.articleEl.hasClass("is-bionic"));
    if (hadBionic) this.clearBionicReading(this.articleEl);

    this.articleEl.querySelectorAll("mark.sg-hl").forEach((m) => {
      const parent = m.parentNode;
      if (!parent) return;
      parent.replaceChild(document.createTextNode(m.textContent || ""), m);
      parent.normalize();
    });
    this.searchMatches = [];
    this.searchIdx = -1;

    const q = (query || "").trim();
    if (q.length < 2) {
      if (hadBionic) this.applyBionicReading(this.articleEl);
      this.updateSearchControls();
      return;
    }

    const normQ = q.toLowerCase().replace(/ё/g, "е");
    const isWordChar = (ch) => Boolean(ch && /[\p{L}\p{N}_]/u.test(ch));

    const walker = document.createTreeWalker(this.articleEl, NodeFilter.SHOW_TEXT, {
      acceptNode: (node) => {
        if (!node.nodeValue || node.nodeValue.length < normQ.length) return NodeFilter.FILTER_REJECT;
        const p = node.parentElement;
        if (!p || p.closest(".sr-footer-nav, script, style")) return NodeFilter.FILTER_REJECT;
        return NodeFilter.FILTER_ACCEPT;
      },
    });
    const textNodes = [];
    let node;
    while ((node = walker.nextNode())) textNodes.push(node);

    for (const tn of textNodes) {
      const raw = tn.nodeValue;
      const normRaw = raw.toLowerCase().replace(/ё/g, "е");
      const ranges = [];
      let from = 0;
      while (from <= normRaw.length - normQ.length) {
        const idx = normRaw.indexOf(normQ, from);
        if (idx < 0) break;
        const prevCh = idx > 0 ? raw[idx - 1] : "";
        const nextIdx = idx + normQ.length;
        const nextCh = nextIdx < raw.length ? raw[nextIdx] : "";
        const startsWord = !isWordChar(prevCh);
        const endsWord = !this.searchWholeWord || !isWordChar(nextCh);
        if (startsWord && endsWord) {
          ranges.push([idx, nextIdx]);
          from = nextIdx;
        } else {
          from = idx + 1;
        }
      }
      if (ranges.length === 0) continue;

      const frag = document.createDocumentFragment();
      let cursor = 0;
      for (const [start, end] of ranges) {
        if (start > cursor) frag.appendChild(document.createTextNode(raw.slice(cursor, start)));
        const mark = document.createElement("mark");
        mark.className = "sg-hl";
        mark.textContent = raw.slice(start, end);
        frag.appendChild(mark);
        this.searchMatches.push(mark);
        cursor = end;
      }
      if (cursor < raw.length) frag.appendChild(document.createTextNode(raw.slice(cursor)));
      tn.parentNode?.replaceChild(frag, tn);
    }

    if (hadBionic) this.applyBionicReading(this.articleEl);

    if (this.searchMatches.length > 0) {
      this.focusSearchMatch(0);
    } else {
      this.updateSearchControls();
    }
  }

  applyArticlePrefs() {
    if (!this.articleEl) return;
    const sz = this.plugin.data.fontSize || 19;
    const width = this.plugin.data.width || "normal";
    const fontKey = this.plugin.data.fontFamily || "serif";
    const lhKey = this.plugin.data.lineHeight || "normal";
    const lhPreset = LINE_HEIGHT_PRESETS[lhKey] || LINE_HEIGHT_PRESETS.normal;
    this.articleEl.style.fontSize = sz + "px";
    this.articleEl.style.fontFamily = getFontStack(fontKey, this.plugin.customFonts);
    this.articleEl.style.lineHeight = String(lhPreset.value);
    this.articleEl.toggleClass("is-sans", fontKey === "sans" || fontKey === "legible");
    this.articleEl.removeClass("lh-tight", "lh-normal", "lh-airy");
    this.articleEl.addClass("lh-" + lhKey);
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
    this.closeRsvpOverlay();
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
    this.renderMarksFootnote();
    if (this.plugin.data.bionicReading) {
      this.applyBionicReading(this.articleEl);
    }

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

  renderMarksFootnote() {
    if (!this.articleEl || !this.file) return;
    const prev = this.articleEl.querySelector(".sr-marks-footnote");
    if (prev) prev.remove();
    this.footnoteEl = null;

    const highlights = this.plugin.getHighlights(this.file.path);
    if (!highlights || highlights.length === 0) return;

    const box = this.articleEl.createDiv({ cls: "sr-marks-footnote" });
    this.footnoteEl = box;
    const head = box.createDiv({ cls: "sr-marks-head" });
    const title = head.createDiv({ cls: "sr-marks-title" });
    setIcon(title.createSpan(), "quote");
    title.createSpan({ text: "Мои отметки (" + highlights.length + ")" });

    const openBtn = head.createEl("button", { cls: "sr-sel-btn is-primary", text: "Открыть карточку книги" });
    openBtn.addEventListener("click", () => this.openLinkedCard());

    for (const hl of highlights) {
      const item = box.createDiv({ cls: "sr-marks-item" });
      const quoteEl = item.createDiv({ cls: "sr-marks-quote", text: "«" + hl.quote + "»" });
      quoteEl.addEventListener("click", async () => {
        if ((hl.chapterIdx || 0) !== this.chapterIdx) {
          await this.goChapter(hl.chapterIdx || 0);
        }
        requestAnimationFrame(() => {
          const mark = this.articleEl?.querySelector('mark.sr-hl-saved[data-hl-id="' + CSS.escape(hl.id) + '"]');
          if (mark) mark.scrollIntoView({ behavior: "smooth", block: "center" });
        });
      });

      if (hl.note && hl.note.trim()) {
        item.createDiv({ cls: "sr-marks-comment", text: "Комментарий: " + hl.note });
      }

      const meta = item.createDiv({ cls: "sr-marks-meta" });
      const dt = hl.createdAt ? new Date(hl.createdAt) : new Date();
      const stamp = formatLocalDate(dt) + ", " + formatLocalTime(dt);
      meta.createSpan({ text: (hl.chapterLabel ? hl.chapterLabel.slice(0, 32) + " · " : "") + stamp });
      const delBtn = meta.createEl("button", { cls: "sr-note-action", text: "Удалить" });
      delBtn.addEventListener("click", async () => {
        await this.deleteHighlight(hl);
      });
    }
  }
}

/* -------------------- Local File Import Modal -------------------- */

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
    contentEl.createEl("h2", { text: "Закинуть книгу или файл" });
    contentEl.createDiv({
      cls: "secretar-import-hint",
      text: "Полностью локальный импорт: файл сохраняется в vault/files/, а карточка создаётся с датой и временем на выбранной полке.",
    });

    const shelfRow = contentEl.createDiv({ cls: "secretar-import-row" });
    shelfRow.createSpan({ text: "Полка для карточки" });
    const select = shelfRow.createEl("select");
    ["Книги", "Статьи", "Дневник"].forEach((name) => {
      const opt = select.createEl("option", { text: name, value: name });
      if (name === this.selectedShelf) opt.selected = true;
    });
    select.addEventListener("change", () => (this.selectedShelf = select.value));

    const openRow = contentEl.createDiv({ cls: "secretar-import-row" });
    const lbl = openRow.createEl("label", { text: "Открыть сразу в читалке" });
    const chk = openRow.createEl("input", { type: "checkbox" });
    chk.checked = this.openAfter;
    chk.addEventListener("change", () => (this.openAfter = chk.checked));
    lbl.addEventListener("click", () => { chk.checked = !chk.checked; this.openAfter = chk.checked; });

    const input = contentEl.createEl("input", { type: "file" });
    input.style.display = "none";
    input.accept = ".epub,.fb2,.fb2.zip,.zip,.mobi,.azw,.prc,.cbz,.pdf,.docx,.odt,.rtf,.html,.htm,.txt,.md,.csv,.tsv,.json,.xml,.yaml,.yml,.toml,.log,.srt,.vtt,.tex";
    input.addEventListener("change", async () => {
      if (input.files && input.files[0]) await this.importFile(input.files[0]);
    });

    const drop = contentEl.createDiv({ cls: "secretar-import-dropzone" });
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

    this.statusEl = contentEl.createDiv({ cls: "secretar-import-status" });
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
      });
    } catch (err) {
      this.statusEl.setText("Ошибка импорта: " + String(err && err.message ? err.message : err));
    }
  }

  async saveImportedBook({ title, author, ext, bytes, coverBytes, coverExt, shelf }) {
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
    const now = new Date();
    const today = formatLocalDate(now);
    const timeStr = formatLocalTime(now);
    const dtStr = formatLocalDateTime(now);
    const itemType = shelf === "Книги" ? "book" : shelf === "Статьи" ? "article" : "note";
    const status = shelf === "Дневник" ? "записано" : "хочу прочитать";

    let md = "---\n";
    md += 'id: "' + cardId + '"\n';
    md += 'title: "' + String(title).replace(/"/g, '\\"') + '"\n';
    md += 'shelf: "' + shelf + '"\n';
    md += 'type: "' + itemType + '"\n';
    md += 'status: "' + status + '"\n';
    md += "created: " + today + "\n";
    md += 'created_time: "' + timeStr + '"\n';
    md += "created_at: " + dtStr + "\n";
    md += 'source_url: ""\n';
    md += 'cover: "' + coverRel + '"\n';
    md += 'file: "' + fileRel + '"\n';
    if (author) md += 'author_or_creator: "' + String(author).replace(/"/g, '\\"') + '"\n';
    md += "tags:\n  - imported\naliases: []\n---\n\n";
    md += "# " + title + "\n\n";
    if (coverRel) md += "![[" + coverRel + "|280]]\n\n";
    md += "> [!info] Карточка\n";
    md += "> - **Полка:** " + shelf + "\n";
    md += "> - **Статус:** 📌 " + status + "\n";
    md += "> - **Дата:** " + formatDisplayDateRu(today) + ", " + timeStr + "\n";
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

/* -------------------- Interactive Liquid Glass Calendar View -------------------- */

const SHELF_COLORS = {
  "Дневник": "#a78bfa",
  "Фильмы": "#60a5fa",
  "Аниме": "#fb7185",
  "Книги": "#34d399",
  "Видео": "#fbbf24",
  "Статьи": "#f472b6",
};

const SHELF_FILTERS = [
  { key: "all", label: "Все" },
  { key: "Дневник", label: "📔 Дневник" },
  { key: "Фильмы", label: "🎬 Фильмы" },
  { key: "Аниме", label: "🎌 Аниме" },
  { key: "Книги", label: "📚 Книги" },
  { key: "Видео", label: "🎥 Видео" },
  { key: "Статьи", label: "📰 Статьи" },
];

class SecretarCalendarView extends ItemView {
  constructor(leaf, plugin) {
    super(leaf);
    this.plugin = plugin;
    const now = new Date();
    this.viewYear = now.getFullYear();
    this.viewMonth = now.getMonth();
    this.selectedDate = formatLocalDate(now);
    this.shelfFilter = "all";
    this.composerOpen = false;
    this.refreshTimer = null;
  }

  getViewType() {
    return VIEW_TYPE_CALENDAR;
  }

  getDisplayText() {
    return "Календарь";
  }

  getIcon() {
    return "calendar";
  }

  async onOpen() {
    this.contentEl.empty();
    this.contentEl.addClass("sr-cal-root");
    this.render();

    const scheduleRefresh = () => {
      if (this.refreshTimer) clearTimeout(this.refreshTimer);
      this.refreshTimer = setTimeout(() => this.render(), 250);
    };
    this.registerEvent(this.app.vault.on("create", scheduleRefresh));
    this.registerEvent(this.app.vault.on("delete", scheduleRefresh));
    this.registerEvent(this.app.vault.on("rename", scheduleRefresh));
    this.registerEvent(this.app.metadataCache.on("changed", scheduleRefresh));
  }

  async onClose() {
    if (this.refreshTimer) {
      clearTimeout(this.refreshTimer);
      this.refreshTimer = null;
    }
    this.contentEl.empty();
  }

  collectEntries() {
    const mdFiles = this.app.vault.getMarkdownFiles();
    const byDate = new Map();

    for (const file of mdFiles) {
      if (file.path === "Главная.md") continue;
      const cache = this.app.metadataCache.getFileCache(file);
      const fm = (cache && cache.frontmatter) || {};
      const shelf = String(fm.shelf || file.parent?.name || "Заметки").trim();
      if (this.shelfFilter !== "all" && shelf.toLowerCase() !== this.shelfFilter.toLowerCase()) {
        continue;
      }

      let dateKey = "";
      let timeStr = "";
      let sortKey = "";

      if (fm.created_at) {
        const rawDt = String(fm.created_at).trim();
        const m = rawDt.match(/^(\d{4}-\d{2}-\d{2})[T ](\d{2}:\d{2})/);
        if (m) {
          dateKey = m[1];
          timeStr = m[2];
          sortKey = rawDt;
        }
      }
      if (!dateKey && fm.created) {
        const rawD = String(fm.created).trim().slice(0, 10);
        if (/^\d{4}-\d{2}-\d{2}$/.test(rawD)) {
          dateKey = rawD;
          if (fm.created_time) {
            const mT = String(fm.created_time).trim().match(/(\d{2}:\d{2})/);
            if (mT) timeStr = mT[1];
          }
          if (!timeStr && file.stat && file.stat.ctime) {
            const cdt = new Date(file.stat.ctime);
            if (formatLocalDate(cdt) === dateKey) timeStr = formatLocalTime(cdt);
          }
          sortKey = dateKey + "T" + (timeStr || "00:00");
        }
      }
      if (!dateKey) {
        const fallback = new Date((file.stat && file.stat.ctime) || Date.now());
        dateKey = formatLocalDate(fallback);
        timeStr = formatLocalTime(fallback);
        sortKey = formatLocalDateTime(fallback);
      }

      if (!byDate.has(dateKey)) byDate.set(dateKey, []);
      byDate.get(dateKey).push({
        file,
        title: String(fm.title || file.basename),
        shelf,
        status: String(fm.status || ""),
        rating: fm.rating != null ? fm.rating : null,
        summary: String(fm.summary || ""),
        dateKey,
        timeStr: timeStr || "--:--",
        sortKey,
      });
    }

    for (const arr of byDate.values()) {
      arr.sort((a, b) => b.sortKey.localeCompare(a.sortKey));
    }
    return byDate;
  }

  render() {
    const byDate = this.collectEntries();
    const todayKey = formatLocalDate(new Date());
    this.contentEl.empty();

    /* --- Top Navigation Bar --- */
    const topbar = this.contentEl.createDiv({ cls: "sr-cal-topbar" });
    const nav = topbar.createDiv({ cls: "sr-cal-nav" });

    const prevBtn = nav.createEl("button", { cls: "sr-cal-btn is-icon", text: "‹" });
    prevBtn.setAttribute("title", "Предыдущий месяц");
    prevBtn.addEventListener("click", () => {
      this.viewMonth--;
      if (this.viewMonth < 0) { this.viewMonth = 11; this.viewYear--; }
      this.render();
    });

    nav.createDiv({
      cls: "sr-cal-title",
      text: RU_MONTHS[this.viewMonth] + " " + this.viewYear,
    });

    const nextBtn = nav.createEl("button", { cls: "sr-cal-btn is-icon", text: "›" });
    nextBtn.setAttribute("title", "Следующий месяц");
    nextBtn.addEventListener("click", () => {
      this.viewMonth++;
      if (this.viewMonth > 11) { this.viewMonth = 0; this.viewYear++; }
      this.render();
    });

    const todayBtn = nav.createEl("button", { cls: "sr-cal-btn", text: "Сегодня" });
    todayBtn.addEventListener("click", () => {
      const now = new Date();
      this.viewYear = now.getFullYear();
      this.viewMonth = now.getMonth();
      this.selectedDate = formatLocalDate(now);
      this.render();
    });

    const filters = topbar.createDiv({ cls: "sr-cal-filters" });
    for (const f of SHELF_FILTERS) {
      const pill = filters.createEl("button", {
        cls: "sr-cal-pill" + (this.shelfFilter === f.key ? " is-active" : ""),
        text: f.label,
      });
      pill.addEventListener("click", () => {
        this.shelfFilter = f.key;
        this.render();
      });
    }

    /* --- 2-Column Body: Month Grid + Selected Day Timeline --- */
    const wrap = this.contentEl.createDiv({ cls: "sr-cal-wrap" });
    const main = wrap.createDiv({ cls: "sr-cal-main" });
    const grid = main.createDiv({ cls: "sr-cal-grid" });

    ["Пн", "Вт", "Ср", "Чт", "Пт", "Сб", "Вс"].forEach((d) => {
      grid.createDiv({ cls: "sr-cal-dow", text: d });
    });

    const firstOfMonth = new Date(this.viewYear, this.viewMonth, 1);
    const startOffset = (firstOfMonth.getDay() + 6) % 7; // Monday = 0
    const startDate = new Date(this.viewYear, this.viewMonth, 1 - startOffset);

    for (let i = 0; i < 42; i++) {
      const cellDate = new Date(startDate.getFullYear(), startDate.getMonth(), startDate.getDate() + i);
      const key = formatLocalDate(cellDate);
      const isOther = cellDate.getMonth() !== this.viewMonth;
      const isToday = key === todayKey;
      const isSel = key === this.selectedDate;
      const entries = byDate.get(key) || [];

      const cell = grid.createDiv({
        cls: "sr-cal-day" + (isOther ? " is-other" : "") + (isToday ? " is-today" : "") + (isSel ? " is-selected" : ""),
      });

      const top = cell.createDiv({ cls: "sr-cal-day-top" });
      top.createSpan({ cls: "sr-cal-num", text: String(cellDate.getDate()) });
      if (entries.length > 0) {
        top.createSpan({ cls: "sr-cal-count", text: String(entries.length) });
      }

      if (entries.length > 0) {
        const dots = cell.createDiv({ cls: "sr-cal-dots" });
        const uniqueShelves = Array.from(new Set(entries.map((e) => e.shelf))).slice(0, 6);
        for (const sh of uniqueShelves) {
          const dot = dots.createSpan({ cls: "sr-cal-dot" });
          dot.style.background = SHELF_COLORS[sh] || "#94a3b8";
          dot.setAttribute("title", sh);
        }
      }

      cell.addEventListener("click", () => {
        this.selectedDate = key;
        if (isOther) {
          this.viewYear = cellDate.getFullYear();
          this.viewMonth = cellDate.getMonth();
        }
        this.composerOpen = false;
        this.render();
      });
    }

    /* --- Right Day Timeline Panel --- */
    const side = wrap.createDiv({ cls: "sr-cal-side" });
    const dayEntries = byDate.get(this.selectedDate) || [];

    const head = side.createDiv({ cls: "sr-cal-side-head" });
    const headInfo = head.createDiv();
    headInfo.createDiv({ cls: "sr-cal-side-title", text: formatDisplayDateRu(this.selectedDate) });
    headInfo.createDiv({ cls: "sr-cal-side-sub", text: "Записей: " + dayEntries.length });

    const addBtn = head.createEl("button", { cls: "sr-cal-btn is-primary", text: "+ Запись в дневник" });
    addBtn.addEventListener("click", () => {
      this.composerOpen = !this.composerOpen;
      this.render();
    });

    if (this.composerOpen) {
      this.renderDiaryComposer(side);
    }

    const listEl = side.createDiv({ cls: "sr-cal-list" });
    if (dayEntries.length === 0) {
      listEl.createDiv({
        cls: "sr-cal-empty",
        text: "За этот день пока нет записей. Нажми «+ Запись в дневник» или отправь голосовое Telegram-боту.",
      });
      return;
    }

    for (const entry of dayEntries) {
      const card = listEl.createDiv({ cls: "sr-cal-entry" });
      card.createDiv({ cls: "sr-cal-entry-time", text: entry.timeStr });
      const body = card.createDiv({ cls: "sr-cal-entry-body" });
      const eHead = body.createDiv({ cls: "sr-cal-entry-head" });
      eHead.createSpan({ cls: "sr-cal-entry-title", text: entry.title });
      const shPill = eHead.createSpan({ cls: "sr-cal-entry-shelf", text: entry.shelf });
      if (SHELF_COLORS[entry.shelf]) {
        shPill.style.borderLeft = "3px solid " + SHELF_COLORS[entry.shelf];
      }
      if (entry.rating != null && entry.rating !== "") {
        eHead.createSpan({ cls: "sr-cal-entry-rating", text: "★ " + entry.rating + "/10" });
      }
      if (entry.summary) {
        body.createDiv({ cls: "sr-cal-entry-snip", text: entry.summary });
      }
      card.addEventListener("click", async () => {
        await this.app.workspace.getLeaf("tab").openFile(entry.file);
      });
    }
  }

  renderDiaryComposer(parent) {
    const box = parent.createDiv({ cls: "sr-cal-composer" });
    const titleInp = box.createEl("input", {
      type: "text",
      placeholder: "Короткий заголовок (опционально)…",
    });
    const textArea = box.createEl("textarea", {
      placeholder: "Мысль или событие дня (например: сегодня я ничего не делал)…",
    });
    const actions = box.createDiv({ cls: "sr-cal-nav" });
    const saveBtn = actions.createEl("button", { cls: "sr-cal-btn is-primary", text: "Сохранить" });
    const cancelBtn = actions.createEl("button", { cls: "sr-cal-btn", text: "Отмена" });

    const commit = async () => {
      const bodyText = textArea.value.trim();
      if (!bodyText) {
        new Notice("Напиши текст заметки.");
        return;
      }
      const now = new Date();
      const timeStr = formatLocalTime(now);
      const secStr = pad2(now.getSeconds());
      const dateStr = this.selectedDate;
      const dtStr = dateStr + "T" + timeStr + ":" + secStr;
      const rawTitle = titleInp.value.trim() || bodyText.split(/\r?\n/)[0].slice(0, 48);
      const stem = sanitizeFilename(rawTitle);

      const adapter = this.app.vault.adapter;
      if (!(await adapter.exists("Дневник"))) await adapter.mkdir("Дневник");
      let cardPath = "Дневник/" + stem + ".md";
      let n = 2;
      while (await adapter.exists(cardPath)) {
        cardPath = "Дневник/" + stem + " (" + n + ").md";
        n++;
      }

      const cardId = Math.random().toString(16).slice(2, 10);
      const summary = bodyText.replace(/\s+/g, " ").slice(0, 140);
      const esc = (s) => String(s || "").replace(/\\/g, "\\\\").replace(/"/g, '\\"');
      const md =
        "---\n" +
        'id: "' + cardId + '"\n' +
        'title: "' + esc(rawTitle) + '"\n' +
        'shelf: "Дневник"\n' +
        'type: "diary"\n' +
        'status: "записано"\n' +
        "created: " + dateStr + "\n" +
        'created_time: "' + timeStr + '"\n' +
        "created_at: " + dtStr + "\n" +
        'source_url: ""\n' +
        'cover: ""\n' +
        'summary: "' + esc(summary) + '"\n' +
        "tags:\n  - дневник\naliases: []\n---\n\n" +
        "# " + rawTitle + "\n\n" +
        "> [!info] Карточка\n" +
        "> - **Полка:** Дневник\n" +
        "> - **Статус:** 📝 записано\n" +
        "> - **Дата:** " + formatDisplayDateRu(dateStr) + ", " + timeStr + "\n\n" +
        "## Заметка\n\n" + bodyText + "\n";

      await this.app.vault.create(cardPath, md);
      this.composerOpen = false;
      new Notice("Записано в дневник: " + rawTitle);
      this.render();
    };

    saveBtn.addEventListener("click", commit);
    cancelBtn.addEventListener("click", () => {
      this.composerOpen = false;
      this.render();
    });
    textArea.addEventListener("keydown", (ev) => {
      if ((ev.ctrlKey || ev.metaKey) && ev.key === "Enter") {
        ev.preventDefault();
        commit();
      }
    });
    textArea.focus();
  }
}

/* -------------------- Plugin Entry Point -------------------- */

class SecretarReaderPlugin extends Plugin {
  async onload() {
    this.customFonts = [];
    this.loadedFontPaths = new Set();
    this.data = Object.assign(
      {
        fontSize: 19,
        fontFamily: "serif",
        lineHeight: "normal",
        width: "normal",
        bionicReading: false,
        rsvpWpm: 320,
        progress: {},
        highlights: {},
      },
      (await this.loadData()) || {}
    );
    if (!this.data.highlights) this.data.highlights = {};
    await this.loadCustomVaultFonts();

    this.registerView(VIEW_TYPE, (leaf) => new SecretarReaderView(leaf, this));
    this.registerView(VIEW_TYPE_CALENDAR, (leaf) => new SecretarCalendarView(leaf, this));
    this.registerExtensions(SUPPORTED_EXTS, VIEW_TYPE);

    this.addRibbonIcon("book-open", "Secretar: Закинуть книгу или файл", () => {
      new SecretarImportModal(this.app, this).open();
    });

    this.addRibbonIcon("calendar", "Secretar: Открыть календарь записей", () => {
      this.openCalendarView();
    });

    this.addCommand({
      id: "secretar-import-file",
      name: "Закинуть книгу или файл",
      callback: () => new SecretarImportModal(this.app, this).open(),
    });

    this.addCommand({
      id: "secretar-open-calendar",
      name: "Открыть календарь записей",
      callback: () => this.openCalendarView(),
    });

    this.registerDomEvent(document, "click", (ev) => {
      const target = ev.target && ev.target.closest ? ev.target : null;
      if (!target) return;
      const importLink = target.closest('a[href="#secretar-import"], a[data-href="#secretar-import"]');
      if (importLink) {
        ev.preventDefault();
        ev.stopPropagation();
        new SecretarImportModal(this.app, this).open();
        return;
      }
      const calLink = target.closest('a[href="#secretar-calendar"], a[data-href="#secretar-calendar"]');
      if (calLink) {
        ev.preventDefault();
        ev.stopPropagation();
        this.openCalendarView();
      }
    });
  }

  async loadCustomVaultFonts() {
    if (!this.app || !this.app.vault || !this.app.vault.adapter) return this.customFonts || [];
    const adapter = this.app.vault.adapter;
    try {
      const exists = await adapter.exists("assets/fonts");
      if (!exists) return this.customFonts || [];
      const listing = await adapter.list("assets/fonts");
      const files = (listing && listing.files) ? listing.files.slice().sort() : [];
      for (const filePath of files) {
        if (this.loadedFontPaths.has(filePath)) continue;
        const name = filePath.split("/").pop() || "";
        const dot = name.lastIndexOf(".");
        if (dot <= 0) continue;
        const ext = name.slice(dot + 1).toLowerCase();
        if (!CUSTOM_FONT_EXTS.has(ext)) continue;
        const label = name.slice(0, dot).replace(/[_-]+/g, " ").trim() || name;
        const idx = this.customFonts.length;
        const family = "SecretarFont_" + idx;
        try {
          const ab = await adapter.readBinary(filePath);
          const ff = new FontFace(family, ab);
          await ff.load();
          document.fonts.add(ff);
          this.customFonts.push({ value: "custom:" + family, label, family, path: filePath });
          this.loadedFontPaths.add(filePath);
        } catch (_) {}
      }
    } catch (_) {}
    return this.customFonts;
  }

  async openCalendarView() {
    const existing = this.app.workspace.getLeavesOfType(VIEW_TYPE_CALENDAR);
    if (existing.length > 0) {
      this.app.workspace.revealLeaf(existing[0]);
      return;
    }
    const leaf = this.app.workspace.getLeaf("tab");
    await leaf.setViewState({ type: VIEW_TYPE_CALENDAR, active: true });
    this.app.workspace.revealLeaf(leaf);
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
        assert_eq!(manifest["version"].as_str(), Some("1.8.0"));

        let styles_css = std::fs::read_to_string(pdir.join("styles.css")).unwrap();
        assert!(styles_css.starts_with("/* secretar-reader-v9 */"));
        assert!(styles_css.contains("user-select: text !important"));
        assert!(styles_css.contains("is-mobile-dock"));
        assert!(styles_css.contains("sr-rsvp-overlay"));
        assert!(styles_css.contains("sr-search-bar"));
        assert!(styles_css.contains("is-current"));

        let main_js = std::fs::read_to_string(pdir.join("main.js")).unwrap();
        assert!(main_js.starts_with("/* secretar-reader-v9 */"));
        assert!(main_js.starts_with(PLUGIN_VERSION_MARKER));
        assert!(main_js.contains("parseMobi"));
        assert!(main_js.contains("parseRtf"));
        assert!(main_js.contains("parseOdt"));
        assert!(main_js.contains("syncHighlightToCard"));
        assert!(main_js.contains("renderMarksFootnote"));
        assert!(main_js.contains("SecretarCalendarView"));
        assert!(main_js.contains("Мои отметки"));
        assert!(main_js.contains("Аниме"));
        assert!(main_js.contains("applyBionicReading"));
        assert!(main_js.contains("openRsvpOverlay"));
        assert!(main_js.contains("loadCustomVaultFonts"));
        assert!(main_js.contains("is-mobile-dock"));
        assert!(main_js.contains("Platform"));
        assert!(main_js.contains("stepSearch"));
        assert!(main_js.contains("searchWholeWord"));
        assert!(!main_js.contains("gutendex.com"));
        assert!(!main_js.contains("openlibrary.org"));
        assert!(!main_js.contains("searchOpdsSource"));
        assert!(!main_js.contains("searchJellyfinSource"));
        assert!(!main_js.contains("searchJsonVideoSource"));
        assert!(!main_js.contains("searchWikisourceCatalog"));
        assert!(!main_js.contains("searchArchiveOrgCatalog"));
        assert!(!main_js.contains("searchArxivCatalog"));
        assert!(!main_js.contains("SecretarReaderSettingTab"));

        let list: Vec<String> = serde_json::from_str(
            &std::fs::read_to_string(obsidian.join("community-plugins.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(list, vec!["dataview", "secretar-reader"]);

        let _ = std::fs::remove_dir_all(&root);
    }
}
