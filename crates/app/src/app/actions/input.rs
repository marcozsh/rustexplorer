use super::super::*;

impl FinderView {
    pub(crate) fn is_dragging_interaction(&self) -> bool {
        self.marquee
            .as_ref()
            .is_some_and(|marquee| marquee.dragging)
            || self.folder_drag.as_ref().is_some_and(|drag| drag.dragging)
            || self.file_drag.as_ref().is_some_and(|drag| drag.dragging)
    }

    pub(crate) fn start_marquee(
        &mut self,
        event: &gpui::MouseDownEvent,
        pane: ActivePane,
        cx: &mut Context<Self>,
    ) {
        let started_on_item = self.pointer_on_item;
        self.pointer_on_item = false;
        let pointer = self.pointer_drag.take();
        if started_on_item {
            if let Some(pointer) = pointer {
                self.begin_file_drag(pointer, event.position);
                cx.notify();
            }
            return;
        }
        self.marquee = Some(MarqueeState {
            start: event.position,
            current: event.position,
            pane,
            started_on_item: false,
            dragging: false,
        });
    }

    pub(crate) fn on_mouse_move(
        &mut self,
        event: &gpui::MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self
            .address_edit
            .as_ref()
            .is_some_and(|edit| edit.drag_anchor.is_some())
        {
            if event.pressed_button == Some(gpui::MouseButton::Left) {
                let window_x = event.position.x / px(1.);
                self.address_mouse_drag(window_x, window, cx);
            } else if let Some(edit) = self.address_edit.as_mut() {
                edit.drag_anchor = None;
                cx.notify();
            }
            return;
        }
        if self.window_drag.is_some() {
            // Keep dragging even if the pointer crosses into a non-client area
            // (GPUI reports `pressed_button: None` for those moves); the drag
            // state is cleared on mouse up.
            if let Some(mut drag) = self.window_drag {
                update_window_drag(&mut drag);
                self.window_drag = Some(drag);
            }
            return;
        }
        if self.folder_drag.is_some() {
            if event.pressed_button != Some(gpui::MouseButton::Left) {
                self.folder_drag = None;
                cx.notify();
                return;
            }
            if let Some(mut drag) = self.folder_drag.take() {
                drag.current = event.position;
                if !drag.dragging {
                    let dx = (drag.current.x - drag.start.x) / px(1.);
                    let dy = (drag.current.y - drag.start.y) / px(1.);
                    if dx.abs() >= 4.0 || dy.abs() >= 4.0 {
                        drag.dragging = true;
                    }
                }
                let dragging = drag.dragging;
                self.folder_drag = Some(drag);
                if dragging {
                    cx.notify();
                }
            }
            return;
        }
        if self.file_drag.is_some() {
            // Don't cancel only because GPUI lost the pressed-button state: a focus
            // change (Alt-Tab) can make moves report `None` while the physical
            // button is still held. The watcher also supervises actual button state.
            if event.pressed_button != Some(gpui::MouseButton::Left)
                && !super::drag_drop::left_button_still_down()
            {
                self.file_drag = None;
                cx.notify();
                return;
            }
            if let Some(mut drag) = self.file_drag.take() {
                let mut started_dragging = false;
                drag.current = event.position;
                if !drag.dragging {
                    let dx = (drag.current.x - drag.start.x) / px(1.);
                    let dy = (drag.current.y - drag.start.y) / px(1.);
                    if dx.abs() >= 4.0 || dy.abs() >= 4.0 {
                        drag.dragging = true;
                        started_dragging = true;
                        self.drag_watch_generation = self.drag_watch_generation.wrapping_add(1);
                        self.drag_source_hwnd = current_window_hwnd() as isize;
                        self.active_pane = drag.source_pane;
                        if let Some(path) = drag.select_only.take() {
                            match drag.source_pane {
                                ActivePane::Right if self.dual_pane => {
                                    self.right_selected.clear();
                                    self.right_selected.insert(path);
                                }
                                _ => {
                                    self.current_selected_mut().clear();
                                    self.current_selected_mut().insert(path);
                                }
                            }
                            self.refresh_preview_for_selection(cx);
                        }
                    }
                }
                let dragging = drag.dragging;
                if dragging {
                    let viewport = window.viewport_size();
                    let vw = viewport.width / px(1.);
                    let vh = viewport.height / px(1.);
                    let x = drag.current.x / px(1.);
                    let y = drag.current.y / px(1.);
                    if x < 0.0 || y < 0.0 || x > vw || y > vh {
                        // Outside the window: hand over to a native OLE drag so the
                        // files can be dropped on Explorer, browsers, editors, etc.
                        self.start_native_drag_out(
                            drag.paths,
                            drag.source_shell,
                            self.drag_source_hwnd,
                            cx,
                        );
                        cx.notify();
                        return;
                    }
                    self.autoscroll_for_file_drag(&drag, vw, vh);
                    let target = self.resolve_drop_target(x, y, vw, vh, &drag.paths);
                    let effect = target
                        .as_ref()
                        .filter(|target| !matches!(target, DropDestination::SidebarPin(_)))
                        .and_then(|target| {
                            self.destination_folder(target).map(|destination| {
                                self.drag_effect_for_folder(
                                    &drag.paths,
                                    drag.source_shell,
                                    &destination,
                                    event.modifiers.control,
                                    event.modifiers.shift,
                                )
                            })
                        });
                    drag.hover = target;
                    drag.effect = effect;
                }
                self.file_drag = Some(drag);
                if started_dragging {
                    let generation = self.drag_watch_generation;
                    let source_hwnd = self.drag_source_hwnd;
                    let client_rect = client_screen_rect_for(source_hwnd);
                    self.spawn_drag_out_watch(generation, source_hwnd, client_rect, cx);
                }
                if dragging {
                    cx.notify();
                }
            }
            return;
        }
        if self.preview_resizing {
            if event.pressed_button != Some(gpui::MouseButton::Left) {
                self.preview_resizing = false;
                cx.notify();
                return;
            }
            let current_x = event.position.x / px(1.);
            let viewport_w = window.viewport_size().width / px(1.);
            let max_width = (viewport_w - 180.0 - 220.0).max(PREVIEW_MIN_WIDTH);
            let new_width = (self.preview_resize_start_width
                + (self.preview_resize_start_x - current_x))
                .clamp(PREVIEW_MIN_WIDTH, max_width);
            if (new_width - self.preview_width).abs() > 0.1 {
                self.preview_width = new_width;
                cx.notify();
            }
            return;
        }
        if event.pressed_button != Some(gpui::MouseButton::Left) {
            if self.marquee.is_some() {
                self.marquee = None;
                cx.notify();
            }
            return;
        }
        let Some(mut state) = self.marquee else {
            return;
        };
        state.current = event.position;
        if !state.dragging {
            let dx = (state.current.x - state.start.x) / px(1.);
            let dy = (state.current.y - state.start.y) / px(1.);
            if dx.abs() >= 4.0 || dy.abs() >= 4.0 {
                state.dragging = true;
            }
        }
        self.marquee = Some(state);
        if state.dragging {
            cx.notify();
        }
    }

