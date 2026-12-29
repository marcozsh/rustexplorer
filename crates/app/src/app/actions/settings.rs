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
        settings.window_effect = self.window_effect;
        settings.liquid_glass = self.liquid_glass_settings;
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
        self.theme = palette_for_theme(resolved, self.window_effect);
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

    pub(crate) fn set_window_effect(&mut self, effect: WindowEffect, cx: &mut Context<Self>) {
        if self.window_effect == effect {
            return;
        }
        self.window_effect = effect;
        self.theme = palette_for_theme(self.resolved_theme, effect);
        self.persist_settings();
        let label = match effect {
            WindowEffect::Standard => tr(Key::EffectStandard),
            WindowEffect::LiquidGlass => tr(Key::EffectLiquidGlass),
        };
        self.status_text = SharedString::from(tf(Key::EffectUpdated, &[label]));
        cx.notify();
    }

    pub(crate) fn invalidate_liquid_glass_assets(&mut self) {
        if let Some((_, old)) = self.liquid_glass_backdrop.take() {
            self.pending_drop_images.push(old);
        }
        if let Some((_, old)) = self.liquid_glass_glows.take() {
            self.pending_drop_images.extend(old);
        }
    }

    pub(crate) fn apply_liquid_glass_colors(
        &mut self,
        colors: [[u8; 3]; 4],
        cx: &mut Context<Self>,
    ) {
        if self.liquid_glass_settings.colors == colors {
            return;
        }
        self.liquid_glass_settings.colors = colors;
        self.invalidate_liquid_glass_assets();
        self.persist_settings();
        cx.notify();
    }

    pub(crate) fn reset_liquid_glass_settings(&mut self, cx: &mut Context<Self>) {
        self.liquid_glass_settings = LiquidGlassSettings::default();
        self.invalidate_liquid_glass_assets();
        self.persist_settings();
        cx.notify();
    }

    pub(crate) fn select_liquid_color_slot(&mut self, slot: usize, cx: &mut Context<Self>) {
        let slot = slot.min(3);
        if self.liquid_color_slot != slot {
            self.liquid_color_slot = slot;
            cx.notify();
        }
    }

    pub(crate) fn glass_slider_fraction(&self, slider: GlassSlider) -> f32 {
        match slider {
            GlassSlider::Red | GlassSlider::Green | GlassSlider::Blue => {
                let slot = self.liquid_color_slot.min(3);
                self.liquid_glass_settings.colors[slot][slider.index()] as f32 / 255.0
            }
            GlassSlider::Intensity => self.liquid_glass_settings.intensity / 100.0,
        }
    }

    fn apply_glass_slider_fraction(&mut self, slider: GlassSlider, fraction: f32) {
        let fraction = fraction.clamp(0.0, 1.0);
        match slider {
            GlassSlider::Red | GlassSlider::Green | GlassSlider::Blue => {
                let slot = self.liquid_color_slot.min(3);
                self.liquid_glass_settings.colors[slot][slider.index()] =
                    (fraction * 255.0).round() as u8;
            }
            GlassSlider::Intensity => {
                self.liquid_glass_settings.intensity = fraction * 100.0;
            }
        }
    }

    fn glass_slider_fraction_from_pointer(
        bounds: &gpui::Bounds<gpui::Pixels>,
        pointer: gpui::Point<gpui::Pixels>,
    ) -> f32 {
        let left = bounds.origin.x / px(1.);
        let width = (bounds.size.width / px(1.)).max(1.0);
        ((pointer.x / px(1.) - left) / width).clamp(0.0, 1.0)
    }

    pub(crate) fn begin_glass_slider_drag(
        &mut self,
        slider: GlassSlider,
        pointer: gpui::Point<gpui::Pixels>,
        bounds_slot: &Rc<RefCell<Option<gpui::Bounds<gpui::Pixels>>>>,
        cx: &mut Context<Self>,
    ) {
        let Some(bounds) = bounds_slot.borrow().clone() else {
            return;
        };
        let fraction = Self::glass_slider_fraction_from_pointer(&bounds, pointer);
        self.apply_glass_slider_fraction(slider, fraction);
        self.glass_slider_drag = Some(GlassSliderDragState {
            slider,
            track_bounds: bounds,
        });
        cx.notify();
    }

    pub(crate) fn update_glass_slider_drag(
        &mut self,
        pointer: gpui::Point<gpui::Pixels>,
        cx: &mut Context<Self>,
    ) {
        let Some(drag) = self.glass_slider_drag.as_ref() else {
            return;
        };
        let slider = drag.slider;
        let bounds = drag.track_bounds;
        let fraction = Self::glass_slider_fraction_from_pointer(&bounds, pointer);
        self.apply_glass_slider_fraction(slider, fraction);
        cx.notify();
    }

    pub(crate) fn finish_glass_slider_drag(&mut self, cx: &mut Context<Self>) {
        let Some(drag) = self.glass_slider_drag.take() else {
            return;
        };
        if drag.slider.is_color_channel() {
            self.invalidate_liquid_glass_assets();
        }
        self.persist_settings();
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
