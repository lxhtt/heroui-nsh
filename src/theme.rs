//! 1:1 port of HeroUI v3 (`@heroui/styles` 3.2.9) **Colors**, **Theming**, and **Dark Mode**
//! (`packages/styles/themes/default/variables.css`, `packages/styles/themes/shared/theme.css`,
//! and `packages/styles/variants/index.css`).
//!
//! Includes:
//! - Exact OKLCH → linear sRGB → sRGB conversion and CSS `color-mix(in oklab, ...)` math
//!   (including un-normalized percentage pairs such as `70% / 40%` and `90% / 2%`).
//! - Complete semantic token set for Light and Dark modes, plus `[data-vibrant-palette="true"]`.
//! - Named theme registry and [`HeroThemeOverrides`] for custom themes and token extensions.
//! - Subtree-scoped [`ThemeProvider`] using NSH reactive context (mirrors `[data-theme]` / `.dark`).
//! - WCAG 2.1 relative luminance and contrast ratio helpers.

use std::cell::RefCell;
use std::collections::BTreeMap;

use nsh_core::prelude::*;

// ---------------------------------------------------------------------------
// Color science: sRGB <-> Linear sRGB <-> OKLab <-> OKLCH
// ---------------------------------------------------------------------------

#[inline]
fn srgb_to_linear(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

#[inline]
fn linear_to_srgb(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.003_130_8 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// Björn Ottosson's OKLab representation `(L, a, b, alpha)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Oklab {
    pub l: f32,
    pub a: f32,
    pub b: f32,
    pub alpha: f32,
}

/// Convert an sRGB [`Rgba`] color into [`Oklab`].
pub fn rgba_to_oklab(c: Rgba) -> Oklab {
    let r = srgb_to_linear(c.r);
    let g = srgb_to_linear(c.g);
    let b = srgb_to_linear(c.b);

    let l = 0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b;
    let m = 0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b;
    let s = 0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b;

    let l_ = l.cbrt();
    let m_ = m.cbrt();
    let s_ = s.cbrt();

    Oklab {
        l: 0.210_454_26 * l_ + 0.793_617_8 * m_ - 0.004_072_047 * s_,
        a: 1.977_998_5 * l_ - 2.428_592_2 * m_ + 0.450_593_7 * s_,
        b: 0.025_904_037 * l_ + 0.782_771_77 * m_ - 0.808_675_77 * s_,
        alpha: c.a.clamp(0.0, 1.0),
    }
}

/// Convert an [`Oklab`] color to clamped sRGB [`Rgba`].
pub fn oklab_to_rgba(lab: Oklab) -> Rgba {
    let l_ = lab.l + 0.396_337_78 * lab.a + 0.215_803_76 * lab.b;
    let m_ = lab.l - 0.105_561_346 * lab.a - 0.063_854_17 * lab.b;
    let s_ = lab.l - 0.089_484_18 * lab.a - 1.291_485_5 * lab.b;

    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;

    let r = 4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s;
    let g = -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s;
    let b = -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s;

    Rgba {
        r: linear_to_srgb(r),
        g: linear_to_srgb(g),
        b: linear_to_srgb(b),
        a: lab.alpha.clamp(0.0, 1.0),
    }
}

/// Convert CSS `oklch(L C H)` (`L` in `0.0..=1.0`, `C >= 0`, `H` in degrees) to sRGB [`Rgba`].
pub fn oklch_to_rgba(l: f32, c: f32, h_deg: f32) -> Rgba {
    let h = h_deg.to_radians();
    oklab_to_rgba(Oklab {
        l,
        a: c * h.cos(),
        b: c * h.sin(),
        alpha: 1.0,
    })
}

/// Exact CSS `color-mix(in oklab, a p_a%, b p_b%)` interpolation with un-normalized
/// percentage handling per CSS Color 5 (matches `variables.css` verbatim).
pub fn mix_oklab_css(a: Rgba, weight_a: f32, b: Rgba, weight_b: f32) -> Rgba {
    let wa = weight_a.max(0.0);
    let wb = weight_b.max(0.0);
    let sum = wa + wb;
    if sum <= 0.0 {
        return a;
    }
    let alpha_mult = sum.min(1.0);
    let t = wa / sum;
    let u = 1.0 - t;
    let la = rgba_to_oklab(a);
    let lb = rgba_to_oklab(b);
    let alpha = (la.alpha * t + lb.alpha * u) * alpha_mult;
    if alpha <= 0.0 {
        return Rgba {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.0,
        };
    }
    // Premultiplied interpolation in OKLab
    let w1 = la.alpha * t;
    let w2 = lb.alpha * u;
    let wsum = (w1 + w2).max(1e-6);
    oklab_to_rgba(Oklab {
        l: (la.l * w1 + lb.l * w2) / wsum,
        a: (la.a * w1 + lb.a * w2) / wsum,
        b: (la.b * w1 + lb.b * w2) / wsum,
        alpha,
    })
}

/// Blend two colors in OKLab space (`weight_a` of `a`, `1 - weight_a` of `b`).
pub fn mix_oklab(a: Rgba, b: Rgba, weight_a: f32) -> Rgba {
    let t = weight_a.clamp(0.0, 1.0);
    mix_oklab_css(a, t, b, 1.0 - t)
}

/// Blend two opaque/translucent colors in linear sRGB space (`weight_a` of `a`, `1 - weight_a` of `b`).
pub fn mix_rgba(a: Rgba, b: Rgba, weight_a: f32) -> Rgba {
    let t = weight_a.clamp(0.0, 1.0);
    let u = 1.0 - t;
    Rgba {
        r: a.r * t + b.r * u,
        g: a.g * t + b.g * u,
        b: a.b * t + b.b * u,
        a: a.a * t + b.a * u,
    }
}

/// Apply an explicit alpha value to a color (`color-mix(..., transparent)`).
pub fn with_alpha(color: Rgba, alpha: f32) -> Rgba {
    Rgba {
        a: alpha.clamp(0.0, 1.0),
        ..color
    }
}

/// Convert `0xRRGGBBAA` to [`Rgba`].
pub const fn hex_rgba(v: u32) -> Rgba {
    Rgba {
        r: ((v >> 24) & 0xff) as f32 / 255.0,
        g: ((v >> 16) & 0xff) as f32 / 255.0,
        b: ((v >> 8) & 0xff) as f32 / 255.0,
        a: (v & 0xff) as f32 / 255.0,
    }
}

/// WCAG 2.1 relative luminance (`0.0` black .. `1.0` white).
pub fn relative_luminance(c: Rgba) -> f32 {
    0.2126 * srgb_to_linear(c.r) + 0.7152 * srgb_to_linear(c.g) + 0.0722 * srgb_to_linear(c.b)
}

/// Composite a translucent foreground `fg` over an opaque `backdrop` (source-over sRGB).
pub fn composite_over(fg: Rgba, backdrop: Rgba) -> Rgba {
    let a = fg.a.clamp(0.0, 1.0);
    let inv = 1.0 - a;
    Rgba {
        r: fg.r * a + backdrop.r * inv,
        g: fg.g * a + backdrop.g * inv,
        b: fg.b * a + backdrop.b * inv,
        a: 1.0,
    }
}

/// WCAG 2.1 contrast ratio (`1.0` .. `21.0`).
pub fn contrast_ratio(a: Rgba, b: Rgba) -> f32 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// WCAG 2.1 contrast ratio accounting for translucent `bg` composited over `surface`.
pub fn contrast_ratio_on(fg: Rgba, bg: Rgba, surface: Rgba) -> f32 {
    let eff_bg = if bg.a < 0.999 {
        composite_over(bg, surface)
    } else {
        bg
    };
    let eff_fg = if fg.a < 0.999 {
        composite_over(fg, eff_bg)
    } else {
        fg
    };
    contrast_ratio(eff_fg, eff_bg)
}

/// Choose high-contrast foreground (`snow` or `eclipse`) for a given background color.
pub fn auto_foreground(bg: Rgba) -> Rgba {
    let snow = oklch_to_rgba(0.9911, 0.0, 0.0);
    let eclipse = oklch_to_rgba(0.2103, 0.0059, 285.89);
    if contrast_ratio(bg, snow) >= contrast_ratio(bg, eclipse) {
        snow
    } else {
        eclipse
    }
}

// ---------------------------------------------------------------------------
// Theme enums, overrides, and token struct
// ---------------------------------------------------------------------------

/// Active resolved color scheme for [`HeroTheme`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum HeroThemeMode {
    #[default]
    Light,
    Dark,
}

