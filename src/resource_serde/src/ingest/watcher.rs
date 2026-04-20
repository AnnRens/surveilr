use anyhow::{anyhow, Result};
use futures::{stream::FuturesUnordered, StreamExt};
use globset;
use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tokio::sync::mpsc;
use tokio::time::sleep;
use tracing::{debug, error, info};

/// File system event types that trigger ingestion
#[derive(Debug, Clone)]
pub enum WatchEvent {
    /// File was created or modified
    Changed { path: PathBuf, is_new: bool },
    /// File was deleted (for cleanup/audit purposes)
    Deleted { path: PathBuf },
}

/// Configuration for file watching behavior
#[derive(Debug, Clone)]
pub struct WatchConfig {
    /// Paths to watch recursively
    pub watch_paths: Vec<PathBuf>,
    /// File patterns to ignore (e.g., "*.tmp", "*.swp")
    pub ignore_patterns: Vec<String>,
    /// File patterns to include (e.g., "*.pdf", "*.docx")
    pub include_patterns: Vec<String>,
    /// Debounce duration to prevent rapid-fire events
    pub debounce_duration: Duration,
    /// Maximum number of concurrent ingestion tasks
    pub max_concurrent_ingestion: usize,
}

impl Default for WatchConfig {
    fn default() -> Self {
        Self {
            watch_paths: vec![],
            ignore_patterns: vec![
                "*.tmp".to_string(),
                "*.swp".to_string(),
                "*.log".to_string(),
                ".DS_Store".to_string(),
                "Thumbs.db".to_string(),
            ],
            include_patterns: vec![], // Empty means include all (after ignore filter)
            debounce_duration: Duration::from_secs(2),
            max_concurrent_ingestion: 4,
        }
    }
}

/// Debouncer to prevent processing files multiple times during rapid changes
struct EventDebouncer {
    pending_events: HashMap<PathBuf, (WatchEvent, Instant)>,
    debounce_duration: Duration,
}

impl EventDebouncer {
    fn new(debounce_duration: Duration) -> Self {
        Self {
            pending_events: HashMap::new(),
            debounce_duration,
        }
    }

    fn add_event(&mut self, event: WatchEvent) {
        let path = match &event {
            WatchEvent::Changed { path, .. } => path.clone(),
            WatchEvent::Deleted { path } => path.clone(),
        };
        
        self.pending_events.insert(path, (event, Instant::now()));
    }

    fn get_ready_events(&mut self) -> Vec<WatchEvent> {
        let now = Instant::now();
        let mut ready_events = Vec::new();
        
        self.pending_events.retain(|_path, (event, timestamp)| {
            if now.duration_since(*timestamp) >= self.debounce_duration {
                ready_events.push(event.clone());
                false // Remove from pending
            } else {
                true // Keep in pending
            }
        });
        
        ready_events
    }
}

/// Main file watcher that monitors file system changes and triggers ingestion
pub struct FileWatcher {
    #[allow(dead_code)]
    config: WatchConfig,
    #[allow(dead_code)]
    event_sender: mpsc::Sender<WatchEvent>,
    _watcher: RecommendedWatcher, // Keep alive to continue receiving events
}

impl FileWatcher {
    /// Create a new file watcher with the given configuration
    pub fn new(config: WatchConfig) -> Result<(Self, mpsc::Receiver<WatchEvent>)> {
        let (event_sender, event_receiver) = mpsc::channel(1000);
        
        // Create file system watcher
        let sender_clone = event_sender.clone();
        let mut watcher = RecommendedWatcher::new(
            move |result: Result<Event, notify::Error>| {
                match result {
                    Ok(event) => {
                        if let Err(e) = sender_clone.try_send(Self::convert_notify_event(event)) {
                            error!("Failed to send watch event: {}", e);
                        }
                    }
                    Err(e) => error!("File watch error: {}", e),
                }
            },
            Config::default(),
        )?;

        // Start watching all configured paths
        for path in &config.watch_paths {
            info!("Starting to watch path: {}", path.display());
            watcher.watch(path, RecursiveMode::Recursive)
                .map_err(|e| anyhow!("Failed to watch path {}: {}", path.display(), e))?;
        }

        let file_watcher = Self {
            config,
            event_sender,
            _watcher: watcher,
        };

        Ok((file_watcher, event_receiver))
    }

    /// Convert notify library events to our internal WatchEvent format
    fn convert_notify_event(event: Event) -> WatchEvent {
        match event.kind {
            EventKind::Create(_) => {
                // File was created
                WatchEvent::Changed {
                    path: event.paths.into_iter().next().unwrap_or_default(),
                    is_new: true,
                }
            }
            EventKind::Modify(_) => {
                // File was modified
                WatchEvent::Changed {
                    path: event.paths.into_iter().next().unwrap_or_default(),
                    is_new: false,
                }
            }
            EventKind::Remove(_) => {
                // File was deleted
                WatchEvent::Deleted {
                    path: event.paths.into_iter().next().unwrap_or_default(),
                }
            }
            _ => {
                // Other events (access, etc.) - treat as modification
                WatchEvent::Changed {
                    path: event.paths.into_iter().next().unwrap_or_default(),
                    is_new: false,
                }
            }
        }
    }

