//! Drag and drop: in-app moves/copies, sidebar pinning and native drag-out
//! (Windows OLE `DoDragDrop` via the `drag` crate, so files can be dropped on
//! other applications and on `<input type="file">` elements in browsers).

use super::super::*;
use std::ffi::OsStr;
use std::io::Cursor;
use std::path::Path;

/// Current physical state of Ctrl/Shift while a drag is in progress.
/// The mouse events of an OLE drag-in don't always carry fresh GPUI modifiers,
/// so read the keyboard state directly on Windows.
#[cfg(target_os = "windows")]
pub(crate) fn drag_modifier_keys() -> (bool, bool) {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_CONTROL, VK_SHIFT};
    unsafe {
        let control = (GetKeyState(VK_CONTROL as i32) as u16 & 0x8000) != 0;
        let shift = (GetKeyState(VK_SHIFT as i32) as u16 & 0x8000) != 0;
        (control, shift)
    }
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn drag_modifier_keys() -> (bool, bool) {
    (false, false)
}

#[cfg(target_os = "windows")]
pub(crate) fn left_button_still_down() -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON,
    };
    // Check both buttons: Windows can swap them (SM_SWAPBUTTON), and injected
    // input during automated tests may report the button under the other VK.
    unsafe {
        let left = (GetAsyncKeyState(VK_LBUTTON as i32) as u16 & 0x8000) != 0;
        let right = (GetAsyncKeyState(VK_RBUTTON as i32) as u16 & 0x8000) != 0;
        left || right
    }
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn left_button_still_down() -> bool {
    true
}

/// True when both paths live on the same drive/share (Explorer moves by default
/// within a volume and copies across volumes).
pub(crate) fn same_volume(a: &Path, b: &Path) -> bool {
    let prefix = |path: &Path| {
        path.components()
            .next()
            .and_then(|component| match component {
                std::path::Component::Prefix(prefix) => {
                    Some(prefix.as_os_str().to_string_lossy().to_lowercase())
                }
                _ => None,
            })
    };
    match (prefix(a), prefix(b)) {
        (Some(left), Some(right)) => left == right,
        _ => true,
    }
}

impl FinderView {
    // ─── Hit testing ─────────────────────────────────────────

    /// Folder represented by a list row, or `None` for files (and for virtual
    /// entries inside a ZIP, which cannot receive dropped files).
    pub(crate) fn row_drop_folder(
        &self,
        pane: ActivePane,
        entry: &rustexplorer_common::FileEntry,
    ) -> Option<DropFolder> {
        if entry.name == ".." {
            return match pane {
                ActivePane::Left => match &self.active_tab().location {
                    Location::Fs(path) => path
                        .parent()
                        .map(|parent| DropFolder::Local(parent.to_path_buf())),
                    Location::Shell { crumbs } => {
                        if crumbs.len() > 1 {
                            let parent = &crumbs[crumbs.len() - 2];
                            Some(DropFolder::Shell {
                                target: parent.target.clone(),
                                pidl: parent.pidl.clone(),
                            })
                        } else {
                            None
                        }
                    }
                    Location::Zip { .. } | Location::Settings | Location::RecycleBin => None,
                },
                ActivePane::Right => self
                    .right_path
                    .parent()
                    .map(|parent| DropFolder::Local(parent.to_path_buf())),
            };
        }
        if !entry.is_dir() {
            return None;
        }
        if pane == ActivePane::Left {
            match &self.active_tab().location {
                Location::Zip { .. } => None,
                Location::Shell { .. } => self
                    .shell_items
                    .get(&entry.path)
                    .filter(|item| item.is_dir)
                    .map(|item| DropFolder::Shell {
                        target: item.target.clone(),
                        pidl: item.pidl.clone(),
                    }),
                Location::Fs(_) => Some(DropFolder::Local(PathBuf::from(&entry.path))),
                Location::Settings | Location::RecycleBin => None,
            }
        } else {
            Some(DropFolder::Local(PathBuf::from(&entry.path)))
        }
    }

    /// Resolve an ancestor breadcrumb segment under `(x, y)` from captured
    /// crumb bounds. The current/last crumb and non-folder targets are ignored.
    fn breadcrumb_drop_target_at(&self, x: f32, y: f32) -> Option<DropDestination> {
        let current = self.current_location();
        let zones = self.breadcrumb_drop_zones.borrow();
        breadcrumb_drop_target_in_zones(&zones, &current, x, y)
    }

