use crate::error::CoreResult;
use serde_json::{Map, Value};
use std::path::Path;

pub const DEFAULT_THEME_NAME: &str = "Secretar Midnight Glass";
pub const THEME_VERSION_MARKER: &str = "/* secretar-glass-theme-v5 */";

/// Design tokens for one built-in Secretar Liquid Glass theme for Obsidian.
#[derive(Debug, Clone)]
pub struct ObsidianThemeDef {
    pub name: &'static str,
    pub description: &'static str,
    pub is_light: bool,
    pub bg_base: &'static str,
    pub bg_glow_1: &'static str,
    pub bg_glow_2: &'static str,
    pub bg_glow_3: &'static str,
    pub glass_card: &'static str,
    pub glass_sidebar: &'static str,
    pub glass_elevated: &'static str,
    pub glass_border: &'static str,
    pub glass_border_hover: &'static str,
    pub poster_placeholder: &'static str,
    pub card_shadow: &'static str,
    pub card_hover_shadow: &'static str,
    pub text_primary: &'static str,
    pub text_muted: &'static str,
    pub text_faint: &'static str,
    pub accent: &'static str,
    pub accent_hover: &'static str,
    pub accent_rgb: &'static str,
    pub pill_done_bg: &'static str,
    pub pill_done_fg: &'static str,
    pub pill_done_border: &'static str,
    pub pill_todo_bg: &'static str,
    pub pill_todo_fg: &'static str,
    pub pill_todo_border: &'static str,
    pub pill_note_bg: &'static str,
    pub pill_note_fg: &'static str,
    pub pill_note_border: &'static str,
    pub rating_bg: &'static str,
    pub rating_fg: &'static str,
    pub rating_border: &'static str,
    pub year_bg: &'static str,
    pub year_fg: &'static str,
    pub scrollbar_thumb: &'static str,
}

