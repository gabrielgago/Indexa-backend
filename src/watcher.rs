use crate::config::Config;
use crate::indexer::Indexer;
use anyhow::Result;
use notify::{
    Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher,
};
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;
use tracing::{debug, error, info, warn};

pub struct WatcherHandle {
    _watcher: RecommendedWatcher,
}

pub fn start_watcher(config: Config, indexer: Indexer) -> Result<WatcherHandle> {
    let (tx, rx) = channel();
    
    let mut watcher = notify::recommended_watcher(move |res: Result<Event, notify::Error>| {
        if let Ok(event) = res {
            let _ = tx.send(event);
        }
    })?;

    // Watch all configured directories
    for dir in &config.watched_directories {
        if dir.exists() && dir.is_dir() {
            info!("Watching directory: {:?}", dir);
            watcher.watch(dir, RecursiveMode::Recursive)?;
        } else {
            warn!("Cannot watch directory (not found): {:?}", dir);
        }
    }

    // Spawn thread to handle events
    let indexer_clone = indexer.clone();
    let config_clone = config.clone();
    
    thread::spawn(move || {
        let mut pending_commits = false;
        let commit_interval = Duration::from_secs(5);
        let mut last_commit = std::time::Instant::now();
        
        loop {
            match rx.recv_timeout(Duration::from_millis(100)) {
                Ok(event) => {
                    if let Err(e) = handle_event(event, &indexer_clone, &config_clone) {
                        error!("Error handling file event: {}", e);
                    } else {
                        pending_commits = true;
                    }
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    // Check if we need to commit
                    if pending_commits && last_commit.elapsed() >= commit_interval {
                        debug!("Committing pending index changes...");
                        if let Err(e) = indexer_clone.commit() {
                            error!("Error committing index: {}", e);
                        }
                        pending_commits = false;
                        last_commit = std::time::Instant::now();
                    }
                }
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                    info!("Watcher channel disconnected, stopping...");
                    break;
                }
            }
        }
    });

    Ok(WatcherHandle { _watcher: watcher })
}

fn handle_event(event: Event, indexer: &Indexer, config: &Config) -> Result<()> {
    match event.kind {
        EventKind::Create(_) | EventKind::Modify(_) => {
            for path in event.paths {
                if path.is_file() && config.should_index(&path) {
                    debug!("File created/modified: {:?}", path);
                    indexer.add_document(&path)?;
                }
            }
        }
        EventKind::Remove(_) => {
            for path in event.paths {
                // Only attempt to delete if it was a file we would have indexed
                if config.should_index(&path) {
                    debug!("File removed: {:?}", path);
                    indexer.delete_document(&path)?;
                }
            }
        }
        _ => {}
    }
    
    Ok(())
}
