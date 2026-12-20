use super::super::*;
use super::video_thumbnail::video_thumbnail_visual;

/// Maximum decoded thumbnails kept in memory (128 px textures). Older entries
/// are evicted LRU-style; they are regenerated from the disk cache when visible again.
const MAX_THUMBNAIL_CACHE: usize = 192;
/// Maximum shell icons kept in memory (most are keyed by extension, so this is generous).
const MAX_ICON_CACHE: usize = 512;

impl FinderView {
    pub(crate) fn ensure_icon(
        &mut self,
        path: &str,
        is_dir: bool,
        ext: &str,
    ) -> Option<Arc<RenderImage>> {
        let key = icons::icon_cache_key(path, is_dir, ext);
        if let Some(cached) = self.icon_cache.get(&key) {
            return cached.clone();
        }
        let png_bytes = icons::load_shell_icon_png(path, is_dir, ext, &key);
        let image = png_bytes.and_then(|bytes| icons::png_to_render_image(&bytes));
        if self.icon_cache.len() >= MAX_ICON_CACHE {
            let old = std::mem::take(&mut self.icon_cache);
            for (_, image) in old {
                if let Some(image) = image {
                    self.pending_drop_images.push(image);
                }
            }
        }
        self.icon_cache.insert(key, image.clone());
        image
    }

    /// Drop all decoded thumbnails and invalidate in-flight requests so their
    /// results are not inserted after navigating to another folder.
    pub(crate) fn clear_thumbnail_cache(&mut self) {
        let old = std::mem::take(&mut self.thumb_cache);
        for (_, state) in old {
            if let ThumbState::Ready(image) = state {
                self.pending_drop_images.push(image);
            }
        }
        self.thumb_order.clear();
        self.thumb_generation = self.thumb_generation.wrapping_add(1);
        self.thumb_service.cancel_pending();
    }

    fn touch_thumbnail(&mut self, path: &str) {
        if let Some(position) = self.thumb_order.iter().position(|entry| entry == path) {
            if let Some(key) = self.thumb_order.remove(position) {
                self.thumb_order.push_back(key);
            }
        } else {
            self.thumb_order.push_back(path.to_string());
        }
        while self.thumb_order.len() > MAX_THUMBNAIL_CACHE {
            let Some(oldest) = self.thumb_order.pop_front() else {
                break;
            };
            if let Some(ThumbState::Ready(image)) = self.thumb_cache.remove(&oldest) {
                self.pending_drop_images.push(image);
            }
        }
    }

    fn insert_thumbnail_state(&mut self, path: String, state: ThumbState) {
        if let Some(ThumbState::Ready(old)) = self.thumb_cache.insert(path.clone(), state) {
            self.pending_drop_images.push(old);
        }
        self.touch_thumbnail(&path);
    }

    pub(crate) fn ensure_thumbnail(
        &mut self,
        path: &str,
        cx: &mut Context<Self>,
    ) -> Option<Arc<RenderImage>> {
        match self.thumb_cache.get(path) {
            Some(ThumbState::Ready(image)) => {
                let image = image.clone();
                self.touch_thumbnail(path);
                return Some(image);
            }
            Some(_) => return None,
            None => {}
        }
        self.insert_thumbnail_state(path.to_string(), ThumbState::Loading);
        let path_owned = path.to_string();
        let generation = self.thumb_generation;
        let rx = self.thumb_service.enqueue(path_owned.clone());
        cx.spawn(async move |this, cx| {
            let outcome = rx.await.unwrap_or(ThumbOutcome::Cancelled);
            let _ = this.update(cx, |view, cx| {
                // Directory changed while this thumbnail was being decoded.
                if view.thumb_generation != generation {
                    return;
                }
                match outcome {
                    ThumbOutcome::Ready(image) => {
                        view.insert_thumbnail_state(path_owned, ThumbState::Ready(image));
                        cx.notify();
                    }
                    ThumbOutcome::Failed => {
                        view.insert_thumbnail_state(path_owned, ThumbState::Failed);
                        cx.notify();
                    }
                    ThumbOutcome::Cancelled => {
                        view.thumb_cache.remove(&path_owned);
                        if let Some(position) = view
                            .thumb_order
                            .iter()
                            .position(|entry| entry == &path_owned)
                        {
                            view.thumb_order.remove(position);
                        }
                        cx.notify();
                    }
                }
            });
        })
        .detach();
        None
    }

