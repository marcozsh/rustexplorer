use super::super::*;

impl FinderView {
    pub(crate) fn is_settings_tab(&self) -> bool {
        matches!(self.active_tab().location, Location::Settings)
    }

    /// Persist all user preferences while preserving any unrelated fields that
    /// might exist in a newer settings file.
    pub(crate) fn persist_settings(&self) {
        let mut settings = load_app_settings();
        settings.view_mode = Some(self.view_mode);
        settings.theme = self.theme_preference;
        settings.language = self.language_preference;
        settings.start_folder = self.start_folder_setting.clone();
        settings.sort_mode = Some(self.sort_mode);
        settings.sort_descending = Some(self.sort_descending);
        if let Err(error) = save_app_settings(&settings) {
            tracing::warn!("Failed to save settings: {}", error);
        }
    }

    pub(crate) fn set_theme_preference(
        &mut self,
        preference: ThemePreference,
        cx: &mut Context<Self>,
    ) {
        let resolved = resolve_theme(preference);
        if self.theme_preference == preference && self.resolved_theme == resolved {
            return;
        }
        self.theme_preference = preference;
        self.resolved_theme = resolved;
        self.theme = palette_for_theme(resolved);
        self.persist_settings();
        self.status_text = SharedString::from(tf(
            Key::ThemeUpdated,
            &[tr(match preference {
                ThemePreference::Light => Key::ThemeLight,
                ThemePreference::Dark => Key::ThemeDark,
                ThemePreference::System => Key::ThemeSystem,
            })],
        ));
        cx.notify();
    }

    pub(crate) fn set_language_preference(
        &mut self,
        preference: LanguagePreference,
        cx: &mut Context<Self>,
    ) {
        let resolved = preference.resolve();
        if self.language_preference == preference && self.language == resolved {
            return;
        }
        self.language_preference = preference;
        self.language = resolved;
        set_language(resolved);
        self.refresh_tab_titles();
        self.persist_settings();
        self.status_text = SharedString::from(tr(Key::LanguageUpdated));
        cx.notify();
    }

    /// Recompute every tab title after a UI language change so built-in tabs
    /// (Settings, Recycle Bin) and well-known folders use the new language.
    pub(crate) fn refresh_tab_titles(&mut self) {
        for tab in &mut self.tabs {
            tab.update_title();
        }
    }

    pub(crate) fn start_settings_folder_edit(&mut self, cx: &mut Context<Self>) {
        let text = self
            .start_folder_setting
            .as_ref()
            .map(|path| path.to_string_lossy().to_string())
            .unwrap_or_default();
        self.settings_error = None;
        self.address_edit = None;
        self.search_focused = false;
        self.search_input.selection_anchor = None;
        self.search_input.drag_anchor = None;
        self.caret_visible = true;
        self.settings_start_edit = Some(TextInputState::selected_all(text));
        cx.notify();
    }

    pub(crate) fn cancel_settings_folder_edit(&mut self, cx: &mut Context<Self>) {
        self.settings_start_edit = None;
        self.settings_error = None;
        cx.notify();
    }

    pub(crate) fn save_settings_start_folder(&mut self, cx: &mut Context<Self>) {
        let Some(input) = self.settings_start_edit.as_ref() else {
            return;
        };
        let mut raw = input.text.trim().to_string();
        if raw.len() >= 2 && raw.starts_with('"') && raw.ends_with('"') {
            raw = raw[1..raw.len() - 1].to_string();
        }
        if raw.is_empty() {
            self.start_folder_setting = None;
            self.settings_start_edit = None;
            self.settings_error = None;
            self.persist_settings();
            self.status_text = SharedString::from(tr(Key::StartFolderReset));
            cx.notify();
            return;
        }
        if raw == "~" || raw.starts_with("~/") || raw.starts_with("~\\") {
            if let Ok(home) = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")) {
                raw = format!("{}{}", home, &raw[1..]);
            }
        }
        if raw.contains('%') {
            let expanded = expand_environment_variables(&raw);
            if !expanded.is_empty() {
                raw = expanded;
            }
        }
        let mut path = PathBuf::from(&raw);
        if !path.is_absolute() {
            path = std::env::current_dir()
                .unwrap_or_else(|_| PathBuf::from("."))
                .join(path);
        }
        if !path.is_dir() {
            self.settings_error = Some(tf(Key::FolderNotFound, &[&raw]));
            cx.notify();
            return;
        }
        self.start_folder_setting = Some(path);
        self.settings_start_edit = None;
        self.settings_error = None;
        self.persist_settings();
        self.status_text = SharedString::from(tr(Key::StartFolderUpdated));
        cx.notify();
    }

    pub(crate) fn reset_settings_start_folder(&mut self, cx: &mut Context<Self>) {
        self.start_folder_setting = None;
        self.settings_start_edit = None;
        self.settings_error = None;
        self.persist_settings();
        self.status_text = SharedString::from(tr(Key::StartFolderReset));
        cx.notify();
    }

    pub(crate) fn set_home_as_start_folder(&mut self, cx: &mut Context<Self>) {
        let home = std::env::var("USERPROFILE")
            .or_else(|_| std::env::var("HOME"))
            .ok()
            .map(PathBuf::from)
            .filter(|path| path.is_dir());
        if let Some(home) = home {
            self.start_folder_setting = Some(home);
            self.settings_start_edit = None;
            self.settings_error = None;
            self.persist_settings();
            self.status_text = SharedString::from(tr(Key::StartFolderUpdated));
            cx.notify();
        }
    }
}