/// User-selected appearance preference (`System` follows the OS/browser scheme).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum HeroThemePreference {
    #[default]
    System,
    Light,
    Dark,
}

/// Global `--skeleton-animation` token (`shimmer`, `pulse`, `none`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum HeroSkeletonAnimation {
    #[default]
    Shimmer,
    Pulse,
    None,
}

/// Exact official HeroUI v3 default accent (`oklch(0.6204 0.195 253.83)` ≈ `#0485f7`).
pub const HERO_DEFAULT_ACCENT: Rgba = hex_rgba(0x0485f7ff);
/// Foreground paired with [`HERO_DEFAULT_ACCENT`] (`--snow`, `oklch(0.9911 0 0)` ≈ `#fcfcfc`).
pub const HERO_DEFAULT_ACCENT_FG: Rgba = hex_rgba(0xfcfcfcff);

/// Partial overrides for registering named themes or extending the default theme.
/// Unset fields inherit the official HeroUI v3.2.9 light/dark baseline.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct HeroThemeOverrides {
    pub accent: Option<Rgba>,
    pub accent_foreground: Option<Rgba>,
    pub success: Option<Rgba>,
    pub success_foreground: Option<Rgba>,
    pub warning: Option<Rgba>,
    pub warning_foreground: Option<Rgba>,
    pub danger: Option<Rgba>,
    pub danger_foreground: Option<Rgba>,
    pub background: Option<Rgba>,
    pub foreground: Option<Rgba>,
    pub surface: Option<Rgba>,
    pub overlay: Option<Rgba>,
    pub muted: Option<Rgba>,
    pub default: Option<Rgba>,
    pub border: Option<Rgba>,
    pub separator: Option<Rgba>,
    pub radius: Option<f32>,
    pub field_radius: Option<f32>,
    pub border_width: Option<f32>,
    pub field_border_width: Option<f32>,
    pub disabled_opacity: Option<f32>,
    pub ring_offset_width: Option<f32>,
    pub tooltip_delay_ms: Option<f32>,
    pub tooltip_close_delay_ms: Option<f32>,
    pub vibrant_palette: Option<bool>,
    pub skeleton_animation: Option<HeroSkeletonAnimation>,
}

