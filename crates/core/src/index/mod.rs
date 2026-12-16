pub mod walker;
pub mod store;
pub mod watcher;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use self::walker::FileSystemWalker;
use self::store::IndexStore;

/// Main file index — holds all entries in memory for fast searching.
#[derive(Serialize, Deserialize)]
pub struct FileIndex {
    entries: Vec<rustexplorer_common::FileEntry>,
    #[serde(skip)]
    id_indices: HashMap<u64, usize>,
    name_index: HashMap<String, Vec<u64>>,
    extension_index: HashMap<String, Vec<u64>>,
    parent_children: HashMap<Option<u64>, Vec<u64>>,
    path_lookup: HashMap<String, u64>,
    next_id: u64,
    indexed_roots: Vec<PathBuf>,
}

impl FileIndex {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            id_indices: HashMap::new(),
            name_index: HashMap::new(),
            extension_index: HashMap::new(),
            parent_children: HashMap::new(),
            path_lookup: HashMap::new(),
            next_id: 1,
            indexed_roots: Vec::new(),
        }
    }

    /// Rebuild the in-memory id -> position map after deserializing an index.
    pub fn rebuild_lookups(&mut self) {
        self.id_indices.clear();
        self.id_indices.reserve(self.entries.len());
        for (position, entry) in self.entries.iter().enumerate() {
            self.id_indices.insert(entry.id, position);
        }
    }

    pub fn add_entry(&mut self, entry: rustexplorer_common::FileEntry) -> u64 {
        let id = entry.id;
        
        self.name_index
            .entry(entry.name.clone())
            .or_default()
            .push(id);
        
        if !entry.extension.is_empty() {
            self.extension_index
                .entry(entry.extension.clone())
                .or_default()
                .push(id);
        }
        
        self.parent_children
            .entry(entry.parent_id)
            .or_default()
            .push(id);
        
        self.path_lookup.insert(entry.path.clone(), id);
        let position = self.entries.len();
        self.entries.push(entry);
        self.id_indices.insert(id, position);
        
        if id >= self.next_id {
            self.next_id = id + 1;
        }
        
        id
    }

    pub fn allocate_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn get_entry(&self, id: u64) -> Option<&rustexplorer_common::FileEntry> {
        self.id_indices
            .get(&id)
            .and_then(|&position| self.entries.get(position))
    }

    pub fn get_children(&self, parent_id: Option<u64>) -> Vec<&rustexplorer_common::FileEntry> {
        self.parent_children
            .get(&parent_id)
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| self.get_entry(*id))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn find_by_name(&self, name: &str) -> Vec<&rustexplorer_common::FileEntry> {
        self.name_index
            .get(name)
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| self.get_entry(*id))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn find_by_extension(&self, ext: &str) -> Vec<&rustexplorer_common::FileEntry> {
        self.extension_index
            .get(ext)
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| self.get_entry(*id))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn find_by_path(&self, path: &str) -> Option<&rustexplorer_common::FileEntry> {
        self.path_lookup
            .get(path)
            .and_then(|id| self.get_entry(*id))
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &rustexplorer_common::FileEntry> {
        self.entries.iter()
    }

    pub fn index_directory(&mut self, root: &Path) -> anyhow::Result<usize> {
        let walker = FileSystemWalker::new();
        let entries = walker.walk(root)?;
        
        let count = entries.len();
        for entry in entries {
            self.add_entry(entry);
        }
        
        if !self.indexed_roots.contains(&root.to_path_buf()) {
            self.indexed_roots.push(root.to_path_buf());
        }
        
        Ok(count)
    }

    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        let store = IndexStore::new();
        store.save(self, path)
    }

    pub fn load(path: &Path) -> anyhow::Result<Self> {
        let store = IndexStore::new();
        store.load(path)
    }

    pub fn indexed_roots(&self) -> &[PathBuf] {
        &self.indexed_roots
    }

    /// Remove an entry by its path. If it's a directory, removes all children recursively.
    /// Returns the number of entries removed.
    pub fn remove_by_path(&mut self, path: &str) -> usize {
        let Some(id) = self.path_lookup.remove(path) else {
            return 0;
        };
        self.remove_entry_recursive(id)
    }

    /// Remove an entry and all its descendants recursively.
    fn remove_entry_recursive(&mut self, id: u64) -> usize {
        // First, collect and remove all children
        let children_ids: Vec<u64> = self
            .parent_children
            .remove(&Some(id))
            .unwrap_or_default();

        let mut count = 0;
        for child_id in children_ids {
            count += self.remove_entry_recursive(child_id);
        }

        // Remove this entry itself
        if let Some(pos) = self.id_indices.remove(&id) {
            let entry = self.entries.swap_remove(pos);
            if let Some(swapped) = self.entries.get(pos) {
                self.id_indices.insert(swapped.id, pos);
            }
            count += 1;

            // Remove from path_lookup (also for entries removed recursively)
            self.path_lookup.remove(&entry.path);

            // Remove from name_index
            if let Some(ids) = self.name_index.get_mut(&entry.name) {
                ids.retain(|&i| i != id);
                if ids.is_empty() {
                    self.name_index.remove(&entry.name);
                }
            }

            // Remove from extension_index
            if !entry.extension.is_empty() {
                if let Some(ids) = self.extension_index.get_mut(&entry.extension) {
                    ids.retain(|&i| i != id);
                    if ids.is_empty() {
                        self.extension_index.remove(&entry.extension);
                    }
                }
            }

            // Remove from parent_children
            if let Some(ids) = self.parent_children.get_mut(&entry.parent_id) {
                ids.retain(|&i| i != id);
                if ids.is_empty() {
                    self.parent_children.remove(&entry.parent_id);
                }
            }
        }

        count
    }

    /// Check if an entry with the given path exists.
    pub fn contains_path(&self, path: &str) -> bool {
        self.path_lookup.contains_key(path)
    }

    /// Update an existing entry in-place. Returns true if found and updated.
    pub fn update_entry(&mut self, path: &str, updater: impl FnOnce(&mut rustexplorer_common::FileEntry)) -> bool {
        if let Some(&id) = self.path_lookup.get(path) {
            if let Some(&position) = self.id_indices.get(&id) {
                if let Some(entry) = self.entries.get_mut(position) {
                    updater(entry);
                    return true;
                }
            }
        }
        false
    }

    /// List entries in a directory (immediate children only), sorted: dirs first, then files.
    pub fn list_directory(&self, dir_path: &str) -> Vec<&rustexplorer_common::FileEntry> {
        tracing::debug!("list_directory called with: {}", dir_path);
        
        // Normalize the path for Windows
        let normalized_path = std::path::Path::new(dir_path)
            .to_string_lossy()
            .to_string();
        
        // Find the directory entry
        let Some(dir_id) = self.path_lookup.get(&normalized_path).copied() else {
            tracing::debug!("Directory not found in path_lookup: {}", normalized_path);
            return Vec::new();
        };

        tracing::debug!("Found directory ID: {}", dir_id);

        let Some(children_ids) = self.parent_children.get(&Some(dir_id)) else {
            tracing::debug!("No children found for directory ID: {}", dir_id);
            return Vec::new();
        };

        tracing::debug!("Found {} children for directory", children_ids.len());

        let mut children: Vec<&rustexplorer_common::FileEntry> = children_ids
            .iter()
            .filter_map(|id| self.get_entry(*id))
            .collect();

        // Sort: directories first, then alphabetically
        children.sort_by_cached_key(|e| (!e.is_dir(), e.name.to_lowercase()));

        tracing::debug!("Returning {} children", children.len());
        children
    }
}

impl Default for FileIndex {
    fn default() -> Self {
        Self::new()
    }
}
