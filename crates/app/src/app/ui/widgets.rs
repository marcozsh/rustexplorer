use super::super::*;

pub(crate) fn dialog_button(
    label: &str,
    theme: &ArchDarkTheme,
    primary: bool,
    listener: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> gpui::Stateful<gpui::Div> {
    div()
        .px_3()
        .py_1()
        .rounded(px(4.))
        .bg(if primary {
            theme.accent
        } else {
            theme.bg_tertiary
        })
        .text_color(if primary {
            gpui::rgba(0xffffffff)
        } else {
            theme.text_secondary
        })
        .hover(|s| s.opacity(0.85))
        .cursor_pointer()
        .text_xs()
        .id(gpui::ElementId::Name(
            format!("dialog_btn_{}", label).into(),
        ))
        .child(label.to_string())
        .on_click(listener)
}

fn input_caret(color: gpui::Rgba, opacity: f32, font_size: f32) -> gpui::AnyElement {
    div()
        .w(px(2.))
        .h(px(font_size + 4.0))
        .flex_shrink_0()
        .rounded(px(1.))
        .bg(color)
        .opacity(opacity)
        .into_any_element()
}

/// Shared single-line text input body: scrolling text, selection highlight,
/// blinking caret, placeholder, and layout capture for click/drag hit-testing.
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_text_input_content(
    input: &TextInputState,
    kind: InputKind,
    focused: bool,
    caret_visible: bool,
    placeholder: &str,
    text_color: gpui::Rgba,
    placeholder_color: gpui::Rgba,
    field_bg: gpui::Rgba,
    fallback_width: f32,
    theme: &ArchDarkTheme,
    window: &Window,
    cx: &mut Context<FinderView>,
) -> gpui::Div {
    let theme = *theme;
    let font_size = kind.font_size();
    let text = &input.text;
    let len = text.len();
    let cursor = clamp_char_boundary(text, input.cursor);
    let selection = input.selection_range();
    let layout = text_input_layout(window, text, font_size);
    let total_width = layout.width / px(1.0);
    let viewport_width = (*input.bounds.borrow())
        .map(|bounds| bounds.size.width / px(1.0))
        .filter(|width| *width > 2.0)
        .unwrap_or_else(|| fallback_width.max(40.0));
    if len == 0 {
        input.scroll_offset.set(0.0);
    } else {
        let full_selection = selection == Some((0, len));
        let margin = 14.0_f32;
        let usable = (viewport_width - 8.0).max(20.0);
        let max_offset = (total_width - usable).max(0.0);
        let mut offset = input.scroll_offset.get();
        if full_selection {
            offset = 0.0;
        } else {
            let cursor_x = layout.x_for_index(cursor) / px(1.0);
            if cursor_x < offset + margin {
                offset = (cursor_x - margin).max(0.0);
            } else if cursor_x > offset + usable - margin {
                offset = cursor_x - usable + margin;
            }
            offset = offset.clamp(0.0, max_offset);
        }
        input.scroll_offset.set(offset);
    }
    let scroll_offset = input.scroll_offset.get();
    let caret_opacity = if focused && caret_visible { 1.0 } else { 0.0 };
    let caret_color = theme.accent;
    let mut segments: Vec<gpui::AnyElement> = Vec::new();
    if len == 0 {
        if focused {
            segments.push(input_caret(caret_color, caret_opacity, font_size));
        }
        if !placeholder.is_empty() {
            segments.push(
                div()
                    .flex_shrink_0()
                    .whitespace_nowrap()
                    .text_color(placeholder_color)
                    .child(placeholder.to_string())
                    .into_any_element(),
            );
        }
    } else {
        let mut stops = vec![0usize, len];
        if let Some((start, end)) = selection {
            stops.push(start);
            stops.push(end);
        } else {
            stops.push(cursor);
        }
        stops.retain(|&index| index <= len && text.is_char_boundary(index));
        stops.sort_unstable();
        stops.dedup();
        let mut caret_drawn = false;
        for pair in stops.windows(2) {
            let (start, end) = (pair[0], pair[1]);
            if focused && selection.is_none() && cursor == start && !caret_drawn {
                segments.push(input_caret(caret_color, caret_opacity, font_size));
                caret_drawn = true;
            }
            if end > start {
                let is_selected = selection.is_some_and(|(s, e)| start >= s && end <= e);
                let mut span = div()
                    .flex_shrink_0()
                    .whitespace_nowrap()
                    .child(text[start..end].replace(' ', "\u{00A0}"));
                if is_selected {
                    span = span
                        .bg(theme.accent)
                        .text_color(gpui::white())
                        .rounded(px(2.));
                } else {
                    span = span.text_color(text_color);
                }
                segments.push(span.into_any_element());
            }
        }
        if focused && selection.is_none() && !caret_drawn && cursor == len {
            segments.push(input_caret(caret_color, caret_opacity, font_size));
        }
    }
    let clipped_left = scroll_offset > 0.5;
    let clipped_right = len > 0 && total_width > scroll_offset + viewport_width - 1.0;
    let bounds_slot = input.bounds.clone();
    div()
        .relative()
        .flex()
        .items_center()
        .flex_1()
        .min_w(px(0.))
        .h_full()
        .overflow_hidden()
        .whitespace_nowrap()
        .font_family(X_UI_FONT)
        .text_size(px(font_size))
        .cursor_text()
        .on_mouse_down(
            gpui::MouseButton::Left,
            cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                this.input_mouse_down(kind, event, window, cx);
            }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .flex_shrink_0()
                .h_full()
                .ml(px(-scroll_offset))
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
                    .bg(field_bg)
                    .text_color(placeholder_color)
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
                    .bg(field_bg)
                    .text_color(placeholder_color)
                    .child("\u{2026}"),
            )
        })
        .child(
            gpui::canvas(
                move |bounds, _window, _cx| {
                    *bounds_slot.borrow_mut() = Some(bounds);
                },
                |_bounds, _state, _window, _cx| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .w_full()
            .h_full(),
        )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn dialog_overlay(
    title: &str,
    input: &TextInputState,
    input_kind: InputKind,
    placeholder: &str,
    caret_visible: bool,
    ok_text: &str,
    cancel_text: &str,
    kind: DialogKind,
    theme: &ArchDarkTheme,
    window: &Window,
    cx: &mut Context<FinderView>,
) -> gpui::AnyElement {
    let theme = *theme;
    let ok_kind = kind;
    let cancel_kind = kind;
    let field = render_text_input_content(
        input,
        input_kind,
        true,
        caret_visible,
        placeholder,
        theme.text_primary,
        theme.chrome_text_dim,
        theme.bg_primary,
        280.0,
        &theme,
        window,
        cx,
    );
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
                .w(px(340.))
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
                        .child(title.to_string()),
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
                        .child(field),
                )
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .justify_end()
                        .child(dialog_button(
                            ok_text,
                            &theme,
                            true,
                            cx.listener(move |this, _: &gpui::ClickEvent, _, cx| match ok_kind {
                                DialogKind::Rename => this.do_rename(cx),
                                DialogKind::Create => this.do_create(cx),
                                DialogKind::BulkRename => this.do_bulk_rename(cx),
                            }),
                        ))
                        .child(dialog_button(
                            cancel_text,
                            &theme,
                            false,
                            cx.listener(
                                move |this, _: &gpui::ClickEvent, _, cx| match cancel_kind {
                                    DialogKind::Rename => {
                                        this.rename_state = RenameState::default();
                                        cx.notify();
                                    }
                                    DialogKind::Create => {
                                        this.create_input = None;
                                        cx.notify();
                                    }
                                    DialogKind::BulkRename => {
                                        this.bulk_rename.active = false;
                                        cx.notify();
                                    }
                                },
                            ),
                        )),
                ),
        )
        .into_any_element()
}

