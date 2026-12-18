use super::super::*;

impl FinderView {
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
            self.replace_preview_image(PreviewImageState::None);
            self.preview_path = None;
            self.pdf_page = 0;
            self.pdf_page_count = 0;
        }
    }

    pub(crate) fn navigate_to_location(&mut self, location: Location, cx: &mut Context<Self>) {
        self.address_edit = None;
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

    fn current_address_text(&self) -> String {
        match &self.active_tab().location {
            Location::Fs(path) => path.to_string_lossy().to_string(),
            Location::Zip { archive, .. } => archive.to_string_lossy().to_string(),
            Location::Shell { crumbs } => crumbs
                .iter()
                .map(|crumb| crumb.title.as_str())
                .collect::<Vec<_>>()
                .join(" > "),
        }
    }

    /// Turn the breadcrumb address bar into an editable path field with the
    /// full path selected.
    pub(crate) fn begin_address_edit(&mut self, cx: &mut Context<Self>) {
        if self.address_edit.is_some() {
            return;
        }
        let text = self.current_address_text();
        let cursor = text.len();
        self.search_focused = false;
        self.search_cursor_visible = true;
        self.address_caret_visible = true;
        self.address_edit = Some(AddressEditState {
            text,
            cursor,
            selection_anchor: Some(0),
            drag_anchor: None,
            scroll_offset: 0.0,
        });
        cx.notify();
    }

    /// Handle a left click inside the address bar: first click enters edit mode
    /// (select all); later clicks place the caret or start a mouse drag selection.
    pub(crate) fn address_mouse_down(
        &mut self,
        window_x: f32,
        shift: bool,
        click_count: usize,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        self.address_caret_visible = true;
        if self.address_edit.is_none() {
            self.begin_address_edit(cx);
            return;
        }
        let viewport_width = window.viewport_size().width / px(1.);
        let Some(edit) = self.address_edit.as_mut() else {
            return;
        };
        edit.clamp();
        if click_count >= 2 {
            edit.selection_anchor = Some(0);
            edit.cursor = edit.text.len();
            edit.scroll_offset = 0.0;
            edit.drag_anchor = None;
            cx.notify();
            return;
        }
        let old_cursor = edit.cursor;
        let index = address_index_for_x(
            window,
            &edit.text,
            edit.scroll_offset,
            window_x,
            viewport_width,
        );
        edit.cursor = index;
        if shift {
            edit.selection_anchor = Some(edit.selection_anchor.unwrap_or(old_cursor));
        } else {
            edit.selection_anchor = None;
        }
        edit.drag_anchor = Some(index);
        cx.notify();
    }

    /// Extend a mouse-drag selection while the left button is held.
    pub(crate) fn address_mouse_drag(
        &mut self,
        window_x: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        self.address_caret_visible = true;
        let viewport_width = window.viewport_size().width / px(1.);
        let Some(edit) = self.address_edit.as_mut() else {
            return;
        };
        let Some(anchor) = edit.drag_anchor else {
            return;
        };
        let visible_width = address_visible_width(viewport_width);
        let index = if window_x <= ADDRESS_TEXT_LEFT - 4.0 {
            0
        } else if window_x >= ADDRESS_TEXT_LEFT + visible_width + 4.0 {
            edit.text.len()
        } else {
            address_index_for_x(
                window,
                &edit.text,
                edit.scroll_offset,
                window_x,
                viewport_width,
            )
        };
        if edit.cursor != index {
            edit.cursor = index;
            edit.selection_anchor = (index != anchor).then_some(anchor);
            cx.notify();
        }
    }

    pub(crate) fn on_address_key(
        &mut self,
        key: &str,
        control: bool,
        alt: bool,
        shift: bool,
        cx: &mut Context<Self>,
    ) {
        self.address_caret_visible = true;
        if key == "escape" {
            self.address_edit = None;
            cx.notify();
            return;
        }
        if key == "enter" {
            self.commit_address_edit(cx);
            return;
        }
        if control {
            match key.to_lowercase().as_str() {
                "a" | "l" => {
                    if let Some(edit) = self.address_edit.as_mut() {
                        edit.clamp();
                        edit.selection_anchor = Some(0);
                        edit.cursor = edit.text.len();
                        edit.scroll_offset = 0.0;
                        cx.notify();
                    }
                }
                "c" => {
                    let Some(copy) = self.address_edit.as_ref().map(|edit| {
                        edit.selection_range()
                            .map(|(start, end)| edit.text[start..end].to_string())
                            .unwrap_or_else(|| edit.text.clone())
                    }) else {
                        return;
                    };
                    if !copy.is_empty() {
                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(copy));
                        self.status_text = SharedString::from("Address copied");
                        cx.notify();
                    }
                }
                "x" => {
                    let Some(cut) = self.address_edit.as_mut().and_then(|edit| {
                        edit.clamp();
                        let (start, end) = edit.selection_range()?;
                        let selected = edit.text[start..end].to_string();
                        edit.delete_selection();
                        Some(selected)
                    }) else {
                        return;
                    };
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(cut));
                    self.status_text = SharedString::from("Address cut");
                    cx.notify();
                }
                "v" => {
                    let pasted = cx.read_from_clipboard().and_then(|item| item.text());
                    if let Some(mut pasted) = pasted {
                        pasted = pasted
                            .trim_end_matches(['\r', '\n'])
                            .lines()
                            .next()
                            .unwrap_or("")
                            .to_string();
                        if pasted.len() >= 2 && pasted.starts_with('"') && pasted.ends_with('"') {
                            pasted = pasted[1..pasted.len() - 1].to_string();
                        }
                        if !pasted.is_empty() {
                            if let Some(edit) = self.address_edit.as_mut() {
                                edit.insert_text(&pasted);
                                cx.notify();
                            }
                        }
                    }
                }
                "left" | "right" => {
                    let Some(edit) = self.address_edit.as_mut() else {
                        return;
                    };
                    edit.clamp();
                    let old = edit.cursor;
                    let next = if key.eq_ignore_ascii_case("left") {
                        address_word_left(&edit.text, old)
                    } else {
                        address_word_right(&edit.text, old)
                    };
                    edit.cursor = next;
                    edit.selection_anchor = if shift {
                        Some(edit.selection_anchor.unwrap_or(old))
                    } else {
                        None
                    };
                    cx.notify();
                }
                _ => {}
            }
            return;
        }
        if alt {
            return;
        }
        let Some(edit) = self.address_edit.as_mut() else {
            return;
        };
        edit.clamp();
        let old_cursor = edit.cursor;
        let mut changed = true;
        match key {
            "left" | "right" => {
                if !shift {
                    if let Some((start, end)) = edit.selection_range() {
                        edit.cursor = if key == "left" { start } else { end };
                        edit.selection_anchor = None;
                        cx.notify();
                        return;
                    }
                }
                edit.cursor = if key == "left" {
                    prev_char_boundary(&edit.text, old_cursor)
                } else {
                    next_char_boundary(&edit.text, old_cursor)
                };
                edit.selection_anchor = if shift {
                    Some(edit.selection_anchor.unwrap_or(old_cursor))
                } else {
                    None
                };
            }
            "home" => {
                edit.cursor = 0;
                edit.selection_anchor = if shift {
                    Some(edit.selection_anchor.unwrap_or(old_cursor))
                } else {
                    None
                };
            }
            "end" => {
                edit.cursor = edit.text.len();
                edit.selection_anchor = if shift {
                    Some(edit.selection_anchor.unwrap_or(old_cursor))
                } else {
                    None
                };
            }
            "backspace" => {
                if !edit.delete_selection() && edit.cursor > 0 {
                    let prev = prev_char_boundary(&edit.text, edit.cursor);
                    edit.text.replace_range(prev..edit.cursor, "");
                    edit.cursor = prev;
                }
                edit.selection_anchor = None;
            }
            "delete" => {
                if !edit.delete_selection() && edit.cursor < edit.text.len() {
                    let next = next_char_boundary(&edit.text, edit.cursor);
                    edit.text.replace_range(edit.cursor..next, "");
                }
                edit.selection_anchor = None;
            }
            _ => {
                let mut chars = key.chars();
                if let (Some(ch), None) = (chars.next(), chars.next()) {
                    if !ch.is_control() {
                        let mut buf = [0u8; 4];
                        edit.insert_text(ch.encode_utf8(&mut buf));
                    } else {
                        changed = false;
                    }
                } else {
                    changed = false;
                }
            }
        }
        if changed {
            cx.notify();
        }
    }

    pub(crate) fn commit_address_edit(&mut self, cx: &mut Context<Self>) {
        let Some(edit) = self.address_edit.as_ref() else {
            return;
        };
        let mut raw = edit.text.trim().to_string();
        if raw.len() >= 2 && raw.starts_with('"') && raw.ends_with('"') {
            raw = raw[1..raw.len() - 1].to_string();
        }
        if raw.is_empty() {
            self.address_edit = None;
            cx.notify();
            return;
        }
        // Expand %ENV% variables when present (e.g. %USERPROFILE%\Desktop).
        if raw.contains('%') {
            let expanded = expand_environment_variables(&raw);
            if !expanded.is_empty() {
                raw = expanded;
            }
        }
        let mut target = PathBuf::from(&raw);
        if raw.len() == 2 && raw.ends_with(':') && raw.as_bytes()[0].is_ascii_alphabetic() {
            target = PathBuf::from(format!("{}\\", raw));
        } else if (raw.starts_with('\\') || raw.starts_with('/')) && !raw.starts_with("\\\\") {
            // Root-relative path: resolve against the current drive.
            let drive = match &self.active_tab().location {
                Location::Fs(path) => path
                    .components()
                    .next()
                    .map(|c| c.as_os_str().to_string_lossy().to_string())
                    .filter(|c| c.ends_with(':'))
                    .unwrap_or_default(),
                _ => String::new(),
            };
            if !drive.is_empty() {
                target = PathBuf::from(format!("{}{}", drive, raw));
            }
        }
        if !target.is_absolute() {
            match self.current_location() {
                Location::Fs(base) => target = base.join(target),
                _ => {
                    self.status_text = SharedString::from(format!("Path not found: {}", raw));
                    cx.notify();
                    return;
                }
            }
        }
        if target.is_dir() {
            self.address_edit = None;
            self.navigate_to(target, cx);
            return;
        }
        if target.is_file() {
            if archive::is_zip_path(&target) {
                self.address_edit = None;
                self.open_zip_archive(target, cx);
                return;
            }
            if let Some(parent) = target.parent().map(|p| p.to_path_buf()) {
                if parent.is_dir() {
                    self.address_edit = None;
                    self.status_text = SharedString::from(format!("Opened {}", parent.display()));
                    self.navigate_to(parent, cx);
                    self.reveal_created_entry(&target, cx);
                    return;
                }
            }
        }
        self.status_text = SharedString::from(format!("Path not found: {}", raw));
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
            self.replace_preview_image(PreviewImageState::None);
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

    pub(crate) fn save_view_mode(&self) {
        let mut settings = load_app_settings();
        settings.view_mode = Some(self.view_mode);
        if let Err(error) = save_app_settings(&settings) {
            tracing::warn!("Failed to save view mode: {}", error);
        }
    }

    pub(crate) fn set_view_mode(&mut self, mode: ViewMode) {
        if self.view_mode != mode {
            self.view_mode = mode;
            self.icon_scale = 1.0;
            self.save_view_mode();
        }
    }
}