    /// Resolve the drop target under logical window coordinates `(x, y)`.
    /// `payload` is used to decide whether the sidebar can be used to pin a folder.
    pub(crate) fn resolve_drop_target(
        &self,
        x: f32,
        y: f32,
        viewport_w: f32,
        viewport_h: f32,
        payload: &[PathBuf],
    ) -> Option<DropDestination> {
        // Breadcrumb segments in the address bar accept drops onto ancestors.
        if let Some(target) = self.breadcrumb_drop_target_at(x, y) {
            return Some(target);
        }
        let content_top = TOP_CONTENT_OFFSET;
        let content_bottom = viewport_h - 24.0;
        if y < content_top || y > content_bottom {
            return None;
        }

        // Sidebar (favorites / drives).
        if x < 180.0 {
            let favorites_top = content_top + SIDEBAR_FAVORITES_TOP_OFFSET;
            let single_folder = payload.len() == 1 && payload[0].is_dir();
            let mut row_top = favorites_top;
            for (index, favorite) in self.favorites.iter().enumerate() {
                let row_height = favorite_row_height(favorite);
                if y >= row_top && y < row_top + row_height {
                    if single_folder {
                        // Top/bottom borders of a sidebar row pin the folder at the
                        // nearest slot; the middle drops it into the favorite folder.
                        let edge = (row_height * 0.27).clamp(8.0, 16.0);
                        let from_top = y - row_top;
                        let from_bottom = row_top + row_height - y;
                        if from_top <= edge || from_bottom <= edge {
                            let pin_index = if from_top <= from_bottom {
                                index
                            } else {
                                index + 1
                            };
                            return Some(DropDestination::SidebarPin(pin_index));
                        }
                    }
                    return if favorite.path.is_dir() {
                        Some(DropDestination::SidebarFavorite(index))
                    } else {
                        None
                    };
                }
                row_top += row_height;
            }
            // Above, between or below rows: a single folder is pinned at the nearest slot.
            if single_folder {
                let index = favorite_drop_index(&self.favorites, y, favorites_top);
                return Some(DropDestination::SidebarPin(index));
            }
            return None;
        }

        let preview_width = if self.preview_visible {
            self.preview_width + PREVIEW_RESIZE_HANDLE_WIDTH
        } else {
            0.0
        };
        let main_width = viewport_w - 180.0 - preview_width;
        if main_width <= 0.0 || x > 180.0 + main_width {
            return None;
        }
        let left_width = if self.dual_pane {
            ((main_width - 1.0) / 2.0).max(0.0)
        } else {
            main_width
        };

        if x < 180.0 + left_width {
            // Left pane.
            let pane_left = 180.0f32;
            let is_grid = matches!(self.view_mode, ViewMode::Grid);
            if is_grid {
                let (card_width, card_height) = self.grid_card_size();
                let row_height = card_height + 8.0;
                let columns = (((left_width - 8.0) / (card_width + 8.0)).floor() as usize).max(1);
                let offset = self.left_grid_scroll.0.borrow().base_handle.offset();
                let start_x = pane_left + 8.0 + offset.x / px(1.);
                let start_y = content_top + 8.0 + offset.y / px(1.);
                let rel_x = x - start_x;
                let rel_y = y - start_y;
                if rel_x >= 0.0 && rel_y >= 0.0 {
                    let column = (rel_x / (card_width + 8.0)).floor();
                    let row = (rel_y / row_height).floor();
                    let within_card_x = rel_x - column * (card_width + 8.0) <= card_width;
                    let within_card_y = rel_y - row * row_height <= card_height;
                    if column >= 0.0
                        && row >= 0.0
                        && (column as usize) < columns
                        && within_card_x
                        && within_card_y
                    {
                        let index = row as usize * columns + column as usize;
                        if let Some(entry) = self.cached_results.get(index) {
                            return self
                                .row_drop_folder(ActivePane::Left, entry)
                                .map(drop_folder_to_destination);
                        }
                    }
                }
                if self.in_zip().is_some() {
                    return None;
                }
                return Some(DropDestination::Pane(ActivePane::Left));
            }

            let list_top = content_top + 24.0;
            if y < list_top {
                return None;
            }
            let row_height = 26.0f32.max(self.list_icon_size() + 8.0);
            let offset_y = self.left_scroll.0.borrow().base_handle.offset().y / px(1.);
            let rel_y = y - list_top - offset_y;
            if rel_y < 0.0 {
                return None;
            }
            let row = (rel_y / row_height).floor() as usize;
            if let Some(entry) = self.cached_results.get(row) {
                return self
                    .row_drop_folder(ActivePane::Left, entry)
                    .map(drop_folder_to_destination);
            }
            if self.in_zip().is_some() {
                return None;
            }
            return Some(DropDestination::Pane(ActivePane::Left));
        }

        if !self.dual_pane {
            return None;
        }
        // Right pane.
        let list_top = content_top + 28.0 + 24.0;
        if y < list_top {
            return None;
        }
        let row_height = 26.0f32.max(self.list_icon_size() + 8.0);
        let offset_y = self.right_scroll.0.borrow().base_handle.offset().y / px(1.);
        let rel_y = y - list_top - offset_y;
        if rel_y >= 0.0 {
            let row = (rel_y / row_height).floor() as usize;
            if let Some(entry) = self.right_results.get(row) {
                return self
                    .row_drop_folder(ActivePane::Right, entry)
                    .map(drop_folder_to_destination);
            }
        }
        Some(DropDestination::Pane(ActivePane::Right))
    }

    /// Destination folder for a resolved target, if it can receive files.
    pub(crate) fn destination_folder(&self, target: &DropDestination) -> Option<DropFolder> {
        match target {
            DropDestination::Folder(path) => Some(DropFolder::Local(path.clone())),
            DropDestination::ShellFolder { target, pidl } => Some(DropFolder::Shell {
                target: target.clone(),
                pidl: pidl.clone(),
            }),
            DropDestination::Breadcrumb { folder, .. } => Some(folder.clone()),
            DropDestination::Pane(ActivePane::Left) => match &self.active_tab().location {
                Location::Fs(path) => Some(DropFolder::Local(path.clone())),
                Location::Shell { crumbs } => crumbs.last().map(|crumb| DropFolder::Shell {
                    target: crumb.target.clone(),
                    pidl: crumb.pidl.clone(),
                }),
                Location::Zip { .. } | Location::Settings | Location::RecycleBin => None,
            },
            DropDestination::Pane(ActivePane::Right) => {
                if self.dual_pane {
                    Some(DropFolder::Local(self.right_path.clone()))
                } else {
                    None
                }
            }
            DropDestination::SidebarFavorite(index) => self
                .favorites
                .get(*index)
                .filter(|favorite| favorite.shell_target.is_none())
                .map(|favorite| DropFolder::Local(favorite.path.clone())),
            DropDestination::SidebarPin(_) => None,
        }
    }

