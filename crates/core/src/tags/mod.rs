//! Color tags for files

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::RwLock;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TagColor {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Purple,
    Gray,
}

impl TagColor {
    pub fn hex(&self) -> &'static str {
        match self {
            TagColor::Red => "#FF4757",
            TagColor::Orange => "#FFA502",
            TagColor::Yellow => "#FFDD59",
            TagColor::Green => "#2ED573",
            TagColor::Blue => "#1E90FF",
            TagColor::Purple => "#A55EEA",
            TagColor::Gray => "#A4B0BE",
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            TagColor::Red => "Red",
            TagColor::Orange => "Orange",
            TagColor::Yellow => "Yellow",
            TagColor::Green => "Green",
            TagColor::Blue => "Blue",
            TagColor::Purple => "Purple",
            TagColor::Gray => "Gray",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagStore {
    tags: HashMap<String, TagColor>,
}

impl TagStore {
    pub fn new() -> Self {
        Self {
            tags: HashMap::new(),
        }
    }

    pub fn load(path: &Path) -> anyhow::Result<Self> {
        let content = fs::read_to_string(path)?;
        let store: TagStore = serde_json::from_str(&content)?;
        Ok(store)
    }

    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        let content = serde_json::to_string_pretty(self)?;
        fs::write(path, content)?;
        Ok(())
    }

    pub fn set_tag(&mut self, path: &str, color: TagColor) {
        self.tags.insert(path.to_string(), color);
    }

    pub fn remove_tag(&mut self, path: &str) {
        self.tags.remove(path);
    }

    pub fn get_tag(&self, path: &str) -> Option<TagColor> {
        self.tags.get(path).copied()
    }

    pub fn get_all_tags(&self) -> Vec<(String, TagColor)> {
        self.tags.iter().map(|(p, c)| (p.clone(), *c)).collect()
    }
}

impl Default for TagStore {
    fn default() -> Self {
        Self::new()
    }
}

// Global tag store with thread-safe access
lazy_static::lazy_static! {
    pub static ref GLOBAL_TAGS: RwLock<TagStore> = RwLock::new(TagStore::new());
}

pub fn init_tags(path: &Path) {
    if let Ok(store) = TagStore::load(path) {
        if let Ok(mut global) = GLOBAL_TAGS.write() {
            *global = store;
        }
    }
}

pub fn save_tags(path: &Path) {
    if let Ok(global) = GLOBAL_TAGS.read() {
        let _ = global.save(path);
    }
}

pub fn set_tag(path: &str, color: TagColor) {
    if let Ok(mut global) = GLOBAL_TAGS.write() {
        global.set_tag(path, color);
    }
}

pub fn remove_tag(path: &str) {
    if let Ok(mut global) = GLOBAL_TAGS.write() {
        global.remove_tag(path);
    }
}

pub fn get_tag(path: &str) -> Option<TagColor> {
    if let Ok(global) = GLOBAL_TAGS.read() {
        global.get_tag(path)
    } else {
        None
    }
}
