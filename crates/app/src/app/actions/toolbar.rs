use super::super::*;

impl FinderView {
    pub(crate) fn execute_toolbar_action(&mut self, action: ToolbarAction, cx: &mut Context<Self>) {
        if !matches!(
            action,
            ToolbarAction::ToggleNewMenu
                | ToolbarAction::ToggleViewMenu
                | ToolbarAction::ToggleSortMenu
        ) {
            self.new_menu_visible = false;
            self.view_menu_visible = false;
            self.sort_menu_visible = false;
        }
        match action {
            ToolbarAction::Back => self.go_back(cx),
            ToolbarAction::Forward => self.go_forward(cx),
            ToolbarAction::Up => self.navigate_to_parent(cx),
            ToolbarAction::Refresh => {
                self.refresh_active_listing();
                self.status_text = SharedString::from("Refreshed");
            }
            ToolbarAction::NewFolder => {
                if self.in_shell() {
                    self.status_text =
                        SharedString::from("New folder is not available on portable devices yet");
                } else if self.in_zip().is_some() {
                    self.status_text =
                        SharedString::from("New folder is not available inside a ZIP archive");
                } else {
                    self.create_input = Some(CreateInput {
                        is_dir: true,
                        name: String::new(),
                        cursor: 0,
                    });
                }
            }
            ToolbarAction::NewFile => {
                if self.in_shell() {
                    self.status_text =
                        SharedString::from("New file is not available on portable devices yet");
                } else if self.in_zip().is_some() {
                    self.status_text =
                        SharedString::from("New file is not available inside a ZIP archive");
                } else {
                    self.create_input = Some(CreateInput {
                        is_dir: false,
                        name: String::new(),
                        cursor: 0,
                    });
                }
            }
            ToolbarAction::Cut => self.copy_selection(true, cx),
            ToolbarAction::Copy => self.copy_selection(false, cx),
            ToolbarAction::Paste => self.paste(cx),
            ToolbarAction::Rename => self.begin_rename_selected(cx),
            ToolbarAction::Delete => {
                let active_right = self.dual_pane && self.active_pane == ActivePane::Right;
                if !active_right && self.in_shell() {
                    self.status_text =
                        SharedString::from("Delete is not available on portable devices yet");
                } else if !active_right && self.in_zip().is_some() {
                    self.status_text =
                        SharedString::from("Delete is not available inside a ZIP archive");
                } else {
                    let paths = self.get_selected_paths();
                    if !paths.is_empty() {
                        let result = ops::delete_items(&paths);
                        self.status_text = if result.success {
                            SharedString::from(format!("Deleted {} items", result.files_affected))
                        } else {
                            SharedString::from(format!(
                                "Delete failed: {}",
                                result.errors.join(", ")
                            ))
                        };
                        self.clear_active_selection();
                        self.refresh_active_listing();
                    }
                }
            }
            ToolbarAction::ToggleSortMenu => {
                self.sort_menu_visible = !self.sort_menu_visible;
                self.new_menu_visible = false;
                self.view_menu_visible = false;
            }
            ToolbarAction::SetSortName
            | ToolbarAction::SetSortType
            | ToolbarAction::SetSortModified
            | ToolbarAction::SetSortSize => {
                let (mode, label) = match action {
                    ToolbarAction::SetSortName => (SortMode::Name, "name"),
                    ToolbarAction::SetSortType => (SortMode::Type, "type"),
                    ToolbarAction::SetSortModified => (SortMode::Modified, "modified date"),
                    ToolbarAction::SetSortSize => (SortMode::Size, "size"),
                    _ => unreachable!(),
                };
                self.sort_mode = mode;
                self.apply_sort();
                self.status_text = SharedString::from(format!(
                    "Sorted by {} ({})",
                    label,
                    if self.sort_descending {
                        "descending"
                    } else {
                        "ascending"
                    }
                ));
            }
            ToolbarAction::SetSortAscending => {
                self.sort_descending = false;
                self.apply_sort();
                self.status_text = SharedString::from("Sorted ascending");
            }
            ToolbarAction::SetSortDescending => {
                self.sort_descending = true;
                self.apply_sort();
                self.status_text = SharedString::from("Sorted descending");
            }
            ToolbarAction::ViewDetails => self.set_view_mode(ViewMode::Details),
            ToolbarAction::ViewGrid => self.set_view_mode(ViewMode::Grid),
            ToolbarAction::SelectAll => self.select_all(cx),
            ToolbarAction::TogglePreview => {
                if self.preview_visible {
                    self.close_preview(cx);
                } else {
                    self.preview_visible = true;
                    self.refresh_preview_for_selection(cx);
                }
            }
            ToolbarAction::ToggleDualPane => {
                self.dual_pane = !self.dual_pane;
                if self.dual_pane {
                    self.update_right_listing();
                }
            }
            ToolbarAction::Undo => self.do_undo(cx),
            ToolbarAction::Redo => self.do_redo(cx),
            ToolbarAction::ToggleNewMenu => {
                self.new_menu_visible = !self.new_menu_visible;
                self.view_menu_visible = false;
                self.sort_menu_visible = false;
            }
            ToolbarAction::ToggleViewMenu => {
                self.view_menu_visible = !self.view_menu_visible;
                self.new_menu_visible = false;
                self.sort_menu_visible = false;
            }
        }
        cx.notify();
    }
}
