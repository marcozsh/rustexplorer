use serde::{Deserialize, Serialize};

/// Kind of filesystem entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EntryKind {
    File,
    Directory,
    Symlink,
}

/// A single file/directory entry in the index.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    /// Unique identifier (stable across renames on same inode).
    pub id: u64,
    /// File name (without path).
    pub name: String,
    /// Full absolute path.
    pub path: String,
    /// Parent directory entry id, if any.
    pub parent_id: Option<u64>,
    /// Whether this is a file, directory, or symlink.
    pub kind: EntryKind,
    /// Size in bytes (0 for directories).
    pub size: u64,
    /// Last modified time (Unix timestamp).
    pub modified: i64,
    /// Created time (Unix timestamp).
    pub created: i64,
    /// File extension (without dot), e.g. "rs", "pdf".
    pub extension: String,
    /// Depth in the filesystem tree (0 for drive roots).
    pub depth: u16,
}

impl FileEntry {
    /// Create a new FileEntry.
    pub fn new(
        id: u64,
        name: impl Into<String>,
        path: impl Into<String>,
        parent_id: Option<u64>,
        kind: EntryKind,
        size: u64,
        modified: i64,
        created: i64,
        extension: impl Into<String>,
        depth: u16,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            path: path.into(),
            parent_id,
            kind,
            size,
            modified,
            created,
            extension: extension.into(),
            depth,
        }
    }

    /// Whether this entry is a directory.
    pub fn is_dir(&self) -> bool {
        self.kind == EntryKind::Directory
    }

    /// Whether this entry is a regular file.
    pub fn is_file(&self) -> bool {
        self.kind == EntryKind::File
    }
}
