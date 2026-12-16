use gpui::{rgb, Rgba};

/// Modern dark theme with transparency effects
#[allow(dead_code)]
#[derive(Clone, Copy)]
pub struct ArchDarkTheme {
    // Background colors with transparency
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
}

impl ArchDarkTheme {
    pub fn new() -> Self {
        Self {
            // Opaque backgrounds (translucent colors caused ghosting behind the window)
            bg_primary: Rgba { r: 0.05, g: 0.05, b: 0.07, a: 1.0 },
            bg_secondary: Rgba { r: 0.10, g: 0.10, b: 0.12, a: 1.0 },
            bg_tertiary: Rgba { r: 0.15, g: 0.15, b: 0.17, a: 1.0 },
            bg_hover: Rgba { r: 0.20, g: 0.20, b: 0.22, a: 1.0 },
            bg_overlay: Rgba { r: 0.08, g: 0.08, b: 0.10, a: 1.0 },
            
            // Glass effects
            glass_light: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.05 },
            glass_dark: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.2 },

            accent: rgb(0xe63946),
            accent_dim: Rgba { r: 0.9, g: 0.22, b: 0.27, a: 0.8 },
            accent_bright: rgb(0xff4757),

            text_primary: rgb(0xf5f5f7),
            text_secondary: rgb(0xbcbcc4),
            text_accent: rgb(0xff8a8a),

            border: Rgba { r: 0.25, g: 0.25, b: 0.28, a: 0.6 },
            border_accent: rgb(0xe63946),
            border_light: Rgba { r: 1.0, g: 1.0, b: 1.0, a: 0.1 },

            shadow: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.5 },
            shadow_light: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.3 },

            scrollbar: Rgba { r: 0.3, g: 0.3, b: 0.35, a: 0.6 },
            scrollbar_hover: rgb(0xe63946),
        }
    }
}

impl Default for ArchDarkTheme {
    fn default() -> Self {
        Self::new()
    }
}
