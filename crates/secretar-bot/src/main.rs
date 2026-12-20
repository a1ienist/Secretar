mod idle;
mod ingest;
mod msg_links;
mod scheduler;
mod telegram;

use anyhow::{Context, Result};
use idle::WindowsIdleDetector;
use ingest::BurstBuffer;
use msg_links::MessageCardMap;
use scheduler::{spawn_scheduler, AppState};
use secretar_core::enrich::HybridEnricher;
use secretar_core::llm::build_llm_provider;
use secretar_core::stt::build_transcriber;
use secretar_core::{
    HybridBookCatalog, QueueStore, SecretarConfig, SecretarPipeline, VaultManager,
};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use teloxide::prelude::*;
use tokio::sync::{Mutex, Notify, RwLock};
use tracing::info;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "secretar_bot=info,secretar_core=info".into()),
        )
        .init();

    let config_path = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("SECRETAR_CONFIG").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("secretar.toml"));

    let config = SecretarConfig::load(&config_path)
        .with_context(|| format!("failed to load config from '{}'", config_path.display()))?;
    config.validate_for_bot()?;
    let config = Arc::new(config);

    let vault = Arc::new(VaultManager::new(
        config.vault.vault_path.clone(),
        &config.vault.data_dir,
        config.vault.allow_auto_create_shelves,
    )?);
    vault.ensure_initialized().await?;
    info!(vault = %vault.vault_path().display(), "Obsidian Vault initialized");

    let queue = Arc::new(QueueStore::new(
        &config.vault.data_dir,
        config.queue.max_attempts,
    )?);
    let llm = build_llm_provider(&config.llm)?;
    let transcriber = build_transcriber(&config.stt);
    let enricher = Arc::new(HybridEnricher::new(config.enrichment.clone()));
    let pipeline = Arc::new(SecretarPipeline::new(
        llm,
        transcriber,
        enricher,
        vault.clone(),
        queue.clone(),
        config.language,
    ));

    let msg_links = Arc::new(MessageCardMap::new(&config.vault.data_dir));
    let burst_buffer = Arc::new(BurstBuffer::new());
    let book_catalog = Arc::new(HybridBookCatalog::new(config.books.clone()));

    let bot = Bot::new(config.telegram.bot_token.clone());
    let state = AppState {
        mode: Arc::new(RwLock::new(config.scheduler.mode)),
        processing: Arc::new(AtomicBool::new(false)),
        manual_requested: Arc::new(AtomicBool::new(false)),
        notify: Arc::new(Notify::new()),
        llm_mutex: Arc::new(Mutex::new(())),
        msg_links,
        burst_buffer,
        pending_questions: Arc::new(Mutex::new(HashMap::new())),
        pending_book_downloads: Arc::new(Mutex::new(HashMap::new())),
        book_catalog,
        pipeline,
        queue,
        vault,
        idle_detector: Arc::new(WindowsIdleDetector),
        bot: bot.clone(),
        config,
    };

    let _scheduler_handle = spawn_scheduler(state.clone());

    info!("starting Secretar Telegram bot (press Ctrl+C to stop)");
    let handler = telegram::build_handler();
    Dispatcher::builder(bot, handler)
        .dependencies(dptree::deps![state])
        .enable_ctrlc_handler()
        .build()
        .dispatch()
        .await;

    Ok(())
}