    /// Check if a file should be processed based on include/ignore patterns
    #[allow(dead_code)]
    fn should_process_file(&self, path: &Path) -> bool {
        let file_name = path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");

        // Skip hidden files and directories
        if file_name.starts_with('.') && file_name != "." && file_name != ".." {
            return false;
        }

        // Check ignore patterns
        for pattern in &self.config.ignore_patterns {
            if Self::matches_pattern(file_name, pattern) {
                debug!("Ignoring file {} (matches ignore pattern {})", path.display(), pattern);
                return false;
            }
        }

        // If include patterns are specified, file must match at least one
        if !self.config.include_patterns.is_empty() {
            for pattern in &self.config.include_patterns {
                if Self::matches_pattern(file_name, pattern) {
                    return true;
                }
            }
            debug!("Skipping file {} (doesn't match any include pattern)", path.display());
            return false;
        }

        true
    }

    /// Simple pattern matching for file names (supports * wildcard)
    #[allow(dead_code)]
    fn matches_pattern(filename: &str, pattern: &str) -> bool {
        // Handle exact match first
        if pattern == "*" {
            return true;
        }
        
        if pattern == filename {
            return true;
        }

        if pattern.contains('*') {
            // Use globset for proper pattern matching
            match globset::Glob::new(pattern) {
                Ok(glob) => glob.compile_matcher().is_match(filename),
                Err(_) => {
                    // Fallback to simple matching for invalid patterns
                    let parts: Vec<&str> = pattern.split('*').collect();
                    if parts.len() == 2 {
                        let prefix = parts[0];
                        let suffix = parts[1];
                        return filename.starts_with(prefix) && filename.ends_with(suffix);
                    }
                    false
                }
            }
        } else {
            filename == pattern
        }
    }
}

/// Event processor that handles debouncing and triggers ingestion
pub struct WatchEventProcessor {
    config: WatchConfig,
    event_receiver: mpsc::Receiver<WatchEvent>,
    debouncer: EventDebouncer,
}

impl WatchEventProcessor {
    /// Create a new event processor
    pub fn new(config: WatchConfig, event_receiver: mpsc::Receiver<WatchEvent>) -> Self {
        let debouncer = EventDebouncer::new(config.debounce_duration);
        
        Self {
            config,
            event_receiver,
            debouncer,
        }
    }

    /// Start processing events and return a stream of files ready for ingestion
    pub async fn start_processing(mut self) -> Result<()> {
        info!("Starting file watch event processing");
        
        let mut ingestion_tasks = FuturesUnordered::new();
        let mut debounce_timer = tokio::time::interval(Duration::from_millis(500));

        loop {
            tokio::select! {
                // Handle incoming file system events
                event = self.event_receiver.recv() => {
                    match event {
                        Some(watch_event) => {
                            debug!("Received watch event: {:?}", watch_event);
                            self.debouncer.add_event(watch_event);
                        }
                        None => {
                            info!("Event channel closed, stopping processor");
                            break;
                        }
                    }
                }

                // Check for debounced events ready for processing
                _ = debounce_timer.tick() => {
                    let ready_events = self.debouncer.get_ready_events();
                    for event in ready_events {
                        if let WatchEvent::Changed { path, is_new } = event {
                            if path.is_file() && self.should_process_file(&path) {
                                // Limit concurrent ingestion tasks
                                while ingestion_tasks.len() >= self.config.max_concurrent_ingestion {
                                    if let Some(result) = ingestion_tasks.next().await {
                                        if let Err(e) = result {
                                            error!("Ingestion task failed: {}", e);
                                        }
                                    }
                                }

                                // Start ingestion task
                                info!("Starting ingestion for {}: {}", 
                                      if is_new { "new file" } else { "modified file" },
                                      path.display());
                                
                                let ingestion_task = Self::ingest_file(path.clone(), is_new);
                                ingestion_tasks.push(ingestion_task);
                            }
                        }
                    }
                }

                // Handle completed ingestion tasks
                result = ingestion_tasks.next(), if !ingestion_tasks.is_empty() => {
                    if let Some(result) = result {
                        if let Err(e) = result {
                            error!("Ingestion task failed: {}", e);
                        }
                    }
                }
            }
        }

        // Wait for remaining ingestion tasks to complete
        while let Some(result) = ingestion_tasks.next().await {
            if let Err(e) = result {
                error!("Final ingestion task failed: {}", e);
            }
        }

        info!("File watch event processing stopped");
        Ok(())
    }

