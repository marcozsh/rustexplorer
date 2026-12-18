use super::super::*;

impl FinderView {
    pub(crate) fn is_recycle_bin_tab(&self) -> bool {
        matches!(self.active_tab().location, Location::RecycleBin)
    }

    /// Open the built-in Recycle Bin page as a tab, or switch to the existing one.
    pub(crate) fn open_recycle_bin_tab(&mut self, cx: &mut Context<Self>) {
        self.clear_thumbnail_cache();
        self.address_edit = None;
        self.new_menu_visible = false;
        self.view_menu_visible = false;
        self.sort_menu_visible = false;
        self.context_menu.visible = false;
        self.sidebar_menu.visible = false;
        self.settings_start_edit = None;
        self.settings_error = None;
        self.recycle_confirm = None;
        if let Some(index) = self
            .tabs
            .iter()
            .position(|tab| tab.location == Location::RecycleBin)
        {
            self.switch_tab(index, cx);
            self.reload_recycle_items();
            cx.notify();
            return;
        }
        if !self.is_settings_tab() && !self.is_recycle_bin_tab() {
            self.last_browsing_location = self.current_location();
        }
        self.tabs.push(Tab::new_location(Location::RecycleBin));
        self.active_tab = self.tabs.len() - 1;
        self.reset_search();
        self.reload_recycle_items();
        self.update_directory_listing();
        self.scroll_left_to_top();
        cx.notify();
    }

    pub(crate) fn reload_recycle_items(&mut self) {
        self.recycle_items = list_recycle_bin();
        let valid: std::collections::HashSet<&str> = self
            .recycle_items
            .iter()
            .map(|item| item.id.as_str())
            .collect();
        self.recycle_selected
            .retain(|id| valid.contains(id.as_str()));
        // Drop a pending delete confirmation for selections that no longer exist.
        if let Some(RecycleConfirm::DeleteSelected(ids)) = self.recycle_confirm.clone() {
            if !ids.iter().all(|id| valid.contains(id.as_str())) {
                self.recycle_confirm = None;
            }
        }
    }

    pub(crate) fn refresh_recycle_bin(&mut self, cx: &mut Context<Self>) {
        self.reload_recycle_items();
        self.recycle_error = None;
        cx.notify();
    }

    fn recycle_entries_for_ids(&self, ids: &[String]) -> Vec<RecycleBinEntry> {
        self.recycle_items
            .iter()
            .filter(|item| ids.iter().any(|id| id == &item.id))
            .cloned()
            .collect()
    }

    pub(crate) fn recycle_restore_ids(&mut self, ids: &[String], cx: &mut Context<Self>) {
        let entries = self.recycle_entries_for_ids(ids);
        if entries.is_empty() {
            return;
        }
        let result = restore_entries(&entries);
        self.recycle_selected.clear();
        self.reload_recycle_items();
        if result.errors.is_empty() {
            self.recycle_error = None;
            self.status_text = SharedString::from(tf(
                Key::RecycleItemRestored,
                &[&result.affected.to_string()],
            ));
        } else {
            self.recycle_error = Some(result.errors.join("  ·  "));
        }
        cx.notify();
    }

    pub(crate) fn recycle_restore_selected(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<String> = self.recycle_selected.iter().cloned().collect();
        self.recycle_restore_ids(&ids, cx);
    }

    pub(crate) fn recycle_request_delete_selected(&mut self, cx: &mut Context<Self>) {
        let mut ids: Vec<String> = self.recycle_selected.iter().cloned().collect();
        if ids.is_empty() {
            return;
        }
        ids.sort();
        self.recycle_confirm = Some(RecycleConfirm::DeleteSelected(ids));
        cx.notify();
    }

    pub(crate) fn recycle_request_empty(&mut self, cx: &mut Context<Self>) {
        if self.recycle_items.is_empty() {
            return;
        }
        self.recycle_confirm = Some(RecycleConfirm::EmptyAll);
        cx.notify();
    }

    pub(crate) fn recycle_cancel_confirm(&mut self, cx: &mut Context<Self>) {
        if self.recycle_confirm.take().is_some() {
            cx.notify();
        }
    }

    pub(crate) fn recycle_confirm_current(&mut self, cx: &mut Context<Self>) {
        let Some(confirm) = self.recycle_confirm.take() else {
            return;
        };
        match confirm {
            RecycleConfirm::EmptyAll => {
                let result = empty_recycle_bin();
                self.recycle_selected.clear();
                self.reload_recycle_items();
                if result.errors.is_empty() {
                    self.recycle_error = None;
                    self.status_text = SharedString::from(tf(
                        Key::RecycleBinEmptied,
                        &[&result.affected.to_string()],
                    ));
                } else {
                    self.recycle_error = Some(result.errors.join("  ·  "));
                }
            }
            RecycleConfirm::DeleteSelected(ids) => {
                let entries = self.recycle_entries_for_ids(&ids);
                let result = delete_entries_permanently(&entries);
                self.recycle_selected.clear();
                self.reload_recycle_items();
                if result.errors.is_empty() {
                    self.recycle_error = None;
                    self.status_text = SharedString::from(tf(
                        Key::RecycleItemDeleted,
                        &[&result.affected.to_string()],
                    ));
                } else {
                    self.recycle_error = Some(result.errors.join("  ·  "));
                }
            }
        }
        cx.notify();
    }

    pub(crate) fn recycle_select_all(&mut self, cx: &mut Context<Self>) {
        if self.recycle_items.is_empty() {
            return;
        }
        if self.recycle_selected.len() == self.recycle_items.len() {
            self.recycle_selected.clear();
        } else {
            self.recycle_selected = self
                .recycle_items
                .iter()
                .map(|item| item.id.clone())
                .collect();
        }
        cx.notify();
    }

    /// Keyboard handling while the Recycle Bin tab is active.
    pub(crate) fn on_recycle_bin_key(&mut self, key: &str, control: bool, cx: &mut Context<Self>) {
        if self.recycle_confirm.is_some() {
            if key == "escape" {
                self.recycle_cancel_confirm(cx);
            } else if key == "enter" {
                self.recycle_confirm_current(cx);
            }
            return;
        }
        if control {
            let control_key = key.to_lowercase();
            match control_key.as_str() {
                "t" => {
                    self.new_tab(cx);
                    return;
                }
                "w" => {
                    self.close_tab(self.active_tab, cx);
                    return;
                }
                "a" => {
                    self.recycle_select_all(cx);
                    return;
                }
                "r" => {
                    self.refresh_recycle_bin(cx);
                    return;
                }
                _ => {}
            }
            if let Some(digit) = control_key.chars().next().and_then(|c| c.to_digit(10)) {
                let idx = (digit as usize).saturating_sub(1);
                if idx < self.tabs.len() {
                    self.switch_tab(idx, cx);
                    return;
                }
            }
            return;
        }
        match key {
            "escape" => {
                if !self.recycle_selected.is_empty() {
                    self.recycle_selected.clear();
                    cx.notify();
                }
            }
            "delete" => self.recycle_request_delete_selected(cx),
            "enter" => self.recycle_restore_selected(cx),
            "f5" => self.refresh_recycle_bin(cx),
            _ => {}
        }
    }

    /// Send local filesystem items to the Windows Recycle Bin instead of deleting permanently.
    pub(crate) fn recycle_local_paths(&mut self, paths: &[PathBuf]) -> Result<usize, String> {
        send_paths_to_recycle_bin(paths)
    }
}