// ─── Explorer-style top bar helpers ───────────────────────────

pub(crate) fn x_toolbar_sep(theme: &ArchDarkTheme) -> gpui::Div {
    div()
        .w(px(1.))
        .h(px(20.))
        .bg(theme.chrome_border)
        .ml(px(5.))
        .mr(px(5.))
}

/// Custom caption button (minimize / maximize-restore / close) for the frameless window.
pub(crate) fn x_caption_button(
    id: &'static str,
    glyph: &'static str,
    close: bool,
    action: CaptionAction,
    theme: &ArchDarkTheme,
    cx: &mut Context<FinderView>,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .w(px(46.))
        .h(px(TOP_TAB_HEIGHT))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .font_family(X_ICON_FONT)
        .text_size(px(10.))
        .text_color(theme.chrome_text)
        .cursor_pointer()
        .when(close, |this| {
            this.hover(|s| s.bg(gpui::rgb(0xc42b1c)).text_color(gpui::rgb(0xffffff)))
        })
        .when(!close, |this| this.hover(|s| s.bg(theme.hover_bg)))
        .child(glyph)
        .on_click(cx.listener(move |_this, _: &gpui::ClickEvent, _, cx| {
            perform_caption_action(action);
            cx.stop_propagation();
        }))
}

pub(crate) fn x_icon_button(
    id: &'static str,
    glyph: &'static str,
    enabled: bool,
    active: bool,
    theme: &ArchDarkTheme,
    action: ToolbarAction,
    cx: &mut Context<FinderView>,
) -> gpui::Stateful<gpui::Div> {
    let color = if !enabled {
        theme.chrome_text_disabled
    } else if active {
        theme.accent
    } else {
        theme.chrome_text
    };
    div()
        .id(id)
        .w(px(32.))
        .h(px(32.))
        .rounded(px(5.))
        .flex()
        .items_center()
        .justify_center()
        .bg(if active {
            theme.active_bg
        } else {
            gpui::rgba(0x00000000)
        })
        .font_family(X_ICON_FONT)
        .text_size(px(16.))
        .text_color(color)
        .when(enabled, |this| {
            this.hover(|s| s.bg(theme.hover_bg)).cursor_pointer()
        })
        .child(glyph)
        .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
            if enabled {
                this.execute_toolbar_action(action, cx);
            }
        }))
}