/// Complete HeroUI v3.2.9 token table (`variables.css` + `shared/theme.css`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeroTheme {
    pub mode: HeroThemeMode,
    pub vibrant_palette: bool,
    pub skeleton_animation: HeroSkeletonAnimation,

    // Primitives
    pub white: Rgba,
    pub black: Rgba,
    pub snow: Rgba,
    pub eclipse: Rgba,

    // Base & surfaces
    pub background: Rgba,
    pub background_secondary: Rgba,
    pub background_tertiary: Rgba,
    pub background_inverse: Rgba,
    pub foreground: Rgba,

    pub surface: Rgba,
    pub surface_foreground: Rgba,
    pub surface_hover: Rgba,
    pub surface_secondary: Rgba,
    pub surface_secondary_foreground: Rgba,
    pub surface_tertiary: Rgba,
    pub surface_tertiary_foreground: Rgba,

    pub overlay: Rgba,
    pub overlay_foreground: Rgba,

    pub muted: Rgba,
    pub scrollbar_thumb: Rgba,

    // Interactive defaults
    pub default: Rgba,
    pub default_foreground: Rgba,
    pub default_hover: Rgba,
    pub default_soft: Rgba,
    pub default_soft_foreground: Rgba,
    pub default_soft_hover: Rgba,

    // Accent
    pub accent: Rgba,
    pub accent_foreground: Rgba,
    pub accent_hover: Rgba,
    pub accent_soft: Rgba,
    pub accent_soft_foreground: Rgba,
    pub accent_soft_hover: Rgba,

    // Status hues
    pub success: Rgba,
    pub success_foreground: Rgba,
    pub success_hover: Rgba,
    pub success_soft: Rgba,
    pub success_soft_foreground: Rgba,
    pub success_soft_hover: Rgba,

    pub warning: Rgba,
    pub warning_foreground: Rgba,
    pub warning_hover: Rgba,
    pub warning_soft: Rgba,
    pub warning_soft_foreground: Rgba,
    pub warning_soft_hover: Rgba,

    pub danger: Rgba,
    pub danger_foreground: Rgba,
    pub danger_hover: Rgba,
    pub danger_soft: Rgba,
    pub danger_soft_foreground: Rgba,
    pub danger_soft_hover: Rgba,

    // Form fields
    pub field_background: Rgba,
    pub field_foreground: Rgba,
    pub field_placeholder: Rgba,
    pub field_border: Rgba,
    pub field_hover: Rgba,
    pub field_focus: Rgba,
    pub field_border_hover: Rgba,
    pub field_border_focus: Rgba,

    // Segment / Fill / Misc
    pub segment: Rgba,
    pub segment_foreground: Rgba,
    pub fill: Rgba,
    pub fill_hover: Rgba,
    pub border: Rgba,
    pub border_secondary: Rgba,
    pub border_tertiary: Rgba,
    pub separator: Rgba,
    pub separator_secondary: Rgba,
    pub separator_tertiary: Rgba,
    pub focus: Rgba,
    pub link: Rgba,
    pub backdrop: Rgba,

    // Geometry, elevation & timing metrics
    pub spacing: f32,
    pub border_width: f32,
    pub field_border_width: f32,
    pub ring_offset_width: f32,
    pub disabled_opacity: f32,
    pub radius: f32,
    pub field_radius: f32,
    pub tooltip_delay_ms: f32,
    pub tooltip_close_delay_ms: f32,
}

impl HeroTheme {
    /// Exact official HeroUI v3.2.9 light theme.
    pub fn light() -> Self {
        Self::build(
            HeroThemeMode::Light,
            oklch_to_rgba(0.6204, 0.195, 253.83),
            oklch_to_rgba(0.9911, 0.0, 0.0),
        )
    }

    /// Exact official HeroUI v3.2.9 dark theme.
    pub fn dark() -> Self {
        Self::build(
            HeroThemeMode::Dark,
            oklch_to_rgba(0.6204, 0.195, 253.83),
            oklch_to_rgba(0.9911, 0.0, 0.0),
        )
    }

    /// Build a theme variant with a custom accent hue.
    pub fn with_accent(self, accent: Rgba, accent_foreground: Rgba) -> Self {
        Self::build(self.mode, accent, accent_foreground)
    }

