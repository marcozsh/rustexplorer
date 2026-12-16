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
        // Portable shell devices are runtime-only; never persist them.
        let persisted: Vec<&Favorite> = self
            .favorites
            .iter()
            .filter(|favorite| favorite.shell_target.is_none())
            .collect();
        if let Ok(content) = serde_json::to_string_pretty(&persisted) {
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
                        shell_target: None,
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
                    shell_target: None,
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
                shell_target: None,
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
                    shell_target: None,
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
                    shell_target: None,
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

    /// Sync dynamic sidebar entries with the background device watcher:
    /// - adds/removes unpinned drive tiles as drive letters appear/disappear;
    /// - adds/removes portable devices (phones/MTP) as shell shortcuts.
    pub(crate) fn sync_sidebar_devices(
        &mut self,
        snapshot: &DeviceSnapshot,
        cx: &mut Context<Self>,
    ) {
        let mut changed = false;
        let mut persisted_changed = false;

        let before = self.favorites.len();
        self.favorites.retain(|favorite| {
            if let Some(target) = &favorite.shell_target {
                snapshot
                    .portable
                    .iter()
                    .any(|device| &device.target == target)
            } else if !favorite.pinned {
                match drive_letter_for_root(&favorite.path) {
                    Some(letter) => snapshot.drives.contains(&letter),
                    None => true,
                }
            } else {
                true
            }
        });
        if self.favorites.len() != before {
            changed = true;
            persisted_changed = true;
        }

        for device in &snapshot.portable {
            if let Some(existing) = self
                .favorites
                .iter_mut()
                .find(|favorite| favorite.shell_target.as_deref() == Some(device.target.as_str()))
            {
                if existing.name != device.name {
                    existing.name = device.name.clone();
                    changed = true;
                }
            } else {
                self.favorites.push(Favorite {
                    name: device.name.clone(),
                    path: PathBuf::from(&device.target),
                    icon: "📱".to_string(),
                    pinned: false,
                    shell_target: Some(device.target.clone()),
                });
                changed = true;
            }
        }

        for &letter in &snapshot.drives {
            let path = PathBuf::from(format!("{}:\\", letter));
            if self
                .favorites
                .iter()
                .any(|favorite| favorite.shell_target.is_none() && favorite.path == path)
            {
                continue;
            }
            let favorite = Favorite {
                name: format!("{}:", letter),
                path: path.clone(),
                icon: "💾".to_string(),
                pinned: false,
                shell_target: None,
            };
            insert_drive_favorite(&mut self.favorites, favorite, &path);
            changed = true;
            persisted_changed = true;
        }

        if changed {
            if persisted_changed {
                self.save_favorites();
            }
            cx.notify();
        }
    }

    pub(crate) fn open_shell_shortcut(&mut self, target: &str, cx: &mut Context<Self>) {
        self.open_shell_shortcut_with_verb(target, "open", cx);
    }

    pub(crate) fn open_shell_shortcut_with_verb(
        &mut self,
        target: &str,
        verb: &str,
        cx: &mut Context<Self>,
    ) {
        let target_owned = target.to_string();
        let verb_owned = verb.to_string();
        let is_properties = verb == "properties";
        self.status_text = SharedString::from(if is_properties {
            "Opening device properties..."
        } else {
            "Opening device in Explorer..."
        });
        let verb_for_task = verb_owned.clone();
        let task = cx
            .background_executor()
            .spawn(async move { open_shell_item(&target_owned, &verb_for_task) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                view.status_text = match result {
                    Ok(()) => SharedString::from(if verb_owned == "properties" {
                        "Device properties opened"
                    } else {
                        "Device opened in Explorer"
                    }),
                    Err(error) => SharedString::from(format!("Could not open device: {}", error)),
                };
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}

fn drive_letter_for_root(path: &std::path::Path) -> Option<char> {
    if !is_drive_root(path) {
        return None;
    }
    let text = path.to_string_lossy();
    let mut chars = text.chars();
    let letter = chars.next()?;
    if !letter.is_ascii_alphabetic() || chars.next()? != ':' {
        return None;
    }
    match chars.next() {
        None | Some('\\') | Some('/') => Some(letter.to_ascii_uppercase()),
        _ => None,
    }
}

fn insert_drive_favorite(
    favorites: &mut Vec<Favorite>,
    favorite: Favorite,
    path: &std::path::Path,
) {
    let new_key = path.to_string_lossy().to_lowercase();
    let drive_indices: Vec<usize> = favorites
        .iter()
        .enumerate()
        .filter(|(_, favorite)| favorite.shell_target.is_none() && is_drive_root(&favorite.path))
        .map(|(index, _)| index)
        .collect();
    let insert_at = if drive_indices.is_empty() {
        favorites.len()
    } else {
        let mut position = drive_indices.last().copied().unwrap_or(0) + 1;
        for index in drive_indices {
            if favorites[index].path.to_string_lossy().to_lowercase() > new_key {
                position = index;
                break;
            }
        }
        position.min(favorites.len())
    };
    favorites.insert(insert_at, favorite);
}
