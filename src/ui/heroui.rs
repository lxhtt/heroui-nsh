//! TSX control module for switching HeroUI theme mode, named theme, brand accent,
//! vibrant soft palette, radius, skeleton animation, and motion preference at runtime.

use nsh_core::prelude::*;

use crate::motion::{MotionPreference, motion_preference, set_motion_preference};
use crate::theme::{
    HeroSkeletonAnimation, HeroThemeMode, HeroThemePreference, active_theme, parse_hex_color,
    reset_theme_overrides, set_accent, set_radius, set_skeleton_animation, set_theme_mode,
    set_theme_name, set_theme_preference, set_vibrant_palette, theme_name, theme_preference,
    toggle_theme_mode,
};

#[module]
pub struct HeroUI;

#[module]
impl HeroUI {
    /// Switch active theme mode (`"light"` or `"dark"`).
    pub fn set_mode(mode: HeroThemeMode) {
        set_theme_mode(mode);
    }

    /// Switch appearance preference (`"system"`, `"light"`, or `"dark"`).
    pub fn set_preference(pref: HeroThemePreference) {
        set_theme_preference(pref);
    }

    /// Read appearance preference.
    pub fn preference() -> HeroThemePreference {
        theme_preference()
    }

    /// Toggle between light and dark theme modes.
    pub fn toggle_mode() {
        toggle_theme_mode();
    }

    /// Return the currently active resolved theme mode.
    pub fn mode() -> HeroThemeMode {
        active_theme().mode
    }

    /// Activate a registered named theme (`"default"` restores official HeroUI v3).
    pub fn set_theme(name: String) -> bool {
        set_theme_name(&name)
    }

    /// Read active named theme.
    pub fn theme() -> String {
        theme_name().to_string()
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

    /// Enable or disable HeroUI's `[data-vibrant-palette="true"]` soft foreground saturation.
    pub fn set_vibrant_palette(enabled: bool) {
        set_vibrant_palette(enabled);
    }

    /// Set global `--radius` base scale in pixels.
    pub fn set_radius(radius_px: f32) {
        set_radius(radius_px);
    }

    /// Set global `--skeleton-animation` (`"shimmer"`, `"pulse"`, or `"none"`).
    pub fn set_skeleton_animation(anim: HeroSkeletonAnimation) {
        set_skeleton_animation(anim);
    }

    /// Override global motion preference (`"system"`, `"reduced"`, or `"full"`).
    pub fn set_motion_preference(pref: MotionPreference) {
        set_motion_preference(pref);
    }

    /// Read global motion preference.
    pub fn motion_preference() -> MotionPreference {
        motion_preference()
    }

    /// Reset all runtime theme overrides back to official HeroUI v3.2.9 defaults.
    pub fn reset_theme() {
        reset_theme_overrides();
    }
}
