use super::*;

mod file_list;
mod liquid_glass;
mod overlays;
mod preview;
mod recycle_bin;
mod settings;
mod sidebar;
mod top_bar;
mod video_thumbnail;
mod widgets;

impl Render for FinderView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.applied_window_effect != Some(self.window_effect) {
            apply_window_effect(window, self.window_effect);
            self.applied_window_effect = Some(self.window_effect);
        }
        self.saved_left_scroll = self.left_scroll.0.borrow().base_handle.offset();
        self.saved_left_grid_scroll = self.left_grid_scroll.0.borrow().base_handle.offset();
        self.saved_right_scroll = self.right_scroll.0.borrow().base_handle.offset();

        // Release GPU sprite-atlas tiles for images evicted from our caches or
        // replaced previews. Their CPU buffers are freed when the Arcs drop.
        let pending_drop_images = std::mem::take(&mut self.pending_drop_images);
        for image in pending_drop_images {
            let _ = window.drop_image(image);
        }

        let theme = self.theme;
        let total = self.cached_results.len();
        let selected = self.current_selected().len();
        let total_text = total.to_string();
        let count_text = if self.search_input.text.is_empty() {
            tf(Key::ItemsCount, &[&total_text])
        } else {
            tf(Key::ResultsCount, &[&total_text])
        };
        let view_mode = self.view_mode;
        let is_grid = matches!(view_mode, ViewMode::Grid);
        let dual_pane = self.dual_pane;
        let has_clipboard = !matches!(self.operation_mode, OperationMode::None);
        let preview_visible = self.preview_visible;
        let preview_width = self.preview_width;

        let right_breadcrumb_parts: Vec<(String, PathBuf)> = {
            let mut parts = Vec::new();
            let mut acc = PathBuf::new();
            for c in self.right_path.components() {
                acc.push(c);
                parts.push((c.as_os_str().to_string_lossy().to_string(), acc.clone()));
            }
            parts
        };

        // Approximate pane width to compute how many grid cards fit per row.
        let viewport_width = window.viewport_size().width / px(1.);
        let main_width = viewport_width
            - 180.0
            - if preview_visible {
                preview_width + PREVIEW_RESIZE_HANDLE_WIDTH
            } else {
                0.0
            };
        let pane_width = if dual_pane {
            (main_width - 1.0) / 2.0
        } else {
            main_width
        };
        let (grid_card_width, _) = self.grid_card_size();
        let grid_columns = (((pane_width - 8.0) / (grid_card_width + 8.0)).floor() as usize).max(1);
        self.last_grid_columns = grid_columns;

        let liquid_background = self.render_liquid_glass_background(window);

        // Build each section before assembling the tree (each helper borrows `self` in turn).
        let is_settings = self.is_settings_tab();
        let is_recycle_bin = self.is_recycle_bin_tab();
        let is_special_page = is_settings || is_recycle_bin;
        let top_bar = self.render_top_bar(window, cx);
        let special_page = if is_settings {
            Some(self.render_settings_page(window, cx))
        } else if is_recycle_bin {
            Some(self.render_recycle_bin_page(window, cx))
        } else {
            None
        };
        let sidebar = if is_special_page {
            None
        } else {
            Some(self.render_sidebar(cx))
        };
        let left_list = if is_special_page {
            None
        } else {
            Some(self.build_left_list(is_grid, grid_columns, window, cx))
        };
        let right_list = if is_special_page {
            None
        } else {
            Some(self.build_right_list(window, cx))
        };
        let preview_elements = if is_special_page {
            None
        } else {
            Some(self.render_preview_panel(cx))
        };
        let overlays = if is_special_page {
            None
        } else {
            Some(self.render_overlays(window, cx))
        };
        let progress_overlay = self.render_progress_dialog();

        div()
            .relative()
            .size_full()
            .bg(theme.bg_primary)
            .when_some(liquid_background, |this, background| {
                this.child(background)
            })
            .flex()
            .flex_col()
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::on_key_down))
            .on_scroll_wheel(cx.listener(Self::on_scroll_wheel))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .on_mouse_up(gpui::MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_down(gpui::MouseButton::Left, cx.listener(|this, _, window, cx| {
                window.focus(&this.focus_handle);
                this.address_edit = None;
                this.pointer_on_item = false;
                this.pointer_drag = None;
                if this.search_focused {
                    this.search_focused = false;
                    this.search_input.selection_anchor = None;
                    this.search_input.drag_anchor = None;
                    cx.notify();
                }
                this.caret_visible = true;
            }))
            .on_mouse_down(gpui::MouseButton::Right, cx.listener(Self::on_right_click))
            .on_drop::<gpui::ExternalPaths>({
                let view = cx.entity();
                move |paths: &gpui::ExternalPaths, window: &mut Window, cx: &mut App| {
                    let position = window.mouse_position();
                    let viewport = window.viewport_size();
                    let dropped: Vec<PathBuf> = paths.paths().to_vec();
                    let _ = view.update(cx, |this, cx| {
                        this.handle_external_paths_drop(dropped, position, viewport, cx);
                    });
                }
            })
            // ─── Top bar (tabs + navigation/address/search + command bar) ───
            .child(top_bar)
            .when_some(special_page, |this, page| this.child(page))
            .when(!is_special_page, |this| {
                this
            // ─── Main content ─────────────────────────────
            .child(
                div().flex_1().min_h(px(0.)).min_w(px(0.)).flex()
                    .child(sidebar.unwrap())
                    // Left pane
                    .child(
                        div().flex_1().min_w(px(0.)).min_h(px(0.)).flex().flex_col()
                            .on_mouse_down(gpui::MouseButton::Left, cx.listener(|this, _, window, cx| {
                                window.focus(&this.focus_handle);
                                if this.active_pane != ActivePane::Left {
                                    this.active_pane = ActivePane::Left;
                                    cx.notify();
                                }
                            }))
                            .when(!is_grid, |this| this.child(
                                div().flex_shrink_0().h(px(24.)).bg(theme.bg_secondary).border_b_1().border_color(theme.border)
                                    .flex().items_center().px_4()
                                    .child(div().w(px(300.)).text_color(theme.text_secondary).text_xs().child(tr(Key::Name)))
                                    .child(div().w(px(100.)).text_color(theme.text_secondary).text_xs().child(tr(Key::Size)))
                                    .child(div().w(px(150.)).text_color(theme.text_secondary).text_xs().child(tr(Key::Modified)))
                                    .child(div().flex_1().text_color(theme.text_secondary).text_xs().child(tr(Key::Type)))
                            ))
                            .child(
                                div().flex_1().min_h(px(0.)).flex().flex_col()
                                    .on_mouse_down(gpui::MouseButton::Left, cx.listener(|this, event, _, cx| {
                                        this.start_marquee(event, ActivePane::Left, cx);
                                    }))
                                    .on_mouse_down(gpui::MouseButton::Right, cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                                        this.open_empty_context_menu_at(event, ActivePane::Left, cx);
                                        cx.stop_propagation();
                                    }))
                                    .child(left_list.unwrap())
                            )
                    )
                    // Right pane
                    .when(dual_pane, |this| {
                        this.child(div().w(px(1.)).flex_shrink_0().bg(theme.border))
                            .child(
                                div().flex_1().min_w(px(0.)).min_h(px(0.)).flex().flex_col()
                                    .on_mouse_down(gpui::MouseButton::Left, cx.listener(|this, _, window, cx| {
                                        window.focus(&this.focus_handle);
                                        if this.active_pane != ActivePane::Right {
                                            this.active_pane = ActivePane::Right;
                                            cx.notify();
                                        }
                                    }))
                                    // Right pane navigation bar
                                    .child(div().flex_shrink_0().h(px(28.)).bg(theme.bg_primary).border_b_1().border_color(theme.border)
                                        .flex().items_center().px_2().gap_1()
                                        .child(div().text_color(theme.text_secondary).text_xs().id("right-nav-back")
                                            .hover(|s| s.text_color(theme.accent)).cursor_pointer().child("◀")
                                            .on_click(cx.listener(|this, _: &gpui::ClickEvent, _, cx| { this.right_go_back(cx); })))
                                        .child(div().text_color(theme.text_secondary).text_xs().id("right-nav-forward")
                                            .hover(|s| s.text_color(theme.accent)).cursor_pointer().child("▶")
                                            .on_click(cx.listener(|this, _: &gpui::ClickEvent, _, cx| { this.right_go_forward(cx); })))
                                        .child(div().text_color(theme.text_secondary).text_xs().id("right-nav-up")
                                            .hover(|s| s.text_color(theme.accent)).cursor_pointer().child("⬆")
                                            .on_click(cx.listener(|this, _: &gpui::ClickEvent, _, cx| { this.right_go_up(cx); })))
                                        .child(div().w(px(4.)))
                                        .children(right_breadcrumb_parts.iter().enumerate().map(|(i, (name, path))| {
                                            let is_last = i == right_breadcrumb_parts.len() - 1;
                                            let name_clone = name.clone();
                                            let path_clone = path.clone();
                                            div().flex().items_center().gap_1()
                                                .child(div().text_sm().text_color(if is_last { theme.text_primary } else { theme.text_secondary })
                                                    .id(gpui::ElementId::Name(format!("right_breadcrumb_{}", i).into()))
                                                    .hover(|s| s.text_color(theme.accent)).cursor_pointer().child(name_clone)
                                                    .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
                                                        this.right_navigate_to(path_clone.clone(), cx);
                                                    })))
                                                .when(!is_last, |this| this.child(div().text_color(theme.text_secondary).text_xs().child("›")))
                                        })))
                                    .child(div().flex_shrink_0().h(px(24.)).bg(theme.bg_secondary).border_b_1().border_color(theme.border)
                                        .flex().items_center().px_4()
                                        .child(div().flex_1().min_w(px(0.)).text_color(theme.text_secondary).text_xs().child(tr(Key::Name)))
                                        .child(div().w(px(76.)).text_color(theme.text_secondary).text_xs().child(tr(Key::Size)))
                                        .child(div().w(px(100.)).text_color(theme.text_secondary).text_xs().child(tr(Key::Modified)))
                                        .child(div().w(px(64.)).text_color(theme.text_secondary).text_xs().child(tr(Key::Type))))
                                    .child(
                                        div().flex_1().min_h(px(0.)).flex().flex_col()
                                            .on_mouse_down(gpui::MouseButton::Left, cx.listener(|this, event, _, cx| {
                                                this.start_marquee(event, ActivePane::Right, cx);
                                            }))
                                            .on_mouse_down(gpui::MouseButton::Right, cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                                                this.open_empty_context_menu_at(event, ActivePane::Right, cx);
                                                cx.stop_propagation();
                                            }))
                                            .child(right_list.unwrap())
                                    )
                            )
                    })
                    // Preview panel
                    .children(preview_elements.unwrap())
            )
            // ─── Status bar ───────────────────────────────
            .child(
                div().h(px(24.)).bg(theme.bg_secondary).border_t_1().border_color(theme.border)
                    .flex().items_center().px_4().justify_between()
                    .child(div().flex().items_center().gap_3().min_w(px(0.))
                        .child(div().text_color(theme.text_primary).text_xs().flex_shrink_0().child(count_text))
                        .child(div().text_color(theme.text_secondary).text_xs().truncate().child(self.status_text.clone())))
                    .child(div().flex().items_center().gap_4()
                        .child(div().text_color(theme.text_secondary).text_xs()
                            .child(if selected > 0 { tf(Key::SelectedCount, &[&selected.to_string()]) } else { String::new() }))
                        .child(div().text_color(if has_clipboard { theme.accent } else { theme.text_secondary }).text_xs()
                            .child(if has_clipboard { "📋" } else { "" }))
                        .child(div().text_color(if self.search_input.text.is_empty() { theme.text_secondary } else { theme.accent }).text_xs()
                            .child(if self.search_input.text.is_empty() { tr(Key::Ready) } else { tr(Key::Searching) })))
            )
            // ─── Floating overlays (drag feedback, menus, dialogs) ───
            .children(overlays.unwrap())
            })
            // Modal progress popup is rendered above special pages too.
            .when_some(progress_overlay, |this, overlay| this.child(overlay))
    }
}
