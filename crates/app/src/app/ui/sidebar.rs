use super::super::*;

impl FinderView {
    /// Left sidebar: favorites / pinned folders and shortcut hints.
    pub(crate) fn render_sidebar(&mut self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let theme = &self.theme;
        let update_available = self.update_available().is_some();
        let drop_hover_index = self
            .file_drag
            .as_ref()
            .filter(|drag| drag.dragging)
            .and_then(|drag| match drag.hover.as_ref() {
                Some(DropDestination::SidebarFavorite(index)) => Some(*index),
                _ => None,
            });
        div()
            .w(px(180.))
            .flex_shrink_0()
            .min_h(px(0.))
            .bg(theme.bg_secondary)
            .border_r_1()
            .border_color(theme.border)
            .flex()
            .flex_col()
            .id("sidebar")
            .child(
                div()
                    .id("sidebar-scroll")
                    .w_full()
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex_shrink_0()
                            .px_2()
                            .py_1()
                            .text_color(theme.text_secondary)
                            .text_xs()
                            .child(tr(Key::Favorites)),
                    )
                    .children(self.favorites.iter().enumerate().map(|(fav_index, fav)| {
                        let fav_path = fav.path.clone();
                        let fav_path_new_tab = fav.path.clone();
                        let fav_path_drag = fav.path.to_string_lossy().to_string();
                        let fav_name_drag = fav.name.clone();
                        let icon = fav.icon.clone();
                        let name = fav.name.clone();
                        let pinned = fav.pinned;
                        let fav_shell_target = fav.shell_target.clone();
                        let fav_shell_target_middle = fav.shell_target.clone();
                        let fav_name_middle = fav.name.clone();
                        let fav_name_click = fav.name.clone();
                        let drive_info = favorite_drive_info(fav);
                        let drop_hover = drop_hover_index == Some(fav_index);
                        let base = div()
                            .flex_shrink_0()
                            .rounded(px(4.))
                            .mx_1()
                            .when(drop_hover, |s| s.bg(theme.selection_bg))
                            .hover(|s| s.bg(theme.bg_hover))
                            .text_color(theme.text_primary)
                            .text_sm()
                            .cursor_pointer()
                            .id(gpui::ElementId::Name(
                                format!("fav_{}", fav.path.display()).into(),
                            ))
                            .on_mouse_down(
                                gpui::MouseButton::Left,
                                cx.listener(move |this, event: &gpui::MouseDownEvent, _, _| {
                                    if pinned {
                                        this.folder_drag = Some(FolderDragState {
                                            path: fav_path_drag.clone(),
                                            name: fav_name_drag.clone(),
                                            from_index: Some(fav_index),
                                            start: event.position,
                                            current: event.position,
                                            dragging: false,
                                        });
                                    }
                                }),
                            )
                            .on_mouse_down(
                                gpui::MouseButton::Middle,
                                cx.listener(move |this, _: &gpui::MouseDownEvent, _, cx| {
                                    if let Some(target) = fav_shell_target_middle.as_deref() {
                                        this.open_shell_target_in_new_tab(
                                            target,
                                            &fav_name_middle,
                                            cx,
                                        );
                                    } else {
                                        this.open_in_new_tab(fav_path_new_tab.clone(), cx);
                                    }
                                    cx.stop_propagation();
                                }),
                            )
                            .on_mouse_down(
                                gpui::MouseButton::Right,
                                cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                                    this.sidebar_menu.visible = true;
                                    this.sidebar_menu.x = event.position.x;
                                    this.sidebar_menu.y = event.position.y;
                                    this.sidebar_menu.favorite_index = fav_index;
                                    this.context_menu.visible = false;
                                    this.new_menu_visible = false;
                                    this.view_menu_visible = false;
                                    this.sort_menu_visible = false;
                                    cx.notify();
                                    cx.stop_propagation();
                                }),
                            )
                            .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
                                if this.is_dragging_interaction() {
                                    return;
                                }
                                if let Some(target) = fav_shell_target.as_deref() {
                                    this.navigate_to_shell_target(target, &fav_name_click, cx);
                                } else {
                                    this.navigate_to(fav_path.clone(), cx);
                                }
                            }));
                        if let Some(info) = drive_info {
                            // Unidad de disco: label + barra de uso + "X GB free of Y GB"
                            base.h(px(SIDEBAR_DRIVE_ROW_HEIGHT))
                                .px_2()
                                .flex()
                                .flex_col()
                                .justify_center()
                                .gap_1()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .min_w(px(0.))
                                        .child(div().flex_shrink_0().child(icon))
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w(px(0.))
                                                .truncate()
                                                .text_size(px(13.))
                                                .child(info.title),
                                        ),
                                )
                                .child(
                                    div()
                                        .w_full()
                                        .h(px(6.))
                                        .rounded(px(2.))
                                        .bg(theme.drive_track)
                                        .child(
                                            div()
                                                .h_full()
                                                .rounded(px(2.))
                                                .bg(theme.drive_fill)
                                                .w(relative(info.used_fraction.clamp(0.0, 1.0))),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.text_secondary)
                                        .whitespace_nowrap()
                                        .child(info.capacity_text),
                                )
                        } else {
                            base.flex()
                                .items_center()
                                .gap_2()
                                .px_2()
                                .py_1()
                                .child(div().flex_1().min_w(px(0.)).truncate().child(format!(
                                    "{} {}",
                                    icon,
                                    favorite_display_name(&name, &fav.path)
                                )))
                                .when(pinned, |this| {
                                    this.child(
                                        div()
                                            .id(gpui::ElementId::Name(
                                                format!("fav_remove_{}", fav_index).into(),
                                            ))
                                            .text_xs()
                                            .text_color(theme.text_secondary)
                                            .hover(|s| s.text_color(theme.accent))
                                            .cursor_pointer()
                                            .child("✕")
                                            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                                                cx.stop_propagation();
                                            })
                                            .on_click(cx.listener(
                                                move |this, _: &gpui::ClickEvent, _, cx| {
                                                    this.remove_pinned_favorite(fav_index, cx);
                                                    cx.stop_propagation();
                                                },
                                            )),
                                    )
                                })
                        }
                    })),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .mx_2()
                    .my_1()
                    .h(px(1.))
                    .bg(theme.border),
            )
            .child(
                div()
                    .id("open-recycle-bin")
                    .flex_shrink_0()
                    .mx_1()
                    .rounded(px(4.))
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .py_2()
                    .text_color(theme.text_primary)
                    .text_sm()
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.bg_hover))
                    .child(
                        div()
                            .font_family(X_ICON_FONT)
                            .text_size(px(15.))
                            .text_color(theme.text_secondary)
                            .child("\u{E74D}"),
                    )
                    .child(tr(Key::RecycleBin))
                    .on_click(cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                        this.open_recycle_bin_tab(cx);
                    })),
            )
            .child(
                div()
                    .id("open-settings")
                    .flex_shrink_0()
                    .mx_1()
                    .rounded(px(4.))
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .py_2()
                    .text_color(theme.text_primary)
                    .text_sm()
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.bg_hover))
                    .child(
                        div()
                            .font_family(X_ICON_FONT)
                            .text_size(px(15.))
                            .text_color(if update_available {
                                theme.accent
                            } else {
                                theme.text_secondary
                            })
                            .child("\u{E713}"),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_w(px(0.))
                            .gap(px(1.))
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(theme.text_primary)
                                    .child(tr(Key::Settings)),
                            )
                            .when(update_available, |this| {
                                this.child(
                                    div()
                                        .text_size(px(10.))
                                        .line_height(px(12.))
                                        .text_color(theme.accent)
                                        .truncate()
                                        .child(tr(Key::SidebarUpdateAvailable)),
                                )
                            }),
                    )
                    .on_click(cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                        this.open_settings_tab(cx);
                    })),
            )
    }
}
