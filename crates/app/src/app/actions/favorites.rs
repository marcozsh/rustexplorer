use super::super::*;

impl FinderView {
    pub(crate) fn load_favorites() -> Option<Vec<Favorite>> {
        let path = get_favorites_path();
        migrate_cwd_file(&path, ".rustexplorer_pinned.json");
        migrate_cwd_file(&path, ".finder_pinned.json");
        let content = std::fs::read_to_string(path).ok()?;
        serde_json::from_str(&content).ok()
    }

    pub(crate) fn save_favorites(&self) {
        if let Ok(content) = serde_json::to_string_pretty(&self.favorites) {
            if let Err(error) = std::fs::write(get_favorites_path(), content) {
                tracing::error!("Failed to save pinned folders: {}", error);
            }
        }
    }

    pub(crate) fn default_favorites() -> Vec<Favorite> {
        let mut favs = Vec::new();
        if let Ok(home) = std::env::var("USERPROFILE") {
            let home = PathBuf::from(&home);
            for (name, icon) in [
                ("Desktop", "🖥"),
                ("Downloads", "📥"),
                ("Documents", "📄"),
                ("Pictures", "🖼"),
            ] {
                let p = home.join(name);
                if p.exists() {
                    favs.push(Favorite {
                        name: name.into(),
                        path: p,
                        icon: icon.to_string(),
                        pinned: false,
                    });
                }
            }
        }
        #[cfg(target_os = "windows")]
        for letter in b'A'..=b'Z' {
            let path = PathBuf::from(format!("{}:\\", letter as char));
            if path.exists() {
                favs.push(Favorite {
                    name: format!("{}:", letter as char),
                    path,
                    icon: "💾".to_string(),
                    pinned: false,
                });
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            favs.push(Favorite {
                name: "/".into(),
                path: PathBuf::from("/"),
                icon: "💾".to_string(),
                pinned: false,
            });
            if let Ok(home) = std::env::var("HOME") {
                favs.push(Favorite {
                    name: "Home".into(),
                    path: PathBuf::from(&home),
                    icon: "🏠".to_string(),
                    pinned: false,
                });
            }
        }
        favs
    }

    pub(crate) fn pin_folder_to_sidebar(
        &mut self,
        path: &str,
        name: String,
        index: usize,
        cx: &mut Context<Self>,
    ) {
        let path_buf = PathBuf::from(path);
        if !path_buf.is_dir() {
            self.status_text = SharedString::from("Only folders can be pinned to the sidebar");
            cx.notify();
            return;
        }
        let display_name = if name.is_empty() {
            path_buf
                .file_name()
                .map(|part| part.to_string_lossy().to_string())
                .unwrap_or_else(|| path.to_string())
        } else {
            name
        };
        if let Some(existing_index) = self.favorites.iter().position(|fav| fav.path == path_buf) {
            self.favorites.remove(existing_index);
            let adjusted = if existing_index < index {
                index.saturating_sub(1)
            } else {
                index
            };
            let insert_at = adjusted.min(self.favorites.len());
            self.favorites.insert(
                insert_at,
                Favorite {
                    name: display_name.clone(),
                    path: path_buf,
                    icon: "📌".to_string(),
                    pinned: true,
                },
            );
        } else {
            let insert_at = index.min(self.favorites.len());
            self.favorites.insert(
                insert_at,
                Favorite {
                    name: display_name.clone(),
                    path: path_buf,
                    icon: "📌".to_string(),
                    pinned: true,
                },
            );
        }
        self.save_favorites();
        self.status_text = SharedString::from(format!("Pinned {} to sidebar", display_name));
        cx.notify();
    }

    pub(crate) fn remove_pinned_favorite(&mut self, index: usize, cx: &mut Context<Self>) {
        if index < self.favorites.len() && self.favorites[index].pinned {
            let removed = self.favorites.remove(index);
            self.save_favorites();
            self.status_text = SharedString::from(format!("Removed {} from sidebar", removed.name));
            cx.notify();
        }
    }

    pub(crate) fn unpin_path_from_sidebar(&mut self, path: &str, cx: &mut Context<Self>) {
        if let Some(index) = self
            .favorites
            .iter()
            .position(|fav| fav.pinned && fav.path == PathBuf::from(path))
        {
            self.remove_pinned_favorite(index, cx);
        }
    }

    pub(crate) fn reorder_favorite(
        &mut self,
        from_index: usize,
        target_index: usize,
        cx: &mut Context<Self>,
    ) {
        if from_index >= self.favorites.len() {
            return;
        }
        let item = self.favorites.remove(from_index);
        let adjusted = if from_index < target_index {
            target_index.saturating_sub(1)
        } else {
            target_index
        };
        let insert_at = adjusted.min(self.favorites.len());
        self.favorites.insert(insert_at, item);
        self.save_favorites();
        self.status_text = SharedString::from("Sidebar position updated");
        cx.notify();
    }
}
