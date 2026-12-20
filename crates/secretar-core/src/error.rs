use thiserror::Error;

/// Unified error type for the portable `secretar-core` crate.
#[derive(Debug, Error)]
pub enum CoreError {
    #[error("configuration error: {0}")]
    Config(String),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("TOML parsing error: {0}")]
    Toml(#[from] toml::de::Error),

    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("LLM backend error: {0}")]
    Llm(String),

    #[error("STT transcription error: {0}")]
    Stt(String),

    #[error("vault error: {0}")]
    Vault(String),

    #[error("queue error: {0}")]
    Queue(String),

    #[error("book catalog error: {0}")]
    Catalog(String),

    #[error("not found: {0}")]
    NotFound(String),
}

pub type CoreResult<T> = Result<T, CoreError>;
