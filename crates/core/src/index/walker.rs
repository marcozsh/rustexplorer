use std::collections::HashMap;
use std::path::Path;
use std::time::SystemTime;

use anyhow::Result;
use rustexplorer_common::{EntryKind, FileEntry};
use jwalk::WalkDir;

/// Parallel filesystem walker using jwalk.
pub struct FileSystemWalker;

impl FileSystemWalker {
    pub fn new() -> Self {
        Self
    }

    /// Returns true if the given file name should be skipped.
    fn should_skip(name: &str) -> bool {
        name.starts_with('.')
            || name == "node_modules"
            || name == "target"
            || name == "$RECYCLE.BIN"
            || name == "System Volume Information"
            || name == "proc"
            || name == "sys"
    }

    /// Walk a directory tree in parallel and return all entries.
    pub fn walk(&self, root: &Path) -> Result<Vec<FileEntry>> {
        let mut entries = Vec::new();
        let mut id_counter = 1u64;
        let mut path_to_id: HashMap<String, u64> = HashMap::new();
        
        let root_depth = root.components().count();

        // Track (entry_index, parent_path) for second pass
        let mut parent_links: Vec<(usize, String)> = Vec::new();

        for entry in WalkDir::new(root).skip_hidden(true).into_iter() {
            match entry {
                Ok(entry) => {
                    let path = entry.path();

                    if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                        if Self::should_skip(name) {
                            continue;
                        }
                    }

                    let metadata = match entry.metadata() {
                        Ok(m) => m,
                        Err(_) => continue,
                    };

                    let kind = if metadata.is_dir() {
                        EntryKind::Directory
                    } else if metadata.is_file() {
                        EntryKind::File
                    } else {
                        EntryKind::Symlink
                    };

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
                        .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
                        .map(|d| d.as_secs() as i64)
                        .unwrap_or(0);

                    let created = metadata
                        .created()
                        .ok()
                        .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
                        .map(|d| d.as_secs() as i64)
                        .unwrap_or(0);

                    let size = if metadata.is_file() {
                        metadata.len()
                    } else {
                        0
                    };

                    let path_str = path.to_string_lossy().to_string();
                    let depth = (path.components().count().saturating_sub(root_depth)) as u16;
                    
                    let parent_path = path.parent()
                        .map(|p| p.to_string_lossy().to_string())
                        .unwrap_or_default();

                    let idx = entries.len();
                    let file_entry = FileEntry::new(
                        id_counter,
                        name,
                        path_str.clone(),
                        None, // Will be filled in second pass
                        kind,
                        size,
                        modified,
                        created,
                        extension,
                        depth,
                    );

                    path_to_id.insert(path_str, id_counter);
                    parent_links.push((idx, parent_path));
                    entries.push(file_entry);
                    id_counter += 1;
                }
                Err(e) => {
                    tracing::warn!("Error walking entry: {}", e);
                    continue;
                }
            }
        }

        // Second pass: fill in parent_id from path_to_id
        for (entry_idx, parent_path) in parent_links {
            if let Some(parent_id) = path_to_id.get(&parent_path) {
                entries[entry_idx].parent_id = Some(*parent_id);
            }
        }

        Ok(entries)
    }
}

impl Default for FileSystemWalker {
    fn default() -> Self {
        Self::new()
    }
}
