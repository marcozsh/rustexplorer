use gpui::{rgb, Rgba};

/// Application theme palette. Supports the original ArchDark dark theme and a
/// matching light variant selected from the user's settings or the OS theme.
#[allow(dead_code)]
#[derive(Clone, Copy)]
pub struct ArchDarkTheme {
    // Background colors
    pub bg_primary: Rgba,
    pub bg_secondary: Rgba,
    pub bg_tertiary: Rgba,
    pub bg_hover: Rgba,
    pub bg_overlay: Rgba,

    // Glass/acrylic effects
    pub glass_light: Rgba,
    pub glass_dark: Rgba,

    // Arch red accent
    pub accent: Rgba,
    pub accent_dim: Rgba,
    pub accent_bright: Rgba,

    // Text
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub text_accent: Rgba,

    // Borders
    pub border: Rgba,
    pub border_accent: Rgba,
    pub border_light: Rgba,

    // Shadows
    pub shadow: Rgba,
    pub shadow_light: Rgba,

    // Scrollbar
    pub scrollbar: Rgba,
    pub scrollbar_hover: Rgba,

    // Explorer chrome
    pub top_bar_bg: Rgba,
    pub tab_bar_bg: Rgba,
    pub field_bg: Rgba,
    pub field_hover: Rgba,
    pub hover_bg: Rgba,
    pub active_bg: Rgba,
    pub chrome_border: Rgba,
    pub chrome_text: Rgba,
    pub chrome_text_dim: Rgba,
    pub chrome_text_disabled: Rgba,
    pub menu_bg: Rgba,
    pub drive_track: Rgba,
    pub drive_fill: Rgba,
    pub pdf_page_bg: Rgba,
    pub selection_bg: Rgba,
}

impl ArchDarkTheme {
    pub fn dark() -> Self {
        Self {
            // Opaque backgrounds (translucent colors caused ghosting behind the window)
            bg_primary: Rgba {
                r: 0.05,
                g: 0.05,
                b: 0.07,
                a: 1.0,
            },
            bg_secondary: Rgba {
                r: 0.10,
                g: 0.10,
                b: 0.12,
                a: 1.0,
            },
            bg_tertiary: Rgba {
                r: 0.15,
                g: 0.15,
                b: 0.17,
                a: 1.0,
            },
            bg_hover: Rgba {
                r: 0.20,
                g: 0.20,
                b: 0.22,
                a: 1.0,
            },
            bg_overlay: Rgba {
                r: 0.08,
                g: 0.08,
                b: 0.10,
                a: 1.0,
            },

            glass_light: Rgba {
                r: 1.0,
                g: 1.0,
                b: 1.0,
                a: 0.05,
            },
            glass_dark: Rgba {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.2,
            },

            accent: rgb(0xe63946),
            accent_dim: Rgba {
                r: 0.9,
                g: 0.22,
                b: 0.27,
                a: 0.8,
            },
            accent_bright: rgb(0xff4757),

            text_primary: rgb(0xf5f5f7),
            text_secondary: rgb(0xbcbcc4),
            text_accent: rgb(0xff8a8a),

            border: Rgba {
                r: 0.25,
                g: 0.25,
                b: 0.28,
                a: 0.6,
            },
            border_accent: rgb(0xe63946),
            border_light: Rgba {
                r: 1.0,
                g: 1.0,
                b: 1.0,
                a: 0.1,
            },

            shadow: Rgba {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.5,
            },
            shadow_light: Rgba {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.3,
            },

            scrollbar: Rgba {
                r: 0.3,
                g: 0.3,
                b: 0.35,
                a: 0.6,
            },
            scrollbar_hover: rgb(0xe63946),

            top_bar_bg: rgb(0x202020),
            tab_bar_bg: rgb(0x1b1b1b),
            field_bg: rgb(0x2d2d2d),
            field_hover: rgb(0x363636),
            hover_bg: gpui::rgba(0xffffff12),
            active_bg: gpui::rgba(0xffffff1f),
            chrome_border: gpui::rgba(0xffffff1a),
            chrome_text: rgb(0xf0f0f0),
            chrome_text_dim: rgb(0xa6a6a6),
            chrome_text_disabled: rgb(0x6b6b6b),
            menu_bg: rgb(0x2b2b2b),
            drive_track: rgb(0xc8c8c8),
            drive_fill: rgb(0x2f7ff7),
            pdf_page_bg: rgb(0xffffff),
            selection_bg: gpui::rgba(0xE6394640),
        }
    }

    pub fn light() -> Self {
        Self {
            bg_primary: rgb(0xf8f8fa),
            bg_secondary: rgb(0xeeeef2),
            bg_tertiary: rgb(0xe2e2e9),
            bg_hover: rgb(0xd9d9e2),
            bg_overlay: rgb(0xffffff),

            glass_light: Rgba {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.04,
            },
            glass_dark: Rgba {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.08,
            },

            accent: rgb(0xe63946),
            accent_dim: Rgba {
                r: 0.90,
                g: 0.22,
                b: 0.27,
                a: 0.16,
            },
            accent_bright: rgb(0xd62b3a),

            text_primary: rgb(0x1b1b21),
            text_secondary: rgb(0x565662),
            text_accent: rgb(0xc42a36),

            border: Rgba {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.13,
            },
            border_accent: rgb(0xe63946),
            border_light: Rgba {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.08,
            },

            shadow: Rgba {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.18,
            },
            shadow_light: Rgba {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.12,
            },

            scrollbar: Rgba {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.24,
            },
            scrollbar_hover: rgb(0xe63946),

            top_bar_bg: rgb(0xf2f2f6),
            tab_bar_bg: rgb(0xe7e7ed),
            field_bg: rgb(0xffffff),
            field_hover: rgb(0xf8f8fc),
            hover_bg: gpui::rgba(0x00000010),
            active_bg: gpui::rgba(0x0000001c),
            chrome_border: gpui::rgba(0x0000001f),
            chrome_text: rgb(0x1c1c22),
            chrome_text_dim: rgb(0x5f5f6b),
            chrome_text_disabled: rgb(0x9a9aa6),
            menu_bg: rgb(0xffffff),
            drive_track: rgb(0xd4d4dd),
            drive_fill: rgb(0x2f7ff7),
            pdf_page_bg: rgb(0xffffff),
            selection_bg: gpui::rgba(0xE6394626),
        }
    }