    /// Copy or move? Ctrl forces copy, Shift forces move, otherwise Explorer's
    /// default applies: move within the same local volume or within a portable
    /// device, copy between PC and phone / different volumes.
    pub(crate) fn drag_effect_for_folder(
        &self,
        paths: &[PathBuf],
        source_shell: bool,
        destination: &DropFolder,
        control: bool,
        shift: bool,
    ) -> DragEffect {
        if control {
            DragEffect::Copy
        } else if shift {
            DragEffect::Move
        } else {
            match destination {
                DropFolder::Local(destination) => {
                    if !source_shell
                        && !paths.is_empty()
                        && paths.iter().all(|path| same_volume(path, destination))
                    {
                        DragEffect::Move
                    } else {
                        DragEffect::Copy
                    }
                }
                DropFolder::Shell { .. } => {
                    if source_shell {
                        DragEffect::Move
                    } else {
                        DragEffect::Copy
                    }
                }
            }
        }
    }

    pub(crate) fn drag_hover_folder(&self, path: &str) -> bool {
        match self
            .file_drag
            .as_ref()
            .filter(|drag| drag.dragging)
            .and_then(|drag| drag.hover.as_ref())
        {
            Some(DropDestination::Folder(target)) => target.as_os_str() == OsStr::new(path),
            Some(DropDestination::ShellFolder { target, .. }) => target == path,
            _ => false,
        }
    }

    pub(crate) fn drag_sidebar_pin_index(&self) -> Option<usize> {
        match self
            .file_drag
            .as_ref()
            .filter(|drag| drag.dragging)
            .and_then(|drag| drag.hover.as_ref())
        {
            Some(DropDestination::SidebarPin(index)) => Some(*index),
            _ => None,
        }
    }

    // ─── Starting drags ──────────────────────────────────────

    pub(crate) fn begin_file_drag(
        &mut self,
        pointer: PointerDrag,
        start: gpui::Point<gpui::Pixels>,
    ) {
        let paths: Vec<PathBuf> =
            if pointer.was_selected && !(pointer.pane == ActivePane::Right && !self.dual_pane) {
                match pointer.pane {
                    ActivePane::Right => self.right_selected.iter().map(PathBuf::from).collect(),
                    ActivePane::Left => self.current_selected().iter().map(PathBuf::from).collect(),
                }
            } else {
                vec![PathBuf::from(&pointer.path)]
            };
        let mut paths = paths;
        if paths.is_empty() {
            paths.push(PathBuf::from(&pointer.path));
        }
        let label = if paths.len() == 1 {
            format!(
                "{} {}",
                if pointer.is_dir { "📁" } else { "📄" },
                pointer.name
            )
        } else {
            tf(Key::DragItemsBadge, &[&paths.len().to_string()])
        };
        let select_only = if pointer.was_selected {
            None
        } else {
            Some(pointer.path.clone())
        };
        let source_shell = pointer.pane == ActivePane::Left && self.in_shell();
        self.file_drag = Some(FileDragState {
            paths,
            label,
            source_pane: pointer.pane,
            source_shell,
            select_only,
            start,
            current: start,
            dragging: false,
            hover: None,
            effect: None,
        });
    }

    /// Scroll the list under the pointer while dragging near its top/bottom edge.
    pub(crate) fn autoscroll_for_file_drag(
        &mut self,
        drag: &FileDragState,
        viewport_w: f32,
        viewport_h: f32,
    ) {
        let x = drag.current.x / px(1.);
        let y = drag.current.y / px(1.);
        let content_top = TOP_CONTENT_OFFSET;
        let content_bottom = viewport_h - 24.0;
        if y < content_top || y > content_bottom {
            return;
        }
        const EDGE: f32 = 30.0;
        const STEP: f32 = 22.0;
        let preview_width = if self.preview_visible {
            self.preview_width + PREVIEW_RESIZE_HANDLE_WIDTH
        } else {
            0.0
        };
        let main_width = viewport_w - 180.0 - preview_width;
        if main_width <= 0.0 {
            return;
        }
        let left_width = if self.dual_pane {
            ((main_width - 1.0) / 2.0).max(0.0)
        } else {
            main_width
        };

        if x >= 180.0 && x <= 180.0 + left_width {
            if self.in_zip().is_some() {
                return;
            }
            let is_grid = matches!(self.view_mode, ViewMode::Grid);
            let list_top = content_top + if is_grid { 0.0 } else { 24.0 };
            let list_height = (content_bottom - list_top).max(0.0);
            let direction = if y < list_top + EDGE {
                -1.0
            } else if y > content_bottom - EDGE {
                1.0
            } else {
                0.0
            };
            if direction == 0.0 {
                return;
            }
            let (viewport_height, content_height) = if is_grid {
                let (card_width, card_height) = self.grid_card_size();
                let columns = (((left_width - 8.0) / (card_width + 8.0)).floor() as usize).max(1);
                let rows = (self.cached_results.len() + columns - 1) / columns;
                (
                    (list_height - 8.0).max(0.0),
                    rows as f32 * (card_height + 8.0) + 8.0,
                )
            } else {
                let row_height = 26.0f32.max(self.list_icon_size() + 8.0);
                (list_height, self.cached_results.len() as f32 * row_height)
            };
            let max_offset = (content_height - viewport_height).max(0.0);
            if max_offset <= 0.0 {
                return;
            }
            let handle = if is_grid {
                &self.left_grid_scroll
            } else {
                &self.left_scroll
            };
            let base = &handle.0.borrow().base_handle;
            let offset = base.offset();
            let current = offset.y / px(1.);
            // GPUI scroll offsets become more negative as the list scrolls down.
            let next = (current - direction * STEP).clamp(-max_offset, 0.0);
            if (next - current).abs() > 0.01 {
                base.set_offset(gpui::Point::new(offset.x, px(next)));
            }
        } else if self.dual_pane && x > 180.0 + left_width + 1.0 && x < 180.0 + main_width {
            let list_top = content_top + 28.0 + 24.0;
            let list_height = (content_bottom - list_top).max(0.0);
            let direction = if y < list_top + EDGE {
                -1.0
            } else if y > content_bottom - EDGE {
                1.0
            } else {
                0.0
            };
            if direction == 0.0 {
                return;
            }
            let row_height = 26.0f32.max(self.list_icon_size() + 8.0);
            let max_offset = (self.right_results.len() as f32 * row_height - list_height).max(0.0);
            if max_offset <= 0.0 {
                return;
            }
            let base = &self.right_scroll.0.borrow().base_handle;
            let offset = base.offset();
            let current = offset.y / px(1.);
            let next = (current - direction * STEP).clamp(-max_offset, 0.0);
            if (next - current).abs() > 0.01 {
                base.set_offset(gpui::Point::new(offset.x, px(next)));
            }
        }
    }

