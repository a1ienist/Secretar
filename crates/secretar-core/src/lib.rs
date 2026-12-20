pub mod books;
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

pub use books::{BookCandidate, BookCatalog, DownloadedBook, HybridBookCatalog};
pub use config::{
    AppLanguage, BookSourceConfig, BookSourceKind, BooksConfig, LlmBackendKind, RuntimeMode,
    SecretarConfig, SttBackendKind,
};
pub use domain::{
    ArticleDigest, CardAction, CardIndexEntry, EnrichedMetadata, ExtractedItem, ExtractionBatch,
    InputKind, QueueStatus, QueuedItem, RelinkStats, SavedCard, ShelfInfo, VaultAnswer,
    VaultQaLlmResponse, VaultSearchHit,
};
pub use error::{CoreError, CoreResult};
pub use pipeline::{ItemOutcome, SecretarPipeline};
pub use queue::{NewQueueItem, QueueStore};
pub use vault::VaultManager;