    pub(crate) fn list_icon_size(&self) -> f32 {
        (18.0 * self.icon_scale).clamp(12.0, 36.0)
    }

    pub(crate) fn grid_icon_size(&self) -> f32 {
        (64.0 * self.icon_scale).clamp(32.0, 128.0)
    }

    pub(crate) fn grid_card_size(&self) -> (f32, f32) {
        let icon = self.grid_icon_size();
        // Room for wrapped names (up to 3 lines) and the optional tag dot.
        ((icon + 56.0).max(96.0), (icon + 72.0).max(96.0))
    }

    pub(crate) fn entry_visual(
        &mut self,
        path: &str,
        is_dir: bool,
        is_parent: bool,
        ext: &str,
        visual_size: f32,
        allow_thumbnail: bool,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let theme = self.theme;
        if is_parent {
            return div()
                .w(px(visual_size))
                .h(px(visual_size))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .text_size(px(visual_size * 0.8))
                        .text_color(theme.text_secondary)
                        .child("⬆"),
                )
                .into_any_element();
        }

        let is_video = icons::is_video_ext(ext);
        if allow_thumbnail && !is_dir && (icons::is_thumbnail_ext(ext) || is_video) {
            if let Some(thumb) = self.ensure_thumbnail(path, cx) {
                if is_video {
                    let app_icon = self.ensure_icon(path, false, ext);
                    return video_thumbnail_visual(thumb, app_icon, visual_size);
                }
                return div()
                    .w(px(visual_size))
                    .h(px(visual_size))
                    .flex_shrink_0()
                    .rounded(px(3.))
                    .overflow_hidden()
                    .child(img(thumb).size_full().object_fit(ObjectFit::Cover))
                    .into_any_element();
            }
        }

