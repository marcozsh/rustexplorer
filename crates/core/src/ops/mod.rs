//! File operations: copy, move, delete, rename.
//! All operations are performed off the main thread and report progress.

// Undo/redo is exported for use by the app crate.
pub mod undo;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, atomic::{AtomicU64, Ordering}};

use anyhow::Result;

/// Progress of a file operation.
#[derive(Debug, Clone)]
pub struct OperationProgress {
    pub total_files: u64,
    pub completed_files: u64,
    pub total_bytes: u64,
    pub completed_bytes: u64,
    pub current_file: String,
}

impl OperationProgress {
    pub fn percent(&self) -> f32 {
        if self.total_bytes == 0 {
            if self.total_files == 0 {
                return 100.0;
            }
            return (self.completed_files as f32 / self.total_files as f32) * 100.0;
        }
        (self.completed_bytes as f32 / self.total_bytes as f32) * 100.0
    }
}

/// Result of a file operation.
#[derive(Debug, Clone)]
pub struct OperationResult {
    pub success: bool,
    pub files_affected: u64,
    pub bytes_affected: u64,
    pub errors: Vec<String>,
}

/// Copy files/directories to a destination.
pub fn copy_items(
    sources: &[PathBuf],
    destination: &Path,
    progress: Option<Arc<OperationProgressTracker>>,
) -> OperationResult {
    let mut result = OperationResult {
        success: true,
        files_affected: 0,
        bytes_affected: 0,
        errors: Vec::new(),
    };

    // Count total files first
    let total = count_items(sources);
    if let Some(ref tracker) = progress {
        tracker.set_total(total, 0);
    }

    for source in sources {
        let file_name = source.file_name().unwrap_or_default();
        let default_dest = destination.join(file_name);
        // If the destination already exists (including pasting into the same folder),
        // pick a unique "name - Copy.ext" destination instead of overwriting/failing.
        let dest = if default_dest.exists() {
            unique_copy_destination(destination, file_name)
        } else {
            default_dest
        };
        match copy_recursive(source, &dest, progress.as_ref()) {
            Ok((files, bytes)) => {
                result.files_affected += files;
                result.bytes_affected += bytes;
            }
            Err(e) => {
                result.success = false;
                result.errors.push(format!("{}: {}", source.display(), e));
            }
        }
    }

    result
}

fn unique_copy_destination(destination: &Path, file_name: &std::ffi::OsStr) -> PathBuf {
    let name_path = Path::new(file_name);
    let stem = name_path
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("file");
    let extension = name_path.extension().and_then(|s| s.to_str());

    for index in 1u32.. {
        let suffix = if index == 1 {
            format!("{} - Copy", stem)
        } else {
            format!("{} - Copy ({})", stem, index)
        };
        let candidate_name = match extension {
            Some(ext) if !ext.is_empty() => format!("{}.{}", suffix, ext),
            _ => suffix,
        };
        let candidate = destination.join(candidate_name);
        if !candidate.exists() {
            return candidate;
        }
    }
    unreachable!()
}

fn copy_recursive(
    from: &Path,
    to: &Path,
    progress: Option<&Arc<OperationProgressTracker>>,
) -> Result<(u64, u64)> {
    let mut files = 0u64;
    let mut bytes = 0u64;

    if from.is_file() {
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent)?;
        }
        let size = fs::copy(from, to)?;
        files += 1;
        bytes += size;

        if let Some(tracker) = progress {
            tracker.add_completed(1, size);
            tracker.set_current_file(from.file_name().unwrap_or_default().to_string_lossy());
        }
    } else if from.is_dir() {
        fs::create_dir_all(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            let dest_path = to.join(entry.file_name());
            let (f, b) = copy_recursive(&entry.path(), &dest_path, progress)?;
            files += f;
            bytes += b;
        }
    }

    Ok((files, bytes))
}

/// Move files/directories to a destination.
pub fn move_items(
    sources: &[PathBuf],
    destination: &Path,
    progress: Option<Arc<OperationProgressTracker>>,
) -> OperationResult {
    let mut result = OperationResult {
        success: true,
        files_affected: 0,
        bytes_affected: 0,
        errors: Vec::new(),
    };

    let total = count_items(sources);
    if let Some(ref tracker) = progress {
        tracker.set_total(total, 0);
    }

    for source in sources {
        let dest = destination.join(source.file_name().unwrap_or_default());

        // Try rename first (same filesystem), fall back to copy+delete
        match fs::rename(source, &dest) {
            Ok(_) => {
                result.files_affected += 1;
                if let Some(ref tracker) = progress {
                    tracker.add_completed(1, 0);
                }
            }
            Err(_) => {
                // Cross-filesystem: copy then delete
                match copy_recursive(source, &dest, progress.as_ref()) {
                    Ok((files, bytes)) => {
                        if let Err(e) = if source.is_dir() {
                            fs::remove_dir_all(source)
                        } else {
                            fs::remove_file(source)
                        } {
                            result.success = false;
                            result.errors.push(format!("Copied but failed to delete source {}: {}", source.display(), e));
                        }
                        result.files_affected += files;
                        result.bytes_affected += bytes;
                    }
                    Err(e) => {
                        result.success = false;
                        result.errors.push(format!("{}: {}", source.display(), e));
                    }
                }
            }
        }
    }

    result
}

