pub mod whisper_cli;

use crate::config::{AppLanguage, SttBackendKind, SttConfig};
use crate::error::CoreResult;
use async_trait::async_trait;
use std::path::Path;
use std::sync::Arc;

/// Swappable speech-to-text backend contract.
#[async_trait]
pub trait Transcriber: Send + Sync {
    fn name(&self) -> &str;

    /// Transcribe an audio file to plain text using `lang`, releasing VRAM when done.
    async fn transcribe(&self, audio_path: &Path, lang: AppLanguage) -> CoreResult<String>;
}

/// Construct the configured `Transcriber` implementation.
pub fn build_transcriber(cfg: &SttConfig) -> Arc<dyn Transcriber> {
    match cfg.backend {
        SttBackendKind::WhisperCli => {
            Arc::new(whisper_cli::WhisperCliTranscriber::new(cfg.clone()))
        }
    }
}