        let icon_size = visual_size.min(96.0);
        if let Some(icon) = self.ensure_icon(path, is_dir, ext) {
            let fallback = icons::fallback_icon(is_dir, ext);
            return div()
                .w(px(visual_size))
                .h(px(visual_size))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    img(icon)
                        .size(px(icon_size))
                        .object_fit(ObjectFit::Contain)
                        .with_fallback(move || {
                            div()
                                .text_size(px(icon_size * 0.8))
                                .child(fallback)
                                .into_any_element()
                        }),
                )
                .into_any_element();
        }

        let fallback = icons::fallback_icon(is_dir, ext);
        div()
            .w(px(visual_size))
            .h(px(visual_size))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .child(div().text_size(px(icon_size * 0.8)).child(fallback))
            .into_any_element()
    }

    pub(crate) fn list_row(
        &mut self,
        ix: usize,
        cx: &mut Context<Self>,
    ) -> Option<gpui::AnyElement> {
        let theme = self.theme;
        let visual_size = self.list_icon_size();
        let base_row_height: f32 = 26.0;
        let row_height = base_row_height.max(visual_size + 8.0);
        let (name, path, extension, is_dir, is_parent, size, modified, tag_color, is_selected) = {
            let entry = self.cached_results.get(ix)?;
            let is_parent = entry.name == "..";
            let is_selected = self.current_selected().contains(&entry.path);
            let tag_color = self.tag_store.get_tag(&entry.path);
            (
                entry.name.clone(),
                entry.path.clone(),
                entry.extension.clone(),
                entry.is_dir(),
                is_parent,
                entry.size,
                entry.modified,
                tag_color,
                is_selected,
            )
        };
        let text_color = if is_dir {
            theme.text_accent
        } else {
            theme.text_primary
        };
        let size_str = if is_dir {
            "—".to_string()
        } else {
            format_size(size)
        };
        let click_path = path.clone();
        let context_path = path.clone();
        let middle_path = path.clone();
        let id_path = if is_parent {
            "__parent__".to_string()
        } else {
            path.clone()
        };
        let drop_hover = self.drag_hover_folder(&path);
        let bg_color = if drop_hover {
            theme.selection_bg
        } else if is_selected {
            theme.bg_tertiary
        } else {
            theme.bg_primary
        };
        let border_color = if drop_hover {
            theme.accent
        } else {
            theme.border
        };
        let ext_upper = extension.to_uppercase();
        let allow_thumbnails = self.in_zip().is_none() && !self.in_shell();
        let pointer_drag = if is_parent || self.in_zip().is_some() {
            None
        } else {
            Some(PointerDrag {
                path: path.clone(),
                name: name.clone(),
                is_dir,
                pane: ActivePane::Left,
                was_selected: is_selected,
            })
        };
        let visual = self.entry_visual(
            &path,
            is_dir,
            is_parent,
            &extension,
            visual_size,
            allow_thumbnails,
            cx,
        );

        Some(
            div()
                .w_full()
                .h(px(row_height))
                .flex_shrink_0()
                .flex()
                .items_center()
                .px_4()
                .border_b(px(0.5))
                .border_color(border_color)
                .bg(bg_color)
                .hover(|s| s.bg(theme.bg_hover))
                .id(gpui::ElementId::Name(id_path.into()))
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(move |this, _, _, _| {
                        this.pointer_on_item = true;
                        this.pointer_drag = pointer_drag.clone();
                    }),
                )
                .on_mouse_down(
                    gpui::MouseButton::Middle,
                    cx.listener(move |this, _: &gpui::MouseDownEvent, _, cx| {
                        if is_parent {
                            this.open_parent_in_new_tab(cx);
                        } else if is_dir {
                            if this.in_shell() {
                                this.open_shell_folder_in_new_tab(&middle_path, cx);
                            } else if let Some((archive, _)) = this.in_zip() {
                                let inner = middle_path.clone();
                                this.open_location_in_new_tab(
                                    Location::Zip {
                                        archive,
                                        inner_dir: inner,
                                    },
                                    cx,
                                );
                            } else {
                                this.open_in_new_tab(PathBuf::from(&middle_path), cx);
                            }
                        } else if archive::is_zip_path(std::path::Path::new(&middle_path))
                            && this.in_zip().is_none()
                        {
                            this.open_in_new_tab(PathBuf::from(&middle_path), cx);
                        }
                        cx.stop_propagation();
                    }),
                )
                .on_mouse_down(
                    gpui::MouseButton::Right,
                    cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                        this.active_pane = ActivePane::Left;
                        if is_parent {
                            this.current_selected_mut().clear();
                        } else if !this.current_selected().contains(&context_path) {
                            this.current_selected_mut().clear();
                            this.current_selected_mut().insert(context_path.clone());
                        }
                        this.context_menu.visible = true;
                        this.context_menu.x = event.position.x;
                        this.context_menu.y = event.position.y;
                        this.context_menu.target_path = if is_parent {
                            None
                        } else {
                            Some(context_path.clone())
                        };
                        this.context_menu.target_is_dir = is_dir;
                        this.context_menu.compress_submenu_open = false;
                        this.context_menu.compress_submenu_y = 0.0;
                        cx.notify();
                        cx.stop_propagation();
                    }),
                )
                .on_click(cx.listener(move |this, event: &gpui::ClickEvent, _, cx| {
                    if this.is_dragging_interaction() {
                        return;
                    }
                    this.active_pane = ActivePane::Left;
                    if event.click_count() == 2 {
                        if !is_parent {
                            this.current_selected_mut().clear();
                            this.current_selected_mut().insert(click_path.clone());
                            this.refresh_preview_for_selection(cx);
                        }
                        this.activate_entry(&click_path, is_dir, is_parent, cx);
                    } else if event.modifiers().control {
                        if !is_parent {
                            this.toggle_file_selection(click_path.clone(), cx);
                        }
                    } else {
                        this.current_selected_mut().clear();
                        if !is_parent {
                            this.current_selected_mut().insert(click_path.clone());
                        }
                        this.refresh_preview_for_selection(cx);
                        cx.notify();
                    }
                }))
                .child(visual)
                .child(
                    div()
                        .w(px(278.))
                        .pl_1()
                        .text_color(text_color)
                        .text_sm()
                        .truncate()
                        .child(name),
                )
                .child(
                    div()
                        .w(px(100.))
                        .text_color(theme.text_secondary)
                        .text_xs()
                        .child(size_str),
                )
                .child(
                    div()
                        .w(px(150.))
                        .text_color(theme.text_secondary)
                        .text_xs()
                        .child(format_timestamp(modified)),
                )
                .child(
                    div()
                        .flex_1()
                        .text_color(theme.text_secondary)
                        .text_xs()
                        .child(ext_upper),
                )
                .when_some(tag_color, |this, tc| {
                    this.child(
                        div()
                            .w(px(6.))
                            .h(px(6.))
                            .rounded_full()
                            .bg(tag_color_to_rgba(tc)),
                    )
                })
                .into_any_element(),
        )
    }

    pub(crate) fn grid_row(
        &mut self,
        row_ix: usize,
        columns: usize,
        cx: &mut Context<Self>,
    ) -> Option<gpui::AnyElement> {
        let start = row_ix * columns;
        if start >= self.cached_results.len() {
            return None;
        }
        let end = (start + columns).min(self.cached_results.len());
        let theme = self.theme;

        let infos: Vec<(String, String, String, bool, bool, Option<TagColor>, bool)> = {
            let entries = &self.cached_results;
            (start..end)
                .filter_map(|ix| {
                    let entry = entries.get(ix)?;
                    let is_parent = entry.name == "..";
                    Some((
                        entry.name.clone(),
                        entry.path.clone(),
                        entry.extension.clone(),
                        entry.is_dir(),
                        is_parent,
                        self.tag_store.get_tag(&entry.path),
                        self.current_selected().contains(&entry.path),
                    ))
                })
                .collect()
        };

        let (card_width, card_height) = self.grid_card_size();
        let grid_icon = self.grid_icon_size();
        let mut cards = Vec::with_capacity(infos.len());
        for (name, path, extension, is_dir, is_parent, tag_color, is_selected) in infos {
            let text_color = if is_dir {
                theme.text_accent
            } else {
                theme.text_primary
            };
            let click_path = path.clone();
            let context_path = path.clone();
            let middle_path = path.clone();
            let drop_hover = self.drag_hover_folder(&path);
            let bg_color = if drop_hover {
                theme.selection_bg
            } else if is_selected {
                theme.bg_tertiary
            } else {
                theme.bg_primary
            };
            let allow_thumbnails = self.in_zip().is_none() && !self.in_shell();
            let pointer_drag = if is_parent || self.in_zip().is_some() {
                None
            } else {
                Some(PointerDrag {
                    path: path.clone(),
                    name: name.clone(),
                    is_dir,
                    pane: ActivePane::Left,
                    was_selected: is_selected,
                })
            };
            let visual = self.entry_visual(
                &path,
                is_dir,
                is_parent,
                &extension,
                grid_icon,
                allow_thumbnails,
                cx,
            );
            cards.push(
                div()
                    .w(px(card_width))
                    .h(px(card_height))
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_1()
                    .bg(bg_color)
                    .rounded(px(6.))
                    .when(drop_hover, |this| {
                        this.border_1().border_color(theme.accent)
                    })
                    .p_1()
                    .hover(|s| s.bg(theme.bg_hover))
                    .id(gpui::ElementId::Name(format!("grid_{}", path).into()))
                    .on_mouse_down(
                        gpui::MouseButton::Left,
                        cx.listener(move |this, _, _, _| {
                            this.pointer_on_item = true;
                            this.pointer_drag = pointer_drag.clone();
                        }),
                    )
                    .on_mouse_down(
                        gpui::MouseButton::Middle,
                        cx.listener(move |this, _: &gpui::MouseDownEvent, _, cx| {
                            if is_parent {
                                this.open_parent_in_new_tab(cx);
                            } else if is_dir {
                                if this.in_shell() {
                                    this.open_shell_folder_in_new_tab(&middle_path, cx);
                                } else if let Some((archive, _)) = this.in_zip() {
                                    let inner = middle_path.clone();
                                    this.open_location_in_new_tab(
                                        Location::Zip {
                                            archive,
                                            inner_dir: inner,
                                        },
                                        cx,
                                    );
                                } else {
                                    this.open_in_new_tab(PathBuf::from(&middle_path), cx);
                                }
                            } else if archive::is_zip_path(std::path::Path::new(&middle_path))
                                && this.in_zip().is_none()
                            {
                                this.open_in_new_tab(PathBuf::from(&middle_path), cx);
                            }
                            cx.stop_propagation();
                        }),
                    )
                    .on_mouse_down(
                        gpui::MouseButton::Right,
                        cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                            this.active_pane = ActivePane::Left;
                            if is_parent {
                                this.current_selected_mut().clear();
                            } else if !this.current_selected().contains(&context_path) {
                                this.current_selected_mut().clear();
                                this.current_selected_mut().insert(context_path.clone());
                            }
                            this.context_menu.visible = true;
                            this.context_menu.x = event.position.x;
                            this.context_menu.y = event.position.y;
                            this.context_menu.target_path = if is_parent {
                                None
                            } else {
                                Some(context_path.clone())
                            };
                            this.context_menu.target_is_dir = is_dir;
                            this.context_menu.compress_submenu_open = false;
                            this.context_menu.compress_submenu_y = 0.0;
                            cx.notify();
                            cx.stop_propagation();
                        }),
                    )
                    .on_click(cx.listener(move |this, event: &gpui::ClickEvent, _, cx| {
                        if this.is_dragging_interaction() {
                            return;
                        }
                        this.active_pane = ActivePane::Left;
                        if event.click_count() == 2 {
                            if !is_parent {
                                this.current_selected_mut().clear();
                                this.current_selected_mut().insert(click_path.clone());
                                this.refresh_preview_for_selection(cx);
                            }
                            this.activate_entry(&click_path, is_dir, is_parent, cx);
                        } else if event.modifiers().control {
                            if !is_parent {
                                this.toggle_file_selection(click_path.clone(), cx);
                            }
                        } else {
                            this.current_selected_mut().clear();
                            if !is_parent {
                                this.current_selected_mut().insert(click_path.clone());
                            }
                            this.refresh_preview_for_selection(cx);
                            cx.notify();
                        }
                    }))
                    .child(visual)
                    .child(
                        div()
                            .w_full()
                            .text_xs()
                            .text_color(text_color)
                            .text_center()
                            .whitespace_normal()
                            .line_clamp(3)
                            .child(name),
                    )
                    .when_some(tag_color, |this, tc| {
                        this.child(
                            div()
                                .w(px(6.))
                                .h(px(6.))
                                .rounded_full()
                                .bg(tag_color_to_rgba(tc)),
                        )
                    })
                    .into_any_element(),
            );
        }

        Some(
            div()
                .w_full()
                .h(px(card_height + 8.0))
                .flex_shrink_0()
                .flex()
                .flex_row()
                .items_start()
                .gap_2()
                .children(cards)
                .into_any_element(),
        )
    }

    pub(crate) fn right_row(
        &mut self,
        ix: usize,
        cx: &mut Context<Self>,
    ) -> Option<gpui::AnyElement> {
        let theme = self.theme;
        let (name, path, extension, is_dir, is_parent, size, modified, is_selected) = {
            let entry = self.right_results.get(ix)?;
            (
                entry.name.clone(),
                entry.path.clone(),
                entry.extension.clone(),
                entry.is_dir(),
                entry.name == "..",
                entry.size,
                entry.modified,
                self.right_selected.contains(&entry.path),
            )
        };
        let text_color = if is_dir {
            theme.text_accent
        } else {
            theme.text_primary
        };
        let size_str = if is_dir {
            "-".to_string()
        } else {
            format_size(size)
        };
        let ext_upper = extension.to_uppercase();
        let visual_size = self.list_icon_size();
        let row_height = 26.0f32.max(visual_size + 8.0);
        let visual = self.entry_visual(&path, is_dir, is_parent, &extension, visual_size, true, cx);
        let click_path = path.clone();
        let row_id = if is_parent {
            "right___parent__".to_string()
        } else {
            format!("right_{}", path)
        };
        let drop_hover = self.drag_hover_folder(&path);
        let bg_color = if drop_hover {
            theme.selection_bg
        } else if is_selected {
            theme.bg_tertiary
        } else {
            theme.bg_primary
        };
        let border_color = if drop_hover {
            theme.accent
        } else {
            theme.border
        };
        let pointer_drag = if is_parent {
            None
        } else {
            Some(PointerDrag {
                path: path.clone(),
                name: name.clone(),
                is_dir,
                pane: ActivePane::Right,
                was_selected: is_selected,
            })
        };

        Some(
            div()
                .w_full()
                .h(px(row_height))
                .flex_shrink_0()
                .flex()
                .items_center()
                .px_4()
                .border_b(px(0.5))
                .border_color(border_color)
                .bg(bg_color)
                .hover(|s| s.bg(theme.bg_hover))
                .id(gpui::ElementId::Name(row_id.into()))
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(move |this, _, _, _| {
                        this.pointer_on_item = true;
                        this.pointer_drag = pointer_drag.clone();
                    }),
                )
                .on_click(cx.listener(move |this, event: &gpui::ClickEvent, _, cx| {
                    if this.is_dragging_interaction() {
                        return;
                    }
                    this.active_pane = ActivePane::Right;
                    if event.click_count() == 2 {
                        if !is_parent {
                            this.right_selected.clear();
                            this.right_selected.insert(click_path.clone());
                            this.refresh_preview_for_selection(cx);
                        }
                        if is_parent {
                            this.right_go_up(cx);
                        } else if is_dir {
                            this.right_navigate_to(PathBuf::from(&click_path), cx);
                        } else if archive::is_zip_path(std::path::Path::new(&click_path)) {
                            this.open_location_in_new_tab(
                                Location::Zip {
                                    archive: PathBuf::from(&click_path),
                                    inner_dir: String::new(),
                                },
                                cx,
                            );
                        } else {
                            this.open_file(&click_path, cx);
                        }
                    } else if event.modifiers().control {
                        if !is_parent {
                            if this.right_selected.contains(&click_path) {
                                this.right_selected.remove(&click_path);
                            } else {
                                this.right_selected.insert(click_path.clone());
                            }
                            this.refresh_preview_for_selection(cx);
                            cx.notify();
                        }
                    } else {
                        this.right_selected.clear();
                        if !is_parent {
                            this.right_selected.insert(click_path.clone());
                        }
                        this.refresh_preview_for_selection(cx);
                        cx.notify();
                    }
                }))
                .child(visual)
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .pl_1()
                        .text_color(text_color)
                        .text_sm()
                        .truncate()
                        .child(name),
                )
                .child(
                    div()
                        .w(px(76.))
                        .text_color(theme.text_secondary)
                        .text_xs()
                        .child(size_str),
                )
                .child(
                    div()
                        .w(px(100.))
                        .text_color(theme.text_secondary)
                        .text_xs()
                        .child(format_timestamp(modified)),
                )
                .child(
                    div()
                        .w(px(64.))
                        .text_color(theme.text_secondary)
                        .text_xs()
                        .truncate()
                        .child(ext_upper),
                )
                .into_any_element(),
        )
    }
}