/// Delete files/directories permanently.
pub fn delete_items(sources: &[PathBuf]) -> OperationResult {
    let mut result = OperationResult {
        success: true,
        files_affected: 0,
        bytes_affected: 0,
        errors: Vec::new(),
    };

    for source in sources {
        if source.is_file() {
            match source.metadata() {
                Ok(m) => result.bytes_affected += m.len(),
                Err(_) => {}
            }
            match fs::remove_file(source) {
                Ok(_) => result.files_affected += 1,
                Err(e) => {
                    result.success = false;
                    result.errors.push(format!("{}: {}", source.display(), e));
                }
            }
        } else if source.is_dir() {
            let (files, bytes) = count_dir_contents(source);
            result.files_affected += files;
            result.bytes_affected += bytes;
            match fs::remove_dir_all(source) {
                Ok(_) => {}
                Err(e) => {
                    result.success = false;
                    result.errors.push(format!("{}: {}", source.display(), e));
                }
            }
        }
    }

    result
}

/// Rename a file or directory.
pub fn rename_item(from: &Path, new_name: &str) -> Result<PathBuf> {
    let new_path = from.parent()
        .unwrap_or(Path::new("."))
        .join(new_name);
    fs::rename(from, &new_path)?;
    Ok(new_path)
}

/// Create a new directory.
pub fn create_directory(path: &Path) -> Result<()> {
    fs::create_dir_all(path)?;
    Ok(())
}

/// Create a new empty file.
pub fn create_file(path: &Path) -> Result<()> {
    fs::File::create(path)?;
    Ok(())
}

/// Bulk rename files with a pattern
pub fn bulk_rename(
    files: &[PathBuf],
    pattern: &str,
    replacement: &str,
) -> Result<Vec<(PathBuf, PathBuf)>> {
    let mut renamed = Vec::new();
    
    for file in files {
        if let Some(name) = file.file_name().and_then(|n| n.to_str()) {
            let new_name = name.replace(pattern, replacement);
            if new_name != name {
                let new_path = file.with_file_name(&new_name);
                match fs::rename(file, &new_path) {
                    Ok(_) => renamed.push((file.clone(), new_path)),
                    Err(e) => {
                        tracing::error!("Failed to rename {}: {}", file.display(), e);
                    }
                }
            }
        }
    }
    
    Ok(renamed)
}

/// Search for text content in files
pub fn search_content(
    dir: &Path,
    query: &str,
    extensions: &[&str],
    max_results: usize,
) -> Vec<PathBuf> {
    let mut results = Vec::new();
    search_content_recursive(dir, query, extensions, max_results, &mut results);
    results
}

fn search_content_recursive(
    dir: &Path,
    query: &str,
    extensions: &[&str],
    max_results: usize,
    results: &mut Vec<PathBuf>,
) {
    if results.len() >= max_results {
        return;
    }

    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            
            if path.is_file() {
                // Check extension filter
                if !extensions.is_empty() {
                    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                        if !extensions.iter().any(|&e| e == ext) {
                            continue;
                        }
                    }
                }
                
                // Search content
                if let Ok(content) = fs::read_to_string(&path) {
                    if content.contains(query) {
                        results.push(path);
                        if results.len() >= max_results {
                            return;
                        }
                    }
                }
            } else if path.is_dir() {
                search_content_recursive(&path, query, extensions, max_results, results);
                if results.len() >= max_results {
                    return;
                }
            }
        }
    }
}

/// Count files and bytes in a directory recursively.
fn count_dir_contents(path: &Path) -> (u64, u64) {
    let mut files = 0u64;
    let mut bytes = 0u64;

    if path.is_file() {
        return (1, path.metadata().map(|m| m.len()).unwrap_or(0));
    }

    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() {
                files += 1;
                bytes += p.metadata().map(|m| m.len()).unwrap_or(0);
            } else if p.is_dir() {
                let (f, b) = count_dir_contents(&p);
                files += f;
                bytes += b;
            }
        }
    }

    (files, bytes)
}

/// Count total items across multiple sources.
fn count_items(sources: &[PathBuf]) -> u64 {
    let mut count = 0u64;
    for source in sources {
        if source.is_file() {
            count += 1;
        } else if source.is_dir() {
            count += count_dir_contents(source).0;
        }
    }
    count
}

/// Thread-safe progress tracker for file operations.
pub struct OperationProgressTracker {
    pub total_files: AtomicU64,
    pub completed_files: AtomicU64,
    pub total_bytes: AtomicU64,
    pub completed_bytes: AtomicU64,
    pub current_file: std::sync::Mutex<String>,
}

impl OperationProgressTracker {
    pub fn new() -> Self {
        Self {
            total_files: AtomicU64::new(0),
            completed_files: AtomicU64::new(0),
            total_bytes: AtomicU64::new(0),
            completed_bytes: AtomicU64::new(0),
            current_file: std::sync::Mutex::new(String::new()),
        }
    }

    pub fn set_total(&self, files: u64, bytes: u64) {
        self.total_files.store(files, Ordering::Relaxed);
        self.total_bytes.store(bytes, Ordering::Relaxed);
    }

    pub fn add_completed(&self, files: u64, bytes: u64) {
        self.completed_files.fetch_add(files, Ordering::Relaxed);
        self.completed_bytes.fetch_add(bytes, Ordering::Relaxed);
    }

    pub fn set_current_file(&self, name: std::borrow::Cow<'_, str>) {
        if let Ok(mut current) = self.current_file.lock() {
            *current = name.to_string();
        }
    }

    pub fn snapshot(&self) -> OperationProgress {
        OperationProgress {
            total_files: self.total_files.load(Ordering::Relaxed),
            completed_files: self.completed_files.load(Ordering::Relaxed),
            total_bytes: self.total_bytes.load(Ordering::Relaxed),
            completed_bytes: self.completed_bytes.load(Ordering::Relaxed),
            current_file: self.current_file.lock().map(|s| s.clone()).unwrap_or_default(),
        }
    }
}
