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
                self.status_text = SharedString::from(tr(Key::StatusRefreshed));
            }
            ToolbarAction::NewFolder => {
                if self.in_zip().is_some() {
                    self.status_text = SharedString::from(tr(Key::StatusNewFolderUnavailableZip));
                } else {
                    self.create_input = Some(CreateInput {
                        is_dir: true,
                        input: TextInputState::default(),
                    });
                    self.caret_visible = true;
                }
            }
            ToolbarAction::NewFile => {
                if self.in_shell() {
                    self.status_text = SharedString::from(tr(Key::StatusNewFilesPortable));
                } else if self.in_zip().is_some() {
                    self.status_text = SharedString::from(tr(Key::StatusNewFileUnavailableZip));
                } else {
                    self.create_input = Some(CreateInput {
                        is_dir: false,
                        input: TextInputState::default(),
                    });
                    self.caret_visible = true;
                }
            }
            ToolbarAction::Cut => self.copy_selection(true, cx),
            ToolbarAction::Copy => self.copy_selection(false, cx),
            ToolbarAction::Paste => self.paste(cx),
            ToolbarAction::Rename => self.begin_rename_selected(cx),
            ToolbarAction::Delete => self.delete_active_selection(cx),
            ToolbarAction::ToggleSortMenu => {
                self.sort_menu_visible = !self.sort_menu_visible;
                self.new_menu_visible = false;
                self.view_menu_visible = false;
            }
            ToolbarAction::SetSortName
            | ToolbarAction::SetSortType
            | ToolbarAction::SetSortModified
            | ToolbarAction::SetSortSize => {
                let (mode, label_key) = match action {
                    ToolbarAction::SetSortName => (SortMode::Name, Key::Name),
                    ToolbarAction::SetSortType => (SortMode::Type, Key::Type),
                    ToolbarAction::SetSortModified => (SortMode::Modified, Key::ModifiedDate),
                    ToolbarAction::SetSortSize => (SortMode::Size, Key::Size),
                    _ => unreachable!(),
                };
                self.sort_mode = mode;
                self.apply_sort();
                self.persist_settings();
                let direction = if self.sort_descending {
                    tr(Key::Descending)
                } else {
                    tr(Key::Ascending)
                };
                self.status_text =
                    SharedString::from(tf(Key::StatusSortedBy, &[tr(label_key), direction]));
            }
            ToolbarAction::SetSortAscending => {
                self.sort_descending = false;
                self.apply_sort();
                self.persist_settings();
                self.status_text = SharedString::from(tr(Key::StatusSortedAscending));
            }
            ToolbarAction::SetSortDescending => {
                self.sort_descending = true;
                self.apply_sort();
                self.persist_settings();
                self.status_text = SharedString::from(tr(Key::StatusSortedDescending));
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