pub(crate) fn x_labeled_button(
    id: &'static str,
    glyph: &'static str,
    label: &'static str,
    trailing: &'static str,
    width: f32,
    enabled: bool,
    active: bool,
    theme: &ArchDarkTheme,
    action: ToolbarAction,
    cx: &mut Context<FinderView>,
) -> gpui::Stateful<gpui::Div> {
    let text_color = if enabled {
        theme.chrome_text
    } else {
        theme.chrome_text_disabled
    };
    div()
        .id(id)
        .w(px(width))
        .h(px(32.))
        .rounded(px(5.))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .bg(if active {
            theme.active_bg
        } else {
            gpui::rgba(0x00000000)
        })
        .when(enabled, |this| {
            this.hover(|s| s.bg(theme.hover_bg)).cursor_pointer()
        })
        .font_family(X_UI_FONT)
        .text_size(px(12.))
        .text_color(text_color)
        .child(
            div()
                .font_family(X_ICON_FONT)
                .text_size(px(15.))
                .text_color(if active { theme.accent } else { text_color })
                .child(glyph),
        )
        .child(div().child(label))
        .when(!trailing.is_empty(), |this| {
            this.child(
                div()
                    .font_family(X_ICON_FONT)
                    .text_size(px(9.))
                    .text_color(if enabled {
                        theme.chrome_text_dim
                    } else {
                        theme.chrome_text_disabled
                    })
                    .child(trailing),
            )
        })
        .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
            if enabled {
                this.execute_toolbar_action(action, cx);
            }
        }))
}

pub(crate) fn x_menu_item(
    glyph: &'static str,
    label: &'static str,
    action: ToolbarAction,
    theme: &ArchDarkTheme,
    cx: &mut Context<FinderView>,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(gpui::ElementId::Name(
            format!("toolbar-menu-{}", label).into(),
        ))
        .mx(px(4.))
        .px(px(10.))
        .py(px(7.))
        .rounded(px(4.))
        .flex()
        .items_center()
        .gap(px(10.))
        .font_family(X_UI_FONT)
        .text_size(px(12.))
        .text_color(theme.chrome_text)
        .hover(|s| s.bg(theme.hover_bg))
        .cursor_pointer()
        .child(
            div()
                .font_family(X_ICON_FONT)
                .text_size(px(15.))
                .text_color(theme.chrome_text)
                .child(glyph),
        )
        .child(label)
        .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
            this.execute_toolbar_action(action, cx);
        }))
}

