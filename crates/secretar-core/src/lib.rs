pub mod config;
pub mod domain;
pub mod enrich;
pub mod error;
pub mod files;
pub mod llm;
pub mod pipeline;
pub mod queue;
pub mod stt;
pub mod vault;

pub use config::{AppLanguage, LlmBackendKind, RuntimeMode, SecretarConfig, SttBackendKind};
pub use domain::{
    ArticleDigest, CardAction, CardIndexEntry, EnrichedMetadata, ExtractedItem, ExtractionBatch,
    InputKind, QueueStatus, QueuedItem, SavedCard, ShelfInfo,
};
pub use error::{CoreError, CoreResult};
pub use pipeline::{ItemOutcome, SecretarPipeline};
pub use queue::QueueStore;
pub use vault::VaultManager;
