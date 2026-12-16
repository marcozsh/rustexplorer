use super::super::*;

impl FinderView {
    pub(crate) fn create_and_save_index(
        index_path: &PathBuf,
        root: &PathBuf,
    ) -> Arc<RwLock<FileIndex>> {
        let index = Arc::new(RwLock::new(FileIndex::new()));
        let index_clone = Arc::clone(&index);
        let root = root.clone();
        let path = index_path.clone();
        let root_marker_path = get_index_root_path();
        std::thread::spawn(move || {
            // Walk and build the new index without holding the shared write lock,
            // so the UI never blocks while indexing.
            let mut built = FileIndex::new();
            match built.index_directory(&root) {
                Ok(count) => {
                    if let Err(e) = built.save(&path) {
                        tracing::warn!("Failed to save index: {}", e);
                    } else {
                        // Remember which root this cache belongs to, so another
                        // root (other CWD or CLI arg folder) rebuilds instead of reusing it.
                        let _ =
                            std::fs::write(&root_marker_path, root.to_string_lossy().as_bytes());
                    }
                    if let Ok(mut idx) = index_clone.write() {
                        *idx = built;
                    }
                    tracing::info!("{} archivos indexados", count);
                }
                Err(e) => tracing::error!("Failed to index {:?}: {}", root, e),
            }
        });
        index
    }

    // ─── Tab helpers ──────────────────────────────────────────

    pub(crate) fn update_directory_listing(&mut self) {
        let location = self.current_location();
        self.shell_items.clear();
        let mut entries: Vec<rustexplorer_common::FileEntry> = match &location {
            Location::Fs(current_path) => {
                // Always read the visible directory from the filesystem. The
                // in-memory index is updated by the debounced watcher and can lag
                // behind just-performed create/delete/rename/copy operations.
                tracing::debug!("update_directory_listing: {}", current_path.display());
                if current_path.is_dir() {
                    Self::read_directory_from_fs(current_path)
                } else {
                    Vec::new()
                }
            }
            Location::Zip { archive, inner_dir } => {
                tracing::debug!(
                    "update_directory_listing (zip): {} :: {}",
                    archive.display(),
                    inner_dir
                );
                match archive::read_zip_directory(archive, inner_dir) {
                    Ok(entries) => entries,
                    Err(error) => {
                        tracing::error!("{}", error);
                        self.status_text = SharedString::from(format!("ZIP error: {}", error));
                        Vec::new()
                    }
                }
            }
            Location::Shell { crumbs } => {
                let mut result = Vec::new();
                if let Some(parent) = crumbs.last() {
                    match portable::list_shell_folder(&parent.pidl) {
                        Ok(items) => {
                            for (index, item) in items.into_iter().enumerate() {
                                let kind = if item.is_dir {
                                    rustexplorer_common::EntryKind::Directory
                                } else {
                                    rustexplorer_common::EntryKind::File
                                };
                                result.push(rustexplorer_common::FileEntry::new(
                                    index as u64 + 1,
                                    item.name.clone(),
                                    item.target.clone(),
                                    None,
                                    kind,
                                    item.size,
                                    item.modified,
                                    item.created,
                                    item.extension.clone(),
                                    0,
                                ));
                                self.shell_items.insert(item.target.clone(), item);
                            }
                        }
                        Err(error) => {
                            tracing::warn!("Portable folder error: {}", error);
                            self.status_text =
                                SharedString::from(format!("Portable device error: {}", error));
                        }
                    }
                }
                result
            }
        };

        let can_go_up = match &location {
            Location::Fs(path) => path.parent().is_some(),
            Location::Zip { archive, inner_dir } => {
                !inner_dir.is_empty() || archive.parent().is_some()
            }
            Location::Shell { crumbs } => crumbs.len() > 1,
        };
        if can_go_up {
            entries.insert(
                0,
                rustexplorer_common::FileEntry::new(
                    u64::MAX,
                    "..",
                    String::new(),
                    None,
                    rustexplorer_common::EntryKind::Directory,
                    0,
                    0,
                    0,
                    "",
                    0,
                ),
            );
        }
        self.current_listing = entries;
        self.cached_results = self.search_current_listing();
        self.apply_sort();
        if self.dual_pane {
            self.update_right_listing();
        }
    }

