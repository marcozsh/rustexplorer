//! Undo/Redo system for file operations.

use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum UndoableAction {
    CreateFile {
        path: PathBuf,
    },
    CreateDirectory {
        path: PathBuf,
    },
    DeleteFile {
        path: PathBuf,
        content: Vec<u8>,
    },
    DeleteDirectory {
        path: PathBuf,
        entries: Vec<(PathBuf, bool)>, // (path, is_dir)
    },
    Rename {
        from: PathBuf,
        to: PathBuf,
    },
    Copy {
        sources: Vec<PathBuf>,
        destinations: Vec<PathBuf>,
    },
    Move {
        sources: Vec<PathBuf>,
        destinations: Vec<PathBuf>,
    },
}

pub struct UndoStack {
    undo_stack: Vec<UndoableAction>,
    redo_stack: Vec<UndoableAction>,
    max_size: usize,
}

impl UndoStack {
    pub fn new(max_size: usize) -> Self {
        Self {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            max_size,
        }
    }

    pub fn push(&mut self, action: UndoableAction) {
        if self.undo_stack.len() >= self.max_size {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(action);
        self.redo_stack.clear();
    }

    pub fn undo(&mut self) -> Option<UndoableAction> {
        if let Some(action) = self.undo_stack.pop() {
            let reverse = Self::make_reverse(&action);
            if let Some(rev) = reverse {
                self.redo_stack.push(action);
                Some(rev)
            } else {
                None
            }
        } else {
            None
        }
    }

    pub fn redo(&mut self) -> Option<UndoableAction> {
        if let Some(action) = self.redo_stack.pop() {
            let reverse = Self::make_reverse(&action);
            if let Some(rev) = reverse {
                self.undo_stack.push(action);
                Some(rev)
            } else {
                None
            }
        } else {
            None
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    fn make_reverse(action: &UndoableAction) -> Option<UndoableAction> {
        match action {
            UndoableAction::CreateFile { path } => {
                // Reverse: delete the created file
                if let Ok(content) = std::fs::read(path) {
                    Some(UndoableAction::DeleteFile {
                        path: path.clone(),
                        content,
                    })
                } else {
                    None
                }
            }
            UndoableAction::CreateDirectory { path } => {
                Some(UndoableAction::DeleteDirectory {
                    path: path.clone(),
                    entries: Vec::new(),
                })
            }
            UndoableAction::Rename { from, to } => {
                // Reverse: rename back
                Some(UndoableAction::Rename {
                    from: to.clone(),
                    to: from.clone(),
                })
            }
            UndoableAction::Copy { destinations, .. } => {
                // Reverse: delete all copied files
                Some(UndoableAction::DeleteDirectory {
                    path: destinations.first()?.parent()?.to_path_buf(),
                    entries: destinations.iter().map(|d| (d.clone(), false)).collect(),
                })
            }
            UndoableAction::Move { sources, destinations } => {
                // Reverse: move back
                Some(UndoableAction::Move {
                    sources: destinations.clone(),
                    destinations: sources.clone(),
                })
            }
            _ => None,
        }
    }
}

impl Default for UndoStack {
    fn default() -> Self {
        Self::new(100)
    }
}
