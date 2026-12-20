use crate::domain::ShelfInfo;
use crate::error::{CoreError, CoreResult};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::{Path, PathBuf};
use std::str::FromStr;

/// Processing mode controlling when the local AI models are loaded into VRAM.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum RuntimeMode {
    /// Process queued items only after PC input idle time and with no excluded apps running.
    #[default]
    Idle,
    /// Process incoming items immediately, still unloading VRAM right after the batch.
    Instant,
    /// Process only when explicitly triggered via `/process`.
    Manual,
}

impl fmt::Display for RuntimeMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Idle => write!(f, "idle"),
            Self::Instant => write!(f, "instant"),
            Self::Manual => write!(f, "manual"),
        }
    }
}

impl FromStr for RuntimeMode {
    type Err = CoreError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_lowercase().as_str() {
            "idle" => Ok(Self::Idle),
            "instant" => Ok(Self::Instant),
            "manual" => Ok(Self::Manual),
            other => Err(CoreError::Config(format!(
                "unknown runtime mode '{other}' (expected: idle, instant, manual)"
            ))),
        }
    }
}

/// Selectable LLM backend implementation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LlmBackendKind {
    #[default]
    Ollama,
    OpenaiCompat,
}

/// Selectable speech-to-text backend implementation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SttBackendKind {
    #[default]
    WhisperCli,
}

/// Active UI, STT, LLM, and enrichment language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppLanguage {
    #[default]
    Ru,
    En,
}

impl AppLanguage {
    pub fn whisper_code(self) -> &'static str {
        match self {
            Self::Ru => "ru",
            Self::En => "en",
        }
    }
}

impl fmt::Display for AppLanguage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ru => write!(f, "ru"),
            Self::En => write!(f, "en"),
        }
    }
}

