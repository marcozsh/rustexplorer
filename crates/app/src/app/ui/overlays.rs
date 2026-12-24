use super::super::*;
use super::widgets::*;

impl FinderView {
    /// Drag feedback overlays: marquee rectangle, folder drag ghost and sidebar insertion line.
    pub(crate) fn render_drag_overlays(&mut self, window: &Window) -> Vec<gpui::AnyElement> {
        let theme = &self.theme;
        let mut out: Vec<gpui::AnyElement> = Vec::new();

        if self
            .marquee
            .as_ref()
            .is_some_and(|marquee| marquee.dragging)
        {
            if let Some(marquee) = self.marquee {
                let x1 = marquee.start.x / px(1.);
                let y1 = marquee.start.y / px(1.);
                let x2 = marquee.current.x / px(1.);
                let y2 = marquee.current.y / px(1.);
                let left = x1.min(x2);
                let top = y1.min(y2);
                let width = (x1 - x2).abs();
                let height = (y1 - y2).abs();
                out.push(
                    div()
                        .absolute()
                        .left(px(left))
                        .top(px(top))
                        .w(px(width))
                        .h(px(height))
                        .border_1()
                        .border_color(theme.accent)
                        .bg(theme.selection_bg)
                        .rounded(px(2.))
                        .into_any_element(),
                );
            }
        }

        let folder_drag_overlay =
            self.folder_drag
                .as_ref()
                .filter(|drag| drag.dragging)
                .map(|drag| {
                    (
                        drag.current.x / px(1.) + 12.0,
                        drag.current.y / px(1.) + 10.0,
                        format!("\u{1F4CC} {}", drag.name),
                    )
                });
        if let Some((x, y, label)) = folder_drag_overlay {
            out.push(
                div()
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .px_2()
                    .py_1()
                    .rounded(px(4.))
                    .bg(theme.bg_overlay)
                    .border_1()
                    .border_color(theme.accent)
                    .text_color(theme.text_primary)
                    .text_xs()
                    .child(label)
                    .into_any_element(),
            );
        }

        // Ghost pill that follows the cursor while dragging one or more items
        // from a file list, with the action that the hovered target would apply.
        if let Some(drag) = self.file_drag.as_ref().filter(|drag| drag.dragging) {
            let x = drag.current.x / px(1.) + 12.0;
            let y = drag.current.y / px(1.) + 12.0;
            let has_target = drag.hover.is_some();
            let badge = match drag.hover.as_ref() {
                Some(DropDestination::SidebarPin(_)) => Some(tr(Key::DragBadgePin).to_string()),
                Some(_) => drag.effect.map(|effect| effect.label().to_string()),
                None => None,
            };
            let mut pill = div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .px_2()
                .py_1()
                .rounded(px(4.))
                .bg(theme.bg_overlay)
                .border_1()
                .border_color(if has_target {
                    theme.accent
                } else {
                    theme.border_light
                })
                .text_color(theme.text_primary)
                .text_xs()
                .flex()
                .items_center()
                .gap_2()
                .child(drag.label.clone());
            if let Some(badge) = badge {
                pill = pill.child(
                    div()
                        .px(px(5.))
                        .py(px(1.))
                        .rounded(px(3.))
                        .bg(if has_target {
                            gpui::rgba(0xE6394666)
                        } else {
                            theme.bg_tertiary
                        })
                        .text_color(if has_target {
                            theme.accent_bright
                        } else {
                            theme.text_secondary
                        })
                        .child(badge),
                );
            }
            out.push(pill.into_any_element());
        }

        // Highlight the empty pane area when it is the current drop target.
        if let Some(DropDestination::Pane(pane)) = self
            .file_drag
            .as_ref()
            .filter(|drag| drag.dragging)
            .and_then(|drag| drag.hover.as_ref())
        {
            let viewport = window.viewport_size();
            let vw = viewport.width / px(1.);
            let vh = viewport.height / px(1.);
            let preview_width = if self.preview_visible {
                self.preview_width + PREVIEW_RESIZE_HANDLE_WIDTH
            } else {
                0.0
            };
            let main_width = vw - 180.0 - preview_width;
            let left_width = if self.dual_pane {
                ((main_width - 1.0) / 2.0).max(0.0)
            } else {
                main_width
            };
            let content_bottom = vh - 24.0;
            let (left, top, width, height) = match pane {
                ActivePane::Left => {
                    let is_grid = matches!(self.view_mode, ViewMode::Grid);
                    let list_top = TOP_CONTENT_OFFSET + if is_grid { 0.0 } else { 24.0 };
                    (
                        180.0,
                        list_top,
                        left_width,
                        (content_bottom - list_top).max(0.0),
                    )
                }
                ActivePane::Right => {
                    let list_top = TOP_CONTENT_OFFSET + 28.0 + 24.0;
                    (
                        180.0 + left_width + 1.0,
                        list_top,
                        (main_width - left_width - 1.0).max(0.0),
                        (content_bottom - list_top).max(0.0),
                    )
                }
            };
            out.push(
                div()
                    .absolute()
                    .left(px(left))
                    .top(px(top))
                    .w(px(width))
                    .h(px(height))
                    .border_1()
                    .border_color(theme.accent)
                    .bg(gpui::rgba(0xE6394614))
                    .into_any_element(),
            );
        }

        let sidebar_drop_line = self
            .folder_drag
            .as_ref()
            .filter(|drag| drag.dragging)
            .and_then(|drag| {
                let x = drag.current.x / px(1.);
                let y = drag.current.y / px(1.);
                let vh = window.viewport_size().height / px(1.);
                let content_top = TOP_CONTENT_OFFSET;
                let content_bottom = vh - 24.0;
                if x >= 0.0 && x <= 180.0 && y >= content_top && y <= content_bottom {
                    let favorites_top = content_top + SIDEBAR_FAVORITES_TOP_OFFSET;
                    let index = favorite_drop_index(&self.favorites, y, favorites_top);
                    Some(favorite_drop_y(&self.favorites, index, favorites_top))
                } else {
                    None
                }
            });
        let sidebar_drop_line = sidebar_drop_line.or_else(|| {
            self.drag_sidebar_pin_index().map(|index| {
                let favorites_top = TOP_CONTENT_OFFSET + SIDEBAR_FAVORITES_TOP_OFFSET;
                favorite_drop_y(&self.favorites, index, favorites_top)
            })
        });
        if let Some(line_y) = sidebar_drop_line {
            out.push(
                div()
                    .absolute()
                    .left(px(4.))
                    .top(px(line_y))
                    .w(px(172.))
                    .h(px(2.))
                    .bg(theme.accent)
                    .rounded(px(1.))
                    .into_any_element(),
            );
        }

        out
    }

