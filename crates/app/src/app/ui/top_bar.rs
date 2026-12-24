use super::super::*;
use super::widgets::*;
use std::cell::RefCell;
use std::rc::Rc;

impl FinderView {
    /// Explorer-style top bar: tab strip (serves as custom title bar), navigation/address/search
    /// row and the command bar.
    fn render_tab_strip(&mut self, is_maximized: bool, cx: &mut Context<Self>) -> gpui::Div {
        let theme = &self.theme;
        let tab_titles: Vec<SharedString> = self.tabs.iter().map(|t| t.title.clone()).collect();
        let tab_icons: Vec<&'static str> = self
            .tabs
            .iter()
            .map(|tab| match tab.location {
                Location::Settings => "\u{E713}",
                Location::RecycleBin => "\u{E74D}",
                _ => "",
            })
            .collect();
        let active_tab = self.active_tab;

        div()
            .h(px(TOP_TAB_HEIGHT))
            .flex_shrink_0()
            .bg(theme.tab_bar_bg)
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
                        theme.top_bar_bg
                    } else {
                        gpui::rgba(0x00000000)
                    })
                    .when(is_active, |this| {
                        this.border_t_1()
                            .border_l_1()
                            .border_r_1()
                            .border_color(theme.chrome_border)
                    })
                    .when(!is_active, |this| this.hover(|s| s.bg(theme.hover_bg)))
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
                                theme.chrome_text
                            } else {
                                theme.chrome_text_dim
                            })
                            .child(if !tab_icons[i].is_empty() {
                                tab_icons[i]
                            } else if is_active {
                                "\u{E838}"
                            } else {
                                "\u{E8B7}"
                            }),
                    )
                    .child(
                        div()
                            .max_w(px(170.))
                            .truncate()
                            .text_size(px(12.))
                            .text_color(if is_active {
                                theme.chrome_text
                            } else {
                                theme.chrome_text_dim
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
                            .text_color(theme.chrome_text_dim)
                            .hover(|s| s.bg(theme.active_bg).text_color(theme.chrome_text))
                            .cursor_pointer()
                            .child("\u{E711}")
                            .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
                                this.close_tab(i, cx);
                                cx.stop_propagation();
                            })),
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
                    .text_color(theme.chrome_text_dim)
                    .hover(|s| s.bg(theme.hover_bg).text_color(theme.chrome_text))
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
                        theme,
                        cx,
                    ))
                    .child(x_caption_button(
                        "win-max",
                        if is_maximized { "\u{E923}" } else { "\u{E922}" },
                        false,
                        CaptionAction::ToggleMaximize,
                        theme,
                        cx,
                    ))
                    .child(x_caption_button(
                        "win-close",
                        "\u{E8BB}",
                        true,
                        CaptionAction::Close,
                        theme,
                        cx,
                    )),
            )
    }

    pub(crate) fn render_top_bar(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        if self.is_settings_tab() || self.is_recycle_bin_tab() {
            self.breadcrumb_drop_zones = Rc::new(RefCell::new(Vec::new()));
            let is_maximized = window.is_maximized();
            return div()
                .flex()
                .flex_col()
                .flex_shrink_0()
                .child(self.render_tab_strip(is_maximized, cx));
        }
        let is_maximized = window.is_maximized();
        let tab_strip = self.render_tab_strip(is_maximized, cx);
        let caret_visible = self.caret_visible;
        let theme = &self.theme;
        let viewport_width = window.viewport_size().width / px(1.);
        let address_fallback = (viewport_width - 520.0).max(80.0);
        let address_editing = self.address_edit.is_some();
        let address_focused = !self.has_modal_input();
        let address_editor = self.address_edit.as_ref().map(|edit| {
            render_text_input_content(
                edit,
                InputKind::Address,
                address_focused,
                caret_visible,
                tr(Key::TypePathPlaceholder),
                theme.chrome_text,
                theme.chrome_text_dim,
                theme.field_bg,
                address_fallback,
                theme,
                window,
                cx,
            )
        });
        let search_focused = self.search_focused && !self.has_primary_input();
        let search_empty = self.search_input.text.is_empty();
        let search_placeholder = tf(Key::SearchPlaceholder, &[&self.active_tab().title]);
        let search_editor = render_text_input_content(
            &self.search_input,
            InputKind::Search,
            search_focused,
            caret_visible,
            &search_placeholder,
            theme.chrome_text,
            theme.chrome_text_dim,
            theme.field_bg,
            190.0,
            theme,
            window,
            cx,
        );

        let can_go_back = self.active_tab().history_index > 0;
        let can_go_forward = self.active_tab().history_index + 1 < self.active_tab().history.len();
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
            Location::Settings | Location::RecycleBin => false,
        };
        let breadcrumb_parts = build_breadcrumb_parts(&self.current_location());
        let drop_zone_count = if address_editing {
            0
        } else {
            breadcrumb_parts.len()
        };
        let drop_zones: Rc<RefCell<Vec<Option<BreadcrumbDropZone>>>> =
            Rc::new(RefCell::new(vec![None; drop_zone_count]));
        self.breadcrumb_drop_zones = Rc::clone(&drop_zones);
        let breadcrumb_drop_hover = self
            .file_drag
            .as_ref()
            .filter(|drag| drag.dragging)
            .and_then(|drag| drag.hover.clone());

        div()
            .flex()
            .flex_col()
            .flex_shrink_0() // ─── Explorer-style top bar: tabs ─────────────
            .child(tab_strip)
            // ─── Explorer-style top bar: navigation + address + search ───
            .child(
                div()
                    .h(px(TOP_NAV_HEIGHT))
                    .flex_shrink_0()
                    .bg(theme.top_bar_bg)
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
                            .bg(theme.field_bg)
                            .border_1()
                            .border_color(if address_editing {
                                theme.accent
                            } else {
                                theme.chrome_border
                            })
                            .hover(|s| s.bg(theme.field_hover))
                            .flex()
                            .items_center()
                            .px(px(8.))
                            .cursor_text()
                            .on_mouse_down(
                                gpui::MouseButton::Left,
                                cx.listener(|this, event: &gpui::MouseDownEvent, window, cx| {
                                    this.input_mouse_down(InputKind::Address, event, window, cx);
                                }),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .font_family(X_ICON_FONT)
                                    .text_size(px(14.))
                                    .text_color(theme.chrome_text_dim)
                                    .mr(px(4.))
                                    .child("\u{E7F4}"),
                            )
                            .when_some(address_editor, |this, editor| {
                                this.child(editor).child(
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
                                        .text_color(theme.chrome_text_dim)
                                        .hover(|s| {
                                            s.bg(theme.hover_bg).text_color(theme.chrome_text)
                                        })
                                        .cursor_pointer()
                                        .child("\u{E711}")
                                        .on_mouse_down(
                                            gpui::MouseButton::Left,
                                            cx.listener(|this, _, _, cx| {
                                                this.address_edit = None;
                                                this.caret_visible = true;
                                                cx.notify();
                                                cx.stop_propagation();
                                            }),
                                        ),
                                )
                            })
                            .when(!address_editing, |this| {
                                this.children(breadcrumb_parts.iter().enumerate().map(
                                    |(i, part)| {
                                        let is_last = i == breadcrumb_parts.len() - 1;
                                        let label = part.label.clone();
                                        let target = part.target.clone();
                                        let zone_target = part.target.clone();
                                        let zone_label = part.label.clone();
                                        let zones_for_crumb = Rc::clone(&drop_zones);
                                        let is_drop_hover =
                                            match (&breadcrumb_drop_hover, &part.target) {
                                                (
                                                    Some(DropDestination::Breadcrumb {
                                                        folder: DropFolder::Local(folder),
                                                        ..
                                                    }),
                                                    Location::Fs(path),
                                                ) => folder == path,
                                                (
                                                    Some(DropDestination::Breadcrumb {
                                                        folder: DropFolder::Shell { pidl, .. },
                                                        ..
                                                    }),
                                                    Location::Shell { crumbs },
                                                ) => crumbs
                                                    .last()
                                                    .is_some_and(|crumb| &crumb.pidl == pidl),
                                                _ => false,
                                            };
                                        div()
                                            .flex_shrink_0()
                                            .flex()
                                            .items_center()
                                            .child(
                                                div()
                                                    .relative()
                                                    .id(gpui::ElementId::Name(
                                                        format!("breadcrumb_{}", i).into(),
                                                    ))
                                                    .px(px(5.))
                                                    .py(px(2.))
                                                    .rounded(px(3.))
                                                    .text_size(px(12.))
                                                    .text_color(if is_last {
                                                        theme.chrome_text
                                                    } else {
                                                        theme.chrome_text_dim
                                                    })
                                                    .hover(|s| s.bg(theme.hover_bg))
                                                    .when(is_drop_hover, |this| {
                                                        this.bg(theme.selection_bg)
                                                            .text_color(theme.accent_bright)
                                                    })
                                                    .when(is_last, |this| this.cursor_text())
                                                    .when(!is_last, |this| this.cursor_pointer())
                                                    .on_mouse_down(
                                                        gpui::MouseButton::Left,
                                                        cx.listener(
                                                            move |this,
                                                                  _: &gpui::MouseDownEvent,
                                                                  window,
                                                                  cx| {
                                                                window.focus(&this.focus_handle);
                                                                cx.stop_propagation();
                                                                if is_last {
                                                                    this.begin_address_edit(cx);
                                                                } else {
                                                                    this.navigate_to_location(
                                                                        target.clone(),
                                                                        cx,
                                                                    );
                                                                }
                                                            },
                                                        ),
                                                    )
                                                    .child(label)
                                                    .child(
                                                        gpui::canvas(
                                                            move |bounds, _window, _cx| {
                                                                if let Some(slot) = zones_for_crumb
                                                                    .borrow_mut()
                                                                    .get_mut(i)
                                                                {
                                                                    *slot =
                                                                        Some(BreadcrumbDropZone {
                                                                            target: zone_target
                                                                                .clone(),
                                                                            label: zone_label
                                                                                .clone(),
                                                                            bounds,
                                                                        });
                                                                }
                                                            },
                                                            |_bounds, _state, _window, _cx| {},
                                                        )
                                                        .absolute()
                                                        .top_0()
                                                        .left_0()
                                                        .w_full()
                                                        .h_full(),
                                                    ),
                                            )
                                            .when(!is_last, |this| {
                                                this.child(
                                                    div()
                                                        .px(px(1.))
                                                        .text_size(px(12.))
                                                        .text_color(theme.chrome_text_dim)
                                                        .child("\u{203A}"),
                                                )
                                            })
                                    },
                                ))
                            }),
                    )
                    .child(
                        div()
                            .id("search-input")
                            .w(px(250.))
                            .flex_shrink_0()
                            .h(px(32.))
                            .rounded(px(5.))
                            .bg(theme.field_bg)
                            .border_1()
                            .border_color(if search_focused {
                                theme.accent
                            } else {
                                theme.chrome_border
                            })
                            .hover(|s| s.bg(theme.field_hover))
                            .flex()
                            .items_center()
                            .pl(px(10.))
                            .pr(px(6.))
                            .gap(px(4.))
                            .on_mouse_down(
                                gpui::MouseButton::Left,
                                cx.listener(|this, event: &gpui::MouseDownEvent, window, cx| {
                                    this.input_mouse_down(InputKind::Search, event, window, cx);
                                }),
                            )
                            .child(search_editor)
                            .when(!search_empty, |this| {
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
                                        .text_color(theme.chrome_text_dim)
                                        .hover(|s| {
                                            s.bg(theme.hover_bg).text_color(theme.chrome_text)
                                        })
                                        .cursor_pointer()
                                        .child("\u{E711}")
                                        .on_click(cx.listener(
                                            |this, _: &gpui::ClickEvent, _, cx| {
                                                this.clear_search();
                                                this.search_focused = true;
                                                this.caret_visible = true;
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
                                    .text_color(theme.chrome_text_dim)
                                    .child("\u{E721}"),
                            ),
                    ),
            )
            // ─── Explorer-style top bar: command bar ──────
            .child(
                div()
                    .h(px(TOP_TOOLBAR_HEIGHT))
                    .flex_shrink_0()
                    .bg(theme.top_bar_bg)
                    .border_b_1()
                    .border_color(theme.chrome_border)
                    .flex()
                    .items_center()
                    .pl(px(8.))
                    .pr(px(8.))
                    .font_family(X_UI_FONT)
                    .child(x_labeled_button(
                        "new-btn",
                        "\u{E710}",
                        tr(Key::New),
                        "\u{E70D}",
                        84.0,
                        can_create,
                        new_menu_visible,
                        theme,
                        ToolbarAction::ToggleNewMenu,
                        cx,
                    ))
                    .child(x_toolbar_sep(theme))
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
                    .child(x_toolbar_sep(theme))
                    .child(x_labeled_button(
                        "cmd-sort",
                        "\u{E8CB}",
                        tr(Key::Sort),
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
                        tr(Key::View),
                        "\u{E70D}",
                        84.0,
                        true,
                        view_menu_visible,
                        theme,
                        ToolbarAction::ToggleViewMenu,
                        cx,
                    ))
                    .child(x_toolbar_sep(theme))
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
                    .child(x_toolbar_sep(theme))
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
                                theme.active_bg
                            } else {
                                gpui::rgba(0x00000000)
                            })
                            .hover(|s| s.bg(theme.hover_bg))
                            .text_size(px(16.))
                            .text_color(if dual_pane {
                                theme.accent
                            } else {
                                theme.chrome_text_dim
                            })
                            .child("◫")
                            .on_click(cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                                this.execute_toolbar_action(ToolbarAction::ToggleDualPane, cx);
                            })),
                    ),
            )
    }
}