/// Returns all 5 built-in Secretar Liquid Glass themes for Obsidian.
pub fn builtin_themes() -> Vec<ObsidianThemeDef> {
    vec![
        ObsidianThemeDef {
            name: "Secretar Midnight Glass",
            description: "Dark Apple TV+ / macOS Liquid Glass with sapphire ambient luminescence.",
            is_light: false,
            bg_base: "#080c16",
            bg_glow_1: "rgba(56, 139, 253, 0.20)",
            bg_glow_2: "rgba(99, 102, 241, 0.16)",
            bg_glow_3: "rgba(56, 189, 248, 0.12)",
            glass_card: "rgba(18, 25, 44, 0.58)",
            glass_sidebar: "rgba(10, 15, 28, 0.66)",
            glass_elevated: "rgba(24, 34, 58, 0.78)",
            glass_border: "rgba(255, 255, 255, 0.13)",
            glass_border_hover: "rgba(125, 190, 255, 0.45)",
            poster_placeholder: "linear-gradient(145deg, rgba(28, 42, 74, 0.92), rgba(12, 18, 34, 0.96))",
            card_shadow: "0 10px 30px rgba(0, 0, 0, 0.42), inset 0 1px 0 rgba(255, 255, 255, 0.12)",
            card_hover_shadow: "0 20px 44px rgba(0, 0, 0, 0.56), 0 0 28px rgba(88, 166, 255, 0.20), inset 0 1px 0 rgba(255, 255, 255, 0.24)",
            text_primary: "#eef4ff",
            text_muted: "#a5b4d4",
            text_faint: "#7181a6",
            accent: "#58a6ff",
            accent_hover: "#79b8ff",
            accent_rgb: "88, 166, 255",
            pill_done_bg: "rgba(16, 185, 129, 0.18)",
            pill_done_fg: "#6ee7b7",
            pill_done_border: "rgba(52, 211, 153, 0.42)",
            pill_todo_bg: "rgba(56, 189, 248, 0.16)",
            pill_todo_fg: "#7dd3fc",
            pill_todo_border: "rgba(56, 189, 248, 0.38)",
            pill_note_bg: "rgba(129, 140, 248, 0.18)",
            pill_note_fg: "#c7d2fe",
            pill_note_border: "rgba(129, 140, 248, 0.40)",
            rating_bg: "rgba(251, 191, 36, 0.16)",
            rating_fg: "#fcd34d",
            rating_border: "rgba(251, 191, 36, 0.38)",
            year_bg: "rgba(255, 255, 255, 0.08)",
            year_fg: "#cbd5e1",
            scrollbar_thumb: "rgba(148, 163, 184, 0.28)",
        },
        ObsidianThemeDef {
            name: "Secretar Aurora Emerald",
            description: "Dark northern-lights pine glass with emerald and turquoise shimmer.",
            is_light: false,
            bg_base: "#061316",
            bg_glow_1: "rgba(16, 185, 129, 0.20)",
            bg_glow_2: "rgba(20, 184, 166, 0.16)",
            bg_glow_3: "rgba(6, 182, 212, 0.12)",
            glass_card: "rgba(10, 32, 36, 0.60)",
            glass_sidebar: "rgba(6, 22, 26, 0.68)",
            glass_elevated: "rgba(14, 42, 46, 0.80)",
            glass_border: "rgba(167, 243, 208, 0.15)",
            glass_border_hover: "rgba(52, 211, 153, 0.48)",
            poster_placeholder: "linear-gradient(145deg, rgba(17, 56, 58, 0.92), rgba(7, 24, 28, 0.96))",
            card_shadow: "0 10px 30px rgba(0, 0, 0, 0.44), inset 0 1px 0 rgba(167, 243, 208, 0.14)",
            card_hover_shadow: "0 20px 44px rgba(0, 0, 0, 0.56), 0 0 28px rgba(52, 211, 153, 0.22), inset 0 1px 0 rgba(209, 250, 229, 0.26)",
            text_primary: "#ecfdf5",
            text_muted: "#9ec9be",
            text_faint: "#67968a",
            accent: "#34d399",
            accent_hover: "#6ee7b7",
            accent_rgb: "52, 211, 153",
            pill_done_bg: "rgba(16, 185, 129, 0.22)",
            pill_done_fg: "#6ee7b7",
            pill_done_border: "rgba(52, 211, 153, 0.48)",
            pill_todo_bg: "rgba(34, 211, 238, 0.15)",
            pill_todo_fg: "#67e8f9",
            pill_todo_border: "rgba(34, 211, 238, 0.38)",
            pill_note_bg: "rgba(45, 212, 191, 0.16)",
            pill_note_fg: "#99f6e4",
            pill_note_border: "rgba(45, 212, 191, 0.38)",
            rating_bg: "rgba(250, 204, 21, 0.16)",
            rating_fg: "#fde047",
            rating_border: "rgba(250, 204, 21, 0.40)",
            year_bg: "rgba(209, 250, 229, 0.09)",
            year_fg: "#ccfbf1",
            scrollbar_thumb: "rgba(94, 234, 212, 0.26)",
        },
        ObsidianThemeDef {
            name: "Secretar Cinema Amber",
            description: "Warm home-theater smoky glass with velvet amber and crimson glow.",
            is_light: false,
            bg_base: "#110c0b",
            bg_glow_1: "rgba(245, 158, 11, 0.19)",
            bg_glow_2: "rgba(220, 38, 38, 0.14)",
            bg_glow_3: "rgba(251, 146, 60, 0.11)",
            glass_card: "rgba(32, 22, 20, 0.62)",
            glass_sidebar: "rgba(20, 14, 13, 0.72)",
            glass_elevated: "rgba(44, 30, 26, 0.82)",
            glass_border: "rgba(254, 215, 170, 0.15)",
            glass_border_hover: "rgba(251, 191, 36, 0.48)",
            poster_placeholder: "linear-gradient(145deg, rgba(64, 38, 28, 0.92), rgba(22, 14, 12, 0.96))",
            card_shadow: "0 10px 30px rgba(0, 0, 0, 0.48), inset 0 1px 0 rgba(254, 215, 170, 0.14)",
            card_hover_shadow: "0 20px 46px rgba(0, 0, 0, 0.60), 0 0 28px rgba(245, 158, 11, 0.22), inset 0 1px 0 rgba(254, 243, 199, 0.25)",
            text_primary: "#fff7ed",
            text_muted: "#d6b8a2",
            text_faint: "#9f7e69",
            accent: "#f59e0b",
            accent_hover: "#fbbf24",
            accent_rgb: "245, 158, 11",
            pill_done_bg: "rgba(34, 197, 94, 0.18)",
            pill_done_fg: "#86efac",
            pill_done_border: "rgba(74, 222, 128, 0.42)",
            pill_todo_bg: "rgba(251, 146, 60, 0.18)",
            pill_todo_fg: "#fdba74",
            pill_todo_border: "rgba(251, 146, 60, 0.42)",
            pill_note_bg: "rgba(244, 114, 182, 0.15)",
            pill_note_fg: "#f9a8d4",
            pill_note_border: "rgba(244, 114, 182, 0.36)",
            rating_bg: "rgba(251, 191, 36, 0.20)",
            rating_fg: "#fde68a",
            rating_border: "rgba(251, 191, 36, 0.45)",
            year_bg: "rgba(254, 215, 170, 0.10)",
            year_fg: "#fed7aa",
            scrollbar_thumb: "rgba(251, 191, 36, 0.26)",
        },
        ObsidianThemeDef {
            name: "Secretar Cyber Violet",
            description: "Cosmic amethyst neon glass with violet, magenta, and cyan luminescence.",
            is_light: false,
            bg_base: "#0b0716",
            bg_glow_1: "rgba(168, 85, 247, 0.22)",
            bg_glow_2: "rgba(236, 72, 153, 0.15)",
            bg_glow_3: "rgba(34, 211, 238, 0.12)",
            glass_card: "rgba(25, 16, 48, 0.60)",
            glass_sidebar: "rgba(15, 10, 30, 0.70)",
            glass_elevated: "rgba(36, 23, 66, 0.80)",
            glass_border: "rgba(233, 213, 255, 0.16)",
            glass_border_hover: "rgba(192, 132, 252, 0.52)",
            poster_placeholder: "linear-gradient(145deg, rgba(56, 30, 94, 0.92), rgba(18, 11, 36, 0.96))",
            card_shadow: "0 10px 30px rgba(0, 0, 0, 0.46), inset 0 1px 0 rgba(233, 213, 255, 0.14)",
            card_hover_shadow: "0 20px 46px rgba(0, 0, 0, 0.60), 0 0 30px rgba(192, 132, 252, 0.26), inset 0 1px 0 rgba(243, 232, 255, 0.28)",
            text_primary: "#faf5ff",
            text_muted: "#c4b5e0",
            text_faint: "#8b78ad",
            accent: "#c084fc",
            accent_hover: "#d8b4fe",
            accent_rgb: "192, 132, 252",
            pill_done_bg: "rgba(16, 185, 129, 0.18)",
            pill_done_fg: "#6ee7b7",
            pill_done_border: "rgba(52, 211, 153, 0.42)",
            pill_todo_bg: "rgba(192, 132, 252, 0.18)",
            pill_todo_fg: "#e9d5ff",
            pill_todo_border: "rgba(192, 132, 252, 0.42)",
            pill_note_bg: "rgba(236, 72, 153, 0.16)",
            pill_note_fg: "#fbcfe8",
            pill_note_border: "rgba(236, 72, 153, 0.38)",
            rating_bg: "rgba(251, 191, 36, 0.17)",
            rating_fg: "#fcd34d",
            rating_border: "rgba(251, 191, 36, 0.40)",
            year_bg: "rgba(233, 213, 255, 0.10)",
            year_fg: "#e9d5ff",
            scrollbar_thumb: "rgba(192, 132, 252, 0.28)",
        },
        ObsidianThemeDef {
            name: "Secretar Frost Light",
            description: "Airy visionOS / macOS Light frosted glass with crisp high-contrast badges.",
            is_light: true,
            bg_base: "#e8eff9",
            bg_glow_1: "rgba(59, 130, 246, 0.18)",
            bg_glow_2: "rgba(168, 85, 247, 0.12)",
            bg_glow_3: "rgba(16, 185, 129, 0.14)",
            glass_card: "rgba(255, 255, 255, 0.72)",
            glass_sidebar: "rgba(241, 245, 252, 0.74)",
            glass_elevated: "rgba(255, 255, 255, 0.88)",
            glass_border: "rgba(255, 255, 255, 0.82)",
            glass_border_hover: "rgba(37, 99, 235, 0.42)",
            poster_placeholder: "linear-gradient(145deg, rgba(203, 213, 225, 0.85), rgba(226, 232, 240, 0.95))",
            card_shadow: "0 8px 24px rgba(15, 23, 42, 0.08), inset 0 1px 0 rgba(255, 255, 255, 0.95)",
            card_hover_shadow: "0 18px 36px rgba(37, 99, 235, 0.16), inset 0 1px 0 rgba(255, 255, 255, 1)",
            text_primary: "#0f172a",
            text_muted: "#475569",
            text_faint: "#64748b",
            accent: "#2563eb",
            accent_hover: "#1d4ed8",
            accent_rgb: "37, 99, 235",
            pill_done_bg: "rgba(16, 185, 129, 0.16)",
            pill_done_fg: "#047857",
            pill_done_border: "rgba(5, 150, 105, 0.34)",
            pill_todo_bg: "rgba(37, 99, 235, 0.12)",
            pill_todo_fg: "#1d4ed8",
            pill_todo_border: "rgba(37, 99, 235, 0.30)",
            pill_note_bg: "rgba(124, 58, 237, 0.12)",
            pill_note_fg: "#6d28d9",
            pill_note_border: "rgba(124, 58, 237, 0.28)",
            rating_bg: "rgba(245, 158, 11, 0.16)",
            rating_fg: "#b45309",
            rating_border: "rgba(217, 119, 6, 0.34)",
            year_bg: "rgba(15, 23, 42, 0.07)",
            year_fg: "#334155",
            scrollbar_thumb: "rgba(71, 85, 105, 0.24)",
        },
    ]
}