    /// Reset the left list/grid viewport to the first row (used when navigating
    /// to another folder; in-place refreshes keep the current scroll offset).
    pub(crate) fn scroll_left_to_top(&mut self) {
        self.left_scroll
            .scroll_to_item_strict(0, ScrollStrategy::Top);
        self.left_grid_scroll
            .scroll_to_item_strict(0, ScrollStrategy::Top);
    }

    /// Reset the right (dual pane) listing viewport to the first row.
    pub(crate) fn scroll_right_to_top(&mut self) {
        self.right_scroll
            .scroll_to_item_strict(0, ScrollStrategy::Top);
    }

    pub(crate) fn read_directory_from_fs(
        path: &std::path::Path,
    ) -> Vec<rustexplorer_common::FileEntry> {
        let mut entries = Vec::new();
        let mut id_counter = 1u64;

        if let Ok(read_dir) = std::fs::read_dir(path) {
            for entry in read_dir.flatten() {
                let path = entry.path();
                let metadata = match entry.metadata() {
                    Ok(m) => m,
                    Err(_) => continue,
                };

                let kind = if metadata.is_dir() {
                    rustexplorer_common::EntryKind::Directory
                } else if metadata.is_file() {
                    rustexplorer_common::EntryKind::File
                } else {
                    rustexplorer_common::EntryKind::Symlink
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
                    .and_then(|t| t.duration_since(std::time::SystemTime::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs() as i64)
                    .unwrap_or(0);

                let created = metadata
                    .created()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::SystemTime::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs() as i64)
                    .unwrap_or(0);

                let size = if metadata.is_file() {
                    metadata.len()
                } else {
                    0
                };

                let file_entry = rustexplorer_common::FileEntry::new(
                    id_counter,
                    name,
                    path.to_string_lossy().to_string(),
                    None,
                    kind,
                    size,
                    modified,
                    created,
                    extension,
                    0,
                );

                entries.push(file_entry);
                id_counter += 1;
            }
        }

        // Sort: directories first, then alphabetically
        entries.sort_by_cached_key(|e| (!e.is_dir(), e.name.to_lowercase()));

        entries
    }

    pub(crate) fn update_right_listing(&mut self) {
        // Read directly from disk (same freshness reason as the left pane).
        let mut entries = if self.right_path.is_dir() {
            Self::read_directory_from_fs(&self.right_path)
        } else {
            Vec::new()
        };
        if self.right_path.parent().is_some() {
            entries.insert(
                0,
                rustexplorer_common::FileEntry::new(
                    u64::MAX - 1,
                    "..",
                    String::new(),
                    None,
                    rustexplorer_common::EntryKind::Directory,
                    0,
                    0,
                    0,
                    "",
                    0,
                ),
            );
        }
        self.right_results = entries;
    }

    pub(crate) fn right_navigate_to(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.clear_thumbnail_cache();
        self.active_pane = ActivePane::Right;
        if path == self.right_path {
            return;
        }
        if self.right_history_index + 1 < self.right_history.len() {
            self.right_history.truncate(self.right_history_index + 1);
        }
        self.right_history.push(path.clone());
        self.right_history_index = self.right_history.len() - 1;
        self.right_path = path;
        self.right_selected.clear();
        self.update_right_listing();
        self.scroll_right_to_top();
        cx.notify();
    }

    pub(crate) fn right_go_back(&mut self, cx: &mut Context<Self>) {
        self.clear_thumbnail_cache();
        self.active_pane = ActivePane::Right;
        if self.right_history_index > 0 {
            self.right_history_index -= 1;
            self.right_path = self.right_history[self.right_history_index].clone();
            self.right_selected.clear();
            self.update_right_listing();
            self.scroll_right_to_top();
            cx.notify();
        }
    }

    pub(crate) fn right_go_forward(&mut self, cx: &mut Context<Self>) {
        self.clear_thumbnail_cache();
        self.active_pane = ActivePane::Right;
        if self.right_history_index + 1 < self.right_history.len() {
            self.right_history_index += 1;
            self.right_path = self.right_history[self.right_history_index].clone();
            self.right_selected.clear();
            self.update_right_listing();
            self.scroll_right_to_top();
            cx.notify();
        }
    }

    pub(crate) fn right_go_up(&mut self, cx: &mut Context<Self>) {
        self.active_pane = ActivePane::Right;
        if let Some(parent) = self.right_path.parent().map(|p| p.to_path_buf()) {
            self.right_navigate_to(parent, cx);
        }
    }

    pub(crate) fn search_current_listing(&self) -> Vec<rustexplorer_common::FileEntry> {
        if self.search_input.is_empty() {
            return self.current_listing.clone();
        }
        let mut engine = SearchEngine::new();
        let (query, filters) = SearchEngine::parse_query(&self.search_input);
        let results = engine.search_entries(&self.current_listing, &query, &filters, 500);
        results
            .into_iter()
            .filter(|entry| entry.name != "..")
            .cloned()
            .collect()
    }

    pub(crate) fn update_search_results(&mut self) {
        if self.search_input == self.last_search_query {
            return;
        }
        self.last_search_query = self.search_input.clone();
        self.cached_results = self.search_current_listing();
        self.clear_thumbnail_cache();
        self.scroll_left_to_top();
    }

    pub(crate) fn clear_search(&mut self) {
        self.search_input.clear();
        self.search_cursor = 0;
        self.search_cursor_visible = true;
        self.update_search_results();
    }

    // ─── Navigation ───────────────────────────────────────────

    pub(crate) fn reset_search(&mut self) {
        self.search_input.clear();
        self.search_cursor = 0;
        self.search_cursor_visible = true;
        self.last_search_query.clear();
        self.search_focused = false;
        if self.preview_visible {
            self.preview_content = None;
            self.preview_image = PreviewImageState::None;
            self.preview_path = None;
            self.pdf_page = 0;
            self.pdf_page_count = 0;
        }
    }

    pub(crate) fn navigate_to_location(&mut self, location: Location, cx: &mut Context<Self>) {
        self.clear_thumbnail_cache();
        self.active_tab_mut().navigate_to_location(location);
        self.reset_search();
        self.update_directory_listing();
        self.scroll_left_to_top();
        cx.notify();
    }

    pub(crate) fn navigate_to(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if path.is_file() && archive::is_zip_path(&path) {
            self.open_zip_archive(path, cx);
            return;
        }
        self.navigate_to_location(Location::Fs(path), cx);
    }

    pub(crate) fn open_zip_archive(&mut self, archive: PathBuf, cx: &mut Context<Self>) {
        self.navigate_to_location(
            Location::Zip {
                archive,
                inner_dir: String::new(),
            },
            cx,
        );
    }

    pub(crate) fn activate_entry(
        &mut self,
        path: &str,
        is_dir: bool,
        is_parent: bool,
        cx: &mut Context<Self>,
    ) {
        if is_parent {
            self.navigate_to_parent(cx);
            return;
        }
        if self.in_shell() {
            self.activate_shell_entry(path, is_dir, cx);
            return;
        }
        if let Some((archive, _)) = self.in_zip() {
            if is_dir {
                self.navigate_to_location(
                    Location::Zip {
                        archive,
                        inner_dir: path.to_string(),
                    },
                    cx,
                );
            } else {
                self.open_zip_inner_file(&archive, path, cx);
            }
        } else if is_dir {
            self.navigate_to(PathBuf::from(path), cx);
        } else if archive::is_zip_path(std::path::Path::new(path)) {
            self.open_zip_archive(PathBuf::from(path), cx);
        } else {
            self.open_file(path, cx);
        }
    }

    pub(crate) fn open_zip_inner_file(
        &mut self,
        archive: &std::path::Path,
        inner_path: &str,
        cx: &mut Context<Self>,
    ) {
        let archive_owned = archive.to_path_buf();
        let inner_owned = inner_path.to_string();
        self.status_text = SharedString::from(format!("Extracting {}...", inner_owned));
        let task = cx
            .background_executor()
            .spawn(async move { archive::extract_zip_entry_to_temp(&archive_owned, &inner_owned) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| match result {
                Ok(temp_path) => {
                    view.open_file(&temp_path.to_string_lossy(), cx);
                }
                Err(error) => {
                    view.status_text = SharedString::from(format!("ZIP error: {}", error));
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn navigate_to_parent(&mut self, cx: &mut Context<Self>) {
        if self.active_tab_mut().go_up() {
            self.clear_thumbnail_cache();
            self.reset_search();
            self.update_directory_listing();
            self.scroll_left_to_top();
            cx.notify();
        }
    }

    pub(crate) fn go_back(&mut self, cx: &mut Context<Self>) {
        if self.active_tab_mut().go_back() {
            self.clear_thumbnail_cache();
            self.reset_search();
            self.update_directory_listing();
            self.scroll_left_to_top();
            cx.notify();
        }
    }

    pub(crate) fn go_forward(&mut self, cx: &mut Context<Self>) {
        if self.active_tab_mut().go_forward() {
            self.clear_thumbnail_cache();
            self.reset_search();
            self.update_directory_listing();
            self.scroll_left_to_top();
            cx.notify();
        }
    }

    /// Open a portable device root (sidebar entry) inside RustExplorer.
    pub(crate) fn navigate_to_shell_target(
        &mut self,
        target: &str,
        title: &str,
        cx: &mut Context<Self>,
    ) {
        match portable::pidl_from_target(target) {
            Ok(pidl) => {
                self.navigate_to_location(
                    Location::Shell {
                        crumbs: vec![ShellCrumb {
                            title: title.to_string(),
                            target: target.to_string(),
                            pidl,
                        }],
                    },
                    cx,
                );
            }
            Err(error) => {
                self.status_text = SharedString::from(format!("Could not open device: {}", error));
                cx.notify();
            }
        }
    }

    pub(crate) fn open_shell_target_in_new_tab(
        &mut self,
        target: &str,
        title: &str,
        cx: &mut Context<Self>,
    ) {
        match portable::pidl_from_target(target) {
            Ok(pidl) => {
                self.open_location_in_new_tab(
                    Location::Shell {
                        crumbs: vec![ShellCrumb {
                            title: title.to_string(),
                            target: target.to_string(),
                            pidl,
                        }],
                    },
                    cx,
                );
            }
            Err(error) => {
                self.status_text = SharedString::from(format!("Could not open device: {}", error));
                cx.notify();
            }
        }
    }

    pub(crate) fn toggle_file_selection(&mut self, path: String, cx: &mut Context<Self>) {
        {
            let sel = self.current_selected_mut();
            if sel.contains(&path) {
                sel.remove(&path);
            } else {
                sel.insert(path);
            }
        }
        self.refresh_preview_for_selection(cx);
        cx.notify();
    }

    pub(crate) fn clear_active_selection(&mut self) {
        if self.dual_pane && self.active_pane == ActivePane::Right {
            self.right_selected.clear();
        } else {
            self.current_selected_mut().clear();
        }
        if self.preview_visible {
            self.preview_content = None;
            self.preview_image = PreviewImageState::None;
            self.preview_path = None;
            self.pdf_page = 0;
            self.pdf_page_count = 0;
        }
    }

    pub(crate) fn refresh_active_listing(&mut self) {
        if self.dual_pane && self.active_pane == ActivePane::Right {
            self.update_right_listing();
        } else {
            self.update_directory_listing();
        }
    }

    /// Called when the background filesystem watcher reports changes. Drops
    /// selections that no longer exist and re-reads the visible folders while
    /// preserving their scroll positions.
    pub(crate) fn refresh_after_filesystem_change(&mut self, cx: &mut Context<Self>) {
        self.tabs[self.active_tab]
            .selected_files
            .retain(|path| std::path::Path::new(path).exists());
        self.right_selected
            .retain(|path| std::path::Path::new(path).exists());
        self.refresh_listings_keeping_scroll();
        self.refresh_preview_for_selection(cx);
        cx.notify();
    }

    pub(crate) fn select_all(&mut self, cx: &mut Context<Self>) {
        let paths: Vec<String> = if self.dual_pane && self.active_pane == ActivePane::Right {
            self.right_results
                .iter()
                .filter(|entry| entry.name != "..")
                .map(|entry| entry.path.clone())
                .collect()
        } else {
            self.cached_results
                .iter()
                .filter(|entry| entry.name != "..")
                .map(|entry| entry.path.clone())
                .collect()
        };
        let count = paths.len();
        if self.dual_pane && self.active_pane == ActivePane::Right {
            self.right_selected.clear();
            self.right_selected.extend(paths);
        } else {
            self.current_selected_mut().clear();
            self.current_selected_mut().extend(paths);
        }
        self.status_text = SharedString::from(format!("Selected {} items", count));
        self.refresh_preview_for_selection(cx);
        cx.notify();
    }

    // ─── Preview ──────────────────────────────────────────────

    pub(crate) fn set_view_mode(&mut self, mode: ViewMode) {
        if self.view_mode != mode {
            self.view_mode = mode;
            self.icon_scale = 1.0;
        }
    }
}