    /// Build a theme with arbitrary [`HeroThemeOverrides`] applied on top of the official baseline.
    pub fn build_with_overrides(mode: HeroThemeMode, ov: HeroThemeOverrides) -> Self {
        let white = oklch_to_rgba(1.0, 0.0, 0.0);
        let black = oklch_to_rgba(0.0, 0.0, 0.0);
        let snow = oklch_to_rgba(0.9911, 0.0, 0.0);
        let eclipse = oklch_to_rgba(0.2103, 0.0059, 285.89);

        let accent = ov
            .accent
            .unwrap_or_else(|| oklch_to_rgba(0.6204, 0.195, 253.83));
        let accent_foreground = ov.accent_foreground.unwrap_or(snow);
        let success = ov
            .success
            .unwrap_or_else(|| oklch_to_rgba(0.7329, 0.1935, 150.81));
        let success_foreground = ov.success_foreground.unwrap_or(eclipse);

        let (
            base_bg,
            base_fg,
            base_surface,
            surface_secondary,
            surface_tertiary,
            base_overlay,
            base_muted,
            base_default,
            default_foreground,
            field_bg_base,
            base_warning,
            base_danger,
            segment,
            base_border,
            base_separator,
            backdrop,
            fill_alpha,
            fill_hover_alpha,
            accent_soft_alpha,
            accent_soft_hover_alpha,
            status_soft_alpha,
            status_soft_hover_alpha,
            danger_soft_alpha,
            danger_soft_hover_alpha,
        ) = match mode {
            HeroThemeMode::Light => (
                oklch_to_rgba(0.9702, 0.0, 0.0),
                eclipse,
                white,
                oklch_to_rgba(0.9524, 0.0013, 286.37),
                oklch_to_rgba(0.9373, 0.0013, 286.37),
                white,
                oklch_to_rgba(0.5517, 0.0138, 285.94),
                oklch_to_rgba(0.94, 0.001, 286.375),
                eclipse,
                white,
                oklch_to_rgba(0.7819, 0.1585, 72.33),
                oklch_to_rgba(0.6532, 0.2328, 25.74),
                white,
                oklch_to_rgba(0.90, 0.004, 286.32),
                oklch_to_rgba(0.92, 0.004, 286.32),
                Rgba {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 0.5,
                },
                0.045,
                0.07,
                0.15,
                0.20,
                0.15,
                0.20,
                0.15,
                0.20,
            ),
            HeroThemeMode::Dark => (
                oklch_to_rgba(0.12, 0.005, 285.823),
                snow,
                oklch_to_rgba(0.2103, 0.0059, 285.89),
                oklch_to_rgba(0.257, 0.0037, 286.14),
                oklch_to_rgba(0.2721, 0.0024, 247.91),
                oklch_to_rgba(0.2103, 0.0059, 285.89),
                oklch_to_rgba(0.705, 0.015, 286.067),
                oklch_to_rgba(0.274, 0.006, 286.033),
                snow,
                oklch_to_rgba(0.2103, 0.0059, 285.89),
                oklch_to_rgba(0.8203, 0.1388, 76.34),
                oklch_to_rgba(0.594, 0.1967, 24.63),
                oklch_to_rgba(0.3964, 0.01, 285.93),
                oklch_to_rgba(0.28, 0.006, 286.033),
                oklch_to_rgba(0.25, 0.006, 286.033),
                Rgba {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 0.6,
                },
                0.09,
                0.12,
                0.12,
                0.16,
                0.12,
                0.16,
                0.15,
                0.20,
            ),
        };

        let background = ov.background.unwrap_or(base_bg);
        let foreground = ov.foreground.unwrap_or(base_fg);
        let surface = ov.surface.unwrap_or(base_surface);
        let overlay = ov.overlay.unwrap_or(base_overlay);
        let muted = ov.muted.unwrap_or(base_muted);
        let default = ov.default.unwrap_or(base_default);
        let warning = ov.warning.unwrap_or(base_warning);
        let warning_foreground = ov.warning_foreground.unwrap_or(eclipse);
        let danger = ov.danger.unwrap_or(base_danger);
        let danger_foreground = ov.danger_foreground.unwrap_or(snow);
        let border = ov.border.unwrap_or(base_border);
        let separator = ov.separator.unwrap_or(base_separator);

        let vibrant = ov.vibrant_palette.unwrap_or(false);
        let (accent_sf, danger_sf, warning_sf, success_sf) = if vibrant {
            // Exact `[data-vibrant-palette="true"]` weights (92% hue / 8% foreground)
            (
                mix_oklab_css(accent, 0.92, foreground, 0.08),
                mix_oklab_css(danger, 0.92, foreground, 0.08),
                mix_oklab_css(warning, 0.92, foreground, 0.08),
                mix_oklab_css(success, 0.92, foreground, 0.08),
            )
        } else {
            match mode {
                HeroThemeMode::Light => (
                    // Exact `variables.css` lines 164, 168, 172, 176
                    mix_oklab_css(accent, 0.70, foreground, 0.30),
                    mix_oklab_css(danger, 0.70, foreground, 0.40),
                    mix_oklab_css(warning, 0.80, foreground, 0.70),
                    mix_oklab_css(success, 0.80, foreground, 0.60),
                ),
                HeroThemeMode::Dark => (
                    // Exact `variables.css` lines 302, 306, 310, 314
                    mix_oklab_css(accent, 0.80, foreground, 0.30),
                    mix_oklab_css(danger, 0.80, foreground, 0.30),
                    mix_oklab_css(warning, 0.80, foreground, 0.30),
                    mix_oklab_css(success, 0.80, foreground, 0.30),
                ),
            }
        };

        let field_background = field_bg_base;
        let field_foreground = foreground;
        let field_placeholder = muted;
        let field_border = Rgba {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.0,
        };
        let radius = ov.radius.unwrap_or(8.0);
        let field_radius = ov.field_radius.unwrap_or(radius * 1.5);

        Self {
            mode,
            vibrant_palette: vibrant,
            skeleton_animation: ov.skeleton_animation.unwrap_or_default(),
            white,
            black,
            snow,
            eclipse,
            background,
            background_secondary: mix_oklab_css(background, 0.96, foreground, 0.04),
            background_tertiary: mix_oklab_css(background, 0.92, foreground, 0.08),
            background_inverse: foreground,
            foreground,
            surface,
            surface_foreground: foreground,
            surface_hover: mix_oklab_css(surface, 0.92, foreground, 0.08),
            surface_secondary,
            surface_secondary_foreground: foreground,
            surface_tertiary,
            surface_tertiary_foreground: foreground,
            overlay,
            overlay_foreground: foreground,
            muted,
            scrollbar_thumb: with_alpha(foreground, 0.15),
            default,
            default_foreground,
            default_hover: mix_oklab_css(default, 0.96, default_foreground, 0.04),
            default_soft: with_alpha(default, 0.50),
            default_soft_foreground: default_foreground,
            default_soft_hover: with_alpha(default, 0.60),
            accent,
            accent_foreground,
            accent_hover: mix_oklab_css(accent, 0.90, accent_foreground, 0.10),
            accent_soft: with_alpha(accent, accent_soft_alpha),
            accent_soft_foreground: accent_sf,
            accent_soft_hover: with_alpha(accent, accent_soft_hover_alpha),
            success,
            success_foreground,
            success_hover: mix_oklab_css(success, 0.90, success_foreground, 0.10),
            success_soft: with_alpha(success, status_soft_alpha),
            success_soft_foreground: success_sf,
            success_soft_hover: with_alpha(success, status_soft_hover_alpha),
            warning,
            warning_foreground,
            warning_hover: mix_oklab_css(warning, 0.90, warning_foreground, 0.10),
            warning_soft: with_alpha(warning, status_soft_alpha),
            warning_soft_foreground: warning_sf,
            warning_soft_hover: with_alpha(warning, status_soft_hover_alpha),
            danger,
            danger_foreground,
            danger_hover: mix_oklab_css(danger, 0.90, danger_foreground, 0.10),
            danger_soft: with_alpha(danger, danger_soft_alpha),
            danger_soft_foreground: danger_sf,
            danger_soft_hover: with_alpha(danger, danger_soft_hover_alpha),
            field_background,
            field_foreground,
            field_placeholder,
            field_border,
            field_hover: mix_oklab_css(field_background, 0.90, field_foreground, 0.02),
            field_focus: field_background,
            field_border_hover: mix_oklab_css(border, 0.88, field_foreground, 0.10),
            field_border_focus: mix_oklab_css(border, 0.74, field_foreground, 0.22),
            segment,
            segment_foreground: foreground,
            fill: with_alpha(foreground, fill_alpha),
            fill_hover: with_alpha(foreground, fill_hover_alpha),
            border,
            border_secondary: mix_oklab_css(surface, 0.78, foreground, 0.22),
            border_tertiary: mix_oklab_css(surface, 0.66, foreground, 0.34),
            separator,
            separator_secondary: mix_oklab_css(surface, 0.85, foreground, 0.15),
            separator_tertiary: mix_oklab_css(surface, 0.81, foreground, 0.19),
            focus: accent,
            link: foreground,
            backdrop,
            spacing: 4.0,
            border_width: ov.border_width.unwrap_or(1.0),
            field_border_width: ov.field_border_width.unwrap_or(0.0),
            ring_offset_width: ov.ring_offset_width.unwrap_or(2.0),
            disabled_opacity: ov.disabled_opacity.unwrap_or(0.5),
            radius,
            field_radius,
            tooltip_delay_ms: ov.tooltip_delay_ms.unwrap_or(1500.0),
            tooltip_close_delay_ms: ov.tooltip_close_delay_ms.unwrap_or(500.0),
        }
    }

