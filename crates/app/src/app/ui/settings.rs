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
        let language_preference = self.language_preference;
        let start_folder = self.start_folder_setting.clone();
        let start_edit = self.settings_start_edit.clone();
        let settings_error = self.settings_error.clone();
        let caret_visible = self.caret_visible;
        let default_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let resolved_system_language = detect_system_language();

        let theme_options = [
            (
                ThemePreference::Light,
                Key::ThemeLight,
                Key::ThemeLightDesc,
            ),
            (
                ThemePreference::Dark,
                Key::ThemeDark,
                Key::ThemeDarkDesc,
            ),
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

        let language_options: Vec<(LanguagePreference, &'static str, &'static str)> = std::iter::once((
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
                    .child(language_section)
                    .child(start_section),
            )
            .into_any_element()
    }
}