impl FromStr for AppLanguage {
    type Err = CoreError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_lowercase().as_str() {
            "ru" | "rus" | "russian" | "рус" | "русский" => Ok(Self::Ru),
            "en" | "eng" | "english" | "англ" | "английский" => Ok(Self::En),
            other => Err(CoreError::Config(format!(
                "unknown language '{other}' (expected: ru, en)"
            ))),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecretarConfig {
    #[serde(default)]
    pub language: AppLanguage,
    pub telegram: TelegramConfig,
    pub vault: VaultConfig,
    #[serde(default)]
    pub queue: QueueConfig,
    #[serde(default)]
    pub scheduler: SchedulerConfig,
    #[serde(default)]
    pub llm: LlmConfig,
    #[serde(default)]
    pub stt: SttConfig,
    #[serde(default)]
    pub enrichment: EnrichmentConfig,
    #[serde(default)]
    pub books: BooksConfig,
}

impl SecretarConfig {
    /// Load configuration from a TOML file and apply safe env overrides.
    pub fn load(path: &Path) -> CoreResult<Self> {
        let raw = std::fs::read_to_string(path).map_err(|err| {
            CoreError::Config(format!("failed to read config '{}': {err}", path.display()))
        })?;
        let mut cfg: Self = toml::from_str(&raw)?;
        if cfg.telegram.bot_token.trim().is_empty() {
            if let Ok(token) = std::env::var("TELOXIDE_TOKEN") {
                cfg.telegram.bot_token = token;
            }
        }
        Ok(cfg)
    }

    pub fn validate_for_bot(&self) -> CoreResult<()> {
        if self.telegram.bot_token.trim().is_empty() {
            return Err(CoreError::Config(
                "telegram.bot_token (or TELOXIDE_TOKEN env var) is required".to_string(),
            ));
        }
        if self.telegram.allowed_user_ids.is_empty() {
            return Err(CoreError::Config(
                "telegram.allowed_user_ids must contain at least one Telegram user ID".to_string(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelegramConfig {
    #[serde(default)]
    pub bot_token: String,
    #[serde(default)]
    pub allowed_user_ids: Vec<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultConfig {
    pub vault_path: PathBuf,
    pub data_dir: PathBuf,
    #[serde(default = "default_true")]
    pub allow_auto_create_shelves: bool,
    /// Maximum incoming Telegram document size (MB) to download and parse (Bot API max is 20 MB).
    #[serde(default = "default_max_file_size_mb")]
    pub max_file_size_mb: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueueConfig {
    #[serde(default = "default_max_attempts")]
    pub max_attempts: u32,
}

impl Default for QueueConfig {
    fn default() -> Self {
        Self {
            max_attempts: default_max_attempts(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchedulerConfig {
    #[serde(default)]
    pub mode: RuntimeMode,
    #[serde(default = "default_idle_minutes")]
    pub idle_minutes: u64,
    #[serde(default = "default_poll_interval_secs")]
    pub poll_interval_secs: u64,
    #[serde(default)]
    pub excluded_processes: Vec<String>,
}

impl Default for SchedulerConfig {
    fn default() -> Self {
        Self {
            mode: RuntimeMode::Idle,
            idle_minutes: default_idle_minutes(),
            poll_interval_secs: default_poll_interval_secs(),
            excluded_processes: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmConfig {
    #[serde(default)]
    pub backend: LlmBackendKind,
    #[serde(default = "default_ollama_url")]
    pub base_url: String,
    #[serde(default = "default_llm_model")]
    pub model: String,
    #[serde(default = "default_llm_timeout")]
    pub timeout_secs: u64,
    #[serde(default = "default_keep_alive")]
    pub keep_alive: String,
    #[serde(default)]
    pub api_key: Option<String>,
    /// Optional executable launched lazily for `openai_compat` (e.g. `llama-server.exe`)
    /// and terminated in `unload()` to guarantee 0 MB VRAM at idle.
    #[serde(default)]
    pub managed_command: Option<String>,
    #[serde(default)]
    pub managed_args: Vec<String>,
    #[serde(default)]
    pub health_url: Option<String>,
    #[serde(default = "default_startup_timeout")]
    pub startup_timeout_secs: u64,
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            backend: LlmBackendKind::Ollama,
            base_url: default_ollama_url(),
            model: default_llm_model(),
            timeout_secs: default_llm_timeout(),
            keep_alive: default_keep_alive(),
            api_key: None,
            managed_command: None,
            managed_args: Vec::new(),
            health_url: None,
            startup_timeout_secs: default_startup_timeout(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SttConfig {
    #[serde(default)]
    pub backend: SttBackendKind,
    #[serde(default = "default_ffmpeg_path")]
    pub ffmpeg_path: String,
    #[serde(default = "default_whisper_cli_path")]
    pub whisper_cli_path: String,
    #[serde(default = "default_whisper_model_path")]
    pub model_path: String,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default)]
    pub extra_args: Vec<String>,
}

impl Default for SttConfig {
    fn default() -> Self {
        Self {
            backend: SttBackendKind::WhisperCli,
            ffmpeg_path: default_ffmpeg_path(),
            whisper_cli_path: default_whisper_cli_path(),
            model_path: default_whisper_model_path(),
            language: default_language(),
            extra_args: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnrichmentConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_enrich_timeout")]
    pub timeout_secs: u64,
    #[serde(default)]
    pub tmdb_api_key: Option<String>,
}

impl Default for EnrichmentConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            timeout_secs: default_enrich_timeout(),
            tmdb_api_key: None,
        }
    }
}

/// Protocol used by a user-configured book catalog API source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BookSourceKind {
    Opds,
    Json,
}

/// User-configured book library API source (e.g. personal Calibre-Web/Kavita/Komga OPDS or custom JSON REST API).
#[derive(Clone, Serialize, Deserialize)]
pub struct BookSourceConfig {
    pub name: String,
    pub kind: BookSourceKind,
    /// Catalog feed URL or search endpoint template (supports `{query}` / `{searchTerms}`).
    pub url: String,
    /// Optional download URL template for REST JSON APIs whose search returns an item `id` (supports `{id}`).
    #[serde(default)]
    pub download_url_template: Option<String>,
    /// Optional Bearer token or custom `Header-Name: value` header (never logged).
    #[serde(default)]
    pub token: Option<String>,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl fmt::Debug for BookSourceConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BookSourceConfig")
            .field("name", &self.name)
            .field("kind", &self.kind)
            .field("url", &self.url)
            .field("download_url_template", &self.download_url_template)
            .field("token", &self.token.as_ref().map(|_| "<redacted>"))
            .field("username", &self.username)
            .field("password", &self.password.as_ref().map(|_| "<redacted>"))
            .field("enabled", &self.enabled)
            .finish()
    }
}

/// Book catalog search & 1-tap download configuration for Telegram and core.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BooksConfig {
    #[serde(default = "default_true")]
    pub enable_gutenberg: bool,
    #[serde(default = "default_true")]
    pub enable_openlibrary: bool,
    #[serde(default = "default_true")]
    pub enable_archive_org: bool,
    #[serde(default = "default_true")]
    pub enable_wikisource: bool,
    #[serde(default = "default_true")]
    pub enable_arxiv: bool,
    #[serde(default = "default_books_timeout")]
    pub timeout_secs: u64,
    #[serde(default = "default_max_book_download_mb")]
    pub max_download_mb: u64,
    #[serde(default)]
    pub sources: Vec<BookSourceConfig>,
}

impl Default for BooksConfig {
    fn default() -> Self {
        Self {
            enable_gutenberg: true,
            enable_openlibrary: true,
            enable_archive_org: true,
            enable_wikisource: true,
            enable_arxiv: true,
            timeout_secs: default_books_timeout(),
            max_download_mb: default_max_book_download_mb(),
            sources: Vec::new(),
        }
    }
}

/// Built-in default shelves initialized inside every fresh Obsidian Vault.
pub fn default_shelves() -> Vec<ShelfInfo> {
    vec![
        ShelfInfo {
            name: "Фильмы".to_string(),
            folder: "Фильмы".to_string(),
            description: "Фильмы, сериалы и мультфильмы к просмотру или уже просмотренные."
                .to_string(),
            aliases: vec![
                "кино",
                "фильм",
                "сериал",
                "сериалы",
                "мультфильм",
                "анимэ",
                "аниме",
                "movie",
                "movies",
                "film",
                "films",
                "series",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            default_status: "хочу посмотреть".to_string(),
        },
        ShelfInfo {
            name: "Книги".to_string(),
            folder: "Книги".to_string(),
            description: "Книги, аудиокниги, нон-фикшн и художественная литература.".to_string(),
            aliases: vec!["книга", "чтение", "аудиокнига", "литература", "book", "books"]
                .into_iter()
                .map(String::from)
                .collect(),
            default_status: "хочу прочитать".to_string(),
        },
        ShelfInfo {
            name: "Видео".to_string(),
            folder: "Видео".to_string(),
            description: "YouTube-ролики, лекции, подкасты и видеозаписи.".to_string(),
            aliases: vec![
                "ютуб",
                "youtube",
                "ролик",
                "ролики",
                "лекция",
                "подкаст",
                "video",
                "videos",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            default_status: "посмотреть позже".to_string(),
        },
        ShelfInfo {
            name: "Статьи".to_string(),
            folder: "Статьи".to_string(),
            description: "Статьи, лонгриды, посты и полезные ссылки.".to_string(),
            aliases: vec![
                "статья",
                "лонгрид",
                "пост",
                "ссылка",
                "ссылки",
                "article",
                "articles",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            default_status: "прочитать позже".to_string(),
        },
        ShelfInfo {
            name: "Дневник".to_string(),
            folder: "Дневник".to_string(),
            description: "Личные мысли, идеи, размышления, наблюдения и заметки.".to_string(),
            aliases: vec![
                "мысли",
                "мысль",
                "заметка",
                "заметки",
                "идея",
                "идеи",
                "рефлексия",
                "diary",
                "journal",
                "note",
                "notes",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            default_status: "записано".to_string(),
        },
    ]
}

fn default_true() -> bool {
    true
}

fn default_max_file_size_mb() -> u64 {
    20
}

fn default_max_attempts() -> u32 {
    3
}

fn default_idle_minutes() -> u64 {
    10
}

fn default_poll_interval_secs() -> u64 {
    30
}

fn default_ollama_url() -> String {
    "http://127.0.0.1:11434".to_string()
}

fn default_llm_model() -> String {
    "qwen2.5:3b".to_string()
}

fn default_llm_timeout() -> u64 {
    180
}

fn default_keep_alive() -> String {
    "0".to_string()
}

fn default_startup_timeout() -> u64 {
    60
}

fn default_ffmpeg_path() -> String {
    "ffmpeg".to_string()
}

fn default_whisper_cli_path() -> String {
    "whisper-cli".to_string()
}

fn default_whisper_model_path() -> String {
    "models/ggml-small-q5_1.bin".to_string()
}

fn default_language() -> String {
    "ru".to_string()
}

fn default_enrich_timeout() -> u64 {
    10
}

fn default_books_timeout() -> u64 {
    25
}

fn default_max_book_download_mb() -> u64 {
    50
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_app_language_aliases() {
        assert_eq!("en".parse::<AppLanguage>().unwrap(), AppLanguage::En);
        assert_eq!("English".parse::<AppLanguage>().unwrap(), AppLanguage::En);
        assert_eq!("англ".parse::<AppLanguage>().unwrap(), AppLanguage::En);
        assert_eq!("ru".parse::<AppLanguage>().unwrap(), AppLanguage::Ru);
        assert_eq!("русский".parse::<AppLanguage>().unwrap(), AppLanguage::Ru);
        assert!("de".parse::<AppLanguage>().is_err());
    }

    #[test]
    fn parses_books_config_defaults_and_sources() {
        let default_cfg = BooksConfig::default();
        assert!(default_cfg.enable_gutenberg);
        assert!(default_cfg.enable_openlibrary);
        assert!(default_cfg.enable_archive_org);
        assert!(default_cfg.enable_wikisource);
        assert!(default_cfg.enable_arxiv);
        assert_eq!(default_cfg.timeout_secs, 25);
        assert_eq!(default_cfg.max_download_mb, 50);
        assert!(default_cfg.sources.is_empty());

        let raw = r#"
[telegram]
allowed_user_ids = [1]
[vault]
vault_path = "v"
data_dir = "d"
[books]
enable_gutenberg = false
timeout_secs = 15
max_download_mb = 40
[[books.sources]]
name = "My OPDS"
kind = "opds"
url = "https://books.example.com/opds"
username = "reader"
password = "secret"
[[books.sources]]
name = "My JSON API"
kind = "json"
url = "http://127.0.0.1:8000/api/books?q={query}"
download_url_template = "http://127.0.0.1:8000/api/books/{id}/download"
token = "tok123"
"#;
        let parsed: SecretarConfig = toml::from_str(raw).unwrap();
        assert!(!parsed.books.enable_gutenberg);
        assert!(parsed.books.enable_openlibrary);
        assert!(parsed.books.enable_archive_org);
        assert!(parsed.books.enable_wikisource);
        assert!(parsed.books.enable_arxiv);
        assert_eq!(parsed.books.timeout_secs, 15);
        assert_eq!(parsed.books.max_download_mb, 40);
        assert_eq!(parsed.books.sources.len(), 2);
        assert_eq!(parsed.books.sources[0].kind, BookSourceKind::Opds);
        assert!(parsed.books.sources[0].enabled);
        assert_eq!(parsed.books.sources[1].kind, BookSourceKind::Json);
        assert_eq!(
            parsed.books.sources[1].download_url_template.as_deref(),
            Some("http://127.0.0.1:8000/api/books/{id}/download")
        );
        let dbg = format!("{:?}", parsed.books.sources[0]);
        assert!(!dbg.contains("secret"));
    }
}