    pub fn build(mode: HeroThemeMode, accent: Rgba, accent_foreground: Rgba) -> Self {
        Self::build_with_overrides(
            mode,
            HeroThemeOverrides {
                accent: Some(accent),
                accent_foreground: Some(accent_foreground),
                ..Default::default()
            },
        )
    }

    pub const fn radius_xs(&self) -> f32 {
        self.radius * 0.25
    }
    pub const fn radius_sm(&self) -> f32 {
        self.radius * 0.5
    }
    pub const fn radius_md(&self) -> f32 {
        self.radius * 0.75
    }
    pub const fn radius_lg(&self) -> f32 {
        self.radius
    }
    pub const fn radius_xl(&self) -> f32 {
        self.radius * 1.5
    }
    pub const fn radius_2xl(&self) -> f32 {
        self.radius * 2.0
    }
    pub const fn radius_3xl(&self) -> f32 {
        self.radius * 3.0
    }
    pub const fn radius_4xl(&self) -> f32 {
        self.radius * 4.0
    }
}

// ---------------------------------------------------------------------------
// Global reactive state, named theme registry, and scoped ThemeProvider
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
struct HeroThemeScope(Signal<HeroTheme>);

thread_local! {
    static THEME_SIGNAL: RefCell<Option<(nsh_core::element::reactive::Owner, Signal<HeroTheme>)>> = const { RefCell::new(None) };
    static PREF_SIGNAL: RefCell<Option<(nsh_core::element::reactive::Owner, Signal<HeroThemePreference>)>> = const { RefCell::new(None) };
    static OVERRIDES_SIGNAL: RefCell<Option<(nsh_core::element::reactive::Owner, Signal<HeroThemeOverrides>)>> = const { RefCell::new(None) };
    static THEME_NAME_SIGNAL: RefCell<Option<(nsh_core::element::reactive::Owner, Signal<SharedString>)>> = const { RefCell::new(None) };
    static THEME_REGISTRY: RefCell<BTreeMap<String, HeroThemeOverrides>> = const { RefCell::new(BTreeMap::new()) };
}

fn ensure_pref_signal() -> Signal<HeroThemePreference> {
    PREF_SIGNAL.with(|cell| {
        if let Some((owner, sig)) = *cell.borrow()
            && owner.is_live()
        {
            return sig;
        }
        let (owner, sig) =
            nsh_core::element::reactive::create_root(|| signal(HeroThemePreference::System));
        *cell.borrow_mut() = Some((owner, sig));
        sig
    })
}

fn ensure_overrides_signal() -> Signal<HeroThemeOverrides> {
    OVERRIDES_SIGNAL.with(|cell| {
        if let Some((owner, sig)) = *cell.borrow()
            && owner.is_live()
        {
            return sig;
        }
        let (owner, sig) =
            nsh_core::element::reactive::create_root(|| signal(HeroThemeOverrides::default()));
        *cell.borrow_mut() = Some((owner, sig));
        sig
    })
}

fn ensure_theme_name_signal() -> Signal<SharedString> {
    THEME_NAME_SIGNAL.with(|cell| {
        if let Some((owner, sig)) = *cell.borrow()
            && owner.is_live()
        {
            return sig;
        }
        let (owner, sig) =
            nsh_core::element::reactive::create_root(|| signal(SharedString::from("default")));
        *cell.borrow_mut() = Some((owner, sig));
        sig
    })
}

fn system_mode() -> HeroThemeMode {
    if nsh_core::element::dark() {
        HeroThemeMode::Dark
    } else {
        HeroThemeMode::Light
    }
}

fn resolve_mode(pref: HeroThemePreference) -> HeroThemeMode {
    match pref {
        HeroThemePreference::System => system_mode(),
        HeroThemePreference::Light => HeroThemeMode::Light,
        HeroThemePreference::Dark => HeroThemeMode::Dark,
    }
}

