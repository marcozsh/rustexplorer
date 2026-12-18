use super::super::*;
use super::widgets::*;

impl FinderView {
    /// Explorer-style top bar: tab strip (serves as custom title bar), navigation/address/search
    /// row and the command bar.
    pub(crate) fn render_top_bar(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let address_caret_visible = self.address_caret_visible;
        let viewport_width = window.viewport_size().width / px(1.);
        let address_visible_width = address_visible_width(viewport_width);
        let mut address_total_width = 0.0_f32;
        if let Some(edit) = self.address_edit.as_mut() {
            edit.clamp();
            if !edit.text.is_empty() {
                let layout = address_text_layout(window, &edit.text);
                address_total_width = layout.width / px(1.);
                let cursor_x = layout.x_for_index(edit.cursor) / px(1.);
                let full_selection = edit.selection_range() == Some((0, edit.text.len()));
                if full_selection {
                    edit.scroll_offset = 0.0;
                } else {
                    let margin = 14.0_f32;
                    let usable = (address_visible_width - 8.0).max(30.0);
                    if cursor_x < edit.scroll_offset + margin {
                        edit.scroll_offset = (cursor_x - margin).max(0.0);
                    } else if cursor_x > edit.scroll_offset + usable - margin {
                        edit.scroll_offset = cursor_x - usable + margin;
                    }
                    let max_offset = (address_total_width - usable).max(0.0);
                    edit.scroll_offset = edit.scroll_offset.clamp(0.0, max_offset);
                }
            } else {
                edit.scroll_offset = 0.0;
            }
        }
        let theme = &self.theme;
        let is_maximized = window.is_maximized();
        let search_cursor = clamp_char_boundary(&self.search_input, self.search_cursor);
        let search_before = self.search_input[..search_cursor].replace(' ', "\u{00A0}");
        let search_after = self.search_input[search_cursor..].replace(' ', "\u{00A0}");
        let search_caret_visible = self.search_cursor_visible;
        let search_focused = self.search_focused;
        let address_edit_state = self.address_edit.clone();

        let tab_titles: Vec<SharedString> = self.tabs.iter().map(|t| t.title.clone()).collect();
        let active_tab = self.active_tab;
        let can_go_back = self.active_tab().history_index > 0;
        let can_go_forward = self.active_tab().history_index + 1 < self.active_tab().history.len();
        let search_placeholder = format!("Search {}", self.active_tab().title);
        let new_menu_visible = self.new_menu_visible;
        let view_menu_visible = self.view_menu_visible;
        let sort_menu_visible = self.sort_menu_visible;
        let dual_pane = self.dual_pane;
        let preview_visible = self.preview_visible;
        let has_clipboard = !matches!(self.operation_mode, OperationMode::None);

        // Enabled/disabled state for the Explorer-style command bar.
        let active_right = dual_pane && self.active_pane == ActivePane::Right;
        let in_zip_location = self.in_zip().is_some();
        let has_any_selection = !self.get_selected_paths().is_empty();
        let can_edit_here = active_right || !in_zip_location;
        let can_clipboard_sel = has_any_selection && can_edit_here;
        let can_paste = has_clipboard && can_edit_here;
        let can_rename_sel = !active_right && has_any_selection && !in_zip_location;
        let can_delete_sel = has_any_selection && can_edit_here;
        let can_create = !in_zip_location;
        let can_go_up = match self.current_location() {
            Location::Fs(path) => path.parent().is_some(),
            Location::Zip { archive, inner_dir } => {
                !inner_dir.is_empty() || archive.parent().is_some()
            }
            Location::Shell { crumbs } => crumbs.len() > 1,
        };
        let breadcrumb_parts = build_breadcrumbs(&self.current_location());

        div()
            .flex()
            .flex_col()
            .flex_shrink_0() // ─── Explorer-style top bar: tabs ─────────────
            .child(
                div()
                    .h(px(TOP_TAB_HEIGHT))
                    .flex_shrink_0()
                    .bg(x_tab_bar_bg())
                    .flex()
                    .items_end()
                    .pl(px(8.))
                    .gap(px(2.))
                    .font_family(X_UI_FONT)
                    .children(tab_titles.iter().enumerate().map(|(i, title)| {
                        let is_active = i == active_tab;
                        div()
                            .id(gpui::ElementId::Name(format!("tab_{}", i).into()))
                            .h(px(32.))
                            .px(px(10.))
                            .rounded_t(px(8.))
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .cursor_pointer()
                            .bg(if is_active {
                                x_top_bar_bg()
                            } else {
                                gpui::rgba(0x00000000)
                            })
                            .when(is_active, |this| {
                                this.border_t_1()
                                    .border_l_1()
                                    .border_r_1()
                                    .border_color(x_border_color())
                            })
                            .when(!is_active, |this| this.hover(|s| s.bg(x_hover_bg())))
                            .on_mouse_down(
                                gpui::MouseButton::Middle,
                                cx.listener(move |this, _: &gpui::MouseDownEvent, _, cx| {
                                    if this.tabs.len() > 1 {
                                        this.close_tab(i, cx);
                                    }
                                    cx.stop_propagation();
                                }),
                            )
                            .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
                                this.switch_tab(i, cx);
                            }))
                            .child(
                                div()
                                    .font_family(X_ICON_FONT)
                                    .text_size(px(14.))
                                    .text_color(if is_active {
                                        x_text_color()
                                    } else {
                                        x_text_dim()
                                    })
                                    .child(if is_active { "\u{E838}" } else { "\u{E8B7}" }),
                            )
                            .child(
                                div()
                                    .max_w(px(170.))
                                    .truncate()
                                    .text_size(px(12.))
                                    .text_color(if is_active {
                                        x_text_color()
                                    } else {
                                        x_text_dim()
                                    })
                                    .child(title.clone()),
                            )
                            .child(
                                div()
                                    .id(gpui::ElementId::Name(format!("tab_close_{}", i).into()))
                                    .w(px(20.))
                                    .h(px(20.))
                                    .rounded(px(4.))
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .font_family(X_ICON_FONT)
                                    .text_size(px(9.))
                                    .text_color(x_text_dim())
                                    .hover(|s| s.bg(x_active_bg()).text_color(x_text_color()))
                                    .cursor_pointer()
                                    .child("\u{E711}")
                                    .on_click(cx.listener(
                                        move |this, _: &gpui::ClickEvent, _, cx| {
                                            this.close_tab(i, cx);
                                            cx.stop_propagation();
                                        },
                                    )),
                            )
                    }))
                    .child(
                        div()
                            .id("new-tab")
                            .w(px(28.))
                            .h(px(28.))
                            .mb(px(2.))
                            .ml(px(2.))
                            .rounded(px(5.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .font_family(X_ICON_FONT)
                            .text_size(px(13.))
                            .text_color(x_text_dim())
                            .hover(|s| s.bg(x_hover_bg()).text_color(x_text_color()))
                            .cursor_pointer()
                            .child("\u{E710}")
                            .on_click(cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                                this.new_tab(cx);
                            })),
                    )
                    .child(div().id("titlebar-drag").flex_1().h_full().on_mouse_down(
                        gpui::MouseButton::Left,
                        cx.listener(|this, event: &gpui::MouseDownEvent, _window, cx| {
                            if event.click_count >= 2 {
                                perform_caption_action(CaptionAction::ToggleMaximize);
                            } else {
                                this.window_drag = begin_window_drag();
                            }
                            cx.stop_propagation();
                        }),
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .h_full()
                            .child(x_caption_button(
                                "win-min",
                                "\u{E921}",
                                false,
                                CaptionAction::Minimize,
                                cx,
                            ))
                            .child(x_caption_button(
                                "win-max",
                                if is_maximized { "\u{E923}" } else { "\u{E922}" },
                                false,
                                CaptionAction::ToggleMaximize,
                                cx,
                            ))
                            .child(x_caption_button(
                                "win-close",
                                "\u{E8BB}",
                                true,
                                CaptionAction::Close,
                                cx,
                            )),
                    ),
            )
            // ─── Explorer-style top bar: navigation + address + search ───
            .child(
                div()
                    .h(px(TOP_NAV_HEIGHT))
                    .flex_shrink_0()
                    .bg(x_top_bar_bg())
                    .flex()
                    .items_center()
                    .pl(px(6.))
                    .pr(px(8.))
                    .gap(px(4.))
                    .font_family(X_UI_FONT)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(1.))
                            .child(x_icon_button(
                                "nav-back",
                                "\u{E72B}",
                                can_go_back,
                                false,
                                theme,
                                ToolbarAction::Back,
                                cx,
                            ))
                            .child(x_icon_button(
                                "nav-forward",
                                "\u{E72A}",
                                can_go_forward,
                                false,
                                theme,
                                ToolbarAction::Forward,
                                cx,
                            ))
                            .child(x_icon_button(
                                "nav-up",
                                "\u{E74A}",
                                can_go_up,
                                false,
                                theme,
                                ToolbarAction::Up,
                                cx,
                            ))
                            .child(x_icon_button(
                                "nav-refresh",
                                "\u{E72C}",
                                true,
                                false,
                                theme,
                                ToolbarAction::Refresh,
                                cx,
                            ))
                            .child(div().w(px(4.))),
                    )
                    .child(
                        div()
                            .id("address-bar")
                            .flex_1()
                            .min_w(px(0.))
                            .h(px(32.))
                            .rounded(px(5.))
                            .overflow_hidden()
                            .bg(x_field_bg())
                            .border_1()
                            .border_color(if address_edit_state.is_some() {
                                theme.accent
                            } else {
                                x_border_color()
                            })
                            .hover(|s| s.bg(x_field_hover()))
                            .flex()
                            .items_center()
                            .px(px(8.))
                            .cursor_text()
                            .on_mouse_down(
                                gpui::MouseButton::Left,
                                cx.listener(|this, event: &gpui::MouseDownEvent, window, cx| {
                                    window.focus(&this.focus_handle);
                                    let x = event.position.x / px(1.);
                                    this.address_mouse_down(
                                        x,
                                        event.modifiers.shift,
                                        event.click_count,
                                        window,
                                        cx,
                                    );
                                    cx.stop_propagation();
                                }),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .font_family(X_ICON_FONT)
                                    .text_size(px(14.))
                                    .text_color(x_text_dim())
                                    .mr(px(4.))
                                    .child("\u{E7F4}"),
                            )
                            .when(address_edit_state.is_some(), |this| {
                                let edit = address_edit_state.clone().unwrap();
                                let mut segments: Vec<gpui::AnyElement> = Vec::new();
                                let caret = |visible: bool| -> gpui::AnyElement {
                                    div()
                                        .w(px(2.))
                                        .h(px(16.))
                                        .flex_shrink_0()
                                        .rounded(px(1.))
                                        .bg(theme.accent)
                                        .opacity(if visible { 1.0 } else { 0.0 })
                                        .into_any_element()
                                };
                                if edit.text.is_empty() {
                                    segments.push(caret(address_caret_visible));
                                    segments.push(
                                        div()
                                            .flex_shrink_0()
                                            .whitespace_nowrap()
                                            .text_color(x_text_dim())
                                            .child("Type a path...")
                                            .into_any_element(),
                                    );
                                } else {
                                    let len = edit.text.len();
                                    let selection = edit.selection_range();
                                    let mut stops = vec![0usize, len];
                                    if let Some((start, end)) = selection {
                                        stops.push(start);
                                        stops.push(end);
                                    } else {
                                        stops.push(edit.cursor);
                                    }
                                    stops.retain(|&index| {
                                        index <= len && edit.text.is_char_boundary(index)
                                    });
                                    stops.sort_unstable();
                                    stops.dedup();
                                    let mut caret_drawn = false;
                                    for pair in stops.windows(2) {
                                        let (start, end) = (pair[0], pair[1]);
                                        if selection.is_none()
                                            && edit.cursor == start
                                            && !caret_drawn
                                        {
                                            segments.push(caret(address_caret_visible));
                                            caret_drawn = true;
                                        }
                                        if end > start {
                                            let is_selected = selection
                                                .is_some_and(|(s, e)| start >= s && end <= e);
                                            let mut span = div()
                                                .flex_shrink_0()
                                                .whitespace_nowrap()
                                                .child(edit.text[start..end].to_string());
                                            if is_selected {
                                                span = span
                                                    .bg(theme.accent)
                                                    .text_color(gpui::white())
                                                    .rounded(px(2.));
                                            } else {
                                                span = span.text_color(x_text_color());
                                            }
                                            segments.push(span.into_any_element());
                                        }
                                    }
                                    if selection.is_none() && !caret_drawn && edit.cursor == len {
                                        segments.push(caret(address_caret_visible));
                                    }
                                }
                                let clipped_left = edit.scroll_offset > 0.5;
                                let clipped_right = address_total_width
                                    > edit.scroll_offset + address_visible_width - 1.0;
                                this.child(
                                    div()
                                        .relative()
                                        .flex()
                                        .items_center()
                                        .flex_1()
                                        .min_w(px(0.))
                                        .h_full()
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .text_size(px(12.))
                                        .font_family(X_UI_FONT)
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .flex_shrink_0()
                                                .h_full()
                                                .ml(px(-edit.scroll_offset))
                                                .children(segments),
                                        )
                                        .when(clipped_left, |this| {
                                            this.child(
                                                div()
                                                    .absolute()
                                                    .left(px(0.))
                                                    .top(px(0.))
                                                    .h_full()
                                                    .flex()
                                                    .items_center()
                                                    .px(px(2.))
                                                    .bg(x_field_bg())
                                                    .text_color(x_text_dim())
                                                    .child("\u{2026}"),
                                            )
                                        })
                                        .when(clipped_right, |this| {
                                            this.child(
                                                div()
                                                    .absolute()
                                                    .right(px(0.))
                                                    .top(px(0.))
                                                    .h_full()
                                                    .flex()
                                                    .items_center()
                                                    .px(px(2.))
                                                    .bg(x_field_bg())
                                                    .text_color(x_text_dim())
                                                    .child("\u{2026}"),
                                            )
                                        }),
                                )
                                .child(
                                    div()
                                        .id("address-cancel")
                                        .w(px(20.))
                                        .h(px(20.))
                                        .rounded(px(4.))
                                        .flex_shrink_0()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .font_family(X_ICON_FONT)
                                        .text_size(px(9.))
                                        .text_color(x_text_dim())
                                        .hover(|s| s.bg(x_hover_bg()).text_color(x_text_color()))
                                        .cursor_pointer()
                                        .child("\u{E711}")
                                        .on_mouse_down(
                                            gpui::MouseButton::Left,
                                            cx.listener(|this, _, _, cx| {
                                                this.address_edit = None;
                                                cx.notify();
                                                cx.stop_propagation();
                                            }),
                                        ),
                                )
                            })
                            .when(address_edit_state.is_none(), |this| {
                                this.children(breadcrumb_parts.iter().enumerate().map(
                                    |(i, name)| {
                                        let is_last = i == breadcrumb_parts.len() - 1;
                                        let name_clone = name.clone();
                                        div()
                                            .flex_shrink_0()
                                            .flex()
                                            .items_center()
                                            .child(
                                                div()
                                                    .id(gpui::ElementId::Name(
                                                        format!("breadcrumb_{}", i).into(),
                                                    ))
                                                    .px(px(5.))
                                                    .py(px(2.))
                                                    .rounded(px(3.))
                                                    .text_size(px(12.))
                                                    .text_color(if is_last {
                                                        x_text_color()
                                                    } else {
                                                        x_text_dim()
                                                    })
                                                    .child(name_clone),
                                            )
                                            .when(!is_last, |this| {
                                                this.child(
                                                    div()
                                                        .px(px(1.))
                                                        .text_size(px(12.))
                                                        .text_color(x_text_dim())
                                                        .child("\u{203A}"),
                                                )
                                            })
                                    },
                                ))
                            }),
                    )
                    .child(
                        div()
                            .w(px(250.))
                            .flex_shrink_0()
                            .h(px(32.))
                            .rounded(px(5.))
                            .bg(x_field_bg())
                            .border_1()
                            .border_color(if search_focused {
                                theme.accent
                            } else {
                                x_border_color()
                            })
                            .hover(|s| s.bg(x_field_hover()))
                            .flex()
                            .items_center()
                            .pl(px(10.))
                            .pr(px(6.))
                            .gap(px(4.))
                            .child(
                                div()
                                    .id("search-input")
                                    .flex_1()
                                    .min_w(px(0.))
                                    .h_full()
                                    .flex()
                                    .items_center()
                                    .whitespace_nowrap()
                                    .overflow_hidden()
                                    .font_family(X_UI_FONT)
                                    .text_size(px(12.))
                                    .text_color(if self.search_input.is_empty() {
                                        x_text_dim()
                                    } else {
                                        x_text_color()
                                    })
                                    .on_mouse_down(
                                        gpui::MouseButton::Left,
                                        cx.listener(|this, _, window, cx| {
                                            window.focus(&this.focus_handle);
                                            this.address_edit = None;
                                            this.search_focused = true;
                                            this.search_cursor = this.search_input.len();
                                            this.search_cursor_visible = true;
                                            cx.notify();
                                            cx.stop_propagation();
                                        }),
                                    )
                                    .when(self.search_input.is_empty(), |this| {
                                        this.when(search_focused, |el| {
                                            el.child(search_caret(theme, search_caret_visible))
                                        })
                                        .child(
                                            div()
                                                .min_w(px(0.))
                                                .truncate()
                                                .child(search_placeholder.clone()),
                                        )
                                    })
                                    .when(!self.search_input.is_empty(), |this| {
                                        this.when(!search_before.is_empty(), |el| {
                                            el.child(search_before.clone())
                                        })
                                        .when(search_focused, |el| {
                                            el.child(search_caret(theme, search_caret_visible))
                                        })
                                        .when(!search_after.is_empty(), |el| {
                                            el.child(search_after.clone())
                                        })
                                    }),
                            )
                            .when(!self.search_input.is_empty(), |this| {
                                this.child(
                                    div()
                                        .id("clear-search")
                                        .w(px(20.))
                                        .h(px(20.))
                                        .rounded(px(4.))
                                        .flex_shrink_0()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .font_family(X_ICON_FONT)
                                        .text_size(px(9.))
                                        .text_color(x_text_dim())
                                        .hover(|s| s.bg(x_hover_bg()).text_color(x_text_color()))
                                        .cursor_pointer()
                                        .child("\u{E711}")
                                        .on_click(cx.listener(
                                            |this, _: &gpui::ClickEvent, _, cx| {
                                                this.clear_search();
                                                this.search_focused = true;
                                                cx.notify();
                                            },
                                        )),
                                )
                            })
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .font_family(X_ICON_FONT)
                                    .text_size(px(14.))
                                    .text_color(x_text_dim())
                                    .child("\u{E721}"),
                            ),
                    ),
            )
            // ─── Explorer-style top bar: command bar ──────
            .child(
                div()
                    .h(px(TOP_TOOLBAR_HEIGHT))
                    .flex_shrink_0()
                    .bg(x_top_bar_bg())
                    .border_b_1()
                    .border_color(x_border_color())
                    .flex()
                    .items_center()
                    .pl(px(8.))
                    .pr(px(8.))
                    .font_family(X_UI_FONT)
                    .child(x_labeled_button(
                        "new-btn",
                        "\u{E710}",
                        "New",
                        "\u{E70D}",
                        84.0,
                        can_create,
                        new_menu_visible,
                        theme,
                        ToolbarAction::ToggleNewMenu,
                        cx,
                    ))
                    .child(x_toolbar_sep())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(2.))
                            .child(x_icon_button(
                                "cmd-cut",
                                "\u{E8C6}",
                                can_clipboard_sel,
                                false,
                                theme,
                                ToolbarAction::Cut,
                                cx,
                            ))
                            .child(x_icon_button(
                                "cmd-copy",
                                "\u{E8C8}",
                                can_clipboard_sel,
                                false,
                                theme,
                                ToolbarAction::Copy,
                                cx,
                            ))
                            .child(x_icon_button(
                                "cmd-paste",
                                "\u{E77F}",
                                can_paste,
                                false,
                                theme,
                                ToolbarAction::Paste,
                                cx,
                            ))
                            .child(x_icon_button(
                                "cmd-rename",
                                "\u{E70F}",
                                can_rename_sel,
                                false,
                                theme,
                                ToolbarAction::Rename,
                                cx,
                            ))
                            .child(x_icon_button(
                                "cmd-delete",
                                "\u{E74D}",
                                can_delete_sel,
                                false,
                                theme,
                                ToolbarAction::Delete,
                                cx,
                            )),
                    )
                    .child(x_toolbar_sep())
                    .child(x_labeled_button(
                        "cmd-sort",
                        "\u{E8CB}",
                        "Sort",
                        "\u{E70D}",
                        84.0,
                        true,
                        sort_menu_visible,
                        theme,
                        ToolbarAction::ToggleSortMenu,
                        cx,
                    ))
                    .child(div().w(px(4.)))
                    .child(x_labeled_button(
                        "cmd-view",
                        "\u{E8A9}",
                        "View",
                        "\u{E70D}",
                        84.0,
                        true,
                        view_menu_visible,
                        theme,
                        ToolbarAction::ToggleViewMenu,
                        cx,
                    ))
                    .child(x_toolbar_sep())
                    .child(x_icon_button(
                        "select-all",
                        "\u{E8B3}",
                        true,
                        false,
                        theme,
                        ToolbarAction::SelectAll,
                        cx,
                    ))
                    .child(div().flex_1())
                    .child(x_icon_button(
                        "undo-btn",
                        "\u{E7A7}",
                        true,
                        false,
                        theme,
                        ToolbarAction::Undo,
                        cx,
                    ))
                    .child(x_icon_button(
                        "redo-btn",
                        "\u{E7A6}",
                        true,
                        false,
                        theme,
                        ToolbarAction::Redo,
                        cx,
                    ))
                    .child(x_toolbar_sep())
                    .child(x_icon_button(
                        "cmd-preview",
                        "\u{E890}",
                        true,
                        preview_visible,
                        theme,
                        ToolbarAction::TogglePreview,
                        cx,
                    ))
                    .child(div().w(px(2.)))
                    .child(
                        div()
                            .id("dual-pane-toggle")
                            .w(px(32.))
                            .h(px(32.))
                            .rounded(px(5.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .bg(if dual_pane {
                                x_active_bg()
                            } else {
                                gpui::rgba(0x00000000)
                            })
                            .hover(|s| s.bg(x_hover_bg()))
                            .text_size(px(16.))
                            .text_color(if dual_pane {
                                theme.accent
                            } else {
                                x_text_dim()
                            })
                            .child("◫")
                            .on_click(cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                                this.execute_toolbar_action(ToolbarAction::ToggleDualPane, cx);
                            })),
                    ),
            )
    }
}