    /// GPUI stops delivering `on_mouse_move` to the root once the pointer leaves the
    /// window, even though Windows keeps sending mouse moves to the captured window.
    /// Poll the real cursor (and mouse button) while dragging so leaving the window
    /// switches to a native OLE drag, and so a missed mouse-up cancels the drag.
    pub(crate) fn spawn_drag_out_watch(
        &mut self,
        generation: u64,
        source_hwnd: isize,
        client_rect: Option<(i32, i32, i32, i32)>,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(25))
                .await;
            let mut outside_paths: Option<(Vec<PathBuf>, bool)> = None;
            let mut finished = false;
            let updated = this.update(cx, |view, cx| {
                if view.drag_watch_generation != generation {
                    finished = true;
                    return;
                }
                let (paths, source_shell) =
                    match view.file_drag.as_ref().filter(|drag| drag.dragging) {
                        Some(drag) => (drag.paths.clone(), drag.source_shell),
                        None => {
                            finished = true;
                            return;
                        }
                    };
                if !left_button_still_down() {
                    // The release happened without reaching our mouse-up handler.
                    view.file_drag = None;
                    finished = true;
                    cx.notify();
                    return;
                }
                let mut leave_window = false;
                if let Some((left, top, right, bottom)) = client_rect {
                    let (cursor_x, cursor_y) = screen_cursor_pos();
                    if cursor_x < left || cursor_y < top || cursor_x >= right || cursor_y >= bottom
                    {
                        leave_window = true;
                    }
                }
                // Alt-Tab / focus change while the mouse button is still held: hand the
                // drag over to OLE right away so it keeps following the cursor even
                // when another application is now in front of us.
                let foreground = foreground_window_hwnd();
                let focus_lost = foreground != 0 && foreground != source_hwnd;
                if leave_window || focus_lost {
                    outside_paths = Some((paths, source_shell));
                }
            });
            if updated.is_err() {
                break;
            }
            if let Some((paths, source_shell)) = outside_paths {
                let _ = this.update(cx, |view, cx| {
                    if view.drag_watch_generation != generation {
                        return;
                    }
                    view.file_drag = None;
                    view.start_native_drag_out(paths, source_shell, source_hwnd, cx);
                    cx.notify();
                });
                break;
            }
            if finished {
                break;
            }
        })
        .detach();
    }

    /// Start a native OLE drag on the UI thread. `DoDragDrop` blocks in its own
    /// modal loop, so it is invoked from our window subclass on a posted message
    /// (`WM_RX_NATIVE_DRAG`) instead of from inside a GPUI entity update.
    pub(crate) fn start_native_drag_out(
        &mut self,
        paths: Vec<PathBuf>,
        source_shell: bool,
        source_hwnd: isize,
        cx: &mut Context<Self>,
    ) {
        if paths.is_empty() {
            return;
        }
        let hwnd = if source_hwnd != 0 {
            source_hwnd as *mut core::ffi::c_void
        } else {
            current_window_hwnd()
        };
        if hwnd.is_null() {
            self.status_text = SharedString::from(tr(Key::StatusCouldNotStartDragNoWindow));
            cx.notify();
            return;
        }
        let (paths, shell_parent_pidl, shell_pidls, drag_image_png) = if source_shell {
            let mut pidls = Vec::new();
            for path in &paths {
                let key = path.to_string_lossy().to_string();
                if let Some(entry) = self.shell_items.get(&key) {
                    pidls.push(entry.pidl.clone());
                }
            }
            if pidls.is_empty() {
                self.status_text = SharedString::from(tr(Key::StatusItemsNoLongerAvailable));
                cx.notify();
                return;
            }
            let parent_pidl = self
                .shell_crumbs()
                .and_then(|crumbs| crumbs.last().map(|crumb| crumb.pidl.clone()))
                .unwrap_or_default();
            (Vec::new(), parent_pidl, pidls, fallback_drag_png())
        } else {
            let first = &paths[0];
            let is_dir = first.is_dir();
            let ext = first.extension().and_then(|ext| ext.to_str()).unwrap_or("");
            let first_text = first.to_string_lossy().to_string();
            let key = icons::icon_cache_key(&first_text, is_dir, ext);
            let png = icons::load_shell_icon_png(&first_text, is_dir, ext, &key)
                .unwrap_or_else(fallback_drag_png);
            (paths.clone(), Vec::new(), Vec::new(), png)
        };
        let (tx, rx) = futures::channel::oneshot::channel();
        let count = if source_shell {
            shell_pidls.len()
        } else {
            paths.len()
        };
        let job = NativeDragJob {
            hwnd: hwnd as isize,
            paths,
            shell_parent_pidl,
            shell_pidls,
            drag_image_png,
            done: Arc::new(std::sync::Mutex::new(Some(tx))),
        };
        // OLE's drag loop must run on the foreground (UI) thread to capture the
        // mouse. Release GPUI's capture and ask our window subclass to call
        // DoDragDrop from a normal message-loop turn.
        release_mouse_capture();
        if !queue_native_drag(job) {
            self.status_text = SharedString::from(tr(Key::StatusCouldNotStartDrag));
            cx.notify();
            return;
        }
        self.status_text = SharedString::from(tf(Key::StatusDraggingItems, &[&count.to_string()]));
        cx.spawn(async move |this, cx| {
            let result = rx.await;
            let _ = this.update(cx, |view, cx| {
                match result {
                    Ok(Ok(outcome)) if outcome.dropped => {
                        view.status_text = if outcome.moved {
                            SharedString::from(tf(
                                Key::StatusMovedItemsCount,
                                &[&count.to_string()],
                            ))
                        } else {
                            SharedString::from(tf(Key::StatusDropCompleted, &[&count.to_string()]))
                        };
                    }
                    Ok(Ok(_)) | Err(_) => {
                        view.status_text = SharedString::from(tr(Key::StatusDragCancelled));
                    }
                    Ok(Err(error)) => {
                        view.status_text =
                            SharedString::from(tf(Key::StatusDragFailed, &[&error.to_string()]));
                    }
                }
                view.refresh_listings_keeping_scroll();
                cx.notify();
            });
            // The filesystem watcher is debounced; refresh again afterwards so
            // moves performed by the drop target are reflected.
            cx.background_executor()
                .timer(std::time::Duration::from_millis(750))
                .await;
            let _ = this.update(cx, |view, cx| {
                view.refresh_listings_keeping_scroll();
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    // ─── Dropping ────────────────────────────────────────────

    /// Refresh the current listings while preserving the scroll positions.
    pub(crate) fn refresh_listings_keeping_scroll(&mut self) {
        let left = self.left_scroll.0.borrow().base_handle.offset();
        let grid = self.left_grid_scroll.0.borrow().base_handle.offset();
        let right = self.right_scroll.0.borrow().base_handle.offset();
        self.update_directory_listing();
        if self.dual_pane {
            self.update_right_listing();
        }
        self.left_scroll.0.borrow().base_handle.set_offset(left);
        self.left_grid_scroll
            .0
            .borrow()
            .base_handle
            .set_offset(grid);
        self.right_scroll.0.borrow().base_handle.set_offset(right);
        self.saved_left_scroll = left;
        self.saved_left_grid_scroll = grid;
        self.saved_right_scroll = right;
    }

    /// Handle an in-app drop (`event.modifiers` available) or an external drop.
    pub(crate) fn perform_file_drop_to_target(
        &mut self,
        paths: Vec<PathBuf>,
        source_shell: bool,
        target: DropDestination,
        effect: DragEffect,
        source_pane: Option<ActivePane>,
        cx: &mut Context<Self>,
    ) {
        if let DropDestination::SidebarPin(index) = target {
            if !source_shell && paths.len() == 1 && paths[0].is_dir() {
                let path = &paths[0];
                let name = path
                    .file_name()
                    .map(|name| name.to_string_lossy().to_string())
                    .unwrap_or_default();
                self.pin_folder_to_sidebar(&path.to_string_lossy(), name, index, cx);
            } else {
                self.status_text = SharedString::from(tr(Key::StatusDropSidebarFolder));
                cx.notify();
            }
            return;
        }

        let breadcrumb_label = match &target {
            DropDestination::Breadcrumb { label, .. } => Some(label.clone()),
            _ => None,
        };
        let Some(destination) = self.destination_folder(&target) else {
            self.status_text = SharedString::from(tr(Key::StatusInvalidDropTarget));
            cx.notify();
            return;
        };
        match &destination {
            DropFolder::Local(path) if !path.is_dir() => {
                self.status_text = SharedString::from(tr(Key::StatusDropTargetNotFolder));
                cx.notify();
                return;
            }
            DropFolder::Shell { pidl, .. } if pidl.is_empty() => {
                self.status_text = SharedString::from(tr(Key::StatusDropTargetNotFolder));
                cx.notify();
                return;
            }
            _ => {}
        }

        let current_shell_target = match &self.active_tab().location {
            Location::Shell { crumbs } => crumbs.last().map(|crumb| crumb.target.clone()),
            _ => None,
        };
        let destination_label = breadcrumb_label.unwrap_or_else(|| match &destination {
            DropFolder::Local(path) => path
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_else(|| path.to_string_lossy().to_string()),
            DropFolder::Shell { target, .. } => current_shell_target
                .as_deref()
                .filter(|current| current == target)
                .and_then(|_| {
                    self.shell_crumbs()
                        .and_then(|crumbs| crumbs.last().map(|crumb| crumb.title.clone()))
                })
                .or_else(|| {
                    target
                        .rsplit(['\\', '/'])
                        .next()
                        .filter(|part| !part.is_empty())
                        .map(|part| part.to_string())
                })
                .unwrap_or_else(|| "portable device".to_string()),
        });

        let mut unique = Vec::with_capacity(paths.len());
        for path in paths {
            if !unique.contains(&path) {
                unique.push(path);
            }
        }
        let moving = effect == DragEffect::Move;

        if source_shell {
            let mut sources = Vec::new();
            let mut skipped = 0usize;
            for path in &unique {
                let key = path.to_string_lossy().to_string();
                let Some(entry) = self.shell_items.get(&key).cloned() else {
                    continue;
                };
                let into_itself = entry.is_dir
                    && matches!(
                        &destination,
                        DropFolder::Shell { target, .. }
                            if target == &entry.target
                                || target.starts_with(&format!("{}\\", entry.target))
                    );
                let same_folder = moving
                    && matches!(
                        (&destination, &current_shell_target),
                        (DropFolder::Shell { target, .. }, Some(current)) if target == current
                    );
                if into_itself || same_folder {
                    skipped += 1;
                    continue;
                }
                sources.push(portable::IoLocation::Shell(entry.pidl));
            }
            if sources.is_empty() {
                self.status_text = if skipped > 0 {
                    SharedString::from(tr(Key::StatusAlreadyInFolder))
                } else {
                    SharedString::from(tr(Key::StatusNothingToDrop))
                };
                cx.notify();
                return;
            }
            let count = sources.len();
            self.status_text = SharedString::from(if moving {
                tf(
                    Key::StatusMovingTo,
                    &[&count.to_string(), destination_label.as_str()],
                )
            } else {
                tf(
                    Key::StatusCopyingTo,
                    &[&count.to_string(), destination_label.as_str()],
                )
            });
            let destination_for_task = match &destination {
                DropFolder::Shell { pidl, .. } => portable::IoLocation::Shell(pidl.clone()),
                DropFolder::Local(path) => portable::IoLocation::Local(path.clone()),
            };
            let task = cx.background_executor().spawn(async move {
                portable::transfer_items(&sources, &destination_for_task, moving)
            });
            let success = if moving {
                tf(
                    Key::StatusMovedTo,
                    &[&count.to_string(), destination_label.as_str()],
                )
            } else {
                tf(
                    Key::StatusCopiedTo,
                    &[&count.to_string(), destination_label.as_str()],
                )
            };
            let clear_pane = if moving {
                Some(source_pane.unwrap_or(ActivePane::Left))
            } else {
                None
            };
            self.finish_shell_task(task, success, clear_pane, cx);
            cx.notify();
            return;
        }

        let mut sources = Vec::with_capacity(unique.len());
        let mut skipped_same_folder = 0usize;
        for path in unique {
            if !path.exists() {
                continue;
            }
            if let DropFolder::Local(destination_path) = &destination {
                let parent_is_destination = path
                    .parent()
                    .is_some_and(|parent| parent == destination_path.as_path());
                let into_itself = path.is_dir() && destination_path.starts_with(&path);
                match effect {
                    DragEffect::Move => {
                        if parent_is_destination || into_itself {
                            skipped_same_folder += 1;
                            continue;
                        }
                    }
                    DragEffect::Copy => {
                        if into_itself {
                            skipped_same_folder += 1;
                            continue;
                        }
                    }
                }
            }
            sources.push(path);
        }
        if sources.is_empty() {
            self.status_text = if skipped_same_folder > 0 {
                SharedString::from(tr(Key::StatusAlreadyInFolder))
            } else {
                SharedString::from(tr(Key::StatusNothingToDrop))
            };
            cx.notify();
            return;
        }

        let count = sources.len();
        if matches!(destination, DropFolder::Shell { .. }) {
            self.status_text = SharedString::from(if moving {
                tf(
                    Key::StatusMovingTo,
                    &[&count.to_string(), destination_label.as_str()],
                )
            } else {
                tf(
                    Key::StatusCopyingTo,
                    &[&count.to_string(), destination_label.as_str()],
                )
            });
            let io_sources: Vec<portable::IoLocation> = sources
                .iter()
                .cloned()
                .map(portable::IoLocation::Local)
                .collect();
            let destination_for_task = match &destination {
                DropFolder::Shell { pidl, .. } => portable::IoLocation::Shell(pidl.clone()),
                DropFolder::Local(path) => portable::IoLocation::Local(path.clone()),
            };
            let task = cx.background_executor().spawn(async move {
                portable::transfer_items(&io_sources, &destination_for_task, moving)
            });
            let success = if moving {
                tf(
                    Key::StatusMovedTo,
                    &[&count.to_string(), destination_label.as_str()],
                )
            } else {
                tf(
                    Key::StatusCopiedTo,
                    &[&count.to_string(), destination_label.as_str()],
                )
            };
            let clear_pane = if moving { source_pane } else { None };
            self.finish_shell_task(task, success, clear_pane, cx);
            cx.notify();
            return;
        }

        let DropFolder::Local(destination) = destination else {
            return;
        };
        self.status_text = SharedString::from(match effect {
            DragEffect::Move => tf(
                Key::StatusMovingTo,
                &[&count.to_string(), destination_label.as_str()],
            ),
            DragEffect::Copy => tf(
                Key::StatusCopyingTo,
                &[&count.to_string(), destination_label.as_str()],
            ),
        });

        let destination_for_task = destination.clone();
        let sources_for_task = sources.clone();
        let task = cx.background_executor().spawn(async move {
            match effect {
                DragEffect::Move => ops::move_items(&sources_for_task, &destination_for_task, None),
                DragEffect::Copy => ops::copy_items(&sources_for_task, &destination_for_task, None),
            }
        });

        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                if result.success {
                    view.status_text = SharedString::from(match effect {
                        DragEffect::Move => tf(
                            Key::StatusMovedTo,
                            &[
                                &result.files_affected.to_string(),
                                destination_label.as_str(),
                            ],
                        ),
                        DragEffect::Copy => tf(
                            Key::StatusCopiedTo,
                            &[
                                &result.files_affected.to_string(),
                                destination_label.as_str(),
                            ],
                        ),
                    });
                    if effect == DragEffect::Move {
                        match source_pane {
                            Some(ActivePane::Right) => {
                                for path in &sources {
                                    view.right_selected
                                        .remove(&path.to_string_lossy().to_string());
                                }
                            }
                            Some(ActivePane::Left) => {
                                for path in &sources {
                                    view.current_selected_mut()
                                        .remove(&path.to_string_lossy().to_string());
                                }
                            }
                            None => {
                                for path in &sources {
                                    let text = path.to_string_lossy().to_string();
                                    view.right_selected.remove(&text);
                                    view.tabs[view.active_tab].selected_files.remove(&text);
                                }
                            }
                        }
                        view.refresh_preview_for_selection(cx);
                    }
                } else {
                    view.status_text = SharedString::from(tf(
                        Key::StatusOperationFailed,
                        &[&result.errors.join(", ")],
                    ));
                }
                view.refresh_listings_keeping_scroll();
                cx.notify();
            });
            cx.background_executor()
                .timer(std::time::Duration::from_millis(750))
                .await;
            let _ = this.update(cx, |view, cx| {
                view.refresh_listings_keeping_scroll();
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// Files dropped from another application (Explorer, a browser download,
    /// or our own native drag re-entering the window).
    pub(crate) fn handle_external_paths_drop(
        &mut self,
        paths: Vec<PathBuf>,
        position: gpui::Point<gpui::Pixels>,
        viewport: gpui::Size<gpui::Pixels>,
        cx: &mut Context<Self>,
    ) {
        if paths.is_empty() || self.is_settings_tab() || self.is_recycle_bin_tab() {
            return;
        }
        let x = position.x / px(1.);
        let y = position.y / px(1.);
        let viewport_w = viewport.width / px(1.);
        let viewport_h = viewport.height / px(1.);
        let Some(target) = self.resolve_drop_target(x, y, viewport_w, viewport_h, &paths) else {
            self.status_text = SharedString::from(tr(Key::StatusDropFilesOnto));
            cx.notify();
            return;
        };
        let (control, shift) = drag_modifier_keys();
        let effect = self
            .destination_folder(&target)
            .map(|destination| {
                self.drag_effect_for_folder(&paths, false, &destination, control, shift)
            })
            .unwrap_or(DragEffect::Copy);
        self.perform_file_drop_to_target(paths, false, target, effect, None, cx);
    }
}

fn drop_folder_to_destination(folder: DropFolder) -> DropDestination {
    match folder {
        DropFolder::Local(path) => DropDestination::Folder(path),
        DropFolder::Shell { target, pidl } => DropDestination::ShellFolder { target, pidl },
    }
}

#[cfg(target_os = "windows")]
fn release_mouse_capture() {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
    unsafe {
        ReleaseCapture();
    }
}

#[cfg(not(target_os = "windows"))]
fn release_mouse_capture() {}

// ─── Native drag-out (main-thread OLE) ──────────────────────

pub(crate) struct NativeDragResult {
    pub(crate) dropped: bool,
    pub(crate) moved: bool,
}

type DragDone = futures::channel::oneshot::Sender<Result<NativeDragResult, String>>;

struct NativeDragJob {
    hwnd: isize,
    paths: Vec<PathBuf>,
    shell_parent_pidl: Vec<u8>,
    shell_pidls: Vec<Vec<u8>>,
    drag_image_png: Vec<u8>,
    done: Arc<std::sync::Mutex<Option<DragDone>>>,
}

#[cfg(target_os = "windows")]
fn old_drag_procs() -> &'static std::sync::Mutex<std::collections::HashMap<isize, isize>> {
    static OLD_PROCS: std::sync::OnceLock<
        std::sync::Mutex<std::collections::HashMap<isize, isize>>,
    > = std::sync::OnceLock::new();
    OLD_PROCS.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
}

#[cfg(target_os = "windows")]
static PENDING_NATIVE_DRAG: std::sync::Mutex<Option<NativeDragJob>> = std::sync::Mutex::new(None);

#[cfg(target_os = "windows")]
const WM_RX_NATIVE_DRAG: u32 = windows_sys::Win32::UI::WindowsAndMessaging::WM_APP + 0x52;

/// Store the drag job and post a message that our window subclass handles on
/// the UI thread outside any GPUI entity borrow.
#[cfg(target_os = "windows")]
fn queue_native_drag(job: NativeDragJob) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW;
    let hwnd = job.hwnd;
    match PENDING_NATIVE_DRAG.lock() {
        Ok(mut pending) => *pending = Some(job),
        Err(_) => return false,
    }
    ensure_drag_subclass(hwnd);
    unsafe { PostMessageW(hwnd as _, WM_RX_NATIVE_DRAG, 0, 0) != 0 }
}

#[cfg(not(target_os = "windows"))]
fn queue_native_drag(_job: NativeDragJob) -> bool {
    false
}

#[cfg(target_os = "windows")]
fn ensure_drag_subclass(hwnd: isize) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, GWLP_WNDPROC,
    };
    let mut procs = match old_drag_procs().lock() {
        Ok(procs) => procs,
        Err(_) => return,
    };
    if procs.contains_key(&hwnd) {
        return;
    }
    unsafe {
        let old = GetWindowLongPtrW(hwnd as _, GWLP_WNDPROC);
        if old == 0 {
            return;
        }
        SetWindowLongPtrW(
            hwnd as _,
            GWLP_WNDPROC,
            rx_drag_window_proc as usize as isize,
        );
        procs.insert(hwnd, old);
    }
}

#[cfg(target_os = "windows")]
unsafe extern "system" fn rx_drag_window_proc(
    hwnd: windows_sys::Win32::Foundation::HWND,
    msg: u32,
    wparam: windows_sys::Win32::Foundation::WPARAM,
    lparam: windows_sys::Win32::Foundation::LPARAM,
) -> windows_sys::Win32::Foundation::LRESULT {
    use windows_sys::Win32::UI::WindowsAndMessaging::{CallWindowProcW, DefWindowProcW, WNDPROC};
    if msg == WM_RX_NATIVE_DRAG {
        run_pending_native_drag(hwnd as isize);
        return 0;
    }
    let old = old_drag_procs()
        .lock()
        .ok()
        .and_then(|procs| procs.get(&(hwnd as isize)).copied())
        .unwrap_or(0);
    if old != 0 {
        let proc: WNDPROC = std::mem::transmute(old);
        CallWindowProcW(proc, hwnd, msg, wparam, lparam)
    } else {
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }
}

#[cfg(target_os = "windows")]
fn run_pending_native_drag(hwnd: isize) {
    let job = match PENDING_NATIVE_DRAG.lock() {
        Ok(mut pending) => pending.take(),
        Err(_) => None,
    };
    let Some(job) = job else {
        return;
    };
    if job.hwnd != hwnd {
        if let Ok(mut pending) = PENDING_NATIVE_DRAG.lock() {
            *pending = Some(job);
        }
        return;
    }
    let done = Arc::clone(&job.done);
    let result = super::ole_drag::run_drag(
        job.paths,
        job.shell_parent_pidl,
        job.shell_pidls,
        job.drag_image_png,
    )
    .map(|outcome| NativeDragResult {
        dropped: outcome.dropped,
        moved: outcome.moved,
    });
    if let Some(sender) = done.lock().ok().and_then(|mut guard| guard.take()) {
        let _ = sender.send(result);
    }
}

/// Small generic document icon used as the native drag image when the shell
/// cannot provide an icon for the first dragged item.
fn fallback_drag_png() -> Vec<u8> {
    let width = 48u32;
    let height = 48u32;
    let mut rgba = image::RgbaImage::from_pixel(width, height, image::Rgba([0, 0, 0, 0]));
    for y in 4..44u32 {
        for x in 8..40u32 {
            let folded = x >= 32 && y <= 16 && (x - 32) + (16 - y) >= 12;
            if folded {
                continue;
            }
            let is_border = x == 8 || x == 39 || y == 4 || y == 43;
            let is_line =
                !is_border && (y == 20 || y == 26 || y == 32 || y == 38) && x > 14 && x < 34;
            let color = if is_border {
                image::Rgba([90, 120, 160, 255])
            } else if is_line {
                image::Rgba([130, 150, 180, 255])
            } else {
                image::Rgba([245, 247, 250, 255])
            };
            rgba.put_pixel(x, y, color);
        }
    }
    let mut png = Vec::new();
    let mut cursor = Cursor::new(&mut png);
    let _ = image::DynamicImage::ImageRgba8(rgba).write_to(&mut cursor, image::ImageFormat::Png);
    png
}

/// Hit-test captured breadcrumb drop zones for a point in window coordinates.
/// Drops onto the current folder or non-local/non-shell locations are ignored.
fn breadcrumb_drop_target_in_zones(
    zones: &[Option<BreadcrumbDropZone>],
    current: &Location,
    x: f32,
    y: f32,
) -> Option<DropDestination> {
    for zone in zones.iter().flatten() {
        let left = zone.bounds.origin.x / px(1.);
        let top = zone.bounds.origin.y / px(1.);
        let width = zone.bounds.size.width / px(1.);
        let height = zone.bounds.size.height / px(1.);
        if x < left || x > left + width || y < top || y > top + height {
            continue;
        }
        if &zone.target == current {
            continue;
        }
        let folder = match &zone.target {
            Location::Fs(path) if path.is_dir() => DropFolder::Local(path.clone()),
            Location::Shell { crumbs } => match crumbs.last() {
                Some(crumb) if !crumb.pidl.is_empty() => DropFolder::Shell {
                    target: crumb.target.clone(),
                    pidl: crumb.pidl.clone(),
                },
                _ => continue,
            },
            _ => continue,
        };
        return Some(DropDestination::Breadcrumb {
            folder,
            label: zone.label.clone(),
        });
    }
    None
}

#[cfg(test)]
mod breadcrumb_drop_tests {
    use super::*;

    fn zone(
        target: Location,
        label: &str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    ) -> Option<BreadcrumbDropZone> {
        Some(BreadcrumbDropZone {
            target,
            label: label.to_string(),
            bounds: gpui::Bounds {
                origin: gpui::point(px(x), px(y)),
                size: gpui::size(px(w), px(h)),
            },
        })
    }

    #[test]
    fn resolves_ancestor_fs_and_shell_breadcrumb_drops() {
        let base = std::env::temp_dir().join(format!(
            "rustexplorer_breadcrumb_drop_test_{}",
            std::process::id()
        ));
        let child = base.join("child");
        std::fs::create_dir_all(&child).unwrap();
        let current = Location::Fs(child.clone());
        let zones = vec![
            zone(Location::Fs(base.clone()), "base", 100.0, 40.0, 60.0, 22.0),
            zone(
                Location::Fs(child.clone()),
                "child",
                170.0,
                40.0,
                60.0,
                22.0,
            ),
            zone(
                Location::Shell {
                    crumbs: vec![ShellCrumb {
                        title: "Phone".to_string(),
                        target: "phone".to_string(),
                        pidl: vec![1, 2],
                    }],
                },
                "Phone",
                240.0,
                40.0,
                50.0,
                22.0,
            ),
            zone(
                Location::Zip {
                    archive: base.join("archive.zip"),
                    inner_dir: "dir".to_string(),
                },
                "dir",
                300.0,
                40.0,
                30.0,
                22.0,
            ),
        ];

        assert_eq!(
            breadcrumb_drop_target_in_zones(&zones, &current, 120.0, 50.0),
            Some(DropDestination::Breadcrumb {
                folder: DropFolder::Local(base.clone()),
                label: "base".to_string(),
            })
        );
        // Current folder segment is not a drop target.
        assert_eq!(
            breadcrumb_drop_target_in_zones(&zones, &current, 190.0, 50.0),
            None
        );
        assert_eq!(
            breadcrumb_drop_target_in_zones(&zones, &current, 250.0, 50.0),
            Some(DropDestination::Breadcrumb {
                folder: DropFolder::Shell {
                    target: "phone".to_string(),
                    pidl: vec![1, 2],
                },
                label: "Phone".to_string(),
            })
        );
        // ZIP inner-folder segments are virtual and cannot receive drops.
        assert_eq!(
            breadcrumb_drop_target_in_zones(&zones, &current, 310.0, 50.0),
            None
        );
        assert_eq!(
            breadcrumb_drop_target_in_zones(&zones, &current, 500.0, 50.0),
            None
        );
        let _ = std::fs::remove_dir_all(&base);
    }
}
