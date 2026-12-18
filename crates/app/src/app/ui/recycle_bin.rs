use super::super::*;
use super::widgets::*;

fn recycle_button(
    id: &'static str,
    label: &str,
    primary: bool,
    danger: bool,
    enabled: bool,
    theme: &ArchDarkTheme,
    listener: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> gpui::Stateful<gpui::Div> {
    let base_bg = if danger {
        theme.accent
    } else if primary {
        theme.accent
    } else {
        theme.bg_secondary
    };
    div()
        .id(id)
        .h(px(30.))
        .px(px(12.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .text_sm()
        .border_1()
        .border_color(if danger || primary {
            theme.accent
        } else {
            theme.border
        })
        .bg(if enabled { base_bg } else { theme.bg_tertiary })
        .text_color(if !enabled {
            theme.chrome_text_disabled
        } else if danger || primary {
            gpui::rgba(0xffffffff)
        } else {
            theme.text_primary
        })
        .when(enabled, |this| {
            this.cursor_pointer()
                .hover(|style| style.opacity(0.88))
                .on_click(listener)
        })
        .child(label.to_string())
}

impl FinderView {
    /// Full-page body for the built-in Recycle Bin tab.
    pub(crate) fn render_recycle_bin_page(
        &mut self,
        _window: &Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let theme = self.theme;
        let items = self.recycle_items.clone();
        let selected = self.recycle_selected.clone();
        let error = self.recycle_error.clone();
        let status = self.status_text.clone();
        let confirm = self.recycle_confirm.clone();
        let all_selected = !items.is_empty() && selected.len() == items.len();

        let has_selection = !selected.is_empty();
        let has_items = !items.is_empty();

        let toolbar = div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap(px(8.))
            .child(recycle_button(
                "recycle-restore",
                tr(Key::RecycleRestoreSelected),
                true,
                false,
                has_selection,
                &theme,
                cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                    this.recycle_restore_selected(cx);
                }),
            ))
            .child(recycle_button(
                "recycle-delete",
                tr(Key::RecycleDeletePermanently),
                false,
                true,
                has_selection,
                &theme,
                cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                    this.recycle_request_delete_selected(cx);
                }),
            ))
            .child(recycle_button(
                "recycle-empty",
                tr(Key::RecycleEmptyButton),
                false,
                true,
                has_items,
                &theme,
                cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                    this.recycle_request_empty(cx);
                }),
            ))
            .child(recycle_button(
                "recycle-select-all",
                tr(Key::RecycleSelectAll),
                false,
                false,
                has_items,
                &theme,
                cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                    this.recycle_select_all(cx);
                }),
            ))
            .child(recycle_button(
                "recycle-refresh",
                tr(Key::RecycleRefresh),
                false,
                false,
                true,
                &theme,
                cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                    this.refresh_recycle_bin(cx);
                }),
            ));

        let header = || {
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .h(px(30.))
                .px(px(12.))
                .border_b_1()
                .border_color(theme.border)
                .bg(theme.bg_secondary)
                .text_xs()
                .text_color(theme.text_secondary)
                .child(
                    div()
                        .w(px(18.))
                        .flex_shrink_0()
                        .font_family(X_ICON_FONT)
                        .text_size(px(12.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(if all_selected { "\u{E73E}" } else { "" }),
                )
                .child(div().w(px(260.)).flex_shrink_0().child(tr(Key::Name)))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .child(tr(Key::RecycleOriginalLocation)),
                )
                .child(
                    div()
                        .w(px(134.))
                        .flex_shrink_0()
                        .child(tr(Key::RecycleDeleted)),
                )
                .child(
                    div()
                        .w(px(80.))
                        .flex_shrink_0()
                        .flex()
                        .justify_end()
                        .child(tr(Key::Size)),
                )
        };

        let mut rows: Vec<gpui::AnyElement> = Vec::new();
        for (index, item) in items.iter().enumerate() {
            let is_selected = selected.contains(&item.id);
            let id = item.id.clone();
            let id_for_click = item.id.clone();
            let row = div()
                .id(gpui::ElementId::Name(
                    format!("recycle-item-{}", index).into(),
                ))
                .flex()
                .items_center()
                .gap(px(10.))
                .h(px(30.))
                .px(px(12.))
                .border_b_1()
                .border_color(theme.border)
                .bg(if is_selected {
                    gpui::rgba(0xE6394626)
                } else {
                    gpui::rgba(0x00000000)
                })
                .hover(|style| style.bg(theme.bg_hover))
                .cursor_pointer()
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                        let id = id_for_click.clone();
                        if event.click_count >= 2 {
                            this.recycle_restore_ids(std::slice::from_ref(&id), cx);
                            return;
                        }
                        if event.modifiers.control {
                            if !this.recycle_selected.remove(&id) {
                                this.recycle_selected.insert(id);
                            }
                        } else {
                            this.recycle_selected.clear();
                            this.recycle_selected.insert(id);
                        }
                        cx.notify();
                    }),
                )
                .child(
                    div()
                        .w(px(18.))
                        .flex_shrink_0()
                        .w(px(14.))
                        .h(px(14.))
                        .rounded(px(3.))
                        .border_1()
                        .border_color(if is_selected {
                            theme.accent
                        } else {
                            theme.chrome_border
                        })
                        .bg(if is_selected {
                            theme.accent
                        } else {
                            gpui::rgba(0x00000000)
                        })
                        .flex()
                        .items_center()
                        .justify_center()
                        .font_family(X_ICON_FONT)
                        .text_size(px(9.))
                        .text_color(gpui::white())
                        .child(if is_selected { "\u{E73E}" } else { "" }),
                )
                .child(
                    div()
                        .w(px(260.))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .gap_2()
                        .min_w(px(0.))
                        .child(div().flex_shrink_0().text_sm().child(if item.is_dir {
                            "📁"
                        } else {
                            "📄"
                        }))
                        .child(
                            div()
                                .min_w(px(0.))
                                .truncate()
                                .text_sm()
                                .text_color(theme.text_primary)
                                .child(item.name.clone()),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .text_sm()
                        .text_color(theme.text_secondary)
                        .child(item.original_path.clone()),
                )
                .child(
                    div()
                        .w(px(134.))
                        .flex_shrink_0()
                        .text_xs()
                        .text_color(theme.text_secondary)
                        .child(format_deleted_timestamp(item.deleted_at)),
                )
                .child(
                    div()
                        .w(px(80.))
                        .flex_shrink_0()
                        .flex()
                        .justify_end()
                        .text_xs()
                        .text_color(theme.text_secondary)
                        .child(format_size(item.size)),
                );
            let _ = id;
            rows.push(row.into_any_element());
        }

        let table_body: gpui::AnyElement = if items.is_empty() {
            div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_3()
                .py(px(86.))
                .child(
                    div()
                        .font_family(X_ICON_FONT)
                        .text_size(px(46.))
                        .text_color(theme.chrome_text_dim)
                        .child("\u{E74D}"),
                )
                .child(
                    div()
                        .text_lg()
                        .text_color(theme.text_primary)
                        .child(tr(Key::RecycleEmptyTitle)),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.text_secondary)
                        .child(tr(Key::RecycleEmptyHint)),
                )
                .into_any_element()
        } else {
            div().flex().flex_col().children(rows).into_any_element()
        };

        let content = div()
            .w_full()
            .max_w(px(1080.))
            .px(px(24.))
            .py(px(30.))
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .font_family(X_ICON_FONT)
                            .text_size(px(26.))
                            .text_color(theme.accent)
                            .child("\u{E74D}"),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(26.))
                                    .text_color(theme.text_primary)
                                    .child(tr(Key::RecycleBin)),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(theme.text_secondary)
                                    .child(tr(Key::RecycleSubtitle)),
                            ),
                    ),
            )
            .child(toolbar)
            .when_some(error, |this, message| {
                this.child(
                    div()
                        .text_xs()
                        .text_color(theme.accent_bright)
                        .child(message),
                )
            })
            .child(
                div()
                    .text_xs()
                    .text_color(theme.text_secondary)
                    .child(status.to_string()),
            )
            .child(
                div()
                    .w_full()
                    .rounded(px(8.))
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.bg_primary)
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .child(header())
                    .child(table_body),
            );

        let mut page = div()
            .id("recycle-bin-page")
            .relative()
            .flex_1()
            .min_h(px(0.))
            .w_full()
            .bg(theme.bg_primary)
            .child(
                div()
                    .id("recycle-bin-scroll")
                    .flex_1()
                    .min_h(px(0.))
                    .w_full()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(content),
            );

        if let Some(confirm_action) = confirm {
            let (title, desc, confirm_label) = match &confirm_action {
                RecycleConfirm::EmptyAll => (
                    tr(Key::RecycleConfirmEmptyTitle),
                    tf(
                        Key::RecycleConfirmEmptyDesc,
                        &[&self.recycle_items.len().to_string()],
                    ),
                    tr(Key::RecycleEmptyButton),
                ),
                RecycleConfirm::DeleteSelected(ids) => (
                    tr(Key::RecycleConfirmDeleteTitle),
                    tf(Key::RecycleConfirmDeleteDesc, &[&ids.len().to_string()]),
                    tr(Key::RecycleDeletePermanently),
                ),
            };
            let modal = div()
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
                        .rounded(px(8.))
                        .p_4()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(div().text_lg().text_color(theme.text_primary).child(title))
                        .child(div().text_sm().text_color(theme.text_secondary).child(desc))
                        .child(
                            div()
                                .flex()
                                .justify_end()
                                .gap_2()
                                .child(
                                    dialog_button(
                                        tr(Key::Cancel),
                                        &theme,
                                        false,
                                        cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                                            this.recycle_cancel_confirm(cx);
                                        }),
                                    )
                                    .into_any_element(),
                                )
                                .child(
                                    dialog_button(
                                        confirm_label,
                                        &theme,
                                        true,
                                        cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                                            this.recycle_confirm_current(cx);
                                        }),
                                    )
                                    .into_any_element(),
                                ),
                        ),
                );
            page = page.child(modal);
        }

        page.into_any_element()
    }
}
