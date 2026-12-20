use super::super::*;

impl FinderView {
    /// Replace the preview image, scheduling the previous GPU-backed image for
    /// sprite-atlas cleanup on the next render.
    pub(crate) fn replace_preview_image(&mut self, next: PreviewImageState) {
        let old = std::mem::replace(&mut self.preview_image, next);
        if let PreviewImageState::Ready(image) = old {
            self.pending_drop_images.push(image);
        }
    }

    pub(crate) fn show_preview_for(&mut self, path: &str, cx: &mut Context<Self>) {
        if self.in_shell() && self.shell_items.contains_key(path) {
            self.show_shell_preview_for(path, cx);
            return;
        }
        self.show_preview_for_local(path, path, cx);
    }

    /// Preview for a portable shell item: stream it to the local cache (or show
    /// folder info) and then reuse the normal local-file preview pipeline.
    fn show_shell_preview_for(&mut self, target: &str, cx: &mut Context<Self>) {
        self.preview_visible = true;
        self.preview_path = Some(target.to_string());
        self.replace_preview_image(PreviewImageState::None);
        self.pdf_page = 0;
        self.pdf_page_count = 0;
        let Some(entry) = self.shell_items.get(target).cloned() else {
            self.preview_content = Some(PreviewContent::Error(
                tr(Key::StatusPortableItemUnavailable).to_string(),
            ));
            cx.notify();
            return;
        };
        if entry.is_dir {
            self.preview_content = Some(PreviewContent::Directory {
                file_count: 0,
                total_size: 0,
            });
            cx.notify();
            return;
        }
        self.preview_content = Some(PreviewContent::Text(
            tr(Key::PreviewLoadingDevice).to_string(),
        ));
        let expected_path = target.to_string();
        let task = cx
            .background_executor()
            .spawn(async move { portable::extract_to_cache(&entry) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                if view.preview_path.as_deref() != Some(expected_path.as_str()) {
                    return;
                }
                match result {
                    Ok(local_path) => {
                        let local = local_path.to_string_lossy().to_string();
                        view.show_preview_for_local(&expected_path, &local, cx);
                    }
                    Err(error) => {
                        view.preview_content = Some(PreviewContent::Error(tf(
                            Key::PreviewPortableError,
                            &[&error],
                        )));
                        view.replace_preview_image(PreviewImageState::None);
                        cx.notify();
                    }
                }
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn show_preview_for_local(
        &mut self,
        display_path: &str,
        local_file: &str,
        cx: &mut Context<Self>,
    ) {
        let p = PathBuf::from(local_file);
        let content = preview::generate_preview(&p);
        let media_path = match &content {
            PreviewContent::Image { path, .. } | PreviewContent::Video { path } => {
                Some(path.clone())
            }
            _ => None,
        };
        let pdf_path = match &content {
            PreviewContent::Pdf { path } => Some(path.clone()),
            _ => None,
        };
        self.preview_content = Some(content);
        self.preview_path = Some(display_path.to_string());
        self.preview_visible = true;
        self.pdf_page = 0;
        self.pdf_page_count = 0;
        self.replace_preview_image(if media_path.is_some() || pdf_path.is_some() {
            PreviewImageState::Loading
        } else {
            PreviewImageState::None
        });

        if let Some(image_path) = media_path {
            let expected_path = display_path.to_string();
            let task = cx.background_executor().spawn(async move {
                icons::generate_thumbnail_png(std::path::Path::new(&image_path), 720)
                    .and_then(|bytes| icons::png_to_render_image(&bytes))
            });
            cx.spawn(async move |this, cx| {
                let result = task.await;
                let _ = this.update(cx, |view, cx| {
                    if view.preview_path.as_deref() != Some(expected_path.as_str()) {
                        return;
                    }
                    match result {
                        Some(image) => {
                            view.replace_preview_image(PreviewImageState::Ready(image));
                        }
                        None => view.replace_preview_image(PreviewImageState::Failed),
                    }
                    cx.notify();
                });
            })
            .detach();
        } else if let Some(pdf_path) = pdf_path {
            self.spawn_pdf_page_render(pdf_path, 0, cx);
        }
        cx.notify();
    }

    pub(crate) fn request_pdf_page(&mut self, page: u32, cx: &mut Context<Self>) {
        let Some(PreviewContent::Pdf { path }) = self.preview_content.clone() else {
            return;
        };
        if self.pdf_page_count > 0 {
            let page = page.min(self.pdf_page_count - 1);
            self.spawn_pdf_page_render(path, page, cx);
        }
    }

    pub(crate) fn spawn_pdf_page_render(
        &mut self,
        pdf_path: String,
        page: u32,
        cx: &mut Context<Self>,
    ) {
        let expected_path = self.preview_path.clone().unwrap_or_default();
        self.pdf_page = page;
        self.replace_preview_image(PreviewImageState::Loading);
        let task = cx.background_executor().spawn(async move {
            let (bytes, page_count) =
                pdf::render_page_png(std::path::Path::new(&pdf_path), page, 900)?;
            let image = icons::png_to_render_image(&bytes)
                .ok_or_else(|| tr(Key::PreviewInvalidPdf).to_string())?;
            Ok::<_, String>((image, page_count))
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                if view.preview_path.as_deref() != Some(expected_path.as_str()) {
                    return;
                }
                match result {
                    Ok((image, page_count)) => {
                        view.pdf_page_count = page_count;
                        view.replace_preview_image(PreviewImageState::Ready(image));
                    }
                    Err(error) => {
                        view.preview_content =
                            Some(PreviewContent::Error(tf(Key::PreviewPdfError, &[&error])));
                        view.replace_preview_image(PreviewImageState::None);
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn refresh_preview_for_selection(&mut self, cx: &mut Context<Self>) {
        if !self.preview_visible {
            return;
        }
        let paths = self.get_selected_paths();
        if paths.len() == 1 {
            let path = paths[0].to_string_lossy().to_string();
            if self.preview_path.as_deref() != Some(path.as_str()) {
                self.show_preview_for(&path, cx);
            }
        } else {
            self.preview_content = None;
            self.replace_preview_image(PreviewImageState::None);
            self.preview_path = None;
            self.pdf_page = 0;
            self.pdf_page_count = 0;
            cx.notify();
        }
    }

    pub(crate) fn close_preview(&mut self, cx: &mut Context<Self>) {
        self.preview_visible = false;
        self.preview_content = None;
        self.replace_preview_image(PreviewImageState::None);
        self.preview_path = None;
        self.pdf_page = 0;
        self.pdf_page_count = 0;
        cx.notify();
    }

    // ─── Tabs ─────────────────────────────────────────────────
}