impl FinderView {
    /// Virtualized list/grid for the active (left) pane.
    pub(crate) fn build_left_list(
        &mut self,
        is_grid: bool,
        grid_columns: usize,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        if is_grid {
            let row_count = (self.cached_results.len() + grid_columns - 1) / grid_columns;
            uniform_list(
                "left-grid-list",
                row_count,
                cx.processor(move |this, range: std::ops::Range<usize>, _window, cx| {
                    range
                        .filter_map(|row_ix| this.grid_row(row_ix, grid_columns, cx))
                        .collect::<Vec<_>>()
                }),
            )
            .flex_1()
            .min_h(px(0.))
            .px_2()
            .pt_2()
            .track_scroll(self.left_grid_scroll.clone())
            .into_any_element()
        } else {
            uniform_list(
                "left-file-list",
                self.cached_results.len(),
                cx.processor(|this, range: std::ops::Range<usize>, _window, cx| {
                    range
                        .filter_map(|ix| this.list_row(ix, cx))
                        .collect::<Vec<_>>()
                }),
            )
            .flex_1()
            .min_h(px(0.))
            .track_scroll(self.left_scroll.clone())
            .into_any_element()
        }
    }

    /// Virtualized list for the right (dual) pane.
    pub(crate) fn build_right_list(&mut self, cx: &mut Context<Self>) -> gpui::AnyElement {
        uniform_list(
            "right-file-list",
            self.right_results.len(),
            cx.processor(|this, range: std::ops::Range<usize>, _window, cx| {
                range
                    .filter_map(|ix| this.right_row(ix, cx))
                    .collect::<Vec<_>>()
            }),
        )
        .flex_1()
        .min_h(px(0.))
        .track_scroll(self.right_scroll.clone())
        .into_any_element()
    }
}
