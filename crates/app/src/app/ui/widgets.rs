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
            theme.text_primary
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

pub(crate) fn dialog_overlay(
    title: &str,
    display: String,
    ok_text: &str,
    cancel_text: &str,
    kind: DialogKind,
    theme: &ArchDarkTheme,
    cx: &mut Context<FinderView>,
) -> gpui::AnyElement {
    let ok_kind = kind;
    let cancel_kind = kind;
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
                        .bg(theme.bg_primary)
                        .border_1()
                        .border_color(theme.border)
                        .rounded(px(4.))
                        .px_2()
                        .py_1()
                        .text_sm()
                        .text_color(theme.text_primary)
                        .child(display),
                )
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .justify_end()
                        .child(dialog_button(
                            ok_text,
                            theme,
                            true,
                            cx.listener(move |this, _: &gpui::ClickEvent, _, cx| match ok_kind {
                                DialogKind::Rename => this.do_rename(cx),
                                DialogKind::Create => this.do_create(cx),
                                DialogKind::BulkRename => this.do_bulk_rename(cx),
                            }),
                        ))
                        .child(dialog_button(
                            cancel_text,
                            theme,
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

pub(crate) fn search_caret(theme: &ArchDarkTheme, visible: bool) -> gpui::Div {
    div()
        .w(px(2.))
        .h(px(16.))
        .rounded(px(1.))
        .flex_shrink_0()
        .bg(theme.accent)
        .opacity(if visible { 1.0 } else { 0.0 })
}

// ─── Explorer-style top bar helpers ───────────────────────────

pub(crate) fn x_top_bar_bg() -> gpui::Rgba {
    gpui::rgb(0x202020)
}
pub(crate) fn x_tab_bar_bg() -> gpui::Rgba {
    gpui::rgb(0x1b1b1b)
}
pub(crate) fn x_field_bg() -> gpui::Rgba {
    gpui::rgb(0x2d2d2d)
}
pub(crate) fn x_field_hover() -> gpui::Rgba {
    gpui::rgb(0x363636)
}
pub(crate) fn x_hover_bg() -> gpui::Rgba {
    gpui::rgba(0xffffff12)
}
pub(crate) fn x_active_bg() -> gpui::Rgba {
    gpui::rgba(0xffffff1f)
}
pub(crate) fn x_border_color() -> gpui::Rgba {
    gpui::rgba(0xffffff1a)
}
pub(crate) fn x_text_color() -> gpui::Rgba {
    gpui::rgb(0xf0f0f0)
}
pub(crate) fn x_text_dim() -> gpui::Rgba {
    gpui::rgb(0xa6a6a6)
}
pub(crate) fn x_text_disabled() -> gpui::Rgba {
    gpui::rgb(0x6b6b6b)
}

pub(crate) fn x_toolbar_sep() -> gpui::Div {
    div()
        .w(px(1.))
        .h(px(20.))
        .bg(x_border_color())
        .ml(px(5.))
        .mr(px(5.))
}

/// Custom caption button (minimize / maximize-restore / close) for the frameless window.
pub(crate) fn x_caption_button(
    id: &'static str,
    glyph: &'static str,
    close: bool,
    action: CaptionAction,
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
        .text_color(x_text_color())
        .cursor_pointer()
        .when(close, |this| {
            this.hover(|s| s.bg(gpui::rgb(0xc42b1c)).text_color(gpui::rgb(0xffffff)))
        })
        .when(!close, |this| this.hover(|s| s.bg(x_hover_bg())))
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
        x_text_disabled()
    } else if active {
        theme.accent
    } else {
        x_text_color()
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
            x_active_bg()
        } else {
            gpui::rgba(0x00000000)
        })
        .font_family(X_ICON_FONT)
        .text_size(px(16.))
        .text_color(color)
        .when(enabled, |this| {
            this.hover(|s| s.bg(x_hover_bg())).cursor_pointer()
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
        x_text_color()
    } else {
        x_text_disabled()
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
            x_active_bg()
        } else {
            gpui::rgba(0x00000000)
        })
        .when(enabled, |this| {
            this.hover(|s| s.bg(x_hover_bg())).cursor_pointer()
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
                        x_text_dim()
                    } else {
                        x_text_disabled()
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
        .text_color(x_text_color())
        .hover(|s| s.bg(x_hover_bg()))
        .cursor_pointer()
        .child(
            div()
                .font_family(X_ICON_FONT)
                .text_size(px(15.))
                .text_color(x_text_color())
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
            x_text_color()
        })
        .hover(|s| s.bg(x_hover_bg()))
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
