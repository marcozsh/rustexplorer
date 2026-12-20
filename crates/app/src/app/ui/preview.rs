use super::super::*;
use super::widgets::*;

pub(crate) fn build_preview_body(
    preview_content: Option<&PreviewContent>,
    preview_image: &PreviewImageState,
    preview_app_icon: Option<&Arc<RenderImage>>,
    preview_path: Option<&str>,
    pdf_page: u32,
    pdf_page_count: u32,
    theme: &ArchDarkTheme,
    cx: &mut Context<FinderView>,
) -> gpui::AnyElement {
    if let Some(content) = preview_content {
        match content {
            PreviewContent::Text(text) => div()
                .id("preview-content")
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .bg(theme.bg_primary)
                .child(
                    div()
                        .p_4()
                        .text_color(theme.text_primary)
                        .text_size(px(14.))
                        .line_height(gpui::relative(1.55))
                        .child(text.clone()),
                )
                .into_any_element(),
            PreviewContent::Image { path, .. } => {
                let image_element: gpui::AnyElement = match preview_image {
                    PreviewImageState::Ready(image) => div()
                        .w_full()
                        .h(px(320.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(theme.bg_primary)
                        .rounded(px(6.))
                        .overflow_hidden()
                        .child(
                            img(image.clone())
                                .size_full()
                                .object_fit(ObjectFit::Contain),
                        )
                        .into_any_element(),
                    PreviewImageState::Loading => div()
                        .w_full()
                        .h(px(220.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(theme.bg_primary)
                        .rounded(px(6.))
                        .child(
                            div()
                                .text_color(theme.text_secondary)
                                .text_sm()
                                .child(tr(Key::PreviewLoading)),
                        )
                        .into_any_element(),
                    PreviewImageState::Failed | PreviewImageState::None => {
                        let fallback_color = theme.text_secondary;
                        div()
                            .w_full()
                            .h(px(320.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(theme.bg_primary)
                            .rounded(px(6.))
                            .overflow_hidden()
                            .child(
                                img(PathBuf::from(path))
                                    .size_full()
                                    .object_fit(ObjectFit::Contain)
                                    .with_fallback(move || {
                                        div()
                                            .text_color(fallback_color)
                                            .text_sm()
                                            .child(tr(Key::PreviewLoadFailed))
                                            .into_any_element()
                                    }),
                            )
                            .into_any_element()
                    }
                };
                let file_name = std::path::Path::new(path)
                    .file_name()
                    .map(|name| name.to_string_lossy().to_string())
                    .unwrap_or_else(|| path.clone());
                div()
                    .id("preview-content")
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .p_4()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .child(image_element)
                    .child(
                        div()
                            .w_full()
                            .text_color(theme.text_primary)
                            .text_sm()
                            .child(file_name),
                    )
                    .child(
                        div()
                            .w_full()
                            .text_color(theme.text_secondary)
                            .text_xs()
                            .child(path.clone()),
                    )
                    .into_any_element()
            }
            PreviewContent::Video { path } => {
                let app_icon = preview_app_icon.cloned();
                let image_element: gpui::AnyElement = match preview_image {
                    PreviewImageState::Ready(image) => div()
                        .relative()
                        .w_full()
                        .h(px(320.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(theme.bg_primary)
                        .rounded(px(6.))
                        .overflow_hidden()
                        .child(
                            img(image.clone())
                                .size_full()
                                .object_fit(ObjectFit::Contain),
                        )
                        .when_some(app_icon.clone(), |this, icon| {
                            this.child(
                                div()
                                    .absolute()
                                    .right(px(10.))
                                    .bottom(px(10.))
                                    .w(px(44.))
                                    .h(px(44.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(img(icon).size_full().object_fit(ObjectFit::Contain)),
                            )
                        })
                        .into_any_element(),
                    PreviewImageState::Loading => div()
                        .w_full()
                        .h(px(220.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(theme.bg_primary)
                        .rounded(px(6.))
                        .child(
                            div()
                                .text_color(theme.text_secondary)
                                .text_sm()
                                .child(tr(Key::PreviewLoading)),
                        )
                        .into_any_element(),
                    PreviewImageState::Failed | PreviewImageState::None => div()
                        .w_full()
                        .h(px(220.))
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap_2()
                        .bg(theme.bg_primary)
                        .rounded(px(6.))
                        .when_some(app_icon, |this, icon| {
                            this.child(
                                div()
                                    .w(px(48.))
                                    .h(px(48.))
                                    .child(img(icon).size_full().object_fit(ObjectFit::Contain)),
                            )
                        })
                        .child(
                            div()
                                .text_color(theme.text_secondary)
                                .text_sm()
                                .child(tr(Key::PreviewLoadFailed)),
                        )
                        .into_any_element(),
                };
                let file_name = std::path::Path::new(path)
                    .file_name()
                    .map(|name| name.to_string_lossy().to_string())
                    .unwrap_or_else(|| path.clone());
                div()
                    .id("preview-content")
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .p_4()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .child(image_element)
                    .child(
                        div()
                            .w_full()
                            .text_color(theme.text_primary)
                            .text_sm()
                            .child(file_name),
                    )
                    .child(
                        div()
                            .w_full()
                            .text_color(theme.text_secondary)
                            .text_xs()
                            .child(path.clone()),
                    )
                    .into_any_element()
            }
            PreviewContent::Pdf { path } => {
                let page_element: gpui::AnyElement = match preview_image {
                    PreviewImageState::Ready(image) => div()
                        .w_full()
                        .h(px(460.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(theme.pdf_page_bg)
                        .rounded(px(6.))
                        .overflow_hidden()
                        .child(
                            img(image.clone())
                                .size_full()
                                .object_fit(ObjectFit::Contain),
                        )
                        .into_any_element(),
                    PreviewImageState::Loading => div()
                        .w_full()
                        .h(px(240.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(theme.bg_primary)
                        .rounded(px(6.))
                        .child(
                            div()
                                .text_color(theme.text_secondary)
                                .text_sm()
                                .child(tr(Key::PreviewPdfRendering)),
                        )
                        .into_any_element(),
                    PreviewImageState::Failed | PreviewImageState::None => div()
                        .w_full()
                        .h(px(160.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(theme.bg_primary)
                        .rounded(px(6.))
                        .child(
                            div()
                                .text_color(theme.text_secondary)
                                .text_sm()
                                .child(tr(Key::PreviewPdfFailed)),
                        )
                        .into_any_element(),
                };
                let file_name = std::path::Path::new(path)
                    .file_name()
                    .map(|name| name.to_string_lossy().to_string())
                    .unwrap_or_else(|| path.clone());
                let mut body = div()
                    .id("preview-content")
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .p_4()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .child(page_element);
                if pdf_page_count > 1 {
                    body = body.child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(if pdf_page > 0 {
                                dialog_button(
                                    tr(Key::PreviewPrevious),
                                    theme,
                                    false,
                                    cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                                        let page = this.pdf_page.saturating_sub(1);
                                        this.request_pdf_page(page, cx);
                                    }),
                                )
                                .into_any_element()
                            } else {
                                div().into_any_element()
                            })
                            .child(div().text_color(theme.text_primary).text_sm().child(tf(
                                Key::PreviewPageOf,
                                &[&(pdf_page + 1).to_string(), &pdf_page_count.to_string()],
                            )))
                            .child(if pdf_page + 1 < pdf_page_count {
                                dialog_button(
                                    tr(Key::PreviewNext),
                                    theme,
                                    false,
                                    cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                                        let page = this.pdf_page + 1;
                                        this.request_pdf_page(page, cx);
                                    }),
                                )
                                .into_any_element()
                            } else {
                                div().into_any_element()
                            }),
                    );
                }
                body.child(
                    div()
                        .w_full()
                        .text_color(theme.text_primary)
                        .text_sm()
                        .child(file_name),
                )
                .child(
                    div()
                        .w_full()
                        .text_color(theme.text_secondary)
                        .text_xs()
                        .child(path.clone()),
                )
                .into_any_element()
            }
            PreviewContent::Directory {
                file_count,
                total_size,
            } => div()
                .id("preview-content")
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .p_4()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .text_color(theme.text_primary)
                        .text_lg()
                        .child(tr(Key::PreviewFolder)),
                )
                .child(
                    div()
                        .text_color(theme.text_primary)
                        .text_sm()
                        .child(tf(Key::PreviewItemsCount, &[&file_count.to_string()])),
                )
                .child(
                    div()
                        .text_color(theme.text_secondary)
                        .text_sm()
                        .child(tf(Key::PreviewSize, &[&format_size(*total_size)])),
                )
                .into_any_element(),
            PreviewContent::Binary { size, mime_type } => div()
                .id("preview-content")
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .p_4()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .text_color(theme.text_primary)
                        .text_lg()
                        .child(tr(Key::PreviewBinary)),
                )
                .child(
                    div()
                        .text_color(theme.text_primary)
                        .text_sm()
                        .child(tf(Key::PreviewSize, &[&format_size(*size)])),
                )
                .child(
                    div()
                        .text_color(theme.text_secondary)
                        .text_sm()
                        .child(tf(Key::PreviewType, &[mime_type.as_str()])),
                )
                .into_any_element(),
            PreviewContent::Error(message) => div()
                .id("preview-content")
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .p_4()
                .child(
                    div()
                        .text_color(theme.accent_bright)
                        .text_sm()
                        .child(tf(Key::PreviewError, &[message.as_str()])),
                )
                .into_any_element(),
        }
    } else if let Some(path) = preview_path {
        div()
            .id("preview-content")
            .flex_1()
            .min_h(px(0.))
            .p_4()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_color(theme.text_primary)
                    .text_sm()
                    .child(tr(Key::PreviewSelectFile)),
            )
            .child(
                div()
                    .text_color(theme.text_secondary)
                    .text_xs()
                    .child(path.to_string()),
            )
            .into_any_element()
    } else {
        div()
            .id("preview-content")
            .flex_1()
            .min_h(px(0.))
            .p_4()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(
                div()
                    .text_color(theme.text_secondary)
                    .text_sm()
                    .child(tr(Key::PreviewSelectFileSpace)),
            )
            .into_any_element()
    }
}

impl FinderView {
    /// Preview panel (resize handle + content). Returns an empty list when hidden.
    pub(crate) fn render_preview_panel(&mut self, cx: &mut Context<Self>) -> Vec<gpui::AnyElement> {
        if !self.preview_visible {
            return Vec::new();
        }
        let preview_app_icon = match self.preview_content.as_ref() {
            Some(PreviewContent::Video { path }) => {
                let video_path = path.clone();
                let ext = std::path::Path::new(&video_path)
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .unwrap_or("")
                    .to_string();
                self.ensure_icon(&video_path, false, &ext)
            }
            _ => None,
        };
        let theme = &self.theme;
        let preview_width = self.preview_width;
        let preview_resizing = self.preview_resizing;
        let preview_body = build_preview_body(
            self.preview_content.as_ref(),
            &self.preview_image,
            preview_app_icon.as_ref(),
            self.preview_path.as_deref(),
            self.pdf_page,
            self.pdf_page_count,
            theme,
            cx,
        );
        vec![
            div()
                .id("preview-resize-handle")
                .w(px(PREVIEW_RESIZE_HANDLE_WIDTH))
                .flex_shrink_0()
                .h_full()
                .bg(if preview_resizing {
                    theme.accent
                } else {
                    theme.border
                })
                .hover(|s| s.bg(theme.accent))
                .cursor(gpui::CursorStyle::ResizeLeftRight)
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                        this.preview_resizing = true;
                        this.preview_resize_start_x = event.position.x / px(1.);
                        this.preview_resize_start_width = this.preview_width;
                        cx.notify();
                        cx.stop_propagation();
                    }),
                )
                .into_any_element(),
            div()
                .w(px(preview_width))
                .flex_shrink_0()
                .min_h(px(0.))
                .bg(theme.bg_secondary)
                .border_l_1()
                .border_color(theme.border)
                .flex()
                .flex_col()
                .child(
                    div()
                        .h(px(36.))
                        .border_b_1()
                        .border_color(theme.border)
                        .flex()
                        .items_center()
                        .px_3()
                        .child(
                            div()
                                .text_sm()
                                .text_color(theme.text_primary)
                                .child(tr(Key::PreviewTitle)),
                        )
                        .child(div().flex_1())
                        .child(
                            div()
                                .text_sm()
                                .text_color(theme.text_secondary)
                                .id("close-preview")
                                .hover(|s| s.text_color(theme.accent))
                                .cursor_pointer()
                                .child("✕")
                                .on_click(cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                                    this.close_preview(cx);
                                })),
                        ),
                )
                .child(preview_body)
                .into_any_element(),
        ]
    }
}
