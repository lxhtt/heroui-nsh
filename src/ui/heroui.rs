//! TSX control module for switching HeroUI theme mode and brand accent at runtime.

use nsh_core::prelude::*;

use crate::theme::{
    HeroThemeMode, active_theme, parse_hex_color, set_accent, set_theme_mode, toggle_theme_mode,
};

#[module]
pub struct HeroUI;

#[module]
impl HeroUI {
    /// Switch active theme mode (`"light"` or `"dark"`).
    pub fn set_mode(mode: HeroThemeMode) {
        set_theme_mode(mode);
    }

    /// Toggle between light and dark theme modes.
    pub fn toggle_mode() {
        toggle_theme_mode();
    }

    /// Return the currently active theme mode.
    pub fn mode() -> HeroThemeMode {
        active_theme().mode
    }

    /// Set a custom accent hex color (e.g. `"#0485F7"` with foreground `"#FCFCFC"`).
    pub fn set_accent(accent_hex: String, foreground_hex: String) -> bool {
        if let (Some(a), Some(fg)) = (
            parse_hex_color(&accent_hex),
            parse_hex_color(&foreground_hex),
        ) {
            set_accent(a, fg);
            true
        } else {
            false
        }
    }
}