    pub(crate) fn on_mouse_up(
        &mut self,
        event: &gpui::MouseUpEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.button != gpui::MouseButton::Left {
            return;
        }
        if let Some(edit) = self.address_edit.as_mut() {
            if edit.drag_anchor.take().is_some() {
                cx.notify();
                return;
            }
        }
        if let Some(drag) = self.window_drag.take() {
            // Snap actions resize/maximize the window. Run them from a task (after this
            // handler returned and no window borrow is held) so GPUI processes the
            // resulting WM_SIZE normally and re-lays out the view for the new size.
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(10))
                    .await;
                finish_window_drag(drag);
                let _ = this.update(cx, |_, cx| cx.notify());
            })
            .detach();
            return;
        }
        if self.preview_resizing {
            self.preview_resizing = false;
            cx.notify();
            return;
        }
        if let Some(drag) = self.folder_drag.take() {
            if drag.dragging {
                let x = event.position.x / px(1.);
                let y = event.position.y / px(1.);
                let viewport = window.viewport_size();
                let vh = viewport.height / px(1.);
                let content_top = TOP_CONTENT_OFFSET;
                let content_bottom = vh - 24.0;
                if x >= 0.0 && x <= 180.0 && y >= content_top && y <= content_bottom {
                    let favorites_top = content_top + SIDEBAR_FAVORITES_TOP_OFFSET;
                    let index = favorite_drop_index(&self.favorites, y, favorites_top);
                    if let Some(from_index) = drag.from_index {
                        self.reorder_favorite(from_index, index, cx);
                    } else {
                        self.pin_folder_to_sidebar(&drag.path, drag.name, index, cx);
                    }
                }
                cx.notify();
            }
            return;
        }
        if let Some(drag) = self.file_drag.take() {
            if drag.dragging {
                let viewport = window.viewport_size();
                let vw = viewport.width / px(1.);
                let vh = viewport.height / px(1.);
                let x = event.position.x / px(1.);
                let y = event.position.y / px(1.);
                let target = self.resolve_drop_target(x, y, vw, vh, &drag.paths);
                match target {
                    Some(target) => {
                        let control = event.modifiers.control;
                        let shift = event.modifiers.shift;
                        let effect = self
                            .destination_folder(&target)
                            .map(|destination| {
                                self.drag_effect_for_folder(
                                    &drag.paths,
                                    drag.source_shell,
                                    &destination,
                                    control,
                                    shift,
                                )
                            })
                            .unwrap_or(DragEffect::Copy);
                        self.perform_file_drop_to_target(
                            drag.paths,
                            drag.source_shell,
                            target,
                            effect,
                            Some(drag.source_pane),
                            cx,
                        );
                    }
                    None => {
                        self.status_text = SharedString::from(
                            "Drop items onto a folder, a sidebar favorite, or an empty area of a pane",
                        );
                        cx.notify();
                    }
                }
            }
            return;
        }
        let Some(state) = self.marquee.take() else {
            return;
        };

        if state.dragging {
            let paths = self.marquee_paths(&state, window);
            let additive = event.modifiers.control;
            if state.pane == ActivePane::Right {
                self.active_pane = ActivePane::Right;
                if !additive {
                    self.right_selected.clear();
                }
                let added = paths.len();
                self.right_selected.extend(paths);
                self.status_text =
                    SharedString::from(format!("Selected {} items", self.right_selected.len()));
                if added == 0 && !additive {
                    self.status_text = SharedString::from("Selection cleared");
                }
            } else {
                self.active_pane = ActivePane::Left;
                if !additive {
                    self.current_selected_mut().clear();
                }
                self.current_selected_mut().extend(paths);
                self.status_text =
                    SharedString::from(format!("Selected {} items", self.current_selected().len()));
            }
            self.refresh_preview_for_selection(cx);
            cx.notify();
        } else if !state.started_on_item {
            // Simple click on empty space clears the selection of that pane.
            if state.pane == ActivePane::Right {
                self.active_pane = ActivePane::Right;
                self.right_selected.clear();
            } else {
                self.active_pane = ActivePane::Left;
                self.current_selected_mut().clear();
            }
            self.status_text = SharedString::from("Selection cleared");
            self.refresh_preview_for_selection(cx);
            cx.notify();
        }
    }

    pub(crate) fn marquee_paths(&self, state: &MarqueeState, window: &Window) -> Vec<String> {
        let viewport = window.viewport_size();
        let vw = viewport.width / px(1.);
        let vh = viewport.height / px(1.);
        let preview_visible = self.preview_visible;
        let main_width = vw
            - 180.0
            - if preview_visible {
                self.preview_width + PREVIEW_RESIZE_HANDLE_WIDTH
            } else {
                0.0
            };
        let left_width = if self.dual_pane {
            (main_width - 1.0) / 2.0
        } else {
            main_width
        };
        let content_top = TOP_CONTENT_OFFSET;
        let content_bottom = vh - 24.0;

        let sel_left = (state.start.x / px(1.)).min(state.current.x / px(1.));
        let sel_right = (state.start.x / px(1.)).max(state.current.x / px(1.));
        let sel_top = (state.start.y / px(1.)).min(state.current.y / px(1.));
        let sel_bottom = (state.start.y / px(1.)).max(state.current.y / px(1.));

        let mut paths = Vec::new();

        if state.pane == ActivePane::Right {
            if !self.dual_pane {
                return paths;
            }
            let list_left = 180.0 + left_width + 1.0;
            let list_width = (main_width - left_width - 1.0).max(0.0);
            let list_top = content_top + 28.0 + 24.0;
            let l = sel_left.max(list_left);
            let r = sel_right.min(list_left + list_width);
            let t = sel_top.max(list_top);
            let b = sel_bottom.min(content_bottom);
            if r <= l || b <= t {
                return paths;
            }
            let row_height = 26.0f32.max(self.list_icon_size() + 8.0);
            let offset_y = self.right_scroll.0.borrow().base_handle.offset().y / px(1.);
            let first_row = ((t - list_top - offset_y) / row_height).floor().max(0.0) as usize;
            let last_row = ((b - list_top - offset_y) / row_height).ceil().max(0.0) as usize;
            for ix in first_row..last_row.min(self.right_results.len()) {
                let entry = &self.right_results[ix];
                if entry.name == ".." {
                    continue;
                }
                let row_top = list_top + offset_y + ix as f32 * row_height;
                let row_bottom = row_top + row_height;
                if row_bottom > t && row_top < b {
                    paths.push(entry.path.clone());
                }
            }
            return paths;
        }

        let is_grid = matches!(self.view_mode, ViewMode::Grid);
        let list_left = 180.0;
        let list_width = left_width;
        let list_top = content_top + if is_grid { 0.0 } else { 24.0 };
        let l = sel_left.max(list_left);
        let r = sel_right.min(list_left + list_width);
        let t = sel_top.max(list_top);
        let b = sel_bottom.min(content_bottom);
        if r <= l || b <= t {
            return paths;
        }

        if is_grid {
            let (card_width, card_height) = self.grid_card_size();
            let row_height = card_height + 8.0;
            let columns = (((left_width - 8.0) / (card_width + 8.0)).floor() as usize).max(1);
            let offset_y = self.left_grid_scroll.0.borrow().base_handle.offset().y / px(1.);
            let start_x =
                list_left + 8.0 + self.left_grid_scroll.0.borrow().base_handle.offset().x / px(1.);
            let start_y = list_top + 8.0 + offset_y;
            let first_row = ((t - start_y) / row_height).floor().max(0.0) as usize;
            let last_row = ((b - start_y) / row_height).ceil().max(0.0) as usize;
            for row in first_row..=last_row {
                let row_top = start_y + row as f32 * row_height;
                let row_bottom = row_top + card_height;
                if row_bottom <= t || row_top >= b {
                    continue;
                }
                for column in 0..columns {
                    let ix = row * columns + column;
                    let Some(entry) = self.cached_results.get(ix) else {
                        break;
                    };
                    if entry.name == ".." {
                        continue;
                    }
                    let card_left = start_x + column as f32 * (card_width + 8.0);
                    let card_right = card_left + card_width;
                    if card_right > l && card_left < r {
                        paths.push(entry.path.clone());
                    }
                }
            }
        } else {
            let row_height = 26.0f32.max(self.list_icon_size() + 8.0);
            let offset_y = self.left_scroll.0.borrow().base_handle.offset().y / px(1.);
            let start_y = list_top + offset_y;
            let first_row = ((t - start_y) / row_height).floor().max(0.0) as usize;
            let last_row = ((b - start_y) / row_height).ceil().max(0.0) as usize;
            for ix in first_row..last_row.min(self.cached_results.len()) {
                let entry = &self.cached_results[ix];
                if entry.name == ".." {
                    continue;
                }
                let row_top = start_y + ix as f32 * row_height;
                let row_bottom = row_top + row_height;
                if row_bottom > t && row_top < b {
                    paths.push(entry.path.clone());
                }
            }
        }

        paths
    }

    pub(crate) fn on_key_down(
        &mut self,
        event: &gpui::KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = &event.keystroke.key;
        let modifiers = &event.keystroke.modifiers;

        if self.compress_dialog.is_some() {
            return;
        }

        if self.address_edit.is_some() {
            let key_owned = key.clone();
            let control = modifiers.control;
            let alt = modifiers.alt;
            let shift = modifiers.shift;
            self.on_address_key(&key_owned, control, alt, shift, cx);
            return;
        }

        // Rename input active
        if self.rename_state.active {
            if key == "enter" {
                self.do_rename(cx);
                return;
            }
            if key == "escape" {
                self.rename_state = RenameState::default();
                cx.notify();
                return;
            }
            if handle_text_key(
                &mut self.rename_state.new_name,
                &mut self.rename_state.cursor,
                key,
                modifiers.control,
                modifiers.alt,
            ) {
                cx.notify();
                return;
            }
            return;
        }

        // Create input active
        if self.create_input.is_some() {
            if key == "enter" {
                self.do_create(cx);
                return;
            }
            if key == "escape" {
                self.create_input = None;
                cx.notify();
                return;
            }
            if let Some(ref mut input) = self.create_input {
                if handle_text_key(
                    &mut input.name,
                    &mut input.cursor,
                    key,
                    modifiers.control,
                    modifiers.alt,
                ) {
                    cx.notify();
                }
            }
            return;
        }

        // Bulk rename input active
        if self.bulk_rename.active {
            if key == "enter" {
                self.do_bulk_rename(cx);
                return;
            }
            if key == "escape" {
                self.bulk_rename.active = false;
                cx.notify();
                return;
            }
            if handle_text_key(
                &mut self.bulk_rename.pattern,
                &mut self.bulk_rename.cursor,
                key,
                modifiers.control,
                modifiers.alt,
            ) {
                cx.notify();
            }
            return;
        }

        // Content search input active
        if self.content_search.active {
            if key == "enter" {
                self.do_content_search(cx);
                return;
            }
            if key == "escape" {
                self.content_search.active = false;
                cx.notify();
                return;
            }
            if handle_text_key(
                &mut self.content_search.query,
                &mut self.content_search.cursor,
                key,
                modifiers.control,
                modifiers.alt,
            ) {
                cx.notify();
            }
            return;
        }

        // Ctrl shortcuts
        if modifiers.control {
            let control_key = key.to_lowercase();
            match control_key.as_str() {
                "c" => {
                    self.copy_selection(false, cx);
                    return;
                }
                "x" => {
                    self.copy_selection(true, cx);
                    return;
                }
                "v" => {
                    self.paste(cx);
                    return;
                }
                "a" => {
                    self.select_all(cx);
                    return;
                }
                "t" => {
                    self.new_tab(cx);
                    return;
                }
                "w" => {
                    self.close_tab(self.active_tab, cx);
                    return;
                }
                "d" => {
                    self.dual_pane = !self.dual_pane;
                    if self.dual_pane {
                        self.update_right_listing();
                    }
                    cx.notify();
                    return;
                }
                "l" => {
                    self.begin_address_edit(cx);
                    return;
                }
                "z" => {
                    self.do_undo(cx);
                    return;
                }
                "y" => {
                    self.do_redo(cx);
                    return;
                }
                "p" => {
                    if self.preview_visible {
                        self.close_preview(cx);
                    } else {
                        self.preview_visible = true;
                        self.refresh_preview_for_selection(cx);
                        cx.notify();
                    }
                    return;
                }
                "1" => {
                    self.set_view_mode(ViewMode::Details);
                    cx.notify();
                    return;
                }
                "2" | "3" => {
                    self.set_view_mode(ViewMode::Grid);
                    cx.notify();
                    return;
                }
                _ => {}
            }
            if let Some(digit) = control_key.chars().next().and_then(|c| c.to_digit(10)) {
                let idx = (digit as usize).saturating_sub(1);
                if idx < self.tabs.len() {
                    self.switch_tab(idx, cx);
                    return;
                }
            }
        }

        // Alt shortcuts
        if modifiers.alt {
            match key.as_str() {
                "left" => {
                    self.go_back(cx);
                    return;
                }
                "right" => {
                    self.go_forward(cx);
                    return;
                }
                "up" => {
                    self.navigate_to_parent(cx);
                    return;
                }
                "d" => {
                    self.begin_address_edit(cx);
                    return;
                }
                "enter" => {
                    if let Some(path) = self.get_selected_paths().into_iter().next() {
                        if self.active_left_is_shell() {
                            let key = path.to_string_lossy().to_string();
                            if let Some(entry) = self.shell_items.get(&key).cloned() {
                                self.open_shell_properties(entry.pidl, entry.name, cx);
                            }
                            return;
                        }
                        if self.in_zip().is_none() {
                            if let Err(error) = open_properties_dialog(&path) {
                                self.status_text = SharedString::from(format!(
                                    "Could not open properties: {}",
                                    error
                                ));
                                cx.notify();
                            }
                        }
                    }
                    return;
                }
                _ => {}
            }
        }

        if key == "escape" {
            if self.file_drag.is_some() || self.folder_drag.is_some() {
                // Cancel an in-progress in-app drag.
                self.file_drag = None;
                self.folder_drag = None;
                self.drag_watch_generation = self.drag_watch_generation.wrapping_add(1);
                self.status_text = SharedString::from("Drag cancelled");
                cx.notify();
            } else if self.context_menu.visible {
                self.context_menu.visible = false;
                self.context_menu.compress_submenu_open = false;
                cx.notify();
            } else if self.sidebar_menu.visible {
                self.sidebar_menu.visible = false;
                cx.notify();
            } else if self.new_menu_visible || self.view_menu_visible || self.sort_menu_visible {
                self.new_menu_visible = false;
                self.view_menu_visible = false;
                self.sort_menu_visible = false;
                cx.notify();
            } else if self.preview_visible {
                self.close_preview(cx);
            } else if !self.search_input.is_empty() {
                self.clear_search();
                self.search_focused = false;
                cx.notify();
            } else if !self.current_selected().is_empty() {
                self.clear_active_selection();
                self.refresh_preview_for_selection(cx);
                cx.notify();
            }
            return;
        }

        // Space = Quick Look
        if key == "space" && !self.search_focused {
            if let Some(selected) = self.current_selected().iter().next().cloned() {
                self.show_preview_for(&selected, cx);
            }
            return;
        }

        if key == "enter" && !self.search_focused {
            if let Some(selected_path) = self.current_selected().iter().next().cloned() {
                let found = self
                    .cached_results
                    .iter()
                    .find(|e| e.path == selected_path)
                    .map(|e| (e.is_dir(), e.name.clone(), e.path.clone()));
                if let Some((is_dir, name, entry_path)) = found {
                    self.activate_entry(&entry_path, is_dir, name == "..", cx);
                    return;
                }
            }
        }

        if key == "backspace" && !self.search_focused {
            self.navigate_to_parent(cx);
            return;
        }

        if key == "delete" {
            self.delete_active_selection(cx);
            return;
        }

        if key == "f2" {
            self.begin_rename_selected(cx);
            return;
        }

        // Search input (scoped to the current directory listing)
        if self.search_focused {
            if handle_text_key(
                &mut self.search_input,
                &mut self.search_cursor,
                key,
                modifiers.control,
                modifiers.alt,
            ) {
                self.search_cursor_visible = true;
                self.update_search_results();
                cx.notify();
            }
        } else if self.search_input.is_empty()
            && !modifiers.control
            && !modifiers.alt
            && key != "space"
        {
            // Type-to-search: focus the search bar on the first typed character.
            let mut chars = key.chars();
            if let (Some(ch), None) = (chars.next(), chars.next()) {
                if !ch.is_control() && ch != ' ' {
                    self.search_focused = true;
                    self.search_cursor = 0;
                    self.search_cursor_visible = true;
                    if handle_text_key(
                        &mut self.search_input,
                        &mut self.search_cursor,
                        key,
                        false,
                        false,
                    ) {
                        self.update_search_results();
                        cx.notify();
                    }
                }
            }
        }
    }

    pub(crate) fn on_scroll_wheel(
        &mut self,
        event: &gpui::ScrollWheelEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !event.modifiers.control {
            return;
        }

        let delta_y = match event.delta {
            gpui::ScrollDelta::Lines(point) => point.y,
            gpui::ScrollDelta::Pixels(point) => point.y / px(20.0),
        };

        // Restore the scroll position: the list under the cursor already consumed
        // this wheel event before it bubbled up here.
        self.left_scroll
            .0
            .borrow()
            .base_handle
            .set_offset(self.saved_left_scroll);
        self.left_grid_scroll
            .0
            .borrow()
            .base_handle
            .set_offset(self.saved_left_grid_scroll);
        self.right_scroll
            .0
            .borrow()
            .base_handle
            .set_offset(self.saved_right_scroll);

        if delta_y.abs() > 0.001 {
            let zoom_in = delta_y > 0.0;
            let step = if zoom_in { 0.15 } else { -0.15 };
            let old_view = self.view_mode;
            let old_scale = self.icon_scale;

            match self.view_mode {
                ViewMode::Details => {
                    let (min, max) = (1.0, 1.75);
                    let next = self.icon_scale + step;
                    if zoom_in && next > max + 0.001 {
                        // Con detalles -> cuadrícula
                        self.view_mode = ViewMode::Grid;
                        self.icon_scale = 0.5;
                    } else if !zoom_in && next < min - 0.001 {
                        self.icon_scale = min;
                    } else {
                        self.icon_scale = next.clamp(min, max);
                    }
                }
                ViewMode::Grid => {
                    let (min, max) = (0.5, 2.0);
                    let next = self.icon_scale + step;
                    if !zoom_in && next < min - 0.001 {
                        // Cuadrícula -> con detalles
                        self.view_mode = ViewMode::Details;
                        self.icon_scale = 1.75;
                    } else if zoom_in && next > max + 0.001 {
                        self.icon_scale = max;
                    } else {
                        self.icon_scale = next.clamp(min, max);
                    }
                }
            }

            if self.view_mode != old_view {
                self.save_view_mode();
            }
            if self.view_mode != old_view || (self.icon_scale - old_scale).abs() > 0.001 {
                cx.notify();
            }
        }
        cx.stop_propagation();
    }

    /// Abre el menú contextual "genérico" (sin objetivo) en la posición indicada.
    pub(crate) fn open_context_menu_empty(
        &mut self,
        x: gpui::Pixels,
        y: gpui::Pixels,
        cx: &mut Context<Self>,
    ) {
        self.new_menu_visible = false;
        self.view_menu_visible = false;
        self.sort_menu_visible = false;
        self.sidebar_menu.visible = false;
        self.context_menu.visible = true;
        self.context_menu.x = x;
        self.context_menu.y = y;
        self.context_menu.target_path = None;
        self.context_menu.target_is_dir = false;
        self.context_menu.compress_submenu_open = false;
        self.context_menu.compress_submenu_y = 0.0;
        cx.notify();
    }

    /// Clic derecho sobre el fondo vacío de un panel de archivos: activa ese panel,
    /// limpia su selección (y la vista previa) y abre el menú normal de espacio vacío.
    pub(crate) fn open_empty_context_menu_at(
        &mut self,
        event: &gpui::MouseDownEvent,
        pane: ActivePane,
        cx: &mut Context<Self>,
    ) {
        self.active_pane = pane;
        self.clear_active_selection();
        self.open_context_menu_empty(event.position.x, event.position.y, cx);
    }

    pub(crate) fn on_right_click(
        &mut self,
        event: &gpui::MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Los clics derechos sobre ítems los manejan las filas (y cortan la propagación).
        // El menú de archivos solo se abre dentro del área principal de listados
        // (entre la sidebar y el preview, debajo de la barra superior y arriba de la
        // barra de estado). En el resto (top bar, sidebar vacía, preview, status bar)
        // no se abre nada; la sidebar tiene su propio menú en cada favorito.
        let viewport = window.viewport_size();
        let vw = viewport.width / px(1.);
        let vh = viewport.height / px(1.);
        let x = event.position.x / px(1.);
        let y = event.position.y / px(1.);
        let preview_w = if self.preview_visible {
            self.preview_width + PREVIEW_RESIZE_HANDLE_WIDTH
        } else {
            0.0
        };
        let main_width = vw - 180.0 - preview_w;
        let in_file_area =
            x >= 180.0 && x <= 180.0 + main_width && y >= TOP_CONTENT_OFFSET && y <= vh - 24.0;
        if !in_file_area {
            if self.new_menu_visible || self.view_menu_visible || self.sort_menu_visible {
                self.new_menu_visible = false;
                self.view_menu_visible = false;
                self.sort_menu_visible = false;
                cx.notify();
            }
            return;
        }
        let pane = if self.dual_pane {
            let left_width = ((main_width - 1.0) / 2.0).max(0.0);
            if x < 180.0 + left_width {
                ActivePane::Left
            } else {
                ActivePane::Right
            }
        } else {
            ActivePane::Left
        };
        self.open_empty_context_menu_at(event, pane, cx);
    }
}