    /// Check if a file should be processed (same logic as FileWatcher)
    fn should_process_file(&self, path: &Path) -> bool {
        let file_name = path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");

        // Skip hidden files and directories
        if file_name.starts_with('.') && file_name != "." && file_name != ".." {
            return false;
        }

        // Check ignore patterns
        for pattern in &self.config.ignore_patterns {
            if Self::matches_pattern(file_name, pattern) {
                debug!("Ignoring file {} (matches ignore pattern {})", path.display(), pattern);
                return false;
            }
        }

        // If include patterns are specified, file must match at least one
        if !self.config.include_patterns.is_empty() {
            for pattern in &self.config.include_patterns {
                if Self::matches_pattern(file_name, pattern) {
                    return true;
                }
            }
            debug!("Skipping file {} (doesn't match any include pattern)", path.display());
            return false;
        }

        true
    }

    /// Simple pattern matching for file names (supports * wildcard)
    #[allow(dead_code)]
    fn matches_pattern(filename: &str, pattern: &str) -> bool {
        // Handle exact match first
        if pattern == "*" {
            return true;
        }
        
        if pattern == filename {
            return true;
        }

        if pattern.contains('*') {
            // Use globset for proper pattern matching
            match globset::Glob::new(pattern) {
                Ok(glob) => glob.compile_matcher().is_match(filename),
                Err(_) => {
                    // Fallback to simple matching for invalid patterns
                    let parts: Vec<&str> = pattern.split('*').collect();
                    if parts.len() == 2 {
                        let prefix = parts[0];
                        let suffix = parts[1];
                        return filename.starts_with(prefix) && filename.ends_with(suffix);
                    }
                    false
                }
            }
        } else {
            filename == pattern
        }
    }

    /// Trigger file ingestion using existing ingestion logic
    async fn ingest_file(path: PathBuf, is_new: bool) -> Result<()> {
        info!("Ingesting file: {} ({})", path.display(), if is_new { "new" } else { "modified" });
        
        // For now, this is a placeholder that will be enhanced to call
        // the actual file ingestion logic. In Phase 2, we'll integrate
        // this with the existing ResourcesCollection and ingestion pipeline.
        
        // Simulate some processing time for now
        sleep(Duration::from_millis(100)).await;
        
        info!("Successfully ingested: {}", path.display());
        Ok(())
    }
}

/// Main entry point for starting file watching daemon mode
pub async fn start_file_watching(config: WatchConfig) -> Result<()> {
    info!("Starting file watching daemon with {} paths", config.watch_paths.len());
    
    // Create file watcher
    let (watcher, event_receiver) = FileWatcher::new(config.clone())?;
    
    // Create event processor
    let processor = WatchEventProcessor::new(config, event_receiver);
    
    // Start processing (this will run until interrupted)
    processor.start_processing().await?;
    
    // Keep watcher alive
    drop(watcher);
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    use tokio::fs;

    #[tokio::test]
    async fn test_pattern_matching() {
        assert!(WatchEventProcessor::matches_pattern("test.txt", "*.txt"));
        assert!(!WatchEventProcessor::matches_pattern("test.txt", "*.pdf"));
        assert!(WatchEventProcessor::matches_pattern("backup.tmp", "*.tmp"));
        assert!(WatchEventProcessor::matches_pattern("anything", "*"));
    }

    #[tokio::test]
    async fn test_should_process_file() {
        let config = WatchConfig {
            ignore_patterns: vec!["*.tmp".to_string(), "*.log".to_string()],
            include_patterns: vec!["*.txt".to_string(), "*.pdf".to_string()],
            ..Default::default()
        };

        let (_watcher, receiver) = FileWatcher::new(config.clone()).unwrap();
        let processor = WatchEventProcessor::new(config, receiver);

        assert!(processor.should_process_file(Path::new("test.txt")));
        assert!(processor.should_process_file(Path::new("document.pdf")));
        assert!(!processor.should_process_file(Path::new("backup.tmp")));
        assert!(!processor.should_process_file(Path::new("app.log")));
        assert!(!processor.should_process_file(Path::new("readme.md"))); // Not in include patterns
    }

    #[tokio::test]
    async fn test_file_watching_basic() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("test.txt");

        let config = WatchConfig {
            watch_paths: vec![temp_dir.path().to_path_buf()],
            debounce_duration: Duration::from_millis(100),
            ..Default::default()
        };

        let (watcher, mut event_receiver) = FileWatcher::new(config).unwrap();

        // Create a test file
        fs::write(&test_file, "test content").await.unwrap();

        // Wait for event
        let event = tokio::time::timeout(Duration::from_secs(2), event_receiver.recv())
            .await
            .expect("Timeout waiting for event")
            .expect("No event received");

        match event {
            WatchEvent::Changed { path, is_new: _ } => {
                assert_eq!(path, test_file);
            }
            _ => panic!("Expected Changed event"),
        }

        drop(watcher);
    }
}