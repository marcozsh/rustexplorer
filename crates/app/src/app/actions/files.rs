use super::super::*;
use crate::progress::TaskProgress;

impl FinderView {
    pub(crate) fn get_selected_paths(&self) -> Vec<PathBuf> {
        if self.dual_pane && self.active_pane == ActivePane::Right {
            self.right_selected
                .iter()
                .map(|p| PathBuf::from(p))
                .collect()
        } else {
            self.current_selected()
                .iter()
                .map(|p| PathBuf::from(p))
                .collect()
        }
    }

    pub(crate) fn copy_selection(&mut self, cut: bool, cx: &mut Context<Self>) {
        let active_right = self.dual_pane && self.active_pane == ActivePane::Right;
        if !active_right && self.in_zip().is_some() {
            self.status_text = SharedString::from(tr(Key::StatusCopyCutUnavailableZip));
            cx.notify();
            return;
        }
        if self.active_left_is_shell() {
            let selected: Vec<String> = self.current_selected().iter().cloned().collect();
            let mut items = Vec::new();
            for target in selected {
                if let Some(entry) = self.shell_items.get(&target) {
                    items.push(ShellClipItem {
                        target: entry.target.clone(),
                        pidl: entry.pidl.clone(),
                    });
                }
            }
            if items.is_empty() {
                self.status_text = SharedString::from(tr(Key::StatusSelectItemFirst));
                cx.notify();
                return;
            }
            let count = items.len();
            let clipboard_text = items
                .iter()
                .map(|item| item.target.clone())
                .collect::<Vec<_>>()
                .join("\n");
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(clipboard_text));
            self.operation_mode = if cut {
                OperationMode::CutShell(items)
            } else {
                OperationMode::CopyShell(items)
            };
            self.status_text = SharedString::from(if cut {
                tf(Key::StatusCutItems, &[&count.to_string()])
            } else {
                tf(Key::StatusCopiedItems, &[&count.to_string()])
            });
            cx.notify();
            return;
        }
        let paths = self.get_selected_paths();
        if paths.is_empty() {
            self.status_text = SharedString::from(tr(Key::StatusSelectItemFirst));
            cx.notify();
            return;
        }
        let count = paths.len();
        let clipboard_text = paths
            .iter()
            .map(|path| path.to_string_lossy().to_string())
            .collect::<Vec<_>>()
            .join("\n");
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(clipboard_text));
        self.operation_mode = if cut {
            OperationMode::Cut(paths)
        } else {
            OperationMode::Copy(paths)
        };
        self.status_text = SharedString::from(if cut {
            tf(Key::StatusCutItems, &[&count.to_string()])
        } else {
            tf(Key::StatusCopiedItems, &[&count.to_string()])
        });
        cx.notify();
    }

    pub(crate) fn paste(&mut self, cx: &mut Context<Self>) {
        let target_right = self.dual_pane && self.active_pane == ActivePane::Right;
        if !target_right && self.in_zip().is_some() {
            self.status_text = SharedString::from(tr(Key::StatusCannotPasteZip));
            cx.notify();
            return;
        }
        let target_shell = self.active_left_is_shell();
        let dest = if target_right {
            self.right_path.clone()
        } else {
            self.current_path()
        };
        let mode = std::mem::replace(&mut self.operation_mode, OperationMode::None);
        let (shell_sources, local_paths, is_cut, source_shell) = match mode {
            OperationMode::Copy(paths) => (Vec::new(), paths, false, false),
            OperationMode::Cut(paths) => (Vec::new(), paths, true, false),
            OperationMode::CopyShell(items) => (items, Vec::new(), false, true),
            OperationMode::CutShell(items) => (items, Vec::new(), true, true),
            OperationMode::None => {
                if target_shell {
                    self.status_text = SharedString::from(tr(Key::StatusClipboardEmpty));
                    cx.notify();
                    return;
                }
                // Fallback: allow pasting paths copied as plain text.
                let clipboard_paths: Vec<PathBuf> = cx
                    .read_from_clipboard()
                    .and_then(|item| item.text())
                    .map(|text| {
                        text.lines()
                            .map(|line| line.trim().trim_matches('"'))
                            .filter(|line| !line.is_empty() && std::path::Path::new(line).exists())
                            .map(PathBuf::from)
                            .collect()
                    })
                    .unwrap_or_default();
                (Vec::new(), clipboard_paths, false, false)
            }
        };
        if shell_sources.is_empty() && local_paths.is_empty() {
            self.status_text = SharedString::from(tr(Key::StatusClipboardEmpty));
            cx.notify();
            return;
        }

        if target_shell {
            let Some(crumb) = self
                .shell_crumbs()
                .and_then(|crumbs| crumbs.last().cloned())
            else {
                self.status_text = SharedString::from(tr(Key::StatusNoPortablePaste));
                cx.notify();
                return;
            };
            let mut sources: Vec<portable::IoLocation> = local_paths
                .iter()
                .cloned()
                .map(portable::IoLocation::Local)
                .collect();
            let mut skipped_same_folder = 0usize;
            for item in shell_sources {
                let parent_is_target = item
                    .target
                    .rsplit_once('\\')
                    .is_some_and(|(parent, _)| parent == crumb.target);
                if is_cut && parent_is_target {
                    skipped_same_folder += 1;
                    continue;
                }
                sources.push(portable::IoLocation::Shell(item.pidl));
            }
            if sources.is_empty() {
                self.status_text = if skipped_same_folder > 0 {
                    SharedString::from(tr(Key::StatusAlreadyInFolder))
                } else {
                    SharedString::from(tr(Key::StatusClipboardEmpty))
                };
                cx.notify();
                return;
            }
            let count = sources.len();
            self.status_text = SharedString::from(if is_cut {
                tf(Key::StatusMovingItems, &[&count.to_string()])
            } else {
                tf(Key::StatusCopyingItems, &[&count.to_string()])
            });
            let destination = portable::IoLocation::Shell(crumb.pidl);
            let task = cx
                .background_executor()
                .spawn(async move { portable::transfer_items(&sources, &destination, is_cut) });
            let success = if is_cut {
                tf(Key::StatusMovedItems, &[&count.to_string()])
            } else {
                tf(Key::StatusCopiedItems, &[&count.to_string()])
            };
            let clear_pane = if is_cut && source_shell {
                Some(ActivePane::Left)
            } else {
                None
            };
            self.finish_shell_task(task, success, clear_pane, cx);
            cx.notify();
            return;
        }

        if source_shell {
            let sources: Vec<portable::IoLocation> = shell_sources
                .iter()
                .map(|item| portable::IoLocation::Shell(item.pidl.clone()))
                .collect();
            let count = sources.len();
            self.status_text = SharedString::from(if is_cut {
                tf(Key::StatusMovingItems, &[&count.to_string()])
            } else {
                tf(Key::StatusCopyingItems, &[&count.to_string()])
            });
            let destination = portable::IoLocation::Local(dest);
            let task = cx
                .background_executor()
                .spawn(async move { portable::transfer_items(&sources, &destination, is_cut) });
            let success = if is_cut {
                tf(Key::StatusMovedItems, &[&count.to_string()])
            } else {
                tf(Key::StatusCopiedItems, &[&count.to_string()])
            };
            let clear_pane = if is_cut { Some(ActivePane::Left) } else { None };
            self.finish_shell_task(task, success, clear_pane, cx);
            cx.notify();
            return;
        }

        let paths = local_paths;
        let count = paths.len();
        self.status_text = SharedString::from(if is_cut {
            tf(Key::StatusMovingItems, &[&count.to_string()])
        } else {
            tf(Key::StatusCopyingItems, &[&count.to_string()])
        });

        let dest_clone = dest.clone();
        let task = cx.background_executor().spawn(async move {
            if is_cut {
                ops::move_items(&paths, &dest_clone, None)
            } else {
                ops::copy_items(&paths, &dest_clone, None)
            }
        });

        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                if result.success {
                    view.status_text = SharedString::from(if is_cut {
                        tf(Key::StatusMovedItems, &[&result.files_affected.to_string()])
                    } else {
                        tf(
                            Key::StatusCopiedItems,
                            &[&result.files_affected.to_string()],
                        )
                    });
                    if is_cut {
                        if target_right {
                            view.right_selected.clear();
                        } else {
                            view.current_selected_mut().clear();
                        }
                    }
                } else {
                    view.status_text = SharedString::from(tf(
                        Key::StatusOperationFailed,
                        &[&result.errors.join(", ")],
                    ));
                }
                if target_right {
                    view.update_right_listing();
                } else {
                    view.update_directory_listing();
                }
                cx.notify();
            });

            // The filesystem watcher debounces index updates; refresh again afterwards
            // so directories served from the in-memory index show the new entries.
            cx.background_executor()
                .timer(std::time::Duration::from_millis(750))
                .await;
            let _ = this.update(cx, |view, cx| {
                view.refresh_listings_keeping_scroll();
                cx.notify();
            });
        })
        .detach();

        cx.notify();
    }

    /// Keep the modal progress dialog animating while a background task runs.
    pub(crate) fn spawn_progress_poll(&self, progress: Arc<TaskProgress>, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(50))
                .await;
            let updated = this.update(cx, |view, cx| {
                let active = view
                    .progress_dialog
                    .as_ref()
                    .is_some_and(|dialog| Arc::ptr_eq(&dialog.progress, &progress));
                if active {
                    cx.notify();
                }
                active
            });
            if !matches!(updated, Ok(true)) {
                break;
            }
        })
        .detach();
    }

    /// Delete the active pane selection: filesystem entries asynchronously
    /// (Recycle Bin, then permanent fallback with progress) or portable shell
    /// items via `IFileOperation`.
    pub(crate) fn delete_active_selection(&mut self, cx: &mut Context<Self>) {
        if self.progress_dialog.is_some() {
            return;
        }
        let active_right = self.dual_pane && self.active_pane == ActivePane::Right;
        if !active_right && self.in_zip().is_some() {
            self.status_text = SharedString::from(tr(Key::StatusDeleteUnavailableZip));
            cx.notify();
            return;
        }
        if !active_right && self.in_shell() {
            let selected: Vec<String> = self.current_selected().iter().cloned().collect();
            let mut pidls = Vec::new();
            for target in selected {
                if let Some(entry) = self.shell_items.get(&target) {
                    pidls.push(entry.pidl.clone());
                }
            }
            if pidls.is_empty() {
                return;
            }
            let count = pidls.len();
            let title = tf(Key::StatusDeletingItems, &[&count.to_string()]);
            self.status_text = SharedString::from(title.clone());
            let progress = Arc::new(TaskProgress::new());
            self.progress_dialog = Some(ProgressDialogState::delayed(
                title,
                tr(Key::CompressWait).to_string(),
                Arc::clone(&progress),
            ));
            self.spawn_progress_poll(Arc::clone(&progress), cx);
            let task = cx
                .background_executor()
                .spawn(async move { portable::delete_shell_items(&pidls) });
            let completion_progress = Arc::clone(&progress);
            cx.spawn(async move |this, cx| {
                let result = task.await;
                let _ =
                    this.update(cx, |view, cx| {
                        if view.progress_dialog.as_ref().is_some_and(|dialog| {
                            Arc::ptr_eq(&dialog.progress, &completion_progress)
                        }) {
                            view.progress_dialog = None;
                        }
                        match result {
                            Ok(()) => {
                                view.status_text = SharedString::from(tf(
                                    Key::StatusDeletedItems,
                                    &[&count.to_string()],
                                ));
                                view.clear_active_selection();
                                view.refresh_preview_for_selection(cx);
                            }
                            Err(error) => {
                                view.status_text = SharedString::from(tf(
                                    Key::StatusPortableDeviceError,
                                    &[&error.to_string()],
                                ));
                            }
                        }
                        view.refresh_listings_keeping_scroll();
                        cx.notify();
                    });
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(600))
                    .await;
                let _ = this.update(cx, |view, cx| {
                    view.refresh_listings_keeping_scroll();
                    cx.notify();
                });
            })
            .detach();
            cx.notify();
            return;
        }
        let paths = self.get_selected_paths();
        if paths.is_empty() {
            return;
        }
        let count = paths.len();
        let title = tf(Key::StatusDeletingItems, &[&count.to_string()]);
        self.status_text = SharedString::from(title.clone());
        let progress = Arc::new(TaskProgress::new());
        self.progress_dialog = Some(ProgressDialogState::delayed(
            title,
            tr(Key::CompressWait).to_string(),
            Arc::clone(&progress),
        ));
        self.spawn_progress_poll(Arc::clone(&progress), cx);

        let task_progress = Arc::clone(&progress);
        let task = cx
            .background_executor()
            .spawn(async move { delete_local_paths_with_progress(&paths, &task_progress) });
        let completion_progress = Arc::clone(&progress);
        cx.spawn(async move |this, cx| {
            let outcome = task.await;
            let _ = this.update(cx, |view, cx| {
                if view
                    .progress_dialog
                    .as_ref()
                    .is_some_and(|dialog| Arc::ptr_eq(&dialog.progress, &completion_progress))
                {
                    view.progress_dialog = None;
                }
                match outcome {
                    LocalDeleteOutcome::MovedToRecycleBin { affected } => {
                        view.status_text = SharedString::from(tf(
                            Key::StatusMovedToRecycleBin,
                            &[&affected.to_string()],
                        ));
                    }
                    LocalDeleteOutcome::PermanentlyDeleted {
                        result,
                        recycle_error,
                    } => {
                        view.status_text = if result.errors.is_empty() {
                            SharedString::from(tf(
                                Key::StatusDeletedItems,
                                &[&result.affected.to_string()],
                            ))
                        } else {
                            let message =
                                format!("{} ({})", result.errors.join(", "), recycle_error);
                            SharedString::from(tf(Key::StatusDeleteFailed, &[&message]))
                        };
                    }
                }
                view.clear_active_selection();
                view.refresh_active_listing();
                if view.is_recycle_bin_tab() {
                    view.reload_recycle_items();
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// Run a background shell mutation and, on completion, report it, refresh
    /// the visible listings (keeping scroll positions), and optionally clear a
    /// pane selection whose paths changed.
    pub(crate) fn finish_shell_task(
        &mut self,
        task: gpui::Task<Result<(), String>>,
        success_message: String,
        clear_pane: Option<ActivePane>,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                match result {
                    Ok(()) => {
                        view.status_text = SharedString::from(success_message);
                        if let Some(pane) = clear_pane {
                            match pane {
                                ActivePane::Right => view.right_selected.clear(),
                                ActivePane::Left => view.current_selected_mut().clear(),
                            }
                            view.refresh_preview_for_selection(cx);
                        }
                    }
                    Err(error) => {
                        view.status_text = SharedString::from(tf(
                            Key::StatusPortableDeviceError,
                            &[&error.to_string()],
                        ));
                    }
                }
                view.refresh_listings_keeping_scroll();
                cx.notify();
            });
            cx.background_executor()
                .timer(std::time::Duration::from_millis(600))
                .await;
            let _ = this.update(cx, |view, cx| {
                view.refresh_listings_keeping_scroll();
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn open_file(&mut self, path: &str, cx: &mut Context<Self>) {
        let path_owned = path.to_string();
        self.status_text = SharedString::from(tf(Key::StatusOpeningPath, &[&path_owned]));

        // ShellExecuteExW can pump Windows messages synchronously. Calling it on the
        // UI thread re-enters GPUI while the app RefCell is already borrowed, so run
        // the shell call on a background thread and report the result afterwards.
        let path_for_task = path_owned.clone();
        let task = cx
            .background_executor()
            .spawn(async move { open::that_detached(path_for_task) });

        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                match result {
                    Ok(()) => {
                        view.status_text =
                            SharedString::from(tf(Key::StatusOpenedPath, &[&path_owned]));
                    }
                    Err(error) => {
                        view.status_text = SharedString::from(tf(
                            Key::StatusFailedOpenFile,
                            &[&error.to_string()],
                        ));
                        tracing::error!("Failed to open {}: {}", path_owned, error);
                    }
                }
                cx.notify();
            });
        })
        .detach();

        cx.notify();
    }

    /// Open a file stored on a portable device: stream it to the local cache
    /// first, then launch it with the default application.
    pub(crate) fn open_shell_file(&mut self, target: &str, cx: &mut Context<Self>) {
        let Some(entry) = self.shell_items.get(target).cloned() else {
            self.status_text = SharedString::from(tr(Key::StatusPortableItemUnavailable));
            cx.notify();
            return;
        };
        self.status_text = SharedString::from(tf(Key::StatusCopyingFromDevice, &[&entry.name]));
        let task = cx
            .background_executor()
            .spawn(async move { portable::extract_to_cache(&entry) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| match result {
                Ok(local_path) => {
                    view.open_file(&local_path.to_string_lossy(), cx);
                }
                Err(error) => {
                    view.status_text = SharedString::from(tf(
                        Key::StatusCouldNotOpenFromDevice,
                        &[&error.to_string()],
                    ));
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn activate_shell_entry(
        &mut self,
        target: &str,
        is_dir: bool,
        cx: &mut Context<Self>,
    ) {
        if !is_dir {
            self.open_shell_file(target, cx);
            return;
        }
        let Some(entry) = self.shell_items.get(target).cloned() else {
            self.status_text = SharedString::from(tr(Key::StatusPortableFolderUnavailable));
            cx.notify();
            return;
        };
        let Some(mut crumbs) = self.shell_crumbs() else {
            return;
        };
        crumbs.push(ShellCrumb {
            title: entry.name.clone(),
            target: entry.target.clone(),
            pidl: entry.pidl.clone(),
        });
        self.navigate_to_location(Location::Shell { crumbs }, cx);
    }

    pub(crate) fn open_shell_folder_in_new_tab(&mut self, target: &str, cx: &mut Context<Self>) {
        let Some(entry) = self.shell_items.get(target).cloned() else {
            return;
        };
        if !entry.is_dir {
            return;
        }
        let Some(mut crumbs) = self.shell_crumbs() else {
            return;
        };
        crumbs.push(ShellCrumb {
            title: entry.name.clone(),
            target: entry.target.clone(),
            pidl: entry.pidl.clone(),
        });
        self.open_location_in_new_tab(Location::Shell { crumbs }, cx);
    }

    pub(crate) fn open_shell_properties(
        &mut self,
        pidl: Vec<u8>,
        label: String,
        cx: &mut Context<Self>,
    ) {
        self.status_text = SharedString::from(tf(Key::StatusOpeningProperties, &[&label]));
        let task = cx
            .background_executor()
            .spawn(async move { portable::open_pidl_with_verb(&pidl, "properties") });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                view.status_text = match result {
                    Ok(()) => SharedString::from(tf(Key::StatusPropertiesOpened, &[&label])),
                    Err(error) => SharedString::from(tf(
                        Key::StatusCouldNotOpenProperties,
                        &[&error.to_string()],
                    )),
                };
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn open_with(&mut self, path: &str, cx: &mut Context<Self>) {
        let path_owned = path.to_string();
        self.status_text = SharedString::from(tf(Key::StatusChooseAppFor, &[&path_owned]));
        let path_for_task = path_owned.clone();

        let task = cx
            .background_executor()
            .spawn(async move { spawn_open_with(&path_for_task) });

        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                match result {
                    Ok(()) => {
                        view.status_text = SharedString::from(tr(Key::StatusOpenWithLaunched));
                    }
                    Err(error) => {
                        view.status_text = SharedString::from(tf(
                            Key::StatusOpenWithFailed,
                            &[&error.to_string()],
                        ));
                        tracing::error!("Open with failed for {}: {}", path_owned, error);
                    }
                }
                cx.notify();
            });
        })
        .detach();

        cx.notify();
    }

    pub(crate) fn reveal_extracted_folder(
        &mut self,
        destination: &std::path::Path,
        cx: &mut Context<Self>,
    ) {
        let folder_name = destination
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default();
        let parent = destination
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .map(|parent| parent.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));

        // Navigate the left pane to the destination folder's parent and read it
        // directly from disk so the extracted folder appears immediately.
        self.active_tab_mut()
            .navigate_to_location(Location::Fs(parent.clone()));
        let mut entries = Self::read_directory_from_fs(&parent);
        if parent.parent().is_some() {
            entries.insert(
                0,
                rustexplorer_common::FileEntry::new(
                    u64::MAX,
                    "..",
                    String::new(),
                    None,
                    rustexplorer_common::EntryKind::Directory,
                    0,
                    0,
                    0,
                    "",
                    0,
                ),
            );
        }
        self.current_listing = entries;
        self.search_input.reset(folder_name.clone());
        self.last_search_query = folder_name;
        self.cached_results = self.search_current_listing();
        self.clear_thumbnail_cache();
        self.left_scroll
            .scroll_to_item_strict(0, ScrollStrategy::Top);
        self.left_grid_scroll
            .scroll_to_item_strict(0, ScrollStrategy::Top);
        cx.notify();
    }

    pub(crate) fn compress_selection(
        &mut self,
        format: archive::CompressFormat,
        cx: &mut Context<Self>,
    ) {
        if self.progress_dialog.is_some() {
            self.status_text = SharedString::from(tr(Key::StatusCompressionInProgress));
            cx.notify();
            return;
        }
        if self.active_left_is_shell() {
            self.status_text = SharedString::from(tr(Key::StatusCompressUnavailablePortable));
            cx.notify();
            return;
        }
        if self.in_zip().is_some() {
            self.status_text = SharedString::from(tr(Key::StatusCompressUnavailableZip));
            cx.notify();
            return;
        }
        if self.dual_pane && self.active_pane == ActivePane::Right {
            self.status_text = SharedString::from(tr(Key::StatusSelectItemsLeft));
            cx.notify();
            return;
        }
        let sources: Vec<PathBuf> = self.current_selected().iter().map(PathBuf::from).collect();
        let sources: Vec<PathBuf> = sources.into_iter().filter(|path| path.exists()).collect();
        if sources.is_empty() {
            self.status_text = SharedString::from(tr(Key::StatusSelectItemsCompress));
            cx.notify();
            return;
        }
        let destination = self.current_path();
        if !destination.is_dir() {
            self.status_text = SharedString::from(tr(Key::StatusCurrentFolderUnavailable));
            cx.notify();
            return;
        }
        let count = sources.len();
        let format_label = format.label();
        let title = tf(
            Key::StatusCompressingItemsAs,
            &[&count.to_string(), format_label],
        );
        self.status_text = SharedString::from(title.clone());
        let progress = Arc::new(TaskProgress::new());
        self.progress_dialog = Some(ProgressDialogState::immediate(
            title,
            tr(Key::CompressWait).to_string(),
            Arc::clone(&progress),
        ));

        let task_progress = Arc::clone(&progress);
        let task = cx.background_executor().spawn(async move {
            archive::compress_paths_with_progress(&sources, &destination, format, &task_progress)
        });
        self.spawn_progress_poll(Arc::clone(&progress), cx);

        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                if view
                    .progress_dialog
                    .as_ref()
                    .is_some_and(|dialog| Arc::ptr_eq(&dialog.progress, &progress))
                {
                    view.progress_dialog = None;
                }
                match result {
                    Ok(path) => {
                        let name = path
                            .file_name()
                            .map(|name| name.to_string_lossy().to_string())
                            .unwrap_or_else(|| path.to_string_lossy().to_string());
                        view.status_text =
                            SharedString::from(tf(Key::StatusCompressedTo, &[&name]));
                        view.update_directory_listing();
                        if view.dual_pane {
                            view.update_right_listing();
                        }
                        view.reveal_created_entry(&path, cx);
                    }
                    Err(error) => {
                        view.status_text = SharedString::from(tf(
                            Key::StatusCompressFailed,
                            &[&error.to_string()],
                        ));
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn extract_with_external_program(
        &mut self,
        archive_path: PathBuf,
        cx: &mut Context<Self>,
    ) {
        let label = archive_path
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| archive_path.to_string_lossy().to_string());
        self.status_text = SharedString::from(tf(Key::StatusExtracting, &[&label]));
        let task = cx
            .background_executor()
            .spawn(async move { archive::extract_with_external_program(&archive_path) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                match result {
                    Ok(Some(destination)) => {
                        view.status_text = SharedString::from(tf(
                            Key::StatusExtractedTo,
                            &[&destination.display().to_string()],
                        ));
                        view.reveal_extracted_folder(&destination, cx);
                        if view.dual_pane {
                            view.update_right_listing();
                        }
                    }
                    Ok(None) => {
                        view.status_text = SharedString::from(tr(Key::StatusArchiveOpened));
                    }
                    Err(error) => {
                        view.status_text =
                            SharedString::from(tf(Key::StatusExtractFailed, &[&error.to_string()]));
                        tracing::error!("External extract failed: {}", error);
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn extract_target(&mut self, cx: &mut Context<Self>) {
        if self.active_left_is_shell() {
            self.status_text = SharedString::from(tr(Key::StatusExtractUnavailablePortable));
            cx.notify();
            return;
        }
        let target = self.context_menu.target_path.clone();

        // Non-ZIP compressed formats are extracted with their own associated program.
        if self.in_zip().is_none() {
            if let Some(path) = target.as_ref() {
                let path_buf = PathBuf::from(path);
                if path_buf.is_file()
                    && !archive::is_zip_path(&path_buf)
                    && archive::is_compressed_path(&path_buf)
                {
                    self.extract_with_external_program(path_buf, cx);
                    return;
                }
            }
        }
        let job: Option<(PathBuf, Option<String>, PathBuf, String)> =
            if let Some((archive, inner_dir)) = self.in_zip() {
                let scope = match target {
                    Some(path) if !path.is_empty() => path,
                    _ => inner_dir.clone(),
                };
                let dest = archive::default_extract_dir(&archive);
                let label = if scope.is_empty() {
                    archive
                        .file_name()
                        .map(|name| name.to_string_lossy().to_string())
                        .unwrap_or_else(|| "archive.zip".to_string())
                } else {
                    scope.clone()
                };
                Some((
                    archive,
                    if scope.is_empty() { None } else { Some(scope) },
                    dest,
                    label,
                ))
            } else if let Some(path) = target {
                let path_buf = PathBuf::from(&path);
                if path_buf.is_file() && archive::is_zip_path(&path_buf) {
                    let dest = archive::default_extract_dir(&path_buf);
                    let label = path_buf
                        .file_name()
                        .map(|name| name.to_string_lossy().to_string())
                        .unwrap_or_else(|| path.clone());
                    Some((path_buf, None, dest, label))
                } else {
                    None
                }
            } else {
                None
            };

        let Some((archive, scope, destination, label)) = job else {
            self.status_text = SharedString::from(tr(Key::StatusSelectZipToExtract));
            cx.notify();
            return;
        };

        self.status_text = SharedString::from(tf(Key::StatusExtracting, &[&label]));
        let dest_for_task = destination.clone();
        let scope_for_task = scope.clone();
        let task = cx.background_executor().spawn(async move {
            archive::extract_zip(&archive, scope_for_task.as_deref(), &dest_for_task)
        });

        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                match result {
                    Ok(count) => {
                        view.status_text = SharedString::from(tf(
                            Key::StatusExtractedFilesTo,
                            &[&count.to_string(), &destination.display().to_string()],
                        ));
                        view.reveal_extracted_folder(&destination, cx);
                    }
                    Err(error) => {
                        view.status_text =
                            SharedString::from(tf(Key::StatusExtractFailed, &[&error.to_string()]));
                        tracing::error!("Extract failed: {}", error);
                        view.update_directory_listing();
                    }
                }
                if view.dual_pane {
                    view.update_right_listing();
                }
                cx.notify();
            });

            cx.background_executor()
                .timer(std::time::Duration::from_millis(750))
                .await;
            let _ = this.update(cx, |view, cx| {
                if view.dual_pane {
                    view.update_right_listing();
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn begin_rename_selected(&mut self, cx: &mut Context<Self>) {
        if self.in_zip().is_some() {
            self.status_text = SharedString::from(tr(Key::StatusRenameUnavailableZip));
            cx.notify();
            return;
        }
        if let Some(selected_path) = self.current_selected().iter().next().cloned() {
            let info = self
                .cached_results
                .iter()
                .find(|e| e.path == selected_path)
                .map(|entry| (entry.path.clone(), entry.name.clone()));
            if let Some((entry_path, new_name)) = info {
                self.rename_state = RenameState {
                    active: true,
                    target_path: entry_path,
                    input: TextInputState::new(new_name),
                };
                self.caret_visible = true;
                cx.notify();
            }
        }
    }

    pub(crate) fn apply_sort(&mut self) {
        let mode = self.sort_mode;
        let descending = self.sort_descending;
        let sort_entries = |entries: &mut Vec<rustexplorer_common::FileEntry>| {
            entries.sort_by(|a, b| {
                let rank = |entry: &rustexplorer_common::FileEntry| {
                    if entry.name == ".." {
                        0
                    } else if entry.is_dir() {
                        1
                    } else {
                        2
                    }
                };
                let name_cmp = |x: &rustexplorer_common::FileEntry,
                                y: &rustexplorer_common::FileEntry| {
                    x.name.to_lowercase().cmp(&y.name.to_lowercase())
                };
                let order = match mode {
                    SortMode::Name => name_cmp(a, b),
                    SortMode::Type => a
                        .extension
                        .to_lowercase()
                        .cmp(&b.extension.to_lowercase())
                        .then_with(|| name_cmp(a, b)),
                    SortMode::Modified => a.modified.cmp(&b.modified).then_with(|| name_cmp(a, b)),
                    SortMode::Size => a.size.cmp(&b.size).then_with(|| name_cmp(a, b)),
                };
                rank(a)
                    .cmp(&rank(b))
                    .then(if descending { order.reverse() } else { order })
            });
        };
        sort_entries(&mut self.current_listing);
        sort_entries(&mut self.cached_results);
    }

    pub(crate) fn do_rename(&mut self, cx: &mut Context<Self>) {
        if self.rename_state.active && !self.rename_state.input.text.is_empty() {
            let target_path = self.rename_state.target_path.clone();
            let new_name = self.rename_state.input.text.clone();
            if let Some(entry) = self.shell_items.get(&target_path).cloned() {
                self.rename_state = RenameState::default();
                if new_name.trim().is_empty() || new_name.contains(['\\', '/']) {
                    self.status_text = SharedString::from(tr(Key::StatusRenameInvalidName));
                    cx.notify();
                    return;
                }
                self.status_text = SharedString::from(tf(Key::StatusRenamingEntry, &[&entry.name]));
                let pidl = entry.pidl;
                let success = tf(Key::StatusRenamedTo, &[new_name.trim()]);
                let task = cx
                    .background_executor()
                    .spawn(async move { portable::rename_shell_item(&pidl, new_name.trim()) });
                self.finish_shell_task(task, success, Some(ActivePane::Left), cx);
                cx.notify();
                return;
            }
            let from = PathBuf::from(&target_path);
            match ops::rename_item(&from, &new_name) {
                Ok(_) => {
                    self.status_text = SharedString::from(tr(Key::StatusRenamed));
                    self.update_directory_listing();
                }
                Err(e) => {
                    self.status_text =
                        SharedString::from(tf(Key::StatusRenameFailed, &[&e.to_string()]));
                }
            }
        }
        self.rename_state = RenameState::default();
        cx.notify();
    }

    pub(crate) fn do_create(&mut self, cx: &mut Context<Self>) {
        if self.active_left_is_shell() {
            let Some(input) = self.create_input.take() else {
                return;
            };
            let name = input.input.text.trim().to_string();
            if name.is_empty() {
                cx.notify();
                return;
            }
            if !input.is_dir {
                self.status_text = SharedString::from(tr(Key::StatusNewFilesPortable));
                cx.notify();
                return;
            }
            let Some(crumb) = self
                .shell_crumbs()
                .and_then(|crumbs| crumbs.last().cloned())
            else {
                self.status_text = SharedString::from(tr(Key::StatusNoPortableFolder));
                cx.notify();
                return;
            };
            if name.contains(['\\', '/']) {
                self.status_text = SharedString::from(tr(Key::StatusCreateInvalidName));
                cx.notify();
                return;
            }
            self.status_text = SharedString::from(tf(Key::StatusCreatingFolder, &[&name]));
            let pidl = crumb.pidl;
            let folder_name = name.clone();
            let task = cx
                .background_executor()
                .spawn(async move { portable::new_shell_folder(&pidl, &folder_name) });
            let success = tf(Key::StatusCreatedFolder, &[&name]);
            self.finish_shell_task(task, success, None, cx);
            cx.notify();
            return;
        }
        let active_right = self.dual_pane && self.active_pane == ActivePane::Right;
        if !active_right && self.in_zip().is_some() {
            self.create_input = None;
            self.status_text = SharedString::from(tr(Key::StatusCannotCreateZip));
            cx.notify();
            return;
        }
        if let Some(input) = self.create_input.take() {
            if !input.input.text.is_empty() {
                let path = self.active_directory_path().join(&input.input.text);
                let result = if input.is_dir {
                    ops::create_directory(&path)
                } else {
                    ops::create_file(&path)
                };
                match result {
                    Ok(_) => {
                        self.status_text =
                            SharedString::from(tf(Key::StatusCreatedName, &[&input.input.text]));
                        self.update_directory_listing();
                        if self.dual_pane {
                            self.update_right_listing();
                        }
                        self.reveal_created_entry(&path, cx);
                    }
                    Err(e) => {
                        self.status_text =
                            SharedString::from(tf(Key::StatusCreateFailed, &[&e.to_string()]));
                    }
                }
            }
        }
        cx.notify();
    }

    /// Select the newly created item and scroll just enough to make it visible
    /// (the list keeps its current scroll position for the rest).
    pub(crate) fn reveal_created_entry(&mut self, path: &std::path::Path, cx: &mut Context<Self>) {
        let path_str = path.to_string_lossy().to_string();
        let Some(index) = self
            .cached_results
            .iter()
            .position(|entry| entry.path == path_str)
        else {
            return;
        };
        self.current_selected_mut().clear();
        self.current_selected_mut().insert(path_str);
        if matches!(self.view_mode, ViewMode::Grid) {
            let columns = self.last_grid_columns.max(1);
            let row = index / columns;
            self.left_grid_scroll
                .scroll_to_item(row, ScrollStrategy::Center);
        } else {
            self.left_scroll
                .scroll_to_item(index, ScrollStrategy::Center);
        }
        self.refresh_preview_for_selection(cx);
    }

    // ─── Tags ─────────────────────────────────────────────────

    pub(crate) fn set_tag_for_selected(&mut self, color: TagColor) {
        let paths: Vec<String> = self.current_selected().iter().cloned().collect();
        for path in &paths {
            self.tag_store.set_tag(path, color);
        }
        let _ = self.tag_store.save(&get_tags_path());
    }

    pub(crate) fn remove_tag_for_selected(&mut self) {
        let paths: Vec<String> = self.current_selected().iter().cloned().collect();
        for path in &paths {
            self.tag_store.remove_tag(path);
        }
        let _ = self.tag_store.save(&get_tags_path());
    }

    // ─── Undo/Redo ────────────────────────────────────────────

    pub(crate) fn do_undo(&mut self, cx: &mut Context<Self>) {
        if let Some(action) = self.undo_stack.undo() {
            match &action {
                rustexplorer_core::ops::undo::UndoableAction::DeleteFile { path, .. } => {
                    let _ = std::fs::remove_file(path);
                }
                rustexplorer_core::ops::undo::UndoableAction::DeleteDirectory { path, .. } => {
                    let _ = std::fs::remove_dir_all(path);
                }
                rustexplorer_core::ops::undo::UndoableAction::Rename { from, to } => {
                    let _ = std::fs::rename(from, to);
                }
                _ => {}
            }
            self.status_text = SharedString::from(tr(Key::StatusUndo));
            self.update_directory_listing();
        }
        cx.notify();
    }

    pub(crate) fn do_redo(&mut self, cx: &mut Context<Self>) {
        if let Some(action) = self.undo_stack.redo() {
            match &action {
                rustexplorer_core::ops::undo::UndoableAction::Rename { from, to } => {
                    let _ = std::fs::rename(from, to);
                }
                _ => {}
            }
            self.status_text = SharedString::from(tr(Key::StatusRedo));
            self.update_directory_listing();
        }
        cx.notify();
    }

    // ─── Bulk Rename ──────────────────────────────────────────

    pub(crate) fn do_bulk_rename(&mut self, cx: &mut Context<Self>) {
        let files = self.get_selected_paths();
        match ops::bulk_rename(
            &files,
            &self.bulk_rename.input.text,
            &self.bulk_rename.replacement,
        ) {
            Ok(renamed) => {
                self.status_text =
                    SharedString::from(tf(Key::StatusRenamedFiles, &[&renamed.len().to_string()]));
                self.bulk_rename.active = false;
                self.update_directory_listing();
            }
            Err(e) => {
                self.status_text =
                    SharedString::from(tf(Key::StatusRenameFailed, &[&e.to_string()]));
            }
        }
        cx.notify();
    }

    // ─── Content Search ───────────────────────────────────────

    pub(crate) fn do_content_search(&mut self, cx: &mut Context<Self>) {
        if self.active_left_is_shell() {
            self.status_text = SharedString::from(tr(Key::StatusContentSearchPortable));
            cx.notify();
            return;
        }
        if self.in_zip().is_some() {
            self.status_text = SharedString::from(tr(Key::StatusContentSearchZip));
            cx.notify();
            return;
        }
        let dir = self.active_directory_path();
        let results = ops::search_content(&dir, &self.content_search.input.text, &[], 100);
        self.content_search.results = results
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect();
        self.status_text =
            SharedString::from(tf(Key::StatusFoundFiles, &[&results.len().to_string()]));
        cx.notify();
    }

    // ─── Key handling ─────────────────────────────────────────
}
