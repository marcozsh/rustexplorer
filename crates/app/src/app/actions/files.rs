use super::super::*;

impl FinderView {
    pub(crate) fn get_selected_paths(&self) -> Vec<PathBuf> {
        if self.dual_pane && self.active_pane == ActivePane::Right {
            self.right_selected
                .iter()
                .map(|p| PathBuf::from(p))
                .collect()
        } else {
            self.current_selected()
                .iter()
                .map(|p| PathBuf::from(p))
                .collect()
        }
    }

    pub(crate) fn copy_selection(&mut self, cut: bool, cx: &mut Context<Self>) {
        if self.dual_pane && self.active_pane == ActivePane::Left && self.in_shell() {
            self.status_text =
                SharedString::from("Copy/Cut from portable devices is not available yet");
            cx.notify();
            return;
        }
        if !(self.dual_pane && self.active_pane == ActivePane::Right) && self.in_shell() {
            self.status_text =
                SharedString::from("Copy/Cut from portable devices is not available yet");
            cx.notify();
            return;
        }
        if !(self.dual_pane && self.active_pane == ActivePane::Right) && self.in_zip().is_some() {
            self.status_text = SharedString::from("Copy/Cut not available inside a ZIP archive");
            cx.notify();
            return;
        }
        let paths = self.get_selected_paths();
        if paths.is_empty() {
            self.status_text = SharedString::from("Select an item first");
            cx.notify();
            return;
        }
        let count = paths.len();
        let clipboard_text = paths
            .iter()
            .map(|path| path.to_string_lossy().to_string())
            .collect::<Vec<_>>()
            .join("\n");
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(clipboard_text));
        self.operation_mode = if cut {
            OperationMode::Cut(paths)
        } else {
            OperationMode::Copy(paths)
        };
        self.status_text = SharedString::from(if cut {
            format!("Cut {} items", count)
        } else {
            format!("Copied {} items", count)
        });
        cx.notify();
    }

    pub(crate) fn paste(&mut self, cx: &mut Context<Self>) {
        if !(self.dual_pane && self.active_pane == ActivePane::Right) && self.in_shell() {
            self.status_text =
                SharedString::from("Paste into portable devices is not available yet");
            cx.notify();
            return;
        }
        if !(self.dual_pane && self.active_pane == ActivePane::Right) && self.in_zip().is_some() {
            self.status_text = SharedString::from("Cannot paste inside a ZIP archive");
            cx.notify();
            return;
        }
        let target_right = self.dual_pane && self.active_pane == ActivePane::Right;
        let dest = if target_right {
            self.right_path.clone()
        } else {
            self.current_path()
        };
        let mode = std::mem::replace(&mut self.operation_mode, OperationMode::None);
        let (paths, is_cut) = match mode {
            OperationMode::Copy(paths) => (paths, false),
            OperationMode::Cut(paths) => (paths, true),
            OperationMode::None => {
                // Fallback: allow pasting paths copied as plain text.
                let clipboard_paths: Vec<PathBuf> = cx
                    .read_from_clipboard()
                    .and_then(|item| item.text())
                    .map(|text| {
                        text.lines()
                            .map(|line| line.trim().trim_matches('"'))
                            .filter(|line| !line.is_empty() && std::path::Path::new(line).exists())
                            .map(PathBuf::from)
                            .collect()
                    })
                    .unwrap_or_default();
                if clipboard_paths.is_empty() {
                    self.status_text = SharedString::from("Clipboard is empty");
                    cx.notify();
                    return;
                }
                (clipboard_paths, false)
            }
        };
        if paths.is_empty() {
            self.status_text = SharedString::from("Clipboard is empty");
            cx.notify();
            return;
        }

        let count = paths.len();
        self.status_text = SharedString::from(if is_cut {
            format!("Moving {} items...", count)
        } else {
            format!("Copying {} items...", count)
        });

        let dest_clone = dest.clone();
        let task = cx.background_executor().spawn(async move {
            if is_cut {
                ops::move_items(&paths, &dest_clone, None)
            } else {
                ops::copy_items(&paths, &dest_clone, None)
            }
        });

        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                if result.success {
                    view.status_text = SharedString::from(format!(
                        "{} {} items",
                        if is_cut { "Moved" } else { "Copied" },
                        result.files_affected
                    ));
                    if is_cut {
                        if target_right {
                            view.right_selected.clear();
                        } else {
                            view.current_selected_mut().clear();
                        }
                    }
                } else {
                    view.status_text = SharedString::from(format!(
                        "Operation failed: {}",
                        result.errors.join(", ")
                    ));
                }
                if target_right {
                    view.update_right_listing();
                } else {
                    view.update_directory_listing();
                }
                cx.notify();
            });

            // The filesystem watcher debounces index updates; refresh again afterwards
            // so directories served from the in-memory index show the new entries.
            cx.background_executor()
                .timer(std::time::Duration::from_millis(750))
                .await;
            let _ = this.update(cx, |view, cx| {
                if target_right {
                    view.update_right_listing();
                } else {
                    view.update_directory_listing();
                }
                cx.notify();
            });
        })
        .detach();

        cx.notify();
    }

    pub(crate) fn open_file(&mut self, path: &str, cx: &mut Context<Self>) {
        let path_owned = path.to_string();
        self.status_text = SharedString::from(format!("Opening {}", path_owned));

        // ShellExecuteExW can pump Windows messages synchronously. Calling it on the
        // UI thread re-enters GPUI while the app RefCell is already borrowed, so run
        // the shell call on a background thread and report the result afterwards.
        let path_for_task = path_owned.clone();
        let task = cx
            .background_executor()
            .spawn(async move { open::that_detached(path_for_task) });

        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                match result {
                    Ok(()) => {
                        view.status_text = SharedString::from(format!("Opened {}", path_owned));
                    }
                    Err(error) => {
                        view.status_text =
                            SharedString::from(format!("Failed to open file: {}", error));
                        tracing::error!("Failed to open {}: {}", path_owned, error);
                    }
                }
                cx.notify();
            });
        })
        .detach();

        cx.notify();
    }

    /// Open a file stored on a portable device: stream it to the local cache
    /// first, then launch it with the default application.
    pub(crate) fn open_shell_file(&mut self, target: &str, cx: &mut Context<Self>) {
        let Some(entry) = self.shell_items.get(target).cloned() else {
            self.status_text = SharedString::from("Portable item is no longer available");
            cx.notify();
            return;
        };
        self.status_text =
            SharedString::from(format!("Copying {} from portable device...", entry.name));
        let task = cx
            .background_executor()
            .spawn(async move { portable::extract_to_cache(&entry) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| match result {
                Ok(local_path) => {
                    view.open_file(&local_path.to_string_lossy(), cx);
                }
                Err(error) => {
                    view.status_text =
                        SharedString::from(format!("Could not open file from device: {}", error));
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn activate_shell_entry(
        &mut self,
        target: &str,
        is_dir: bool,
        cx: &mut Context<Self>,
    ) {
        if !is_dir {
            self.open_shell_file(target, cx);
            return;
        }
        let Some(entry) = self.shell_items.get(target).cloned() else {
            self.status_text = SharedString::from("Portable folder is no longer available");
            cx.notify();
            return;
        };
        let Some(mut crumbs) = self.shell_crumbs() else {
            return;
        };
        crumbs.push(ShellCrumb {
            title: entry.name.clone(),
            target: entry.target.clone(),
            pidl: entry.pidl.clone(),
        });
        self.navigate_to_location(Location::Shell { crumbs }, cx);
    }

    pub(crate) fn open_shell_folder_in_new_tab(&mut self, target: &str, cx: &mut Context<Self>) {
        let Some(entry) = self.shell_items.get(target).cloned() else {
            return;
        };
        if !entry.is_dir {
            return;
        }
        let Some(mut crumbs) = self.shell_crumbs() else {
            return;
        };
        crumbs.push(ShellCrumb {
            title: entry.name.clone(),
            target: entry.target.clone(),
            pidl: entry.pidl.clone(),
        });
        self.open_location_in_new_tab(Location::Shell { crumbs }, cx);
    }

    pub(crate) fn open_shell_properties(
        &mut self,
        pidl: Vec<u8>,
        label: String,
        cx: &mut Context<Self>,
    ) {
        self.status_text = SharedString::from(format!("Opening properties for {}...", label));
        let task = cx
            .background_executor()
            .spawn(async move { portable::open_pidl_with_verb(&pidl, "properties") });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                view.status_text = match result {
                    Ok(()) => SharedString::from(format!("Properties opened for {}", label)),
                    Err(error) => {
                        SharedString::from(format!("Could not open properties: {}", error))
                    }
                };
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn open_with(&mut self, path: &str, cx: &mut Context<Self>) {
        let path_owned = path.to_string();
        self.status_text = SharedString::from(format!("Choose an app for {}", path_owned));
        let path_for_task = path_owned.clone();

        let task = cx
            .background_executor()
            .spawn(async move { spawn_open_with(&path_for_task) });

        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                match result {
                    Ok(()) => {
                        view.status_text = SharedString::from("Open with dialog launched");
                    }
                    Err(error) => {
                        view.status_text =
                            SharedString::from(format!("Open with failed: {}", error));
                        tracing::error!("Open with failed for {}: {}", path_owned, error);
                    }
                }
                cx.notify();
            });
        })
        .detach();

        cx.notify();
    }

    pub(crate) fn reveal_extracted_folder(
        &mut self,
        destination: &std::path::Path,
        cx: &mut Context<Self>,
    ) {
        let folder_name = destination
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default();
        let parent = destination
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .map(|parent| parent.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));

        // Navigate the left pane to the destination folder's parent and read it
        // directly from disk so the extracted folder appears immediately.
        self.active_tab_mut()
            .navigate_to_location(Location::Fs(parent.clone()));
        let mut entries = Self::read_directory_from_fs(&parent);
        if parent.parent().is_some() {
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
        self.search_input = folder_name;
        self.search_cursor = self.search_input.len();
        self.search_cursor_visible = true;
        self.last_search_query = self.search_input.clone();
        self.cached_results = self.search_current_listing();
        self.clear_thumbnail_cache();
        self.left_scroll
            .scroll_to_item_strict(0, ScrollStrategy::Top);
        self.left_grid_scroll
            .scroll_to_item_strict(0, ScrollStrategy::Top);
        cx.notify();
    }

    pub(crate) fn extract_with_external_program(
        &mut self,
        archive_path: PathBuf,
        cx: &mut Context<Self>,
    ) {
        let label = archive_path
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| archive_path.to_string_lossy().to_string());
        self.status_text = SharedString::from(format!("Extracting {}...", label));
        let task = cx
            .background_executor()
            .spawn(async move { archive::extract_with_external_program(&archive_path) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                match result {
                    Ok(Some(destination)) => {
                        view.status_text =
                            SharedString::from(format!("Extracted to {}", destination.display()));
                        view.reveal_extracted_folder(&destination, cx);
                        if view.dual_pane {
                            view.update_right_listing();
                        }
                    }
                    Ok(None) => {
                        view.status_text =
                            SharedString::from("Archive opened with its associated application");
                    }
                    Err(error) => {
                        view.status_text = SharedString::from(format!("Extract failed: {}", error));
                        tracing::error!("External extract failed: {}", error);
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn extract_target(&mut self, cx: &mut Context<Self>) {
        if self.active_left_is_shell() {
            self.status_text =
                SharedString::from("Extract is not available on portable devices yet");
            cx.notify();
            return;
        }
        let target = self.context_menu.target_path.clone();

        // Non-ZIP compressed formats are extracted with their own associated program.
        if self.in_zip().is_none() {
            if let Some(path) = target.as_ref() {
                let path_buf = PathBuf::from(path);
                if path_buf.is_file()
                    && !archive::is_zip_path(&path_buf)
                    && archive::is_compressed_path(&path_buf)
                {
                    self.extract_with_external_program(path_buf, cx);
                    return;
                }
            }
        }
        let job: Option<(PathBuf, Option<String>, PathBuf, String)> =
            if let Some((archive, inner_dir)) = self.in_zip() {
                let scope = match target {
                    Some(path) if !path.is_empty() => path,
                    _ => inner_dir.clone(),
                };
                let dest = archive::default_extract_dir(&archive);
                let label = if scope.is_empty() {
                    archive
                        .file_name()
                        .map(|name| name.to_string_lossy().to_string())
                        .unwrap_or_else(|| "archive.zip".to_string())
                } else {
                    scope.clone()
                };
                Some((
                    archive,
                    if scope.is_empty() { None } else { Some(scope) },
                    dest,
                    label,
                ))
            } else if let Some(path) = target {
                let path_buf = PathBuf::from(&path);
                if path_buf.is_file() && archive::is_zip_path(&path_buf) {
                    let dest = archive::default_extract_dir(&path_buf);
                    let label = path_buf
                        .file_name()
                        .map(|name| name.to_string_lossy().to_string())
                        .unwrap_or_else(|| path.clone());
                    Some((path_buf, None, dest, label))
                } else {
                    None
                }
            } else {
                None
            };

        let Some((archive, scope, destination, label)) = job else {
            self.status_text =
                SharedString::from("Select a .zip archive or a file inside a ZIP to extract");
            cx.notify();
            return;
        };

        self.status_text = SharedString::from(format!("Extracting {}...", label));
        let dest_for_task = destination.clone();
        let scope_for_task = scope.clone();
        let task = cx.background_executor().spawn(async move {
            archive::extract_zip(&archive, scope_for_task.as_deref(), &dest_for_task)
        });

        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                match result {
                    Ok(count) => {
                        view.status_text = SharedString::from(format!(
                            "Extracted {} file(s) to {}",
                            count,
                            destination.display()
                        ));
                        view.reveal_extracted_folder(&destination, cx);
                    }
                    Err(error) => {
                        view.status_text = SharedString::from(format!("Extract failed: {}", error));
                        tracing::error!("Extract failed: {}", error);
                        view.update_directory_listing();
                    }
                }
                if view.dual_pane {
                    view.update_right_listing();
                }
                cx.notify();
            });

            cx.background_executor()
                .timer(std::time::Duration::from_millis(750))
                .await;
            let _ = this.update(cx, |view, cx| {
                if view.dual_pane {
                    view.update_right_listing();
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn begin_rename_selected(&mut self, cx: &mut Context<Self>) {
        if self.active_left_is_shell() {
            self.status_text =
                SharedString::from("Rename is not available on portable devices yet");
            cx.notify();
            return;
        }
        if self.in_zip().is_some() {
            self.status_text = SharedString::from("Rename is not available inside a ZIP archive");
            cx.notify();
            return;
        }
        if let Some(selected_path) = self.current_selected().iter().next().cloned() {
            let info = self
                .cached_results
                .iter()
                .find(|e| e.path == selected_path)
                .map(|entry| (entry.path.clone(), entry.name.clone()));
            if let Some((entry_path, new_name)) = info {
                let cursor = new_name.len();
                self.rename_state = RenameState {
                    active: true,
                    target_path: entry_path,
                    new_name,
                    cursor,
                };
                cx.notify();
            }
        }
    }

    pub(crate) fn apply_sort(&mut self) {
        let mode = self.sort_mode;
        let descending = self.sort_descending;
        let sort_entries = |entries: &mut Vec<rustexplorer_common::FileEntry>| {
            entries.sort_by(|a, b| {
                let rank = |entry: &rustexplorer_common::FileEntry| {
                    if entry.name == ".." {
                        0
                    } else if entry.is_dir() {
                        1
                    } else {
                        2
                    }
                };
                let name_cmp = |x: &rustexplorer_common::FileEntry,
                                y: &rustexplorer_common::FileEntry| {
                    x.name.to_lowercase().cmp(&y.name.to_lowercase())
                };
                let order = match mode {
                    SortMode::Name => name_cmp(a, b),
                    SortMode::Type => a
                        .extension
                        .to_lowercase()
                        .cmp(&b.extension.to_lowercase())
                        .then_with(|| name_cmp(a, b)),
                    SortMode::Modified => a.modified.cmp(&b.modified).then_with(|| name_cmp(a, b)),
                    SortMode::Size => a.size.cmp(&b.size).then_with(|| name_cmp(a, b)),
                };
                rank(a)
                    .cmp(&rank(b))
                    .then(if descending { order.reverse() } else { order })
            });
        };
        sort_entries(&mut self.current_listing);
        sort_entries(&mut self.cached_results);
    }

    pub(crate) fn do_rename(&mut self, cx: &mut Context<Self>) {
        if self.rename_state.active && !self.rename_state.new_name.is_empty() {
            let from = PathBuf::from(&self.rename_state.target_path);
            match ops::rename_item(&from, &self.rename_state.new_name) {
                Ok(_) => {
                    self.status_text = SharedString::from("Renamed");
                    self.update_directory_listing();
                }
                Err(e) => {
                    self.status_text = SharedString::from(format!("Rename failed: {}", e));
                }
            }
        }
        self.rename_state = RenameState::default();
        cx.notify();
    }

    pub(crate) fn do_create(&mut self, cx: &mut Context<Self>) {
        if self.in_shell() {
            self.create_input = None;
            self.status_text =
                SharedString::from("Creating items on portable devices is not available yet");
            cx.notify();
            return;
        }
        if self.in_zip().is_some() {
            self.create_input = None;
            self.status_text = SharedString::from("Cannot create items inside a ZIP archive");
            cx.notify();
            return;
        }
        if let Some(input) = self.create_input.take() {
            if !input.name.is_empty() {
                let path = self.current_path().join(&input.name);
                let result = if input.is_dir {
                    ops::create_directory(&path)
                } else {
                    ops::create_file(&path)
                };
                match result {
                    Ok(_) => {
                        self.status_text = SharedString::from(format!("Created {}", input.name));
                        self.update_directory_listing();
                        self.reveal_created_entry(&path, cx);
                    }
                    Err(e) => {
                        self.status_text = SharedString::from(format!("Create failed: {}", e));
                    }
                }
            }
        }
        cx.notify();
    }

    /// Select the newly created item and scroll just enough to make it visible
    /// (the list keeps its current scroll position for the rest).
    fn reveal_created_entry(&mut self, path: &std::path::Path, cx: &mut Context<Self>) {
        let path_str = path.to_string_lossy().to_string();
        let Some(index) = self
            .cached_results
            .iter()
            .position(|entry| entry.path == path_str)
        else {
            return;
        };
        self.current_selected_mut().clear();
        self.current_selected_mut().insert(path_str);
        if matches!(self.view_mode, ViewMode::Grid) {
            let columns = self.last_grid_columns.max(1);
            let row = index / columns;
            self.left_grid_scroll
                .scroll_to_item(row, ScrollStrategy::Center);
        } else {
            self.left_scroll
                .scroll_to_item(index, ScrollStrategy::Center);
        }
        self.refresh_preview_for_selection(cx);
    }

    // ─── Tags ─────────────────────────────────────────────────

    pub(crate) fn set_tag_for_selected(&mut self, color: TagColor) {
        let paths: Vec<String> = self.current_selected().iter().cloned().collect();
        for path in &paths {
            self.tag_store.set_tag(path, color);
        }
        let _ = self.tag_store.save(&get_tags_path());
    }

    pub(crate) fn remove_tag_for_selected(&mut self) {
        let paths: Vec<String> = self.current_selected().iter().cloned().collect();
        for path in &paths {
            self.tag_store.remove_tag(path);
        }
        let _ = self.tag_store.save(&get_tags_path());
    }

    // ─── Undo/Redo ────────────────────────────────────────────

    pub(crate) fn do_undo(&mut self, cx: &mut Context<Self>) {
        if let Some(action) = self.undo_stack.undo() {
            match &action {
                rustexplorer_core::ops::undo::UndoableAction::DeleteFile { path, .. } => {
                    let _ = std::fs::remove_file(path);
                }
                rustexplorer_core::ops::undo::UndoableAction::DeleteDirectory { path, .. } => {
                    let _ = std::fs::remove_dir_all(path);
                }
                rustexplorer_core::ops::undo::UndoableAction::Rename { from, to } => {
                    let _ = std::fs::rename(from, to);
                }
                _ => {}
            }
            self.status_text = SharedString::from("Undo");
            self.update_directory_listing();
        }
        cx.notify();
    }

    pub(crate) fn do_redo(&mut self, cx: &mut Context<Self>) {
        if let Some(action) = self.undo_stack.redo() {
            match &action {
                rustexplorer_core::ops::undo::UndoableAction::Rename { from, to } => {
                    let _ = std::fs::rename(from, to);
                }
                _ => {}
            }
            self.status_text = SharedString::from("Redo");
            self.update_directory_listing();
        }
        cx.notify();
    }

    // ─── Bulk Rename ──────────────────────────────────────────

    pub(crate) fn do_bulk_rename(&mut self, cx: &mut Context<Self>) {
        let files = self.get_selected_paths();
        match ops::bulk_rename(
            &files,
            &self.bulk_rename.pattern,
            &self.bulk_rename.replacement,
        ) {
            Ok(renamed) => {
                self.status_text = SharedString::from(format!("Renamed {} files", renamed.len()));
                self.bulk_rename.active = false;
                self.update_directory_listing();
            }
            Err(e) => {
                self.status_text = SharedString::from(format!("Rename failed: {}", e));
            }
        }
        cx.notify();
    }

    // ─── Content Search ───────────────────────────────────────

    pub(crate) fn do_content_search(&mut self, cx: &mut Context<Self>) {
        if self.in_shell() {
            self.status_text =
                SharedString::from("Content search is not available on portable devices yet");
            cx.notify();
            return;
        }
        if self.in_zip().is_some() {
            self.status_text =
                SharedString::from("Content search is not available inside a ZIP archive");
            cx.notify();
            return;
        }
        let dir = self.current_path();
        let results = ops::search_content(&dir, &self.content_search.query, &[], 100);
        self.content_search.results = results
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect();
        self.status_text = SharedString::from(format!("Found {} files", results.len()));
        cx.notify();
    }

    // ─── Key handling ─────────────────────────────────────────
}
