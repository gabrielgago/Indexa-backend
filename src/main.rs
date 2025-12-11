mod config;
mod indexer;
mod watcher;
mod api;
#[cfg(windows)]
mod systray;

use anyhow::Result;
use tracing::{info, error};
use tracing_subscriber;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt::init();
    
    info!("Starting Indexa daemon...");
    
    // Load configuration
    let config = match config::Config::load() {
        Ok(cfg) => cfg,
        Err(e) => {
            error!("Failed to load config, using defaults: {}", e);
            config::Config::default()
        }
    };
    
    // Initialize indexer
    let indexer = indexer::Indexer::new(&config)?;
    
    // Perform initial scan
    info!("Starting initial directory scan...");
    indexer.initial_scan()?;
    
    // Start file system watcher
    let watcher_handle = watcher::start_watcher(config.clone(), indexer.clone())?;
    
    // Start API server
    let config_clone = config.clone();
    let api_handle = tokio::spawn(async move {
        if let Err(e) = api::start_server(indexer.clone(), config_clone).await {
            error!("API server error: {}", e);
        }
    });
    
    // Start systray (Windows only)
    #[cfg(windows)]
    {
        info!("Starting systray...");
        systray::run_systray()?;
    }
    
    #[cfg(not(windows))]
    {
        info!("Daemon running (press Ctrl+C to stop)...");
        tokio::signal::ctrl_c().await?;
    }
    
    info!("Shutting down...");
    drop(watcher_handle);
    api_handle.abort();
    
    Ok(())
}