/// Ítem de menú desplegable con marca de selección (usado por el menú Sort).
pub(crate) fn x_option_menu_item(
    id: &'static str,
    label: &'static str,
    selected: bool,
    action: ToolbarAction,
    theme: &ArchDarkTheme,
    cx: &mut Context<FinderView>,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .mx(px(4.))
        .px(px(10.))
        .py(px(7.))
        .rounded(px(4.))
        .flex()
        .items_center()
        .gap(px(8.))
        .font_family(X_UI_FONT)
        .text_size(px(12.))
        .text_color(if selected {
            theme.accent
        } else {
            theme.chrome_text
        })
        .hover(|s| s.bg(theme.hover_bg))
        .cursor_pointer()
        .child(
            div()
                .w(px(12.))
                .font_family(X_ICON_FONT)
                .text_size(px(11.))
                .text_color(theme.accent)
                .child(if selected { "\u{E73E}" } else { "" }),
        )
        .child(label)
        .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
            this.execute_toolbar_action(action, cx);
        }))
}

pub(crate) fn ctx_item(
    label: &str,
    theme: &ArchDarkTheme,
    cx: &mut Context<FinderView>,
    action: ContextMenuAction,
) -> gpui::Stateful<gpui::Div> {
    div()
        .px_3()
        .py(px(6.))
        .hover(|s| s.bg(theme.accent_dim).text_color(theme.text_primary))
        .text_color(theme.text_primary)
        .text_sm()
        .cursor_pointer()
        .rounded(px(4.))
        .mx(px(4.))
        .child(label.to_string())
        .id(gpui::ElementId::Name(format!("ctx_{}", label).into()))
        .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
            this.execute_context_action(action.clone(), cx);
        }))
}

/// Context-menu row that opens a submenu (e.g. Compress formats) on hover/click.
pub(crate) fn ctx_submenu_item(
    label: &str,
    theme: &ArchDarkTheme,
    cx: &mut Context<FinderView>,
    open: bool,
) -> gpui::Stateful<gpui::Div> {
    div()
        .px_3()
        .py(px(6.))
        .flex()
        .items_center()
        .justify_between()
        .hover(|s| s.bg(theme.accent_dim).text_color(theme.text_primary))
        .text_color(theme.text_primary)
        .text_sm()
        .cursor_pointer()
        .rounded(px(4.))
        .mx(px(4.))
        .when(open, |this| this.bg(theme.accent_dim))
        .child(label.to_string())
        .child(
            div()
                .text_xs()
                .text_color(theme.text_secondary)
                .child("\u{25B8}"),
        )
        .id(gpui::ElementId::Name(format!("ctx_{}", label).into()))
        .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
            if !this.context_menu.compress_submenu_open {
                this.context_menu.compress_submenu_open = true;
                this.context_menu.compress_submenu_y = event.position.y / px(1.);
                cx.notify();
            }
        }))
        .on_click(cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
            this.context_menu.compress_submenu_open = true;
            cx.notify();
        }))
}

pub(crate) fn ctx_item_red(
    label: &str,
    theme: &ArchDarkTheme,
    cx: &mut Context<FinderView>,
    action: ContextMenuAction,
) -> gpui::Stateful<gpui::Div> {
    div()
        .px_3()
        .py(px(6.))
        .hover(|s| s.bg(theme.accent_dim))
        .text_color(theme.accent_bright)
        .text_sm()
        .cursor_pointer()
        .rounded(px(4.))
        .mx(px(4.))
        .child(label.to_string())
        .id(gpui::ElementId::Name(format!("ctx_{}", label).into()))
        .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
            this.execute_context_action(action.clone(), cx);
        }))
}

/// Ítem del menú contextual de la barra lateral (favoritos).
pub(crate) fn sidebar_menu_item(
    label: &'static str,
    theme: &ArchDarkTheme,
    cx: &mut Context<FinderView>,
    action: SidebarMenuAction,
) -> gpui::Stateful<gpui::Div> {
    div()
        .px_3()
        .py(px(6.))
        .hover(|s| s.bg(theme.accent_dim).text_color(theme.text_primary))
        .text_color(theme.text_primary)
        .text_sm()
        .cursor_pointer()
        .rounded(px(4.))
        .mx(px(4.))
        .child(label)
        .id(gpui::ElementId::Name(
            format!("sidebar-menu-{}", label).into(),
        ))
        .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
            this.execute_sidebar_menu_action(action, cx);
        }))
}

pub(crate) fn ctx_section_header(label: &str, theme: &ArchDarkTheme) -> gpui::Div {
    div()
        .px_3()
        .py_1()
        .text_color(theme.text_secondary)
        .text_xs()
        .child(label.to_string())
}

pub(crate) fn ctx_sep(theme: &ArchDarkTheme) -> gpui::Div {
    div().h(px(1.)).bg(theme.border_light).mx_2().my_1()
}
