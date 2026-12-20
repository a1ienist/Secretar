use crate::config::{AppLanguage, SttConfig};
use crate::error::{CoreError, CoreResult};
use crate::stt::Transcriber;
use async_trait::async_trait;
use std::path::{Path, PathBuf};
use tokio::process::Command;
use tracing::{debug, info, warn};
use uuid::Uuid;

/// One-shot `whisper-cli` transcriber (Vulkan/CPU) with `ffmpeg` conversion.
/// Exits immediately after transcribing so 0 MB VRAM remains occupied.
pub struct WhisperCliTranscriber {
    cfg: SttConfig,
}

impl WhisperCliTranscriber {
    pub fn new(cfg: SttConfig) -> Self {
        Self { cfg }
    }

    async fn convert_to_wav(&self, input: &Path, wav_out: &Path) -> CoreResult<()> {
        debug!(
            ffmpeg = %self.cfg.ffmpeg_path,
            input = %input.display(),
            output = %wav_out.display(),
            "converting audio to 16 kHz mono WAV"
        );
        let output = Command::new(&self.cfg.ffmpeg_path)
            .arg("-y")
            .arg("-i")
            .arg(input)
            .args(["-ar", "16000", "-ac", "1", "-c:a", "pcm_s16le"])
            .arg(wav_out)
            .output()
            .await
            .map_err(|err| {
                CoreError::Stt(format!(
                    "failed to launch ffmpeg '{}': {err}",
                    self.cfg.ffmpeg_path
                ))
            })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(CoreError::Stt(format!(
                "ffmpeg failed ({}): {}",
                output.status,
                stderr.trim()
            )));
        }
        Ok(())
    }

    async fn run_whisper(
        &self,
        wav_path: &Path,
        out_prefix: &Path,
        lang: AppLanguage,
    ) -> CoreResult<String> {
        let lang_arg = if self.cfg.language.eq_ignore_ascii_case("auto") {
            "auto"
        } else {
            lang.whisper_code()
        };
        debug!(
            whisper = %self.cfg.whisper_cli_path,
            model = %self.cfg.model_path,
            wav = %wav_path.display(),
            language = %lang_arg,
            "running one-shot whisper-cli transcription"
        );
        let mut cmd = Command::new(&self.cfg.whisper_cli_path);
        cmd.arg("-m")
            .arg(&self.cfg.model_path)
            .arg("-l")
            .arg(lang_arg)
            .arg("-f")
            .arg(wav_path)
            .arg("-nt")
            .arg("-otxt")
            .arg("-of")
            .arg(out_prefix);
        for arg in &self.cfg.extra_args {
            cmd.arg(arg);
        }

        let output = cmd.output().await.map_err(|err| {
            CoreError::Stt(format!(
                "failed to launch whisper-cli '{}': {err}",
                self.cfg.whisper_cli_path
            ))
        })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(CoreError::Stt(format!(
                "whisper-cli failed ({}): {}",
                output.status,
                stderr.trim()
            )));
        }

        let txt_path = PathBuf::from(format!("{}.txt", out_prefix.display()));
        let transcript = if txt_path.exists() {
            let content = tokio::fs::read_to_string(&txt_path).await?;
            let _ = tokio::fs::remove_file(&txt_path).await;
            content
        } else {
            String::from_utf8_lossy(&output.stdout).into_owned()
        };

        Ok(transcript.trim().to_string())
    }
}

#[async_trait]
impl Transcriber for WhisperCliTranscriber {
    fn name(&self) -> &str {
        "whisper_cli"
    }

    async fn transcribe(&self, audio_path: &Path, lang: AppLanguage) -> CoreResult<String> {
        if !audio_path.exists() {
            return Err(CoreError::Stt(format!(
                "audio file does not exist: {}",
                audio_path.display()
            )));
        }

        let temp_dir = std::env::temp_dir().join("secretar-stt");
        tokio::fs::create_dir_all(&temp_dir).await?;
        let job_id = Uuid::new_v4().simple().to_string();

        let is_wav = audio_path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.eq_ignore_ascii_case("wav"))
            .unwrap_or(false);

        let (wav_path, cleanup_wav) = if is_wav {
            (audio_path.to_path_buf(), false)
        } else {
            let converted = temp_dir.join(format!("{job_id}.wav"));
            self.convert_to_wav(audio_path, &converted).await?;
            (converted, true)
        };

        let out_prefix = temp_dir.join(format!("{job_id}_out"));
        let result = self.run_whisper(&wav_path, &out_prefix, lang).await;

        if cleanup_wav {
            if let Err(err) = tokio::fs::remove_file(&wav_path).await {
                warn!(path = %wav_path.display(), error = %err, "failed to clean up temp wav");
            }
        }
        let leftover_txt = PathBuf::from(format!("{}.txt", out_prefix.display()));
        if leftover_txt.exists() {
            let _ = tokio::fs::remove_file(&leftover_txt).await;
        }

        if let Ok(ref text) = result {
            info!(chars = text.chars().count(), "transcription finished (VRAM released)");
        }
        result
    }
}
