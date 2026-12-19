#![allow(dead_code)]
//! Shared layout, color, and inline SVG helpers for `heroui-nsh` components.

use nsh_core::prelude::*;

use crate::theme::{HeroTheme, active_theme, with_alpha};

/// Fractional length (`1.0` = `100%`).
#[inline]
pub const fn pct(fraction: f32) -> Length {
    Length::Definite(DefiniteLength::Fraction(Percentage(fraction)))
}

/// Transparent color.
#[inline]
pub const fn clear() -> Rgba {
    Rgba {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
    }
}

/// Format an [`Rgba`] as CSS `#RRGGBB` for inline SVG markup.
pub fn rgba_hex(c: Rgba) -> String {
    let r = (c.r.clamp(0.0, 1.0) * 255.0).round() as u8;
    let g = (c.g.clamp(0.0, 1.0) * 255.0).round() as u8;
    let b = (c.b.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// Render an inline SVG icon string sized to `size` points.
pub fn inline_svg(markup: String, size: f32) -> Svg {
    svg(nsh_core::element::ImageSrc::svg_markup(&markup))
        .w(px(size))
        .h(px(size))
}

/// Shared HeroUI v3 semantic color palette enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum HeroColor {
    #[default]
    Default,
    Accent,
    Success,
    Warning,
    Danger,
}

/// Shared HeroUI v3 control size enum (`sm`, `md`, `lg`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum HeroSize {
    Sm,
    #[default]
    Md,
    Lg,
}

/// Resolve solid `(bg, fg)` pair for a semantic [`HeroColor`].
pub fn solid_colors(t: HeroTheme, color: HeroColor) -> (Rgba, Rgba) {
    match color {
        HeroColor::Default => (t.default, t.default_foreground),
        HeroColor::Accent => (t.accent, t.accent_foreground),
        HeroColor::Success => (t.success, t.success_foreground),
        HeroColor::Warning => (t.warning, t.warning_foreground),
        HeroColor::Danger => (t.danger, t.danger_foreground),
    }
}

/// Resolve soft `(bg, fg)` pair for a semantic [`HeroColor`].
pub fn soft_colors(t: HeroTheme, color: HeroColor) -> (Rgba, Rgba) {
    match color {
        HeroColor::Default => (t.default_soft, t.default_soft_foreground),
        HeroColor::Accent => (t.accent_soft, t.accent_soft_foreground),
        HeroColor::Success => (t.success_soft, t.success_soft_foreground),
        HeroColor::Warning => (t.warning_soft, t.warning_soft_foreground),
        HeroColor::Danger => (t.danger_soft, t.danger_soft_foreground),
    }
}

/// Resolve foreground tint for a semantic [`HeroColor`] on a neutral surface.
pub fn soft_fg(t: HeroTheme, color: HeroColor) -> Rgba {
    match color {
        HeroColor::Default => t.default_foreground,
        HeroColor::Accent => t.accent_soft_foreground,
        HeroColor::Success => t.success_soft_foreground,
        HeroColor::Warning => t.warning_soft_foreground,
        HeroColor::Danger => t.danger_soft_foreground,
    }
}

/// Helper for subtle neutral outline/divider hover fills.
pub fn subtle_bg(alpha: f32) -> Rgba {
    with_alpha(active_theme().foreground, alpha)
}

/// Generate a crisp circular arc SVG used by `Spinner`, `ProgressCircle`, and status icons.
pub fn ring_svg(size: f32, stroke: f32, track: Rgba, indicator: Rgba, ratio: f32) -> String {
    let c = size / 2.0;
    let r = (size - stroke) / 2.0;
    let circ = 2.0 * std::f32::consts::PI * r;
    let clamped = ratio.clamp(0.0, 1.0);
    let dash = circ * clamped;
    let gap = (circ - dash).max(0.0);
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 {size} {size}">
  <circle cx="{c}" cy="{c}" r="{r}" fill="none" stroke="{track}" stroke-width="{stroke}" stroke-opacity="{track_a}"/>
  <circle cx="{c}" cy="{c}" r="{r}" fill="none" stroke="{ind}" stroke-width="{stroke}" stroke-linecap="round" stroke-dasharray="{dash:.2} {gap:.2}" transform="rotate(-90 {c} {c})"/>
</svg>"#,
        track = rgba_hex(track),
        track_a = track.a,
        ind = rgba_hex(indicator),
    )
}

/// Simple Lucide-style stroke SVG icons (16×16/24×24 viewBox).
pub fn icon_x(color: Rgba, size: f32) -> Svg {
    let hex = rgba_hex(color);
    inline_svg(
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="{hex}" stroke-width="2" stroke-linecap="round"><path d="M18 6 6 18M6 6l12 12"/></svg>"#
        ),
        size,
    )
}

pub fn icon_check(color: Rgba, size: f32) -> Svg {
    let hex = rgba_hex(color);
    inline_svg(
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="{hex}" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></svg>"#
        ),
        size,
    )
}

pub fn icon_chevron_down(color: Rgba, size: f32) -> Svg {
    let hex = rgba_hex(color);
    inline_svg(
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="{hex}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>"#
        ),
        size,
    )
}

pub fn icon_chevron_right(color: Rgba, size: f32) -> Svg {
    let hex = rgba_hex(color);
    inline_svg(
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="{hex}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"/></svg>"#
        ),
        size,
    )
}

pub fn icon_search(color: Rgba, size: f32) -> Svg {
    let hex = rgba_hex(color);
    inline_svg(
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="{hex}" stroke-width="2" stroke-linecap="round"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>"#
        ),
        size,
    )
}