fn ensure_theme_signal() -> Signal<HeroTheme> {
    THEME_SIGNAL.with(|cell| {
        if let Some((owner, sig)) = *cell.borrow()
            && owner.is_live()
        {
            return sig;
        }
        let (owner, sig) = nsh_core::element::reactive::create_root(|| signal(HeroTheme::light()));
        *cell.borrow_mut() = Some((owner, sig));
        sig
    })
}

fn rebuild_global_theme() {
    let mode = resolve_mode(ensure_pref_signal().get_untracked());
    let ov = ensure_overrides_signal().get_untracked();
    ensure_theme_signal().set(HeroTheme::build_with_overrides(mode, ov));
}

/// Register a named custom theme override bundle (e.g. `"lavender"`, `"ocean"`).
/// Safe to call before the NSH reactive runtime starts (e.g. during app initialization).
pub fn register_theme(name: impl Into<String>, overrides: HeroThemeOverrides) {
    let key = name.into();
    THEME_REGISTRY.with(|reg| {
        reg.borrow_mut().insert(key.clone(), overrides);
    });
    let active_matches = THEME_NAME_SIGNAL.with(|cell| {
        cell.borrow()
            .as_ref()
            .is_some_and(|(owner, sig)| owner.is_live() && sig.get_untracked().as_ref() == key)
    });
    if active_matches {
        ensure_overrides_signal().set(overrides);
        rebuild_global_theme();
    }
}

/// Look up a registered named theme override bundle (`"default"` returns empty defaults).
pub fn registered_theme(name: &str) -> Option<HeroThemeOverrides> {
    if name == "default" {
        return Some(HeroThemeOverrides::default());
    }
    THEME_REGISTRY.with(|reg| reg.borrow().get(name).copied())
}

/// Activate a registered named theme (`"default"` restores official HeroUI v3 tokens).
pub fn set_theme_name(name: &str) -> bool {
    let Some(ov) = registered_theme(name) else {
        return false;
    };
    ensure_theme_name_signal().set(SharedString::from(name.to_string()));
    ensure_overrides_signal().set(ov);
    rebuild_global_theme();
    true
}

/// Read the active named theme (`"default"` unless switched via [`set_theme_name`]).
pub fn theme_name() -> SharedString {
    ensure_theme_name_signal().get()
}

/// Read the active global theme overrides.
pub fn theme_overrides() -> HeroThemeOverrides {
    ensure_overrides_signal().get()
}

/// Replace active global theme overrides and immediately recompute derived OKLab tokens.
pub fn set_theme_overrides(overrides: HeroThemeOverrides) {
    ensure_overrides_signal().set(overrides);
    rebuild_global_theme();
}

/// Reset global overrides back to official HeroUI v3.2.9 defaults.
pub fn reset_theme_overrides() {
    ensure_theme_name_signal().set(SharedString::from("default"));
    ensure_overrides_signal().set(HeroThemeOverrides::default());
    rebuild_global_theme();
}

/// Read the active user appearance preference (`System`, `Light`, or `Dark`).
pub fn theme_preference() -> HeroThemePreference {
    ensure_pref_signal().get()
}

/// Read the active reactive [`HeroTheme`].
/// Checks the nearest [`ThemeProvider`] subtree context first; otherwise tracks the global
/// preference, overrides, and OS/browser dark mode when set to `System`.
pub fn active_theme() -> HeroTheme {
    if let Some(scope) = nsh_core::element::reactive::use_context::<HeroThemeScope>() {
        return scope.0.get();
    }
    let base = ensure_theme_signal().get();
    let mode = resolve_mode(ensure_pref_signal().get());
    let ov = ensure_overrides_signal().get();
    if base.mode == mode {
        base
    } else {
        HeroTheme::build_with_overrides(mode, ov)
    }
}

/// Set the appearance preference (`System`, `Light`, or `Dark`) and sync NSH's surface appearance.
pub fn set_theme_preference(pref: HeroThemePreference) {
    ensure_pref_signal().set(pref);
    match pref {
        HeroThemePreference::System => nsh_core::element::set_color_scheme(Appearance::System),
        HeroThemePreference::Light => nsh_core::element::set_color_scheme(Appearance::Light),
        HeroThemePreference::Dark => nsh_core::element::set_color_scheme(Appearance::Dark),
    }
    rebuild_global_theme();
}

/// Cycle appearance preference matching HeroUI v3 docs: `Dark -> Light -> System`.
pub fn cycle_theme_preference() {
    let next = match ensure_pref_signal().get_untracked() {
        HeroThemePreference::Dark => HeroThemePreference::Light,
        HeroThemePreference::Light => HeroThemePreference::System,
        HeroThemePreference::System => HeroThemePreference::Dark,
    };
    set_theme_preference(next);
}

/// Switch between [`HeroThemeMode::Light`] and [`HeroThemeMode::Dark`], preserving custom overrides.
pub fn set_theme_mode(mode: HeroThemeMode) {
    let pref = match mode {
        HeroThemeMode::Light => HeroThemePreference::Light,
        HeroThemeMode::Dark => HeroThemePreference::Dark,
    };
    set_theme_preference(pref);
}

/// Toggle between light and dark themes.
pub fn toggle_theme_mode() {
    let next = match active_theme().mode {
        HeroThemeMode::Light => HeroThemeMode::Dark,
        HeroThemeMode::Dark => HeroThemeMode::Light,
    };
    set_theme_mode(next);
}

/// Update the active brand accent color across every HeroUI component, preserving other overrides.
pub fn set_accent(accent: Rgba, accent_foreground: Rgba) {
    let mut ov = ensure_overrides_signal().get_untracked();
    ov.accent = Some(accent);
    ov.accent_foreground = Some(accent_foreground);
    ensure_overrides_signal().set(ov);
    rebuild_global_theme();
}