/// Render Obsidian `manifest.json` for a theme.
pub fn render_theme_manifest(theme: &ObsidianThemeDef) -> String {
    serde_json::to_string_pretty(&serde_json::json!({
        "name": theme.name,
        "version": "1.0.0",
        "minAppVersion": "1.9.0",
        "author": "Secretar",
        "description": theme.description,
    }))
    .unwrap_or_else(|_| "{}".to_string())
}

/// Render complete Liquid Glass CSS stylesheet for one Obsidian theme.
/// Targets both `body.theme-dark` and `body.theme-light` so switching themes works in 1 click.
pub fn render_theme_css(theme: &ObsidianThemeDef) -> String {
    let color_scheme = if theme.is_light { "light" } else { "dark" };
    let modal_shadow = if theme.is_light {
        "0 24px 64px rgba(15, 23, 42, 0.18)"
    } else {
        "0 24px 64px rgba(0, 0, 0, 0.65)"
    };
    let table_hover = if theme.is_light {
        "rgba(37, 99, 235, 0.07)"
    } else {
        "rgba(255, 255, 255, 0.06)"
    };
    let table_divider = if theme.is_light {
        "rgba(15, 23, 42, 0.08)"
    } else {
        "rgba(255, 255, 255, 0.07)"
    };

    format!(
        r##"{THEME_VERSION_MARKER}
/* Theme: {name} */
/* {description} */

body.theme-dark,
body.theme-light {{
  color-scheme: {color_scheme};

  --sg-base: {bg_base};
  --sg-glow-1: {bg_glow_1};
  --sg-glow-2: {bg_glow_2};
  --sg-glow-3: {bg_glow_3};
  --sg-glass-card: {glass_card};
  --sg-glass-sidebar: {glass_sidebar};
  --sg-glass-elevated: {glass_elevated};
  --sg-glass-border: {glass_border};
  --sg-glass-border-hover: {glass_border_hover};
  --sg-poster-placeholder: {poster_placeholder};
  --sg-card-shadow: {card_shadow};
  --sg-card-hover-shadow: {card_hover_shadow};
  --sg-accent: {accent};
  --sg-accent-hover: {accent_hover};
  --sg-accent-rgb: {accent_rgb};

  --sg-pill-done-bg: {pill_done_bg};
  --sg-pill-done-fg: {pill_done_fg};
  --sg-pill-done-border: {pill_done_border};
  --sg-pill-todo-bg: {pill_todo_bg};
  --sg-pill-todo-fg: {pill_todo_fg};
  --sg-pill-todo-border: {pill_todo_border};
  --sg-pill-note-bg: {pill_note_bg};
  --sg-pill-note-fg: {pill_note_fg};
  --sg-pill-note-border: {pill_note_border};
  --sg-rating-bg: {rating_bg};
  --sg-rating-fg: {rating_fg};
  --sg-rating-border: {rating_border};
  --sg-year-bg: {year_bg};
  --sg-year-fg: {year_fg};

  /* Obsidian Core Variables */
  --background-primary: transparent;
  --background-primary-alt: var(--sg-glass-card);
  --background-secondary: var(--sg-glass-sidebar);
  --background-secondary-alt: var(--sg-glass-elevated);
  --background-modifier-border: var(--sg-glass-border);
  --background-modifier-border-hover: var(--sg-glass-border-hover);
  --background-modifier-hover: {table_hover};

  --text-normal: {text_primary};
  --text-muted: {text_muted};
  --text-faint: {text_faint};
  --interactive-accent: {accent};
  --interactive-accent-hover: {accent_hover};
  --text-accent: {accent};
  --text-accent-hover: {accent_hover};

  --tag-background: rgba({accent_rgb}, 0.14);
  --tag-color: {accent_hover};
  --tag-border-width: 1px;
  --tag-border-color: rgba({accent_rgb}, 0.28);
  --tag-padding-x: 0.6em;
  --tag-padding-y: 0.18em;
  --tag-radius: 999px;

  --radius-s: 8px;
  --radius-m: 12px;
  --radius-l: 16px;
  --radius-xl: 20px;

  /* Bases Cards Variables */
  --bases-cards-container-background: transparent;
  --bases-cards-background: var(--sg-glass-card);
  --bases-cards-cover-background: var(--sg-poster-placeholder);
  --bases-cards-border-width: 1px;
  --bases-cards-shadow: var(--sg-card-shadow);
  --bases-cards-line-height: 30px;
  --bases-header-border-width: 0;
  --bases-header-height: 44px;
  --bases-header-padding-start: 14px;
  --bases-header-padding-end: 14px;
  --bases-table-header-background: var(--sg-glass-elevated);
  --bases-table-row-border-width: 1px;
  --metadata-label-width: 11em;
}}

/* =========================================================
   Ambient Liquid Glass Backdrop & Chrome
   ========================================================= */
.app-container {{
  background-color: var(--sg-base);
  background-image:
    radial-gradient(ellipse 70% 55% at 15% 8%, var(--sg-glow-1), transparent 62%),
    radial-gradient(ellipse 60% 50% at 88% 12%, var(--sg-glow-2), transparent 60%),
    radial-gradient(ellipse 75% 60% at 52% 96%, var(--sg-glow-3), transparent 65%);
  background-attachment: fixed;
}}

.workspace,
.workspace-split,
.workspace-tabs,
.workspace-tab-container,
.workspace-leaf,
.workspace-leaf-content,
.view-content {{
  background: transparent !important;
}}

.workspace-split.mod-left-split,
.workspace-split.mod-right-split {{
  background: var(--sg-glass-sidebar) !important;
  backdrop-filter: blur(26px) saturate(165%);
  -webkit-backdrop-filter: blur(26px) saturate(165%);
  border-color: var(--sg-glass-border);
}}

.titlebar,
.workspace-tab-header-container {{
  background: var(--sg-glass-sidebar) !important;
  backdrop-filter: blur(22px) saturate(150%);
  -webkit-backdrop-filter: blur(22px) saturate(150%);
  border-bottom: 1px solid var(--sg-glass-border);
}}

.workspace-tab-header {{
  border-radius: 10px 10px 0 0;
  transition: background 180ms ease, color 180ms ease;
}}

.workspace-tab-header.is-active {{
  background: var(--sg-glass-card) !important;
  box-shadow: inset 0 1px 0 var(--sg-glass-border);
}}

.view-header {{
  background: transparent !important;
  border-bottom: 1px solid var(--sg-glass-border);
  backdrop-filter: blur(16px);
  -webkit-backdrop-filter: blur(16px);
}}

.status-bar {{
  background: var(--sg-glass-sidebar) !important;
  backdrop-filter: blur(20px);
  -webkit-backdrop-filter: blur(20px);
  border-top: 1px solid var(--sg-glass-border);
}}

.modal,
.prompt,
.menu,
.suggestion-container {{
  background: var(--sg-glass-elevated) !important;
  backdrop-filter: blur(28px) saturate(180%);
  -webkit-backdrop-filter: blur(28px) saturate(180%);
  border: 1px solid var(--sg-glass-border) !important;
  border-radius: 16px !important;
  box-shadow: {modal_shadow} !important;
}}

::-webkit-scrollbar {{
  width: 8px;
  height: 8px;
}}

::-webkit-scrollbar-track {{
  background: transparent;
}}

::-webkit-scrollbar-thumb {{
  background: {scrollbar_thumb};
  border-radius: 999px;
}}

/* =========================================================
   Obsidian Bases — Poster Gallery (Apple TV+ Glass Cards)
   ========================================================= */
.bases-view {{
  padding: 12px 18px 28px;
}}

.bases-header {{
  background: var(--sg-glass-card) !important;
  backdrop-filter: blur(18px) saturate(155%);
  -webkit-backdrop-filter: blur(18px) saturate(155%);
  border: 1px solid var(--sg-glass-border) !important;
  border-radius: 14px !important;
  padding: 4px 14px !important;
  margin: 0 0 14px 0 !important;
  min-height: 44px;
  box-shadow: var(--sg-card-shadow);
  display: flex;
  align-items: center;
  box-sizing: border-box;
}}

.bases-toolbar {{
  background: transparent !important;
  border: none !important;
  border-radius: 0 !important;
  box-shadow: none !important;
  backdrop-filter: none !important;
  -webkit-backdrop-filter: none !important;
  margin: 0 !important;
  padding: 0 !important;
  width: 100%;
}}

.bases-cards-group {{
  gap: 18px !important;
  padding: 12px 4px !important;
}}

.bases-cards-item {{
  background: var(--sg-glass-card) !important;
  backdrop-filter: blur(20px) saturate(165%);
  -webkit-backdrop-filter: blur(20px) saturate(165%);
  border: 1px solid var(--sg-glass-border) !important;
  border-radius: 16px !important;
  box-shadow: var(--sg-card-shadow) !important;
  overflow: hidden;
  transition: transform 220ms cubic-bezier(0.22, 1, 0.36, 1),
              box-shadow 220ms ease,
              border-color 220ms ease;
}}

.bases-cards-item:hover {{
  transform: translateY(-5px);
  border-color: var(--sg-glass-border-hover) !important;
  box-shadow: var(--sg-card-hover-shadow) !important;
}}

.bases-cards-cover {{
  background: var(--sg-poster-placeholder);
  overflow: hidden;
  position: relative;
  transition: transform 320ms cubic-bezier(0.22, 1, 0.36, 1);
  border-bottom: 1px solid var(--sg-glass-border);
}}

.bases-cards-cover::after {{
  content: "";
  position: absolute;
  inset: 0;
  background: linear-gradient(155deg, rgba(255, 255, 255, 0.08) 0%, transparent 42%, rgba(0, 0, 0, 0.14) 100%);
  pointer-events: none;
}}

.bases-cards-cover img {{
  object-fit: cover;
  width: 100%;
  height: 100%;
  transition: transform 360ms cubic-bezier(0.22, 1, 0.36, 1);
}}

.bases-cards-item:hover .bases-cards-cover img {{
  transform: scale(1.045);
}}

.bases-cards-label {{
  display: none !important;
}}

.bases-cards-property,
.bases-cards-property > *,
.bases-rendered-value {{
  overflow: visible !important;
  height: auto !important;
  line-height: normal !important;
}}

.bases-cards-property {{
  padding: 2px 12px !important;
  border: none !important;
  min-height: 26px;
  display: flex;
  align-items: center;
}}

.bases-cards-property.mod-title {{
  padding: 10px 12px 5px !important;
  font-size: 0.96rem !important;
  font-weight: 650 !important;
  letter-spacing: -0.01em;
  line-height: 1.32 !important;
  color: {text_primary} !important;
  min-height: 28px;
}}

.bases-cards-item .bases-cards-property:last-child {{
  padding-bottom: 14px !important;
}}

/* Status & Meta Glass Pills rendered via Bases html() formulas */
.sg-pill {{
  display: inline-flex;
  align-items: center;
  gap: 4px;
  padding: 3px 10px;
  border-radius: 999px;
  font-size: 0.75rem;
  font-weight: 600;
  line-height: 1.25;
  letter-spacing: 0.01em;
  border: 1px solid transparent;
  box-sizing: border-box;
  backdrop-filter: blur(10px);
  -webkit-backdrop-filter: blur(10px);
  white-space: nowrap;
}}

.sg-pill-done {{
  background: var(--sg-pill-done-bg);
  color: var(--sg-pill-done-fg);
  border-color: var(--sg-pill-done-border);
}}

.sg-pill-todo {{
  background: var(--sg-pill-todo-bg);
  color: var(--sg-pill-todo-fg);
  border-color: var(--sg-pill-todo-border);
}}

.sg-pill-note {{
  background: var(--sg-pill-note-bg);
  color: var(--sg-pill-note-fg);
  border-color: var(--sg-pill-note-border);
}}

.sg-meta {{
  display: inline-flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 6px;
  padding: 2px 0;
  line-height: 1.25;
}}

.sg-year {{
  display: inline-flex;
  align-items: center;
  padding: 1px 7px;
  border-radius: 6px;
  font-size: 0.72rem;
  font-weight: 550;
  background: var(--sg-year-bg);
  color: var(--sg-year-fg);
}}

.sg-rating {{
  display: inline-flex;
  align-items: center;
  padding: 1px 8px;
  border-radius: 999px;
  font-size: 0.73rem;
  font-weight: 650;
  background: var(--sg-rating-bg);
  color: var(--sg-rating-fg);
  border: 1px solid var(--sg-rating-border);
}}

/* Bases Table View */
.bases-table-container {{
  background: var(--sg-glass-card);
  backdrop-filter: blur(20px) saturate(160%);
  -webkit-backdrop-filter: blur(20px) saturate(160%);
  border: 1px solid var(--sg-glass-border);
  border-radius: 16px;
  box-shadow: var(--sg-card-shadow);
  overflow: hidden;
}}

.bases-tr {{
  border-bottom: 1px solid {table_divider};
  transition: background 140ms ease;
}}

.bases-tr:hover {{
  background: {table_hover};
}}

/* =========================================================
   Inside Notes — Glass Poster, Infobox, Callouts & Tags
   ========================================================= */
.markdown-preview-view img,
.markdown-source-view .image-embed img {{
  border-radius: 14px;
  border: 1px solid var(--sg-glass-border);
  box-shadow: var(--sg-card-shadow);
}}

.callout[data-callout="info"],
.callout[data-callout="quote"],
.callout[data-callout="tip"],
.callout[data-callout="abstract"] {{
  background: var(--sg-glass-card) !important;
  backdrop-filter: blur(22px) saturate(165%);
  -webkit-backdrop-filter: blur(22px) saturate(165%);
  border: 1px solid var(--sg-glass-border) !important;
  border-radius: 16px !important;
  box-shadow: var(--sg-card-shadow);
  padding: 14px 18px !important;
}}

/* Synced book highlights & notes inside ## Цитаты и заметки */
.callout[data-callout="note"] {{
  background: rgba({accent_rgb}, 0.08) !important;
  backdrop-filter: blur(18px) saturate(155%);
  -webkit-backdrop-filter: blur(18px) saturate(155%);
  border: 1px solid rgba({accent_rgb}, 0.24) !important;
  border-left: 3px solid var(--sg-accent) !important;
  border-radius: 12px !important;
  box-shadow: var(--sg-card-shadow);
  padding: 12px 16px !important;
  margin: 10px 0 !important;
}}

.callout[data-callout="note"] .callout-title {{
  font-size: 0.78rem;
  font-weight: 650;
  color: {text_muted};
  letter-spacing: 0.02em;
}}

.callout[data-callout="note"] .callout-content p {{
  margin: 0.35em 0;
  line-height: 1.58;
}}

.callout[data-callout="info"] .callout-title {{
  font-weight: 700;
  letter-spacing: 0.01em;
}}

.callout[data-callout="info"] ul {{
  margin-bottom: 0;
  padding-left: 1.1em;
}}

a.tag,
.cm-hashtag {{
  border: 1px solid var(--tag-border-color);
  font-weight: 500;
  transition: background 150ms ease, border-color 150ms ease;
}}

a.tag:hover {{
  background: rgba({accent_rgb}, 0.24);
  border-color: var(--sg-glass-border-hover);
}}

/* Glass Properties panel styling (when user enables Properties view) */
.metadata-container {{
  background: var(--sg-glass-card);
  backdrop-filter: blur(20px) saturate(160%);
  -webkit-backdrop-filter: blur(20px) saturate(160%);
  border: 1px solid var(--sg-glass-border);
  border-radius: 14px;
  padding: 10px 14px;
  margin-bottom: 16px;
}}

/* =========================================================
   Glass Dashboard Hub (Главная.md)
   ========================================================= */
.secretar-dashboard {{
  --file-line-width: 1200px;
}}

.secretar-dashboard .metadata-container,
.secretar-dashboard .inline-title {{
  display: none !important;
}}

.secretar-dashboard h1 {{
  font-size: 2.1rem;
  font-weight: 750;
  letter-spacing: -0.025em;
  margin-top: 0.35em;
  margin-bottom: 0.45em;
}}

.secretar-dashboard h2 {{
  margin-top: 1.55em;
  margin-bottom: 0.45em;
  font-weight: 680;
  letter-spacing: -0.015em;
}}

.sg-dashboard-actions {{
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
  margin: 4px 0 18px;
}}

a.sg-import-btn,
.secretar-dashboard a[href="#secretar-import"],
.secretar-dashboard a[href="#secretar-calendar"] {{
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 10px 18px;
  margin-right: 10px;
  margin-bottom: 6px;
  border-radius: 999px;
  background: rgba({accent_rgb}, 0.16);
  color: {text_primary} !important;
  border: 1px solid rgba({accent_rgb}, 0.42);
  box-shadow: 0 6px 20px rgba(0, 0, 0, 0.22), inset 0 1px 0 rgba(255, 255, 255, 0.18);
  backdrop-filter: blur(18px) saturate(160%);
  -webkit-backdrop-filter: blur(18px) saturate(160%);
  font-weight: 620;
  font-size: 0.92rem;
  text-decoration: none !important;
  cursor: pointer;
  transition: transform 180ms ease, background 180ms ease, border-color 180ms ease, box-shadow 180ms ease;
}}

a.sg-import-btn:hover,
.secretar-dashboard a[href="#secretar-import"]:hover,
.secretar-dashboard a[href="#secretar-calendar"]:hover {{
  transform: translateY(-2px);
  background: rgba({accent_rgb}, 0.26);
  border-color: var(--sg-glass-border-hover);
  box-shadow: 0 12px 28px rgba({accent_rgb}, 0.24), inset 0 1px 0 rgba(255, 255, 255, 0.26);
}}

.secretar-dashboard .callout[data-callout="shelves"] {{
  background: transparent !important;
  border: none !important;
  box-shadow: none !important;
  padding: 0 !important;
  margin: 14px 0 22px !important;
}}

.secretar-dashboard .callout[data-callout="shelves"] > .callout-title {{
  display: none !important;
}}

.secretar-dashboard .callout[data-callout="shelves"] > .callout-content {{
  padding: 0 !important;
}}

.secretar-dashboard .callout[data-callout="shelves"] ul {{
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(205px, 1fr));
  gap: 14px;
  list-style: none;
  padding: 0;
  margin: 0;
}}

.secretar-dashboard .callout[data-callout="shelves"] li {{
  background: var(--sg-glass-card);
  backdrop-filter: blur(22px) saturate(170%);
  -webkit-backdrop-filter: blur(22px) saturate(170%);
  border: 1px solid var(--sg-glass-border);
  border-radius: 16px;
  padding: 16px 18px;
  box-shadow: var(--sg-card-shadow);
  color: {text_muted};
  font-size: 0.84rem;
  line-height: 1.45;
  transition: transform 200ms cubic-bezier(0.22, 1, 0.36, 1),
              border-color 200ms ease,
              box-shadow 200ms ease;
}}

.secretar-dashboard .callout[data-callout="shelves"] li:hover {{
  transform: translateY(-4px);
  border-color: var(--sg-glass-border-hover);
  box-shadow: var(--sg-card-hover-shadow);
}}

.secretar-dashboard .callout[data-callout="shelves"] li a.internal-link {{
  display: inline-block;
  font-size: 1.06rem;
  font-weight: 700;
  color: {text_primary};
  text-decoration: none;
  margin-bottom: 4px;
}}

.secretar-dashboard .callout[data-callout="shelves"] li a.internal-link:hover {{
  color: var(--sg-accent-hover);
}}

.secretar-dashboard .cm-embed-block,
.secretar-dashboard .internal-embed.bases-embed,
.secretar-dashboard .internal-embed {{
  border: none !important;
  box-shadow: none !important;
  padding: 0 !important;
  margin-top: 8px;
  position: relative;
}}

.secretar-dashboard .bases-header {{
  padding-right: 48px !important;
}}

.secretar-dashboard .cm-embed-block .edit-block-button,
.secretar-dashboard .internal-embed .edit-block-button {{
  top: 12px !important;
  right: 10px !important;
  opacity: 0.45;
  background: transparent !important;
  border: none !important;
  box-shadow: none !important;
  z-index: 6;
  transition: opacity 150ms ease;
}}

.secretar-dashboard .cm-embed-block .edit-block-button:hover,
.secretar-dashboard .internal-embed .edit-block-button:hover {{
  opacity: 1;
}}

.secretar-dashboard .internal-embed .bases-view,
.secretar-dashboard .cm-embed-block .bases-view {{
  padding: 4px 0 18px !important;
}}
"##,
        name = theme.name,
        description = theme.description,
        color_scheme = color_scheme,
        bg_base = theme.bg_base,
        bg_glow_1 = theme.bg_glow_1,
        bg_glow_2 = theme.bg_glow_2,
        bg_glow_3 = theme.bg_glow_3,
        glass_card = theme.glass_card,
        glass_sidebar = theme.glass_sidebar,
        glass_elevated = theme.glass_elevated,
        glass_border = theme.glass_border,
        glass_border_hover = theme.glass_border_hover,
        poster_placeholder = theme.poster_placeholder,
        card_shadow = theme.card_shadow,
        card_hover_shadow = theme.card_hover_shadow,
        text_primary = theme.text_primary,
        text_muted = theme.text_muted,
        text_faint = theme.text_faint,
        accent = theme.accent,
        accent_hover = theme.accent_hover,
        accent_rgb = theme.accent_rgb,
        pill_done_bg = theme.pill_done_bg,
        pill_done_fg = theme.pill_done_fg,
        pill_done_border = theme.pill_done_border,
        pill_todo_bg = theme.pill_todo_bg,
        pill_todo_fg = theme.pill_todo_fg,
        pill_todo_border = theme.pill_todo_border,
        pill_note_bg = theme.pill_note_bg,
        pill_note_fg = theme.pill_note_fg,
        pill_note_border = theme.pill_note_border,
        rating_bg = theme.rating_bg,
        rating_fg = theme.rating_fg,
        rating_border = theme.rating_border,
        year_bg = theme.year_bg,
        year_fg = theme.year_fg,
        scrollbar_thumb = theme.scrollbar_thumb,
        modal_shadow = modal_shadow,
        table_hover = table_hover,
        table_divider = table_divider,
    )
}

