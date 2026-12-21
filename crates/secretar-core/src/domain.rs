use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Kind of incoming message saved in the local queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputKind {
    Text,
    Voice,
    Audio,
    PhotoCaption,
    Document,
}

impl InputKind {
    pub fn is_audio(self) -> bool {
        matches!(self, Self::Voice | Self::Audio)
    }
}

/// Whether an extracted item creates a new card or updates an existing one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardAction {
    #[default]
    Create,
    Update,
}

/// Lifecycle state of an item in the persistent queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueueStatus {
    Pending,
    Done,
    Failed,
}

/// One queued user message waiting to be processed by a local AI batch.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueuedItem {
    pub id: String,
    pub chat_id: i64,
    pub user_id: u64,
    pub kind: InputKind,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub media_path: Option<PathBuf>,
    #[serde(default)]
    pub original_filename: Option<String>,
    #[serde(default)]
    pub reply_target_card_id: Option<String>,
    #[serde(default)]
    pub extra_media_paths: Vec<PathBuf>,
    #[serde(default)]
    pub was_voice: bool,
    pub created_at: DateTime<Utc>,
    pub status: QueueStatus,
    #[serde(default)]
    pub attempts: u32,
    #[serde(default)]
    pub last_error: Option<String>,
}

/// Definition of a shelf (Obsidian folder + `.base` gallery).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShelfInfo {
    pub name: String,
    pub folder: String,
    pub description: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    pub default_status: String,
}

/// Structured item extracted from raw user input by an `LlmProvider`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedItem {
    #[serde(default)]
    pub action: CardAction,
    #[serde(default)]
    pub target_card_id: Option<String>,
    pub title: String,
    #[serde(default)]
    pub original_title: Option<String>,
    pub shelf: String,
    #[serde(default)]
    pub create_new_shelf: bool,
    #[serde(default = "default_item_type")]
    pub item_type: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub rating: Option<f32>,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub body_markdown: String,
    #[serde(default)]
    pub user_notes: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub source_url: Option<String>,
    #[serde(default)]
    pub search_query: Option<String>,
    #[serde(default)]
    pub author_or_creator: Option<String>,
    #[serde(default)]
    pub year: Option<u16>,
    #[serde(default)]
    pub is_diary: bool,
}

fn default_item_type() -> String {
    "note".to_string()
}

/// Batch output returned by the LLM (supports splitting multi-topic messages).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractionBatch {
    #[serde(default)]
    pub items: Vec<ExtractedItem>,
}

/// Optional metadata fetched from online sources (gracefully empty when offline).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EnrichedMetadata {
    pub title: Option<String>,
    pub description: Option<String>,
    /// Concise factual description (e.g. Wikidata/Wikipedia subtitle).
    pub short_description: Option<String>,
    /// Full encyclopedic lead paragraph for `## Описание`.
    pub extract: Option<String>,
    /// Extracted full article body text used by LLM summarization to build a real knowledge digest.
    #[serde(default)]
    pub full_text: Option<String>,
    pub cover_url: Option<String>,
    pub author_or_creator: Option<String>,
    pub year: Option<u16>,
    pub source_url: Option<String>,
    #[serde(default)]
    pub aliases: Vec<String>,
}

/// Structured knowledge digest produced by the LLM from a real fetched article.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ArticleDigest {
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub key_points: Vec<String>,
    #[serde(default)]
    pub structured_markdown: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

/// Result returned when a card is created or updated in the Obsidian Vault.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedCard {
    /// Short 8-char hex ID (safe for Telegram 64-byte callback payloads).
    pub id: String,
    pub title: String,
    pub shelf: String,
    pub status: String,
    pub rating: Option<f32>,
    pub file_path: PathBuf,
    pub cover_rel_path: Option<String>,
    #[serde(default)]
    pub attachment_rel_path: Option<String>,
    pub tags: Vec<String>,
    pub summary: String,
    pub created_shelf: bool,
    pub updated_existing: bool,
}

/// Compact persistent index record for `/list`, `/find`, move, delete, and LLM matching.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CardIndexEntry {
    pub id: String,
    pub title: String,
    pub shelf: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub rating: Option<f32>,
    #[serde(default)]
    pub aliases: Vec<String>,
    /// Relative path inside the Vault (using forward slashes for portability).
    pub rel_path: String,
    #[serde(default)]
    pub cover_rel_path: Option<String>,
    #[serde(default)]
    pub attachment_rel_path: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub summary: String,
    pub created_at: DateTime<Utc>,
}

/// Ranked vault search result with a relevant text excerpt for Q&A or offline fallback.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultSearchHit {
    pub card: CardIndexEntry,
    pub score: f32,
    pub excerpt: String,
}

/// Raw JSON response from an `LlmProvider::answer_question` call.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VaultQaLlmResponse {
    #[serde(default)]
    pub answer: String,
    #[serde(default)]
    pub cited_card_ids: Vec<String>,
}

/// Final answer returned by `SecretarPipeline::ask_vault`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultAnswer {
    pub answer: String,
    #[serde(default)]
    pub cited_cards: Vec<CardIndexEntry>,
    pub used_llm: bool,
}

/// Summary statistics from rebuilding bidirectional `[[wikilinks]]` across the Vault.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RelinkStats {
    pub cards_scanned: usize,
    pub cards_updated: usize,
    pub total_links: usize,
}