/// Toggle official `[data-vibrant-palette="true"]` soft foreground saturation globally.
pub fn set_vibrant_palette(enabled: bool) {
    let mut ov = ensure_overrides_signal().get_untracked();
    ov.vibrant_palette = Some(enabled);
    ensure_overrides_signal().set(ov);
    rebuild_global_theme();
}

/// Update the global `--radius` base scale (in px) and derived `field-radius` (`1.5x`).
pub fn set_radius(radius_px: f32) {
    let mut ov = ensure_overrides_signal().get_untracked();
    ov.radius = Some(radius_px.max(0.0));
    ov.field_radius = None;
    ensure_overrides_signal().set(ov);
    rebuild_global_theme();
}

/// Update global `--skeleton-animation` (`Shimmer`, `Pulse`, or `None`).
pub fn set_skeleton_animation(anim: HeroSkeletonAnimation) {
    let mut ov = ensure_overrides_signal().get_untracked();
    ov.skeleton_animation = Some(anim);
    ensure_overrides_signal().set(ov);
    rebuild_global_theme();
}

/// Parse `#RRGGBB` or `#RRGGBBAA` into [`Rgba`].
pub fn parse_hex_color(input: &str) -> Option<Rgba> {
    let s = input.trim().strip_prefix('#').unwrap_or(input.trim());
    match s.len() {
        6 => {
            let rgb = u32::from_str_radix(s, 16).ok()?;
            Some(hex_rgba((rgb << 8) | 0xff))
        }
        8 => {
            let rgba = u32::from_str_radix(s, 16).ok()?;
            Some(hex_rgba(rgba))
        }
        _ => None,
    }
}

/// Subtree-scoped theme provider (mirrors `.dark` / `[data-theme="..."]` / `[data-vibrant-palette]`).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ThemeProviderProps {
    /// Override color mode for this subtree (empty/unset inherits parent).
    #[prop(default)]
    pub mode: Prop<SharedString>,
    /// Named registered theme (e.g. `"default"` or custom registered theme).
    #[prop(default)]
    pub theme: Prop<SharedString>,
    /// Optional hex accent override (e.g. `"#8b5cf6"`).
    #[prop(default)]
    pub accent: Prop<SharedString>,
    /// Optional base radius override in px (`<= 0` inherits).
    #[prop(default = -1.0)]
    pub radius: Prop<f32>,
    /// Optional vibrant soft palette flag.
    #[prop(default)]
    pub vibrant: Prop<bool>,
    pub children: Prop<Children>,
}

#[component]
pub fn ThemeProvider(props: ThemeProviderProps) -> impl IntoElement {
    let mode_prop = props.mode;
    let theme_prop = props.theme;
    let accent_prop = props.accent;
    let radius_prop = props.radius;
    let vibrant_prop = props.vibrant;

    let parent_scope = nsh_core::element::reactive::use_context::<HeroThemeScope>();
    let compute = move || {
        let parent = parent_scope.map(|s| s.0.get()).unwrap_or_else(|| {
            let mode = resolve_mode(ensure_pref_signal().get());
            let ov = ensure_overrides_signal().get();
            HeroTheme::build_with_overrides(mode, ov)
        });
        let mode_s = mode_prop.get();
        let mode = match mode_s.trim() {
            "light" => HeroThemeMode::Light,
            "dark" => HeroThemeMode::Dark,
            "system" => system_mode(),
            _ => parent.mode,
        };
        let tname = theme_prop.get();
        let mut ov = if !tname.is_empty() {
            registered_theme(&tname).unwrap_or_default()
        } else {
            HeroThemeOverrides {
                accent: Some(parent.accent),
                accent_foreground: Some(parent.accent_foreground),
                radius: Some(parent.radius),
                vibrant_palette: Some(parent.vibrant_palette),
                skeleton_animation: Some(parent.skeleton_animation),
                ..Default::default()
            }
        };
        let acc = accent_prop.get();
        if let Some(c) = parse_hex_color(&acc) {
            ov.accent = Some(c);
            ov.accent_foreground = Some(auto_foreground(c));
        }
        let rad = radius_prop.get();
        if rad >= 0.0 {
            ov.radius = Some(rad);
            ov.field_radius = None;
        }
        if vibrant_prop.get() {
            ov.vibrant_palette = Some(true);
        }
        HeroTheme::build_with_overrides(mode, ov)
    };

    let scoped = signal(compute());
    effect(move || {
        scoped.set(compute());
    });
    provide_context(HeroThemeScope(scoped));

    view()
        .bg(move || scoped.get().background)
        .text_color(move || scoped.get().foreground)
        .child(props.children)
}