/// Install/upgrade all 5 built-in Secretar Glass themes inside `<Vault>/.obsidian/themes/`
/// and activate `Secretar Midnight Glass` in `appearance.json` ONLY when no theme is set yet
/// (preserving all other user preferences and any theme the user later picks).
pub fn ensure_themes_and_appearance(vault_path: &Path) -> CoreResult<()> {
    let obsidian_dir = vault_path.join(".obsidian");
    let themes_dir = obsidian_dir.join("themes");
    std::fs::create_dir_all(&themes_dir)?;

    for theme in builtin_themes() {
        let dir = themes_dir.join(theme.name);
        std::fs::create_dir_all(&dir)?;

        let manifest_path = dir.join("manifest.json");
        let manifest_json = render_theme_manifest(&theme);
        let write_manifest = !manifest_path.exists()
            || std::fs::read_to_string(&manifest_path)
                .map(|existing| existing != manifest_json)
                .unwrap_or(true);
        if write_manifest {
            let tmp = manifest_path.with_extension("json.tmp");
            std::fs::write(&tmp, &manifest_json)?;
            std::fs::rename(&tmp, &manifest_path)?;
        }

        let css_path = dir.join("theme.css");
        let css_body = render_theme_css(&theme);
        let write_css = !css_path.exists()
            || std::fs::read_to_string(&css_path)
                .map(|existing| !existing.contains(THEME_VERSION_MARKER) || existing != css_body)
                .unwrap_or(true);
        if write_css {
            let tmp = css_path.with_extension("css.tmp");
            std::fs::write(&tmp, &css_body)?;
            std::fs::rename(&tmp, &css_path)?;
        }
    }

    let appearance_path = obsidian_dir.join("appearance.json");
    let mut obj: Map<String, Value> = if appearance_path.exists() {
        std::fs::read_to_string(&appearance_path)
            .ok()
            .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
            .and_then(|val| val.as_object().cloned())
            .unwrap_or_default()
    } else {
        Map::new()
    };

    let mut changed = false;
    let has_theme = obj
        .get("cssTheme")
        .and_then(Value::as_str)
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);
    if !has_theme {
        obj.insert(
            "cssTheme".to_string(),
            Value::String(DEFAULT_THEME_NAME.to_string()),
        );
        changed = true;
    }

    if !obj.contains_key("theme") {
        obj.insert("theme".to_string(), Value::String("obsidian".to_string()));
        changed = true;
    }

    if changed || !appearance_path.exists() {
        let json = serde_json::to_string_pretty(&Value::Object(obj))?;
        let tmp = appearance_path.with_extension("json.tmp");
        std::fs::write(&tmp, json)?;
        std::fs::rename(&tmp, &appearance_path)?;
    }

    // Hide giant raw Properties table at the top of notes by default so posters & Glass Infoboxes
    // appear immediately at the top of the screen (user can toggle back anytime in Settings -> Editor).
    let app_path = obsidian_dir.join("app.json");
    let mut app_obj: Map<String, Value> = if app_path.exists() {
        std::fs::read_to_string(&app_path)
            .ok()
            .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
            .and_then(|val| val.as_object().cloned())
            .unwrap_or_default()
    } else {
        Map::new()
    };
    if !app_obj.contains_key("propertiesInDocument") {
        app_obj.insert(
            "propertiesInDocument".to_string(),
            Value::String("hidden".to_string()),
        );
        let json = serde_json::to_string_pretty(&Value::Object(app_obj))?;
        let tmp = app_path.with_extension("json.tmp");
        std::fs::write(&tmp, json)?;
        std::fs::rename(&tmp, &app_path)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn generates_all_five_themes_and_respects_user_appearance() {
        let root = std::env::temp_dir().join(format!("secretar-theme-{}", Uuid::new_v4().simple()));
        let obsidian = root.join(".obsidian");
        std::fs::create_dir_all(&obsidian).unwrap();
        std::fs::write(
            obsidian.join("appearance.json"),
            r#"{"showRibbon": false}"#,
        )
        .unwrap();

        ensure_themes_and_appearance(&root).expect("install themes");

        let themes = builtin_themes();
        assert_eq!(themes.len(), 5);
        for t in &themes {
            let m = obsidian.join("themes").join(t.name).join("manifest.json");
            let c = obsidian.join("themes").join(t.name).join("theme.css");
            assert!(m.exists(), "missing manifest for {}", t.name);
            assert!(c.exists(), "missing theme.css for {}", t.name);
            let parsed: Value = serde_json::from_str(&std::fs::read_to_string(&m).unwrap()).unwrap();
            assert_eq!(parsed["name"].as_str(), Some(t.name));
            let css = std::fs::read_to_string(&c).unwrap();
            assert!(css.starts_with(THEME_VERSION_MARKER));
            assert!(css.contains(".bases-cards-item"));
            assert!(css.contains(".sg-pill-done"));
        }

        let app: Value = serde_json::from_str(
            &std::fs::read_to_string(obsidian.join("appearance.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(app["showRibbon"].as_bool(), Some(false));
        assert_eq!(app["cssTheme"].as_str(), Some(DEFAULT_THEME_NAME));
        assert_eq!(app["theme"].as_str(), Some("obsidian"));

        // Simulate user switching theme manually -> subsequent init MUST NOT overwrite it.
        std::fs::write(
            obsidian.join("appearance.json"),
            r#"{"showRibbon": false, "cssTheme": "Secretar Aurora Emerald", "theme": "obsidian"}"#,
        )
        .unwrap();
        ensure_themes_and_appearance(&root).expect("re-run init");
        let app2: Value = serde_json::from_str(
            &std::fs::read_to_string(obsidian.join("appearance.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(app2["cssTheme"].as_str(), Some("Secretar Aurora Emerald"));

        // app.json defaults propertiesInDocument to "hidden" and never overwrites user choice.
        let app_cfg: Value =
            serde_json::from_str(&std::fs::read_to_string(obsidian.join("app.json")).unwrap())
                .unwrap();
        assert_eq!(app_cfg["propertiesInDocument"].as_str(), Some("hidden"));

        std::fs::write(
            obsidian.join("app.json"),
            r#"{"propertiesInDocument": "visible"}"#,
        )
        .unwrap();
        ensure_themes_and_appearance(&root).expect("re-run init app.json");
        let app_cfg2: Value =
            serde_json::from_str(&std::fs::read_to_string(obsidian.join("app.json")).unwrap())
                .unwrap();
        assert_eq!(app_cfg2["propertiesInDocument"].as_str(), Some("visible"));

        let _ = std::fs::remove_dir_all(&root);
    }
}