    /// Dropdown menus for the New / View command-bar buttons.
    /// Small dropdown for the Sort button: sort criterion + direction.
    pub(crate) fn render_sort_menu(&mut self, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        let theme = &self.theme;
        let sort_mode = self.sort_mode;
        let sort_descending = self.sort_descending;
        Some(
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .bottom_0()
                .id("toolbar-menu-overlay")
                .occlude()
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.sort_menu_visible = false;
                        cx.notify();
                    }),
                )
                .on_mouse_down(
                    gpui::MouseButton::Right,
                    cx.listener(|this, _, _, cx| {
                        this.sort_menu_visible = false;
                        cx.notify();
                    }),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(TOP_CONTENT_OFFSET - 2.0))
                        .left(px(282.))
                        .id("toolbar-menu-panel")
                        .w(px(200.))
                        .bg(theme.menu_bg)
                        .border_1()
                        .border_color(theme.chrome_border)
                        .rounded(px(8.))
                        .shadow_lg()
                        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                            cx.stop_propagation();
                        })
                        .on_mouse_down(gpui::MouseButton::Right, |_, _, cx| {
                            cx.stop_propagation();
                        })
                        .flex()
                        .flex_col()
                        .py(px(6.))
                        .child(
                            div()
                                .px(px(14.))
                                .pt(px(2.))
                                .pb(px(4.))
                                .font_family(X_UI_FONT)
                                .text_size(px(11.))
                                .text_color(theme.chrome_text_dim)
                                .child(tr(Key::SortBy)),
                        )
                        .child(x_option_menu_item(
                            "sort-name",
                            tr(Key::Name),
                            sort_mode == SortMode::Name,
                            ToolbarAction::SetSortName,
                            theme,
                            cx,
                        ))
                        .child(x_option_menu_item(
                            "sort-type",
                            tr(Key::Type),
                            sort_mode == SortMode::Type,
                            ToolbarAction::SetSortType,
                            theme,
                            cx,
                        ))
                        .child(x_option_menu_item(
                            "sort-modified",
                            tr(Key::ModifiedDate),
                            sort_mode == SortMode::Modified,
                            ToolbarAction::SetSortModified,
                            theme,
                            cx,
                        ))
                        .child(x_option_menu_item(
                            "sort-size",
                            tr(Key::Size),
                            sort_mode == SortMode::Size,
                            ToolbarAction::SetSortSize,
                            theme,
                            cx,
                        ))
                        .child(ctx_sep(theme))
                        .child(x_option_menu_item(
                            "sort-ascending",
                            tr(Key::Ascending),
                            !sort_descending,
                            ToolbarAction::SetSortAscending,
                            theme,
                            cx,
                        ))
                        .child(x_option_menu_item(
                            "sort-descending",
                            tr(Key::Descending),
                            sort_descending,
                            ToolbarAction::SetSortDescending,
                            theme,
                            cx,
                        )),
                )
                .into_any_element(),
        )
    }

    pub(crate) fn render_toolbar_menus(
        &mut self,
        cx: &mut Context<Self>,
    ) -> Option<gpui::AnyElement> {
        let theme = self.theme;
        if self.sort_menu_visible {
            return self.render_sort_menu(cx);
        }
        let new_menu_visible = self.new_menu_visible;
        let view_menu_visible = self.view_menu_visible;
        if !(new_menu_visible || view_menu_visible) {
            return None;
        }
        let (panel_x, panel_w, title, items): (
            f32,
            f32,
            &'static str,
            Vec<(&'static str, &'static str, ToolbarAction)>,
        ) = if new_menu_visible {
            (
                8.0,
                190.0,
                tr(Key::New),
                vec![
                    ("\u{E8F4}", tr(Key::Folder), ToolbarAction::NewFolder),
                    ("\u{E7C3}", tr(Key::File), ToolbarAction::NewFile),
                ],
            )
        } else {
            (
                370.0,
                180.0,
                tr(Key::View),
                vec![
                    ("\u{E8FD}", tr(Key::Details), ToolbarAction::ViewDetails),
                    ("\u{E80A}", tr(Key::LargeIcons), ToolbarAction::ViewGrid),
                ],
            )
        };
        Some(
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .bottom_0()
                .id("toolbar-menu-overlay")
                .occlude()
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.new_menu_visible = false;
                        this.view_menu_visible = false;
                        cx.notify();
                    }),
                )
                .on_mouse_down(
                    gpui::MouseButton::Right,
                    cx.listener(|this, _, _, cx| {
                        this.new_menu_visible = false;
                        this.view_menu_visible = false;
                        cx.notify();
                    }),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(TOP_CONTENT_OFFSET - 2.0))
                        .left(px(panel_x))
                        .id("toolbar-menu-panel")
                        .w(px(panel_w))
                        .bg(theme.menu_bg)
                        .border_1()
                        .border_color(theme.chrome_border)
                        .rounded(px(8.))
                        .shadow_lg()
                        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                            cx.stop_propagation();
                        })
                        .on_mouse_down(gpui::MouseButton::Right, |_, _, cx| {
                            cx.stop_propagation();
                        })
                        .flex()
                        .flex_col()
                        .py(px(6.))
                        .child(
                            div()
                                .px(px(14.))
                                .pt(px(2.))
                                .pb(px(4.))
                                .font_family(X_UI_FONT)
                                .text_size(px(11.))
                                .text_color(theme.chrome_text_dim)
                                .child(title),
                        )
                        .children(items.into_iter().map(|(glyph, label, action)| {
                            x_menu_item(glyph, label, action, &theme, cx)
                        })),
                )
                .into_any_element(),
        )
    }

    /// Right-click context menu overlay.
    pub(crate) fn render_context_menu(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<gpui::AnyElement> {
        if !self.context_menu.visible {
            return None;
        }
        let theme = &self.theme;
        let context_x = self.context_menu.x;
        let context_y = self.context_menu.y;
        let context_in_zip = self.in_zip().is_some();
        let context_in_shell = self.active_left_is_shell();
        let context_entry = self
            .context_menu
            .target_path
            .as_ref()
            .and_then(|path| self.cached_results.iter().find(|entry| entry.path == *path));
        let ctx_has_target = context_entry.is_some();
        let ctx_is_dir = context_entry.map(|entry| entry.is_dir()).unwrap_or(false);
        let ctx_is_file = ctx_has_target && !ctx_is_dir;
        let ctx_is_zip = !context_in_zip
            && !context_in_shell
            && ctx_is_file
            && self
                .context_menu
                .target_path
                .as_deref()
                .is_some_and(|path| archive::is_zip_path(std::path::Path::new(path)));
        let ctx_is_other_archive = !context_in_zip
            && !context_in_shell
            && ctx_is_file
            && !ctx_is_zip
            && self
                .context_menu
                .target_path
                .as_deref()
                .is_some_and(|path| archive::is_compressed_path(std::path::Path::new(path)));
        let ctx_sel_count = self.current_selected().len();
        let ctx_has_clipboard = !matches!(self.operation_mode, OperationMode::None);
        let terminals = available_terminals();
        let has_terminal = !terminals.is_empty() && self.terminal_directory().is_some();

        let ctx_is_pinned = ctx_is_dir
            && !context_in_zip
            && self
                .context_menu
                .target_path
                .as_deref()
                .is_some_and(|path| {
                    self.favorites
                        .iter()
                        .any(|fav| fav.pinned && fav.path == PathBuf::from(path))
                });
        let ctx_can_open = ctx_has_target;
        let ctx_can_open_with = ctx_is_file && !context_in_zip && !context_in_shell;
        let ctx_can_new_tab = ctx_is_dir || ctx_is_zip;
        let ctx_can_pin = ctx_is_dir && !context_in_zip && !context_in_shell && !ctx_is_pinned;
        let ctx_can_extract =
            !context_in_shell && (ctx_is_zip || context_in_zip || ctx_is_other_archive);
        let compress_formats = archive::available_compress_formats();
        let ctx_can_compress = self.active_pane == ActivePane::Left
            && ctx_sel_count > 0
            && !context_in_zip
            && !context_in_shell
            && !compress_formats.is_empty()
            && self.active_directory_path().is_dir();
        let ctx_extract_label = if ctx_is_other_archive {
            tr(Key::CtxExtractWith)
        } else {
            tr(Key::CtxExtractHere)
        };
        let ctx_can_copy = ctx_sel_count > 0 && !context_in_zip;
        let ctx_can_paste = ctx_has_clipboard && !context_in_zip;
        let ctx_can_delete = ctx_sel_count > 0 && !context_in_zip;
        let ctx_can_rename = ctx_has_target && !context_in_zip;
        let ctx_can_create = !context_in_zip && (!ctx_has_target || ctx_is_dir);
        let ctx_can_new_file = ctx_can_create && !context_in_shell;
        let ctx_can_bulk = ctx_sel_count > 0 && !context_in_zip && !context_in_shell;
        let ctx_can_search = !context_in_zip && !context_in_shell;
        let ctx_can_tag = ctx_sel_count > 0 && !context_in_zip && !context_in_shell;
        // En área vacía de una carpeta real también se ofrecen las propiedades de la carpeta actual.
        let ctx_empty_folder_props = !ctx_has_target
            && !context_in_zip
            && !context_in_shell
            && self.active_directory_path().is_dir();
        let ctx_can_info = ctx_has_target || ctx_empty_folder_props || context_in_shell;

        let any_primary = ctx_can_open
            || ctx_can_open_with
            || ctx_can_new_tab
            || ctx_can_pin
            || ctx_is_pinned
            || ctx_can_extract
            || ctx_can_compress;
        let any_edit = ctx_can_copy || ctx_can_paste;
        let any_modify = ctx_can_delete || ctx_can_rename;
        let any_create = ctx_can_create;
        let any_tools = ctx_can_bulk || ctx_can_search;
        let any_tags = ctx_can_tag;
        let any_info = ctx_can_info;
        let any_after_primary = has_terminal
            || any_edit
            || any_modify
            || any_create
            || any_tools
            || any_tags
            || any_info;
        let any_after_terminal =
            any_edit || any_modify || any_create || any_tools || any_tags || any_info;
        let any_after_edit = any_modify || any_create || any_tools || any_tags || any_info;
        let any_after_modify = any_create || any_tools || any_tags || any_info;
        let any_after_create = any_tools || any_tags || any_info;
        let any_after_tools = any_tags || any_info;
        let any_after_tags = any_info;

        // Keep the context menu inside the window bounds.
        let viewport_size = window.viewport_size();
        let viewport_w = viewport_size.width / px(1.);
        let viewport_h = viewport_size.height / px(1.);
        let menu_x_f = (context_x / px(1.)).clamp(8.0, (viewport_w - 228.0).max(8.0));
        let menu_y_f = (context_y / px(1.)).clamp(8.0, (viewport_h - 472.0).max(8.0));
        let menu_x = px(menu_x_f);
        let menu_y = px(menu_y_f);
        let show_compress_submenu = ctx_can_compress && self.context_menu.compress_submenu_open;
        let submenu_width = 160.0f32;
        let submenu_height = compress_formats.len() as f32 * 31.0 + 16.0;
        let submenu_x_f = if menu_x_f + 222.0 + submenu_width + 8.0 <= viewport_w {
            menu_x_f + 222.0
        } else {
            (menu_x_f - submenu_width - 2.0).max(8.0)
        };
        let anchor_y = if self.context_menu.compress_submenu_y > 0.0 {
            self.context_menu.compress_submenu_y
        } else {
            menu_y_f + 150.0
        };
        let submenu_y_f = anchor_y.clamp(8.0, (viewport_h - submenu_height - 8.0).max(8.0));
        Some(
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .bottom_0()
                .id("context-menu-overlay")
                .occlude()
                .on_mouse_move(
                    cx.listener(|this, event: &gpui::MouseMoveEvent, window, cx| {
                        if !this.context_menu.compress_submenu_open {
                            return;
                        }
                        let x = event.position.x / px(1.);
                        let y = event.position.y / px(1.);
                        let viewport = window.viewport_size();
                        let vw = viewport.width / px(1.);
                        let vh = viewport.height / px(1.);
                        let menu_x =
                            (this.context_menu.x / px(1.)).clamp(8.0, (vw - 228.0).max(8.0));
                        let menu_y =
                            (this.context_menu.y / px(1.)).clamp(8.0, (vh - 472.0).max(8.0));
                        let anchor_y = if this.context_menu.compress_submenu_y > 0.0 {
                            this.context_menu.compress_submenu_y
                        } else {
                            menu_y + 150.0
                        };
                        let formats_len = archive::available_compress_formats().len() as f32;
                        let submenu_width = 160.0f32;
                        let submenu_height = formats_len * 31.0 + 16.0;
                        let submenu_x = if menu_x + 222.0 + submenu_width + 8.0 <= vw {
                            menu_x + 222.0
                        } else {
                            (menu_x - submenu_width - 2.0).max(8.0)
                        };
                        let submenu_y = anchor_y.clamp(8.0, (vh - submenu_height - 8.0).max(8.0));
                        let over_compress_item = x >= menu_x
                            && x <= menu_x + 220.0
                            && y >= anchor_y - 18.0
                            && y <= anchor_y + 18.0;
                        let over_submenu = x >= submenu_x
                            && x <= submenu_x + submenu_width
                            && y >= submenu_y
                            && y <= submenu_y + submenu_height;
                        let (gap_left, gap_right) = if submenu_x >= menu_x {
                            (menu_x + 220.0, submenu_x)
                        } else {
                            (submenu_x + submenu_width, menu_x)
                        };
                        let over_bridge = x >= gap_left.min(gap_right)
                            && x <= gap_left.max(gap_right)
                            && y >= anchor_y - 18.0
                            && y <= anchor_y + 18.0;
                        if !over_compress_item && !over_submenu && !over_bridge {
                            this.context_menu.compress_submenu_open = false;
                            this.context_menu.compress_submenu_y = 0.0;
                            cx.notify();
                        }
                    }),
                )
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.context_menu.visible = false;
                        this.context_menu.compress_submenu_open = false;
                        cx.notify();
                    }),
                )
                .on_mouse_down(
                    gpui::MouseButton::Right,
                    cx.listener(|this, _, _, cx| {
                        this.context_menu.visible = false;
                        this.context_menu.compress_submenu_open = false;
                        cx.notify();
                    }),
                )
                .child(
                    div()
                        .absolute()
                        .top(menu_y)
                        .left(menu_x)
                        .id("context-menu-panel")
                        .w(px(220.))
                        .max_h(px(460.))
                        .bg(theme.bg_overlay)
                        .border_1()
                        .border_color(theme.border_light)
                        .rounded(px(8.))
                        .shadow_lg()
                        .overflow_y_scroll()
                        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                            cx.stop_propagation();
                        })
                        .on_mouse_down(gpui::MouseButton::Right, |_, _, cx| {
                            cx.stop_propagation();
                        })
                        .flex()
                        .flex_col()
                        .py_1()
                        .when(any_primary, |this| {
                            this.when(ctx_can_open, |this| {
                                this.child(ctx_item(
                                    tr(Key::CtxOpen),
                                    theme,
                                    cx,
                                    ContextMenuAction::Open,
                                ))
                            })
                            .when(ctx_can_open_with, |this| {
                                this.child(ctx_item(
                                    tr(Key::CtxOpenWith),
                                    theme,
                                    cx,
                                    ContextMenuAction::OpenWith,
                                ))
                            })
                            .when(ctx_can_new_tab, |this| {
                                this.child(ctx_item(
                                    tr(Key::CtxOpenInNewTab),
                                    theme,
                                    cx,
                                    ContextMenuAction::OpenInNewTab,
                                ))
                            })
                            .when(ctx_can_pin, |this| {
                                this.child(ctx_item(
                                    tr(Key::CtxPinToSidebar),
                                    theme,
                                    cx,
                                    ContextMenuAction::PinToSidebar,
                                ))
                            })
                            .when(ctx_is_pinned, |this| {
                                this.child(ctx_item(
                                    tr(Key::CtxRemoveFromSidebar),
                                    theme,
                                    cx,
                                    ContextMenuAction::UnpinFromSidebar,
                                ))
                            })
                            .when(ctx_can_extract, |this| {
                                this.child(ctx_item(
                                    ctx_extract_label,
                                    theme,
                                    cx,
                                    ContextMenuAction::ExtractHere,
                                ))
                            })
                            .when(ctx_can_compress, |this| {
                                this.child(ctx_submenu_item(
                                    tr(Key::CtxCompress),
                                    theme,
                                    cx,
                                    self.context_menu.compress_submenu_open,
                                ))
                            })
                        })
                        .when(any_primary && any_after_primary, |this| {
                            this.child(ctx_sep(theme))
                        })
                        .when(has_terminal, |this| {
                            this.child(ctx_section_header(tr(Key::CtxOpenTerminalHere), theme))
                                .children(terminals.iter().map(|kind| {
                                    ctx_item(
                                        kind.display_name(),
                                        theme,
                                        cx,
                                        ContextMenuAction::OpenTerminal(*kind),
                                    )
                                }))
                        })
                        .when(has_terminal && any_after_terminal, |this| {
                            this.child(ctx_sep(theme))
                        })
                        .when(any_edit, |this| {
                            this.when(ctx_can_copy, |this| {
                                this.child(ctx_item(
                                    tr(Key::CtxCopy),
                                    theme,
                                    cx,
                                    ContextMenuAction::Copy,
                                ))
                                .child(ctx_item(
                                    tr(Key::CtxCut),
                                    theme,
                                    cx,
                                    ContextMenuAction::Cut,
                                ))
                            })
                            .when(ctx_can_paste, |this| {
                                this.child(ctx_item(
                                    tr(Key::CtxPaste),
                                    theme,
                                    cx,
                                    ContextMenuAction::Paste,
                                ))
                            })
                        })
                        .when(any_edit && any_after_edit, |this| {
                            this.child(ctx_sep(theme))
                        })
                        .when(any_modify, |this| {
                            this.when(ctx_can_delete, |this| {
                                this.child(ctx_item_red(
                                    tr(Key::CtxDelete),
                                    theme,
                                    cx,
                                    ContextMenuAction::Delete,
                                ))
                            })
                            .when(ctx_can_rename, |this| {
                                this.child(ctx_item(
                                    tr(Key::CtxRename),
                                    theme,
                                    cx,
                                    ContextMenuAction::Rename,
                                ))
                            })
                        })
                        .when(any_modify && any_after_modify, |this| {
                            this.child(ctx_sep(theme))
                        })
                        .when(any_create, |this| {
                            this.child(ctx_item(
                                tr(Key::CtxNewFolder),
                                theme,
                                cx,
                                ContextMenuAction::NewFolder,
                            ))
                            .when(ctx_can_new_file, |this| {
                                this.child(ctx_item(
                                    tr(Key::CtxNewFile),
                                    theme,
                                    cx,
                                    ContextMenuAction::NewFile,
                                ))
                            })
                        })
                        .when(any_create && any_after_create, |this| {
                            this.child(ctx_sep(theme))
                        })
                        .when(any_tools, |this| {
                            this.when(ctx_can_bulk, |this| {
                                this.child(ctx_item(
                                    tr(Key::CtxBulkRename),
                                    theme,
                                    cx,
                                    ContextMenuAction::BulkRename,
                                ))
                            })
                            .when(ctx_can_search, |this| {
                                this.child(ctx_item(
                                    tr(Key::CtxSearchContent),
                                    theme,
                                    cx,
                                    ContextMenuAction::SearchContent,
                                ))
                            })
                        })
                        .when(any_tools && any_after_tools, |this| {
                            this.child(ctx_sep(theme))
                        })
                        .when(any_tags, |this| {
                            this.child(ctx_section_header(tr(Key::CtxColorTags), theme))
                                .child(ctx_item(
                                    tr(Key::CtxTagRed),
                                    theme,
                                    cx,
                                    ContextMenuAction::TagRed,
                                ))
                                .child(ctx_item(
                                    tr(Key::CtxTagOrange),
                                    theme,
                                    cx,
                                    ContextMenuAction::TagOrange,
                                ))
                                .child(ctx_item(
                                    tr(Key::CtxTagYellow),
                                    theme,
                                    cx,
                                    ContextMenuAction::TagYellow,
                                ))
                                .child(ctx_item(
                                    tr(Key::CtxTagGreen),
                                    theme,
                                    cx,
                                    ContextMenuAction::TagGreen,
                                ))
                                .child(ctx_item(
                                    tr(Key::CtxTagBlue),
                                    theme,
                                    cx,
                                    ContextMenuAction::TagBlue,
                                ))
                                .child(ctx_item(
                                    tr(Key::CtxTagPurple),
                                    theme,
                                    cx,
                                    ContextMenuAction::TagPurple,
                                ))
                                .child(ctx_item(
                                    tr(Key::CtxTagRemove),
                                    theme,
                                    cx,
                                    ContextMenuAction::TagRemove,
                                ))
                        })
                        .when(any_tags && any_after_tags, |this| {
                            this.child(ctx_sep(theme))
                        })
                        .when(any_info, |this| {
                            this.when(ctx_has_target, |this| {
                                this.child(ctx_item(
                                    tr(Key::CtxCopyPath),
                                    theme,
                                    cx,
                                    ContextMenuAction::CopyPath,
                                ))
                            })
                            .child(ctx_item(
                                tr(Key::CtxProperties),
                                theme,
                                cx,
                                ContextMenuAction::Properties,
                            ))
                        }),
                )
                .when(show_compress_submenu, |this| {
                    this.child(
                        div()
                            .absolute()
                            .top(px(submenu_y_f))
                            .left(px(submenu_x_f))
                            .id("context-compress-submenu")
                            .w(px(submenu_width))
                            .bg(theme.bg_overlay)
                            .border_1()
                            .border_color(theme.border_light)
                            .rounded(px(8.))
                            .shadow_lg()
                            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .on_mouse_down(gpui::MouseButton::Right, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .flex()
                            .flex_col()
                            .py_1()
                            .children(compress_formats.iter().map(|format| {
                                ctx_item(
                                    format.label(),
                                    theme,
                                    cx,
                                    ContextMenuAction::Compress(*format),
                                )
                            })),
                    )
                })
                .into_any_element(),
        )
    }

    /// Context menu for a sidebar favorite (right-click on the left sidebar).
    pub(crate) fn render_sidebar_menu(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<gpui::AnyElement> {
        if !self.sidebar_menu.visible {
            return None;
        }
        let theme = &self.theme;
        let index = self.sidebar_menu.favorite_index;
        if index >= self.favorites.len() {
            return None;
        }
        let can_unpin = self.favorites[index].pinned;
        let viewport_size = window.viewport_size();
        let viewport_w = viewport_size.width / px(1.);
        let viewport_h = viewport_size.height / px(1.);
        let menu_x_f = (self.sidebar_menu.x / px(1.)).clamp(8.0, (viewport_w - 238.0).max(8.0));
        let menu_y_f = (self.sidebar_menu.y / px(1.)).clamp(8.0, (viewport_h - 230.0).max(8.0));
        Some(
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .bottom_0()
                .id("sidebar-menu-overlay")
                .occlude()
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.sidebar_menu.visible = false;
                        cx.notify();
                    }),
                )
                .on_mouse_down(
                    gpui::MouseButton::Right,
                    cx.listener(|this, _, _, cx| {
                        this.sidebar_menu.visible = false;
                        cx.notify();
                    }),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(menu_y_f))
                        .left(px(menu_x_f))
                        .id("sidebar-menu-panel")
                        .w(px(230.))
                        .bg(theme.bg_overlay)
                        .border_1()
                        .border_color(theme.border_light)
                        .rounded(px(8.))
                        .shadow_lg()
                        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                            cx.stop_propagation();
                        })
                        .on_mouse_down(gpui::MouseButton::Right, |_, _, cx| {
                            cx.stop_propagation();
                        })
                        .flex()
                        .flex_col()
                        .py_1()
                        .child(sidebar_menu_item(
                            tr(Key::CtxOpenInNewTab),
                            theme,
                            cx,
                            SidebarMenuAction::OpenInNewTab,
                        ))
                        .child(sidebar_menu_item(
                            tr(Key::CtxOpenInNewWindow),
                            theme,
                            cx,
                            SidebarMenuAction::OpenInNewWindow,
                        ))
                        .child(sidebar_menu_item(
                            tr(Key::CtxCopyAsPath),
                            theme,
                            cx,
                            SidebarMenuAction::CopyPath,
                        ))
                        .when(can_unpin, |this| {
                            this.child(ctx_sep(theme)).child(sidebar_menu_item(
                                tr(Key::CtxRemoveFromSidebar),
                                theme,
                                cx,
                                SidebarMenuAction::Unpin,
                            ))
                        })
                        .child(ctx_sep(theme))
                        .child(sidebar_menu_item(
                            tr(Key::CtxProperties),
                            theme,
                            cx,
                            SidebarMenuAction::Properties,
                        )),
                )
                .into_any_element(),
        )
    }

    /// Rename / create / bulk rename / content search dialogs.
    pub(crate) fn render_dialogs(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Vec<gpui::AnyElement> {
        let theme = &self.theme;
        let caret_visible = self.caret_visible;
        let mut out: Vec<gpui::AnyElement> = Vec::new();

        if self.rename_state.active {
            out.push(
                dialog_overlay(
                    tr(Key::RenameTitle),
                    &self.rename_state.input,
                    InputKind::Rename,
                    tr(Key::EnterNamePlaceholder),
                    caret_visible,
                    tr(Key::OkEnter),
                    tr(Key::CancelEsc),
                    DialogKind::Rename,
                    theme,
                    window,
                    cx,
                )
                .into_any_element(),
            );
        }

        if let Some(input) = self.create_input.as_ref() {
            let label = if input.is_dir {
                tr(Key::NewFolderTitle)
            } else {
                tr(Key::NewFileTitle)
            };
            out.push(
                dialog_overlay(
                    label,
                    &input.input,
                    InputKind::Create,
                    tr(Key::EnterNamePlaceholder),
                    caret_visible,
                    tr(Key::CreateEnter),
                    tr(Key::CancelEsc),
                    DialogKind::Create,
                    theme,
                    window,
                    cx,
                )
                .into_any_element(),
            );
        }

        if self.bulk_rename.active {
            out.push(
                dialog_overlay(
                    tr(Key::BulkRenameTitle),
                    &self.bulk_rename.input,
                    InputKind::BulkRename,
                    tr(Key::PatternPlaceholder),
                    caret_visible,
                    tr(Key::RenameEnter),
                    tr(Key::CancelEsc),
                    DialogKind::BulkRename,
                    theme,
                    window,
                    cx,
                )
                .into_any_element(),
            );
        }

        if self.content_search.active {
            let results = self.content_search.results.clone();
            let editor = render_text_input_content(
                &self.content_search.input,
                InputKind::ContentSearch,
                true,
                caret_visible,
                tr(Key::SearchTextPlaceholder),
                theme.text_primary,
                theme.chrome_text_dim,
                theme.bg_primary,
                460.0,
                theme,
                window,
                cx,
            );
            out.push(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .occlude()
                    .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .on_mouse_down(gpui::MouseButton::Right, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .w(px(500.))
                            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .bg(theme.bg_secondary)
                            .border_1()
                            .border_color(theme.border_accent)
                            .rounded(px(6.))
                            .p_3()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(theme.text_primary)
                                    .child(tr(Key::SearchContentTitle)),
                            )
                            .child(
                                div()
                                    .w_full()
                                    .h(px(32.))
                                    .bg(theme.bg_primary)
                                    .border_1()
                                    .border_color(theme.accent)
                                    .rounded(px(4.))
                                    .px(px(8.))
                                    .flex()
                                    .items_center()
                                    .overflow_hidden()
                                    .child(editor),
                            )
                            .when(!results.is_empty(), |this| {
                                this.child(
                                    div()
                                        .id("content-search-results")
                                        .max_h(px(200.))
                                        .overflow_y_scroll()
                                        .flex()
                                        .flex_col()
                                        .children(results.iter().map(|r| {
                                            div()
                                                .flex_shrink_0()
                                                .text_xs()
                                                .text_color(theme.text_secondary)
                                                .px_1()
                                                .child(r.clone())
                                        })),
                                )
                            })
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .justify_end()
                                    .child(dialog_button(
                                        tr(Key::SearchEnter),
                                        theme,
                                        true,
                                        cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                                            this.do_content_search(cx);
                                        }),
                                    ))
                                    .child(dialog_button(
                                        tr(Key::CancelEsc),
                                        theme,
                                        false,
                                        cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                                            this.content_search.active = false;
                                            cx.notify();
                                        }),
                                    )),
                            ),
                    )
                    .into_any_element(),
            );
        }

        out
    }

    /// Modal progress popup shared by compression and deletion operations.
    pub(crate) fn render_progress_dialog(&self) -> Option<gpui::AnyElement> {
        let dialog = self.progress_dialog.as_ref()?;
        if !dialog.is_visible() {
            return None;
        }
        let theme = &self.theme;
        let title = dialog.title.clone();
        let detail = dialog.detail.clone();
        let percent = dialog.progress.percent();
        let elapsed = dialog.started.elapsed().as_secs_f32();
        let track_width = 360.0f32;
        let (fill_element, percent_text): (gpui::AnyElement, String) = if let Some(percent) =
            percent
        {
            (
                div()
                    .h_full()
                    .w(relative(percent.clamp(0.0, 1.0)))
                    .bg(theme.accent)
                    .rounded(px(4.))
                    .into_any_element(),
                format!("{}%", (percent * 100.0).round() as u32),
            )
        } else {
            let segment_fraction = 0.30f32;
            let phase = ((elapsed * 0.9) % 1.0) * 2.0;
            let triangle = if phase <= 1.0 { phase } else { 2.0 - phase };
            let left = (triangle * (1.0 - segment_fraction) * track_width).clamp(0.0, track_width);
            (
                div()
                    .absolute()
                    .top_0()
                    .left(px(left))
                    .h_full()
                    .w(px(track_width * segment_fraction))
                    .bg(theme.accent)
                    .rounded(px(4.))
                    .into_any_element(),
                tr(Key::Working).to_string(),
            )
        };
        Some(
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .bottom_0()
                .occlude()
                .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                    cx.stop_propagation();
                })
                .on_mouse_down(gpui::MouseButton::Right, |_, _, cx| {
                    cx.stop_propagation();
                })
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .w(px(420.))
                        .bg(theme.bg_secondary)
                        .border_1()
                        .border_color(theme.border_accent)
                        .rounded(px(6.))
                        .p_4()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(div().text_sm().text_color(theme.text_primary).child(title))
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.text_secondary)
                                .child(detail),
                        )
                        .child(
                            div()
                                .w(px(track_width))
                                .h(px(10.))
                                .relative()
                                .rounded(px(5.))
                                .bg(theme.bg_tertiary)
                                .overflow_hidden()
                                .child(fill_element),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.text_secondary)
                                .child(percent_text),
                        ),
                )
                .into_any_element(),
        )
    }

    /// All floating overlays (drag feedback, menus, dialogs), in paint order.
    pub(crate) fn render_overlays(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Vec<gpui::AnyElement> {
        let mut out = self.render_drag_overlays(window);
        if let Some(menu) = self.render_toolbar_menus(cx) {
            out.push(menu);
        }
        if let Some(menu) = self.render_context_menu(window, cx) {
            out.push(menu);
        }
        if let Some(menu) = self.render_sidebar_menu(window, cx) {
            out.push(menu);
        }
        out.extend(self.render_dialogs(window, cx));
        out
    }
}
