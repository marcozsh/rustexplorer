use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::Path;

use crate::FileIndex;

/// Handles saving and loading the index to/from disk using bincode.
pub struct IndexStore;

impl IndexStore {
    pub fn new() -> Self {
        Self
    }

    /// Save the index to a file using bincode serialization.
    pub fn save(&self, index: &FileIndex, path: &Path) -> anyhow::Result<()> {
        let file = File::create(path)?;
        let writer = BufWriter::new(file);
        
        bincode::serialize_into(writer, index)?;
        
        tracing::info!("Saved index with {} entries to {:?}", index.len(), path);
        Ok(())
    }

    /// Load the index from a file using bincode deserialization.
    pub fn load(&self, path: &Path) -> anyhow::Result<FileIndex> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);
        
        let mut index: FileIndex = bincode::deserialize_from(reader)?;
        index.rebuild_lookups();
        
        tracing::info!("Loaded index with {} entries from {:?}", index.len(), path);
        Ok(index)
    }
}

impl Default for IndexStore {
    fn default() -> Self {
        Self::new()
    }
}