/// Run a lazy child builder inside an isolated scoped [`HeroThemeMode`] context so sibling
/// light/dark subtrees never interfere and every descendant calling [`active_theme()`] resolves
/// to the overridden Light/Dark palette.
pub fn theme_scope<F, E>(mode: HeroThemeMode, build: F) -> impl IntoElement
where
    F: FnOnce() -> E + 'static,
    E: IntoElement,
{
    let build_cell = std::rc::Rc::new(RefCell::new(Some(build)));
    dynamic(move || {
        let parent_scope = nsh_core::element::reactive::use_context::<HeroThemeScope>();
        let compute = move || {
            let parent = parent_scope.map(|s| s.0.get()).unwrap_or_else(|| {
                let m = resolve_mode(ensure_pref_signal().get());
                let ov = ensure_overrides_signal().get();
                HeroTheme::build_with_overrides(m, ov)
            });
            HeroTheme::build_with_overrides(
                mode,
                HeroThemeOverrides {
                    accent: Some(parent.accent),
                    accent_foreground: Some(parent.accent_foreground),
                    radius: Some(parent.radius),
                    vibrant_palette: Some(parent.vibrant_palette),
                    skeleton_animation: Some(parent.skeleton_animation),
                    ..Default::default()
                },
            )
        };
        let scoped = signal(compute());
        effect(move || {
            scoped.set(compute());
        });
        provide_context(HeroThemeScope(scoped));
        let child = build_cell
            .borrow_mut()
            .take()
            .map(|f| f().into_element())
            .unwrap_or_else(|| view().into_element());
        Some(child)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx_eq(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    #[test]
    fn hex_rgba_and_parse_hex_color() {
        let parsed = parse_hex_color("#0485f7").unwrap();
        assert_eq!(parsed, HERO_DEFAULT_ACCENT);
        let with_a = parse_hex_color("0485f780").unwrap();
        assert!((with_a.a - 0x80 as f32 / 255.0).abs() < 1e-4);
        assert!(parse_hex_color("#12345").is_none());
        assert!(parse_hex_color("zzzzzz").is_none());
    }

    #[test]
    fn oklch_round_trip_matches_official_primitives() {
        let accent = oklch_to_rgba(0.6204, 0.195, 253.83);
        let eclipse = oklch_to_rgba(0.2103, 0.0059, 285.89);
        let snow = oklch_to_rgba(0.9911, 0.0, 0.0);
        // Official HeroUI v3 hex equivalents are #0485f7, #18181b, #fcfcfc (±1/255 rounding)
        assert!((accent.r - 4.0 / 255.0).abs() < 0.02);
        assert!((accent.g - 133.0 / 255.0).abs() < 0.02);
        assert!((accent.b - 247.0 / 255.0).abs() < 0.02);
        assert!((eclipse.r - 24.0 / 255.0).abs() < 0.01);
        assert!((snow.r - 252.0 / 255.0).abs() < 0.01);

        let rt = oklab_to_rgba(rgba_to_oklab(accent));
        assert!(approx_eq(rt.r, accent.r));
        assert!(approx_eq(rt.g, accent.g));
        assert!(approx_eq(rt.b, accent.b));
    }

    #[test]
    fn mix_oklab_and_css_unnormalized_weights() {
        let a = hex_rgba(0xff0000ff);
        let b = hex_rgba(0x0000ffff);
        let mid_srgb = mix_rgba(a, b, 0.5);
        assert!((mid_srgb.r - 0.5).abs() < 1e-4);
        assert!((mid_srgb.b - 0.5).abs() < 1e-4);
        assert_eq!(mix_rgba(a, b, 2.0), a);
        assert_eq!(mix_rgba(a, b, -1.0), b);

        // CSS un-normalized sum > 1.0 preserves alpha=1.0 and normalizes weights
        let lab_mix = mix_oklab_css(a, 0.70, b, 0.40);
        assert!(approx_eq(lab_mix.a, 1.0));
        // CSS sum < 1.0 reduces alpha per CSS Color 5
        let lab_semi = mix_oklab_css(a, 0.40, b, 0.10);
        assert!(approx_eq(lab_semi.a, 0.50));
    }

    #[test]
    fn light_and_dark_theme_tokens_and_wcag_contrast() {
        let light = HeroTheme::light();
        let dark = HeroTheme::dark();
        assert_eq!(light.mode, HeroThemeMode::Light);
        assert_eq!(dark.mode, HeroThemeMode::Dark);
        assert!((light.backdrop.a - 0.5).abs() < 1e-4);
        assert!((dark.backdrop.a - 0.6).abs() < 1e-4);
        assert_eq!(light.radius_xl(), light.field_radius);
        assert!(approx_eq(light.ring_offset_width, 2.0));
        assert!(approx_eq(light.tooltip_delay_ms, 1500.0));
        assert!(approx_eq(light.tooltip_close_delay_ms, 500.0));

        // Surface elevation order: dark surfaces get progressively lighter
        assert!(relative_luminance(dark.background) < relative_luminance(dark.surface));
        assert!(relative_luminance(dark.surface) < relative_luminance(dark.surface_secondary));
        assert!(
            relative_luminance(dark.surface_secondary) < relative_luminance(dark.surface_tertiary)
        );
        // WCAG AA (>= 4.5) for primary body text on background & surface
        assert!(contrast_ratio(light.foreground, light.background) >= 4.5);
        assert!(contrast_ratio(light.foreground, light.surface) >= 4.5);
        assert!(contrast_ratio(dark.foreground, dark.background) >= 4.5);
        assert!(contrast_ratio(dark.foreground, dark.surface) >= 4.5);
        assert!(contrast_ratio(light.accent_soft_foreground, light.surface) >= 3.0);
        assert!(contrast_ratio(dark.accent_soft_foreground, dark.surface) >= 3.0);
    }

    #[test]
    fn custom_theme_registry_and_vibrant_palette() {
        register_theme(
            "test-violet",
            HeroThemeOverrides {
                accent: Some(hex_rgba(0x7c3aedff)),
                accent_foreground: Some(hex_rgba(0xfcfcfcff)),
                radius: Some(12.0),
                vibrant_palette: Some(true),
                ..Default::default()
            },
        );
        let ov = registered_theme("test-violet").unwrap();
        let t = HeroTheme::build_with_overrides(HeroThemeMode::Light, ov);
        assert_eq!(t.accent, hex_rgba(0x7c3aedff));
        assert!(t.vibrant_palette);
        assert!(approx_eq(t.radius, 12.0));
        assert!(approx_eq(t.field_radius, 18.0));
        // Vibrant soft foreground shifts closer to raw accent than default
        let default_v = HeroTheme::build_with_overrides(
            HeroThemeMode::Light,
            HeroThemeOverrides {
                accent: Some(hex_rgba(0x7c3aedff)),
                ..Default::default()
            },
        );
        assert_ne!(t.accent_soft_foreground, default_v.accent_soft_foreground);
    }
}
