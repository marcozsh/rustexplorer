use super::super::*;
use super::widgets::*;

fn settings_button(
    id: &'static str,
    label: &str,
    primary: bool,
    enabled: bool,
    theme: &ArchDarkTheme,
    listener: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .h(px(32.))
        .px(px(14.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .text_sm()
        .border_1()
        .border_color(if primary { theme.accent } else { theme.border })
        .bg(if primary {
            theme.accent
        } else {
            theme.bg_secondary
        })
        .text_color(if !enabled {
            theme.chrome_text_disabled
        } else if primary {
            gpui::rgba(0xffffffff)
        } else {
            theme.text_primary
        })
        .when(enabled, |this| {
            this.cursor_pointer()
                .hover(|s| {
                    if primary {
                        s.opacity(0.9)
                    } else {
                        s.bg(theme.bg_hover)
                    }
                })
                .on_click(listener)
        })
        .child(label.to_string())
}

impl FinderView {
    /// Full-page body for the Settings tab.
    pub(crate) fn render_settings_page(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let theme = self.theme;
        let theme_preference = self.theme_preference;
        let resolved_theme = self.resolved_theme;
        let window_effect = self.window_effect;
        let language_preference = self.language_preference;
        let start_folder = self.start_folder_setting.clone();
        let start_edit = self.settings_start_edit.clone();
        let settings_error = self.settings_error.clone();
        let caret_visible = self.caret_visible;
        let default_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let resolved_system_language = detect_system_language();
        let update_available = self.update_available().cloned();
        let update_checking = self.update_checking;
        let update_downloading = self.update_downloading;
        let update_progress = self.update_progress;
        let update_error = self.update_error.clone();
        let update_last_checked = self.update_cache.last_checked;
        let app_mode = current_app_mode();

        let theme_options = [
            (ThemePreference::Light, Key::ThemeLight, Key::ThemeLightDesc),
            (ThemePreference::Dark, Key::ThemeDark, Key::ThemeDarkDesc),
            (
                ThemePreference::System,
                Key::ThemeSystem,
                Key::ThemeSystemDesc,
            ),
        ];

        let theme_cards = theme_options
            .into_iter()
            .map(|(preference, title_key, desc_key)| {
                let selected = theme_preference == preference;
                let title = tr(title_key);
                let desc = tr(desc_key);
                div()
                    .id(gpui::ElementId::Name(
                        format!("settings-theme-{}", preference.label().to_lowercase()).into(),
                    ))
                    .flex_1()
                    .min_w(px(150.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(if selected { theme.accent } else { theme.border })
                    .bg(if selected {
                        gpui::rgba(0xE6394626)
                    } else {
                        theme.bg_primary
                    })
                    .hover(|s| s.bg(theme.bg_hover))
                    .cursor_pointer()
                    .p_3()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(div().text_sm().text_color(theme.text_primary).child(title))
                            .child(
                                div()
                                    .font_family(X_ICON_FONT)
                                    .text_size(px(12.))
                                    .text_color(theme.accent)
                                    .child(if selected { "\u{E73E}" } else { "" }),
                            ),
                    )
                    .child(div().text_xs().text_color(theme.text_secondary).child(desc))
                    .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
                        this.set_theme_preference(preference, cx);
                    }))
            })
            .collect::<Vec<_>>();

        let system_hint = if theme_preference == ThemePreference::System {
            Some(tr(match resolved_theme {
                ResolvedTheme::Light => Key::WindowsThemeLight,
                ResolvedTheme::Dark => Key::WindowsThemeDark,
            }))
        } else {
            None
        };

        let effect_options = [
            (
                WindowEffect::Standard,
                Key::EffectStandard,
                Key::EffectStandardDesc,
            ),
            (
                WindowEffect::LiquidGlass,
                Key::EffectLiquidGlass,
                Key::EffectLiquidGlassDesc,
            ),
        ];
        let effect_cards = effect_options
            .into_iter()
            .map(|(effect, title_key, desc_key)| {
                let selected = window_effect == effect;
                let title = tr(title_key);
                let desc = tr(desc_key);
                let swatch: gpui::AnyElement = match effect {
                    WindowEffect::Standard => div()
                        .h(px(30.))
                        .w_full()
                        .rounded(px(5.))
                        .bg(theme.bg_primary)
                        .border_1()
                        .border_color(theme.border)
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .px(px(6.))
                        .child(
                            div()
                                .w(px(46.))
                                .h(px(16.))
                                .rounded(px(3.))
                                .bg(theme.bg_secondary),
                        )
                        .child(div().w(px(34.)).h(px(6.)).rounded(px(3.)).bg(theme.border))
                        .into_any_element(),
                    WindowEffect::LiquidGlass => div()
                        .relative()
                        .h(px(30.))
                        .w_full()
                        .rounded(px(5.))
                        .overflow_hidden()
                        .bg(gpui::linear_gradient(
                            120.,
                            gpui::linear_color_stop(gpui::rgba(0x7b4dffff), 0.0),
                            gpui::linear_color_stop(gpui::rgba(0x18c8ffff), 1.0),
                        ))
                        .child(
                            div()
                                .absolute()
                                .left(px(6.))
                                .top(px(6.))
                                .w(px(46.))
                                .h(px(18.))
                                .rounded(px(4.))
                                .bg(gpui::rgba(0xffffff30))
                                .border_1()
                                .border_color(gpui::rgba(0xffffff70)),
                        )
                        .child(
                            div()
                                .absolute()
                                .left(px(58.))
                                .top(px(8.))
                                .w(px(34.))
                                .h(px(6.))
                                .rounded(px(3.))
                                .bg(gpui::rgba(0xffffff66)),
                        )
                        .child(
                            div()
                                .absolute()
                                .left(px(58.))
                                .top(px(17.))
                                .w(px(24.))
                                .h(px(5.))
                                .rounded(px(3.))
                                .bg(gpui::rgba(0xffffff44)),
                        )
                        .into_any_element(),
                };
                div()
                    .id(gpui::ElementId::Name(
                        format!("settings-effect-{}", effect.label()).into(),
                    ))
                    .flex_1()
                    .min_w(px(190.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(if selected { theme.accent } else { theme.border })
                    .bg(if selected {
                        gpui::rgba(0xE6394626)
                    } else {
                        theme.bg_primary
                    })
                    .hover(|s| s.bg(theme.bg_hover))
                    .cursor_pointer()
                    .p_3()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(swatch)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(div().text_sm().text_color(theme.text_primary).child(title))
                            .child(
                                div()
                                    .font_family(X_ICON_FONT)
                                    .text_size(px(12.))
                                    .text_color(theme.accent)
                                    .child(if selected { "\u{E73E}" } else { "" }),
                            ),
                    )
                    .child(div().text_xs().text_color(theme.text_secondary).child(desc))
                    .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
                        this.set_window_effect(effect, cx);
                    }))
            })
            .collect::<Vec<_>>();

        let language_options: Vec<(LanguagePreference, &'static str, &'static str)> =
            std::iter::once((
                LanguagePreference::System,
                tr(Key::LanguageSystem),
                "system",
            ))
            .chain(Language::ALL.into_iter().map(|language| {
                (
                    LanguagePreference::for_language(language),
                    language.native_name(),
                    match language {
                        Language::English => "english",
                        Language::Spanish => "spanish",
                        Language::French => "french",
                        Language::German => "german",
                        Language::PortugueseBrazil => "portuguese_brazil",
                        Language::Russian => "russian",
                    },
                )
            }))
            .collect();

        let language_cards = language_options
            .into_iter()
            .map(|(preference, label, id_suffix)| {
                let selected = language_preference == preference;
                div()
                    .id(gpui::ElementId::Name(
                        format!("settings-language-{}", id_suffix).into(),
                    ))
                    .w(px(212.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(if selected { theme.accent } else { theme.border })
                    .bg(if selected {
                        gpui::rgba(0xE6394626)
                    } else {
                        theme.bg_primary
                    })
                    .hover(|s| s.bg(theme.bg_hover))
                    .cursor_pointer()
                    .px_3()
                    .py(px(10.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .min_w(px(0.))
                            .text_sm()
                            .text_color(theme.text_primary)
                            .child(label),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .font_family(X_ICON_FONT)
                            .text_size(px(12.))
                            .text_color(theme.accent)
                            .child(if selected { "\u{E73E}" } else { "" }),
                    )
                    .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
                        this.set_language_preference(preference, cx);
                    }))
            })
            .collect::<Vec<_>>();

        let language_hint = if language_preference == LanguagePreference::System {
            Some(tf(
                Key::LanguageSystemHint,
                &[resolved_system_language.native_name()],
            ))
        } else {
            None
        };

        let start_field: gpui::AnyElement = if let Some(input) = start_edit.as_ref() {
            let editor = render_text_input_content(
                input,
                InputKind::SettingsStart,
                true,
                caret_visible,
                tr(Key::StartFolderPlaceholder),
                theme.text_primary,
                theme.chrome_text_dim,
                theme.field_bg,
                320.0,
                &theme,
                window,
                cx,
            );
            div()
                .id("settings-start-input")
                .flex_1()
                .min_w(px(0.))
                .h(px(34.))
                .px(px(10.))
                .rounded(px(6.))
                .bg(theme.field_bg)
                .border_1()
                .border_color(theme.accent)
                .flex()
                .items_center()
                .overflow_hidden()
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(|this, _, window, cx| {
                        window.focus(&this.focus_handle);
                        cx.stop_propagation();
                    }),
                )
                .child(editor)
                .into_any_element()
        } else {
            let (display, color) = match &start_folder {
                Some(path) => (path.to_string_lossy().to_string(), theme.text_primary),
                None => (
                    tf(Key::DefaultFolder, &[&default_dir.display().to_string()]),
                    theme.text_secondary,
                ),
            };
            div()
                .id("settings-start-display")
                .flex_1()
                .min_w(px(0.))
                .h(px(34.))
                .px(px(10.))
                .rounded(px(6.))
                .bg(theme.bg_primary)
                .border_1()
                .border_color(theme.border)
                .flex()
                .items_center()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_sm()
                .text_color(color)
                .child(display)
                .into_any_element()
        };

        let is_editing = start_edit.is_some();
        let action_buttons = if is_editing {
            vec![
                settings_button(
                    "settings-start-save",
                    tr(Key::Save),
                    true,
                    true,
                    &theme,
                    cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                        this.save_settings_start_folder(cx);
                    }),
                )
                .into_any_element(),
                settings_button(
                    "settings-start-cancel",
                    tr(Key::Cancel),
                    false,
                    true,
                    &theme,
                    cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                        this.cancel_settings_folder_edit(cx);
                    }),
                )
                .into_any_element(),
            ]
        } else {
            vec![
                settings_button(
                    "settings-start-change",
                    tr(Key::Change),
                    true,
                    true,
                    &theme,
                    cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                        this.start_settings_folder_edit(cx);
                    }),
                )
                .into_any_element(),
                settings_button(
                    "settings-start-home",
                    tr(Key::HomeFolder),
                    false,
                    true,
                    &theme,
                    cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                        this.set_home_as_start_folder(cx);
                    }),
                )
                .into_any_element(),
                settings_button(
                    "settings-start-reset",
                    tr(Key::Reset),
                    false,
                    start_folder.is_some(),
                    &theme,
                    cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                        this.reset_settings_start_folder(cx);
                    }),
                )
                .into_any_element(),
            ]
        };

        let section_style = |title: &'static str, desc: &'static str| {
            div()
                .w_full()
                .rounded(px(10.))
                .border_1()
                .border_color(theme.border)
                .bg(theme.bg_secondary)
                .p(px(24.))
                .flex()
                .flex_col()
                .gap(px(14.))
                .child(
                    div()
                        .text_size(px(16.))
                        .text_color(theme.text_primary)
                        .child(title),
                )
                .child(div().text_xs().text_color(theme.text_secondary).child(desc))
        };

        let appearance_section = section_style(tr(Key::ThemeTitle), tr(Key::ThemeDesc))
            .child(div().flex().gap(px(10.)).children(theme_cards))
            .when_some(system_hint, |this, hint| {
                this.child(div().text_xs().text_color(theme.text_secondary).child(hint))
            });

        let effect_section = section_style(tr(Key::EffectTitle), tr(Key::EffectDesc))
            .child(div().flex().gap(px(10.)).children(effect_cards));

        let glass_section = if window_effect == WindowEffect::LiquidGlass {
            let colors = self.liquid_glass_settings.colors;
            let color_slot = self.liquid_color_slot.min(3);
            let presets: [(&'static str, Key, [[u8; 3]; 4]); 6] = [
                ("aurora", Key::GlassPresetAurora, DEFAULT_GLASS_COLORS),
                (
                    "crimson",
                    Key::GlassPresetCrimson,
                    [[255, 42, 74], [255, 94, 58], [255, 158, 64], [173, 32, 74]],
                ),
                (
                    "ocean",
                    Key::GlassPresetOcean,
                    [
                        [38, 208, 255],
                        [24, 120, 255],
                        [64, 255, 213],
                        [110, 88, 255],
                    ],
                ),
                (
                    "violet",
                    Key::GlassPresetViolet,
                    [
                        [176, 92, 255],
                        [255, 92, 214],
                        [86, 126, 255],
                        [72, 224, 255],
                    ],
                ),
                (
                    "sunset",
                    Key::GlassPresetSunset,
                    [
                        [255, 176, 64],
                        [255, 103, 86],
                        [255, 64, 150],
                        [143, 80, 255],
                    ],
                ),
                (
                    "emerald",
                    Key::GlassPresetEmerald,
                    [
                        [48, 255, 170],
                        [22, 190, 150],
                        [60, 224, 255],
                        [140, 255, 96],
                    ],
                ),
            ];
            let selected_preset = presets
                .iter()
                .find(|(_, _, preset_colors)| *preset_colors == colors)
                .map(|(_, key, _)| *key);
            let mut preset_chips: Vec<gpui::AnyElement> = presets
                .into_iter()
                .map(|(id, key, preset_colors)| {
                    let selected = selected_preset == Some(key);
                    let dots = preset_colors.into_iter().map(|c| {
                        let rgb = ((c[0] as u32) << 16) | ((c[1] as u32) << 8) | c[2] as u32;
                        div()
                            .w(px(10.))
                            .h(px(10.))
                            .rounded(px(5.))
                            .bg(gpui::rgb(rgb))
                    });
                    div()
                        .id(gpui::ElementId::Name(
                            format!("settings-glass-preset-{}", id).into(),
                        ))
                        .flex()
                        .items_center()
                        .gap_2()
                        .rounded(px(6.))
                        .border_1()
                        .border_color(if selected { theme.accent } else { theme.border })
                        .bg(if selected {
                            gpui::rgba(0xE6394626)
                        } else {
                            theme.bg_primary
                        })
                        .hover(|s| s.bg(theme.bg_hover))
                        .cursor_pointer()
                        .px_2()
                        .py_1()
                        .child(div().flex().items_center().gap(px(2.)).children(dots))
                        .child(
                            div()
                                .text_xs()
                                .text_color(if selected {
                                    theme.accent
                                } else {
                                    theme.text_primary
                                })
                                .child(tr(key)),
                        )
                        .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
                            this.apply_liquid_glass_colors(preset_colors, cx);
                        }))
                        .into_any_element()
                })
                .collect();
            if selected_preset.is_none() {
                preset_chips.push(
                    div()
                        .flex()
                        .items_center()
                        .rounded(px(6.))
                        .border_1()
                        .border_color(theme.accent)
                        .bg(gpui::rgba(0xE6394626))
                        .px_2()
                        .py_1()
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.accent)
                                .child(tr(Key::GlassPresetCustom)),
                        )
                        .into_any_element(),
                );
            }
            let slot_labels = [
                Key::GlassColorOne,
                Key::GlassColorTwo,
                Key::GlassColorThree,
                Key::GlassColorFour,
            ];
            let slot_cards = (0..4)
                .map(|index| {
                    let color = colors[index];
                    let selected = index == color_slot;
                    let rgb =
                        ((color[0] as u32) << 16) | ((color[1] as u32) << 8) | color[2] as u32;
                    let hex = format!("#{:02X}{:02X}{:02X}", color[0], color[1], color[2]);
                    div()
                        .id(gpui::ElementId::Name(
                            format!("settings-glass-color-{}", index).into(),
                        ))
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .rounded(px(8.))
                        .border_1()
                        .border_color(if selected { theme.accent } else { theme.border })
                        .bg(if selected {
                            gpui::rgba(0xE6394626)
                        } else {
                            theme.bg_primary
                        })
                        .hover(|s| s.bg(theme.bg_hover))
                        .cursor_pointer()
                        .p_2()
                        .child(
                            div()
                                .h(px(30.))
                                .w_full()
                                .rounded(px(5.))
                                .bg(gpui::rgb(rgb))
                                .border_1()
                                .border_color(gpui::rgba(0xffffff44)),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.text_primary)
                                        .child(tr(slot_labels[index])),
                                )
                                .child(div().text_xs().text_color(theme.text_secondary).child(hex)),
                        )
                        .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
                            this.select_liquid_color_slot(index, cx);
                        }))
                        .into_any_element()
                })
                .collect::<Vec<_>>();
            let selected_color = colors[color_slot];
            let rgb_sliders = [
                (GlassSlider::Red, "R", selected_color[0]),
                (GlassSlider::Green, "G", selected_color[1]),
                (GlassSlider::Blue, "B", selected_color[2]),
            ]
            .into_iter()
            .map(|(slider, label, value)| {
                let id = match slider {
                    GlassSlider::Red => "settings-glass-slider-red",
                    GlassSlider::Green => "settings-glass-slider-green",
                    GlassSlider::Blue => "settings-glass-slider-blue",
                    _ => "settings-glass-slider",
                };
                self.render_glass_slider(
                    id,
                    slider,
                    label.to_string(),
                    value.to_string(),
                    &theme,
                    cx,
                )
            })
            .collect::<Vec<_>>();
            let intensity_value = self.liquid_glass_settings.intensity.round() as i32;
            let intensity_slider = self.render_glass_slider(
                "settings-glass-slider-intensity",
                GlassSlider::Intensity,
                tr(Key::GlassIntensity).to_string(),
                format!("{}%", intensity_value),
                &theme,
                cx,
            );
            let reset_button = settings_button(
                "settings-glass-reset",
                tr(Key::Reset),
                false,
                true,
                &theme,
                cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                    this.reset_liquid_glass_settings(cx);
                }),
            )
            .into_any_element();
            Some(
                section_style(tr(Key::GlassColorsTitle), tr(Key::GlassColorsDesc))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.text_secondary)
                                    .child(tr(Key::GlassPresets)),
                            )
                            .child(div().flex().flex_wrap().gap(px(8.)).children(preset_chips)),
                    )
                    .child(div().flex().gap(px(10.)).children(slot_cards))
                    .child(div().flex().flex_col().gap_1().children(rgb_sliders))
                    .child(div().h(px(1.)).w_full().bg(theme.border))
                    .child(intensity_slider)
                    .child(div().flex().justify_end().child(reset_button)),
            )
        } else {
            None
        };

        let language_section = section_style(tr(Key::LanguageTitle), tr(Key::LanguageDesc))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(10.))
                    .children(language_cards),
            )
            .when_some(language_hint, |this, hint| {
                this.child(div().text_xs().text_color(theme.text_secondary).child(hint))
            });

        let current_version_line = tf(
            Key::CurrentVersion,
            &[current_version(), tr(app_mode.label_key())],
        );
        let mut update_status: Vec<gpui::AnyElement> = Vec::new();
        if update_downloading {
            let label = update_progress
                .map(|percent| tf(Key::DownloadingUpdatePercent, &[&percent.to_string()]))
                .unwrap_or_else(|| tr(Key::DownloadingUpdate).to_string());
            update_status.push(
                div()
                    .text_sm()
                    .text_color(theme.accent)
                    .child(label)
                    .into_any_element(),
            );
        } else if update_checking {
            update_status.push(
                div()
                    .text_sm()
                    .text_color(theme.text_secondary)
                    .child(tr(Key::CheckingForUpdates))
                    .into_any_element(),
            );
        } else if let Some(release) = update_available.as_ref() {
            update_status.push(
                div()
                    .text_sm()
                    .text_color(theme.accent)
                    .child(tf(Key::UpdateAvailableVersion, &[&release.version]))
                    .into_any_element(),
            );
        } else if update_error.is_none() && update_last_checked > 0 {
            update_status.push(
                div()
                    .text_sm()
                    .text_color(theme.text_primary)
                    .child(tr(Key::UpdateUpToDate))
                    .into_any_element(),
            );
        } else if update_error.is_none() {
            update_status.push(
                div()
                    .text_sm()
                    .text_color(theme.text_secondary)
                    .child(tr(Key::UpdateNeverChecked))
                    .into_any_element(),
            );
        }
        if !update_checking && !update_downloading {
            if let Some(error) = update_error.as_ref() {
                update_status.push(
                    div()
                        .text_sm()
                        .text_color(theme.accent_bright)
                        .child(error.message())
                        .into_any_element(),
                );
            }
        }

        let check_enabled = !update_checking && !update_downloading;
        let download_enabled =
            update_available.is_some() && !update_checking && !update_downloading;
        let check_label = if update_checking {
            tr(Key::CheckingForUpdates)
        } else {
            tr(Key::CheckForUpdates)
        };
        let mut update_buttons: Vec<gpui::AnyElement> = Vec::new();
        update_buttons.push(
            settings_button(
                "settings-check-updates",
                check_label,
                false,
                check_enabled,
                &theme,
                cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                    this.check_for_updates_if_due(true, cx);
                }),
            )
            .into_any_element(),
        );
        if update_available.is_some() {
            let download_label = if update_downloading {
                update_progress
                    .map(|percent| tf(Key::DownloadingUpdatePercent, &[&percent.to_string()]))
                    .unwrap_or_else(|| tr(Key::DownloadingUpdate).to_string())
            } else {
                tr(Key::UpdateDownloadInstall).to_string()
            };
            update_buttons.push(
                settings_button(
                    "settings-download-update",
                    &download_label,
                    true,
                    download_enabled,
                    &theme,
                    cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                        this.start_update_download(cx);
                    }),
                )
                .into_any_element(),
            );
            if !update_downloading {
                update_buttons.push(
                    settings_button(
                        "settings-update-release",
                        tr(Key::ViewReleaseNotes),
                        false,
                        !update_checking,
                        &theme,
                        cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                            this.open_update_release_page(cx);
                        }),
                    )
                    .into_any_element(),
                );
            }
        }

        let updates_section = section_style(tr(Key::UpdatesTitle), tr(Key::UpdatesDesc))
            .child(
                div()
                    .text_sm()
                    .text_color(theme.text_primary)
                    .child(current_version_line),
            )
            .children(update_status)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.))
                    .children(update_buttons),
            )
            .when(update_last_checked > 0, |this| {
                this.child(div().text_xs().text_color(theme.text_secondary).child(tf(
                    Key::UpdateLastChecked,
                    &[&format_last_checked(update_last_checked)],
                )))
            });

        let start_section = section_style(tr(Key::StartFolderTitle), tr(Key::StartFolderDesc))
            .child(div().flex().items_center().gap(px(8.)).child(start_field))
            .when_some(settings_error, |this, error| {
                this.child(div().text_xs().text_color(theme.accent_bright).child(error))
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .children(action_buttons),
            )
            .when(!is_editing && start_folder.is_some(), |this| {
                this.child(
                    div()
                        .text_xs()
                        .text_color(theme.text_secondary)
                        .child(tr(Key::StartFolderSavedHint)),
                )
            });

        div()
            .id("settings-page")
            .flex_1()
            .min_h(px(0.))
            .w_full()
            .overflow_y_scroll()
            .bg(theme.bg_primary)
            .flex()
            .flex_col()
            .items_center()
            .child(
                div()
                    .w_full()
                    .max_w(px(760.))
                    .px(px(24.))
                    .py(px(40.))
                    .flex()
                    .flex_col()
                    .gap(px(20.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(26.))
                                    .text_color(theme.text_primary)
                                    .child(tr(Key::SettingsTitle)),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(theme.text_secondary)
                                    .child(tr(Key::SettingsSubtitle)),
                            ),
                    )
                    .child(appearance_section)
                    .child(effect_section)
                    .when_some(glass_section, |this, section| this.child(section))
                    .child(language_section)
                    .child(start_section)
                    .child(updates_section),
            )
            .into_any_element()
    }
}
