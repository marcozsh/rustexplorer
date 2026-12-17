use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;

use notify::{RecommendedWatcher, RecursiveMode};
use notify_debouncer_mini::{new_debouncer, DebouncedEvent, DebouncedEventKind, Debouncer};

use crate::FileIndex;

/// Lightweight filesystem watcher that only bumps a change counter (no
/// in-memory recursive index). The app watches the currently visible folders
/// non-recursively and updates the watched paths when navigating/toggling panes.
pub struct FsChangeWatcher {
    debouncer: Debouncer<RecommendedWatcher>,
    watched: Vec<PathBuf>,
}

impl FsChangeWatcher {
    pub fn new(change_counter: Arc<AtomicU64>) -> anyhow::Result<Self> {
        let (tx, rx) = std::sync::mpsc::channel();
        let debouncer = new_debouncer(Duration::from_millis(400), tx)?;
        std::thread::spawn(move || {
            for result in rx {
                match result {
                    Ok(events) => {
                        if !events.is_empty() {
                            change_counter.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                    Err(error) => tracing::error!("Watcher error: {}", error),
                }
            }
        });
        Ok(Self {
            debouncer,
            watched: Vec::new(),
        })
    }

    /// Start watching a single folder recursively (legacy helper).
    pub fn watch(root: &Path, change_counter: Arc<AtomicU64>) -> anyhow::Result<Self> {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut debouncer = new_debouncer(Duration::from_millis(400), tx)?;
        debouncer.watcher().watch(root, RecursiveMode::Recursive)?;
        std::thread::spawn(move || {
            for result in rx {
                match result {
                    Ok(events) => {
                        if !events.is_empty() {
                            change_counter.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                    Err(error) => tracing::error!("Watcher error: {}", error),
                }
            }
        });
        Ok(Self {
            debouncer,
            watched: vec![root.to_path_buf()],
        })
    }

    fn path_key(path: &Path) -> String {
        path.to_string_lossy().to_ascii_lowercase()
    }

    /// Replace the set of directly watched folders. Returns paths that could
    /// not be watched (the app keeps a lightweight polling fallback for those).
    pub fn set_paths(&mut self, paths: &[PathBuf]) -> Vec<PathBuf> {
        let mut wanted: Vec<PathBuf> = Vec::new();
        let mut wanted_keys: HashSet<String> = HashSet::new();
        for path in paths {
            if !path.is_dir() {
                continue;
            }
            let key = Self::path_key(path);
            if wanted_keys.insert(key) {
                wanted.push(path.clone());
            }
        }

        let old = std::mem::take(&mut self.watched);
        let mut kept = Vec::new();
        for path in old {
            let key = Self::path_key(&path);
            if wanted_keys.contains(&key) {
                kept.push(path);
            } else {
                let _ = self.debouncer.watcher().unwatch(&path);
            }
        }

        let mut failed = Vec::new();
        let mut kept_keys: HashSet<String> = kept.iter().map(|p| Self::path_key(p)).collect();
        for path in wanted {
            let key = Self::path_key(&path);
            if kept_keys.contains(&key) {
                continue;
            }
            match self
                .debouncer
                .watcher()
                .watch(&path, RecursiveMode::NonRecursive)
            {
                Ok(()) => {
                    kept_keys.insert(key);
                    kept.push(path);
                }
                Err(_) => failed.push(path),
            }
        }

        self.watched = kept;
        failed
    }
}

/// Filesystem watcher that updates the index incrementally.
pub struct IndexWatcher {
    _debouncer: Debouncer<RecommendedWatcher>,
}

impl IndexWatcher {
    /// Start watching a directory for changes.
    /// Updates the index when files are created, modified, deleted, or renamed.
    pub fn watch(index: Arc<RwLock<FileIndex>>, root: &Path) -> anyhow::Result<Self> {
        Self::watch_with_counter(index, root, Arc::new(AtomicU64::new(0)))
    }

    /// Like [`Self::watch`], but also bumps `change_counter` every time a batch of
    /// filesystem changes has been applied to the index. The UI can poll this
    /// counter to refresh listings automatically without coupling the core crate
    /// to GPUI.
    pub fn watch_with_counter(
        index: Arc<RwLock<FileIndex>>,
        root: &Path,
        change_counter: Arc<AtomicU64>,
    ) -> anyhow::Result<Self> {
        let index_clone = Arc::clone(&index);
        let root = root.to_path_buf();

        let (tx, rx) = std::sync::mpsc::channel();

        let mut debouncer = new_debouncer(Duration::from_millis(500), tx)?;

        debouncer.watcher().watch(&root, RecursiveMode::Recursive)?;

        // Spawn background thread to process events
        std::thread::spawn(move || {
            Self::process_events(rx, index_clone, root, change_counter);
        });

        tracing::info!("Started filesystem watcher");

        Ok(Self {
            _debouncer: debouncer,
        })
    }

    /// Process filesystem events and update the index.
    fn process_events(
        rx: std::sync::mpsc::Receiver<Result<Vec<DebouncedEvent>, notify::Error>>,
        index: Arc<RwLock<FileIndex>>,
        _root: PathBuf,
        change_counter: Arc<AtomicU64>,
    ) {
        for result in rx {
            match result {
                Ok(events) => {
                    let had_events = !events.is_empty();
                    for event in events {
                        Self::handle_event(&index, event);
                    }
                    if had_events {
                        change_counter.fetch_add(1, Ordering::Relaxed);
                    }
                }
                Err(e) => {
                    tracing::error!("Watcher error: {}", e);
                }
            }
        }
    }

    /// Handle a single filesystem event.
    fn handle_event(index: &Arc<RwLock<FileIndex>>, event: DebouncedEvent) {
        let path = &event.path;

        match event.kind {
            DebouncedEventKind::Any | DebouncedEventKind::AnyContinuous => {
                // Check if file/dir exists
                if path.exists() {
                    if path.is_file() {
                        Self::upsert_file_entry(index, path);
                    } else if path.is_dir() {
                        Self::upsert_dir_entry(index, path);
                    }
                } else {
                    // File/dir was deleted
                    Self::remove_entry(index, path);
                }
            }
            _ => {}
        }
    }

    /// Insert or update a file entry in the index.
    fn upsert_file_entry(index: &Arc<RwLock<FileIndex>>, path: &Path) {
        let path_str = path.to_string_lossy().to_string();

        if let Ok(mut idx) = index.write() {
            // Check if already exists - update if so
            if idx.contains_path(&path_str) {
                if let Ok(metadata) = path.metadata() {
                    idx.update_entry(&path_str, |entry| {
                        entry.size = metadata.len();
                        entry.modified = metadata
                            .modified()
                            .ok()
                            .and_then(|t| t.duration_since(std::time::SystemTime::UNIX_EPOCH).ok())
                            .map(|d| d.as_secs() as i64)
                            .unwrap_or(0);
                    });
                }
                return;
            }

            // Doesn't exist - add new entry
            if let Ok(metadata) = path.metadata() {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("")
                    .to_string();

                let extension = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_string();

                let modified = metadata
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::SystemTime::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs() as i64)
                    .unwrap_or(0);

                let created = metadata
                    .created()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::SystemTime::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs() as i64)
                    .unwrap_or(0);

                // Find parent_id
                let parent_id = path
                    .parent()
                    .and_then(|p| idx.find_by_path(&p.to_string_lossy()))
                    .map(|e| e.id);

                let depth = parent_id
                    .and_then(|pid| idx.get_entry(pid))
                    .map(|e| e.depth + 1)
                    .unwrap_or(0);

                let entry = rustexplorer_common::FileEntry::new(
                    idx.allocate_id(),
                    name,
                    path_str,
                    parent_id,
                    rustexplorer_common::EntryKind::File,
                    metadata.len(),
                    modified,
                    created,
                    extension,
                    depth,
                );

                idx.add_entry(entry);
            }
        }
    }

    /// Insert or update a directory entry in the index.
    fn upsert_dir_entry(index: &Arc<RwLock<FileIndex>>, path: &Path) {
        let path_str = path.to_string_lossy().to_string();

        if let Ok(mut idx) = index.write() {
            // Check if already exists
            if idx.contains_path(&path_str) {
                return;
            }

            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_string();

            // Find parent_id
            let parent_id = path
                .parent()
                .and_then(|p| idx.find_by_path(&p.to_string_lossy()))
                .map(|e| e.id);

            let depth = parent_id
                .and_then(|pid| idx.get_entry(pid))
                .map(|e| e.depth + 1)
                .unwrap_or(0);

            let entry = rustexplorer_common::FileEntry::new(
                idx.allocate_id(),
                name,
                path_str,
                parent_id,
                rustexplorer_common::EntryKind::Directory,
                0,
                0,
                0,
                "",
                depth,
            );

            idx.add_entry(entry);
        }
    }

    /// Remove an entry from the index.
    fn remove_entry(index: &Arc<RwLock<FileIndex>>, path: &Path) {
        let path_str = path.to_string_lossy().to_string();

        if let Ok(mut idx) = index.write() {
            let removed = idx.remove_by_path(&path_str);
            if removed > 0 {
                tracing::debug!("Removed {} entries for {:?}", removed, path);
            }
        }
    }
}