    pub fn liquid_glass_dark() -> Self {
        let mut theme = Self::dark();
        theme.bg_primary = Rgba {
            r: 0.035,
            g: 0.045,
            b: 0.085,
            a: 0.42,
        };
        theme.bg_secondary = Rgba {
            r: 0.06,
            g: 0.08,
            b: 0.15,
            a: 0.50,
        };
        theme.bg_tertiary = Rgba {
            r: 0.22,
            g: 0.28,
            b: 0.46,
            a: 0.42,
        };
        theme.bg_hover = Rgba {
            r: 0.72,
            g: 0.82,
            b: 1.0,
            a: 0.12,
        };
        theme.bg_overlay = Rgba {
            r: 0.05,
            g: 0.07,
            b: 0.14,
            a: 0.86,
        };
        theme.glass_light = Rgba {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 0.18,
        };
        theme.glass_dark = Rgba {
            r: 0.0,
            g: 0.02,
            b: 0.08,
            a: 0.30,
        };
        theme.text_primary = rgb(0xf7f9ff);
        theme.text_secondary = rgb(0xc6cee3);
        theme.text_accent = rgb(0xffa0ad);
        theme.accent_bright = rgb(0xff6472);
        theme.border = Rgba {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 0.20,
        };
        theme.border_light = Rgba {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 0.34,
        };
        theme.scrollbar = Rgba {
            r: 0.82,
            g: 0.90,
            b: 1.0,
            a: 0.36,
        };
        theme.top_bar_bg = Rgba {
            r: 0.045,
            g: 0.06,
            b: 0.12,
            a: 0.56,
        };
        theme.tab_bar_bg = Rgba {
            r: 0.025,
            g: 0.035,
            b: 0.075,
            a: 0.40,
        };
        theme.field_bg = Rgba {
            r: 0.08,
            g: 0.10,
            b: 0.19,
            a: 0.55,
        };
        theme.field_hover = Rgba {
            r: 0.13,
            g: 0.16,
            b: 0.28,
            a: 0.68,
        };
        theme.hover_bg = gpui::rgba(0xffffff1c);
        theme.active_bg = gpui::rgba(0xffffff2c);
        theme.chrome_border = gpui::rgba(0xffffff30);
        theme.chrome_text = rgb(0xf7f9ff);
        theme.chrome_text_dim = rgb(0xc6cee3);
        theme.chrome_text_disabled = rgb(0x8a93ab);
        theme.menu_bg = Rgba {
            r: 0.055,
            g: 0.075,
            b: 0.14,
            a: 0.90,
        };
        theme.selection_bg = gpui::rgba(0xE6394658);
        theme
    }

    pub fn liquid_glass_light() -> Self {
        let mut theme = Self::light();
        theme.bg_primary = Rgba {
            r: 0.95,
            g: 0.97,
            b: 1.0,
            a: 0.50,
        };
        theme.bg_secondary = Rgba {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 0.42,
        };
        theme.bg_tertiary = Rgba {
            r: 0.74,
            g: 0.84,
            b: 1.0,
            a: 0.42,
        };
        theme.bg_hover = Rgba {
            r: 0.10,
            g: 0.16,
            b: 0.32,
            a: 0.08,
        };
        theme.bg_overlay = Rgba {
            r: 0.98,
            g: 0.99,
            b: 1.0,
            a: 0.86,
        };
        theme.glass_light = Rgba {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 0.55,
        };
        theme.glass_dark = Rgba {
            r: 0.10,
            g: 0.18,
            b: 0.34,
            a: 0.10,
        };
        theme.text_primary = rgb(0x141a2b);
        theme.text_secondary = rgb(0x3b4760);
        theme.text_accent = rgb(0xb82432);
        theme.border = Rgba {
            r: 0.14,
            g: 0.22,
            b: 0.42,
            a: 0.18,
        };
        theme.border_light = Rgba {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 0.65,
        };
        theme.scrollbar = Rgba {
            r: 0.10,
            g: 0.18,
            b: 0.35,
            a: 0.30,
        };
        theme.top_bar_bg = Rgba {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 0.46,
        };
        theme.tab_bar_bg = Rgba {
            r: 0.90,
            g: 0.94,
            b: 1.0,
            a: 0.34,
        };
        theme.field_bg = Rgba {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 0.55,
        };
        theme.field_hover = Rgba {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 0.72,
        };
        theme.hover_bg = gpui::rgba(0x0a163018);
        theme.active_bg = gpui::rgba(0x0a163028);
        theme.chrome_border = gpui::rgba(0x10204030);
        theme.chrome_text = rgb(0x141a2b);
        theme.chrome_text_dim = rgb(0x3b4760);
        theme.chrome_text_disabled = rgb(0x7c879e);
        theme.menu_bg = Rgba {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 0.88,
        };
        theme.selection_bg = gpui::rgba(0xE6394636);
        theme
    }

    pub fn new() -> Self {
        Self::dark()
    }
}

impl Default for ArchDarkTheme {
    fn default() -> Self {
        Self::new()
    }
}
