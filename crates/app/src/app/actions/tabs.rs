use super::super::*;

impl FinderView {
    pub(crate) fn new_tab(&mut self, cx: &mut Context<Self>) {
        let location = if self.is_settings_tab() || self.is_recycle_bin_tab() {
            self.last_browsing_location.clone()
        } else {
            self.current_location()
        };
        self.open_location_in_new_tab(location, cx);
    }

    /// Open the built-in Settings page as a tab, or switch to the existing one.
    pub(crate) fn open_settings_tab(&mut self, cx: &mut Context<Self>) {
        self.clear_thumbnail_cache();
        self.address_edit = None;
        self.new_menu_visible = false;
        self.view_menu_visible = false;
        self.sort_menu_visible = false;
        self.context_menu.visible = false;
        self.sidebar_menu.visible = false;
        self.settings_start_edit = None;
        self.settings_error = None;
        if let Some(index) = self
            .tabs
            .iter()
            .position(|tab| tab.location == Location::Settings)
        {
            self.switch_tab(index, cx);
            return;
        }
        if !self.is_settings_tab() && !self.is_recycle_bin_tab() {
            self.last_browsing_location = self.current_location();
        }
        self.tabs.push(Tab::new_location(Location::Settings));
        self.active_tab = self.tabs.len() - 1;
        self.reset_search();
        self.update_directory_listing();
        self.scroll_left_to_top();
        cx.notify();
    }

    pub(crate) fn open_location_in_new_tab(&mut self, location: Location, cx: &mut Context<Self>) {
        if let Location::Fs(path) = &location {
            let valid = path.is_dir() || (path.is_file() && archive::is_zip_path(path));
            if !valid {
                return;
            }
        }
        self.tabs.push(Tab::new_location(location));
        self.active_tab = self.tabs.len() - 1;
        self.clear_thumbnail_cache();
        self.reset_search();
        self.update_directory_listing();
        self.scroll_left_to_top();
        cx.notify();
    }

    pub(crate) fn open_in_new_tab(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if path.is_dir() {
            self.open_location_in_new_tab(Location::Fs(path), cx);
        } else if path.is_file() && archive::is_zip_path(&path) {
            self.open_location_in_new_tab(
                Location::Zip {
                    archive: path,
                    inner_dir: String::new(),
                },
                cx,
            );
        }
    }

    pub(crate) fn open_parent_in_new_tab(&mut self, cx: &mut Context<Self>) {
        match self.current_location() {
            Location::Shell { mut crumbs } => {
                if crumbs.len() > 1 {
                    crumbs.pop();
                    self.open_location_in_new_tab(Location::Shell { crumbs }, cx);
                }
            }
            Location::Fs(path) => {
                if let Some(parent) = path.parent().map(|p| p.to_path_buf()) {
                    self.open_location_in_new_tab(Location::Fs(parent), cx);
                }
            }
            Location::Zip { archive, inner_dir } => {
                if inner_dir.is_empty() {
                    if let Some(parent) = archive.parent().map(|p| p.to_path_buf()) {
                        self.open_location_in_new_tab(Location::Fs(parent), cx);
                    }
                } else {
                    let parent_inner = inner_dir
                        .rfind('/')
                        .map(|index| inner_dir[..index].to_string())
                        .unwrap_or_default();
                    self.open_location_in_new_tab(
                        Location::Zip {
                            archive,
                            inner_dir: parent_inner,
                        },
                        cx,
                    );
                }
            }
            Location::Settings | Location::RecycleBin => {}
        }
    }

    pub(crate) fn close_tab(&mut self, idx: usize, cx: &mut Context<Self>) {
        if self.tabs.len() <= 1 {
            return;
        }
        self.settings_start_edit = None;
        self.settings_error = None;
        self.recycle_confirm = None;
        self.tabs.remove(idx);
        if self.active_tab >= self.tabs.len() {
            self.active_tab = self.tabs.len() - 1;
        }
        self.record_browsing_location();
        self.clear_thumbnail_cache();
        self.reset_search();
        self.update_directory_listing();
        self.scroll_left_to_top();
        cx.notify();
    }

    pub(crate) fn switch_tab(&mut self, idx: usize, cx: &mut Context<Self>) {
        if idx < self.tabs.len() {
            if idx != self.active_tab && !self.is_settings_tab() && !self.is_recycle_bin_tab() {
                self.last_browsing_location = self.current_location();
            }
            self.active_tab = idx;
            self.settings_start_edit = None;
            self.settings_error = None;
            self.record_browsing_location();
            self.clear_thumbnail_cache();
            self.reset_search();
            self.update_directory_listing();
            self.scroll_left_to_top();
            cx.notify();
        }
    }

    fn record_browsing_location(&mut self) {
        if !self.is_settings_tab() && !self.is_recycle_bin_tab() {
            self.last_browsing_location = self.current_location();
        }
    }

    // ─── Context actions ──────────────────────────────────────
}
