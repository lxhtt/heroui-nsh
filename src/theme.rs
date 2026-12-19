//! 1:1 design token translation of official `@heroui/styles` 3.2.9
//! (`packages/styles/themes/default/variables.css`) with a reactive runtime signal.

use std::cell::RefCell;

use nsh_core::prelude::*;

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

/// Official HeroUI v3 default accent (`#0485f7`).
pub const HERO_DEFAULT_ACCENT: Rgba = hex_rgba(0x0485f7ff);
/// Foreground paired with [`HERO_DEFAULT_ACCENT`] (`#fcfcfc`).
pub const HERO_DEFAULT_ACCENT_FG: Rgba = hex_rgba(0xfcfcfcff);

/// Complete HeroUI v3.2.9 token table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeroTheme {
    pub mode: HeroThemeMode,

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

    // Geometry & metrics
    pub spacing: f32,
    pub border_width: f32,
    pub field_border_width: f32,
    pub disabled_opacity: f32,
    pub radius: f32,
    pub field_radius: f32,
}

impl HeroTheme {
    /// Exact official HeroUI v3.2.9 light theme.
    pub fn light() -> Self {
        Self::build(
            HeroThemeMode::Light,
            HERO_DEFAULT_ACCENT,
            HERO_DEFAULT_ACCENT_FG,
        )
    }

    /// Exact official HeroUI v3.2.9 dark theme.
    pub fn dark() -> Self {
        Self::build(
            HeroThemeMode::Dark,
            HERO_DEFAULT_ACCENT,
            HERO_DEFAULT_ACCENT_FG,
        )
    }

    /// Build a theme variant with a custom accent hue.
    pub fn with_accent(self, accent: Rgba, accent_foreground: Rgba) -> Self {
        Self::build(self.mode, accent, accent_foreground)
    }

    pub fn build(mode: HeroThemeMode, accent: Rgba, accent_foreground: Rgba) -> Self {
        let white = hex_rgba(0xffffffff);
        let black = hex_rgba(0x000000ff);
        let snow = hex_rgba(0xfcfcfcff);
        let eclipse = hex_rgba(0x18181bff);
        let success = hex_rgba(0x17c964ff);
        let success_foreground = eclipse;

        let (
            background,
            foreground,
            surface,
            surface_secondary,
            surface_tertiary,
            overlay,
            muted,
            default,
            default_foreground,
            field_background,
            warning,
            danger,
            segment,
            border,
            separator,
            backdrop,
            fill_alpha,
            fill_hover_alpha,
            accent_soft_alpha,
            accent_soft_hover_alpha,
            accent_soft_fg_weight,
            status_soft_alpha,
            status_soft_hover_alpha,
            status_soft_fg_weight,
        ) = match mode {
            HeroThemeMode::Light => (
                hex_rgba(0xf5f5f5ff),
                eclipse,
                white,
                hex_rgba(0xefeff0ff),
                hex_rgba(0xeaeaebff),
                white,
                hex_rgba(0x71717aff),
                hex_rgba(0xebebecff),
                eclipse,
                white,
                hex_rgba(0xf5a524ff),
                hex_rgba(0xff383cff),
                white,
                hex_rgba(0xdedee0ff),
                hex_rgba(0xe4e4e7ff),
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
                0.70,
                0.15,
                0.20,
                0.80,
            ),
            HeroThemeMode::Dark => (
                hex_rgba(0x060607ff),
                snow,
                hex_rgba(0x18181bff),
                hex_rgba(0x232325ff),
                hex_rgba(0x262728ff),
                hex_rgba(0x18181bff),
                hex_rgba(0x9f9fa9ff),
                hex_rgba(0x27272aff),
                snow,
                hex_rgba(0x18181bff),
                hex_rgba(0xf7b750ff),
                hex_rgba(0xdb3b3eff),
                hex_rgba(0x46464cff),
                hex_rgba(0x28282cff),
                hex_rgba(0x212124ff),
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
                0.80,
                0.12,
                0.16,
                0.80,
            ),
        };

        let danger_foreground = snow;
        let warning_foreground = eclipse;
        let field_foreground = foreground;
        let field_placeholder = muted;
        let field_border = Rgba {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.0,
        };

        Self {
            mode,
            white,
            black,
            snow,
            eclipse,
            background,
            background_secondary: mix_rgba(background, foreground, 0.96),
            background_tertiary: mix_rgba(background, foreground, 0.92),
            background_inverse: foreground,
            foreground,
            surface,
            surface_foreground: foreground,
            surface_hover: mix_rgba(surface, foreground, 0.92),
            surface_secondary,
            surface_secondary_foreground: foreground,
            surface_tertiary,
            surface_tertiary_foreground: foreground,
            overlay,
            overlay_foreground: foreground,
            muted,
            default,
            default_foreground,
            default_hover: mix_rgba(default, default_foreground, 0.96),
            default_soft: with_alpha(default, 0.50),
            default_soft_foreground: default_foreground,
            default_soft_hover: with_alpha(default, 0.60),
            accent,
            accent_foreground,
            accent_hover: mix_rgba(accent, accent_foreground, 0.90),
            accent_soft: with_alpha(accent, accent_soft_alpha),
            accent_soft_foreground: mix_rgba(accent, foreground, accent_soft_fg_weight),
            accent_soft_hover: with_alpha(accent, accent_soft_hover_alpha),
            success,
            success_foreground,
            success_hover: mix_rgba(success, success_foreground, 0.90),
            success_soft: with_alpha(success, status_soft_alpha),
            success_soft_foreground: mix_rgba(success, foreground, status_soft_fg_weight),
            success_soft_hover: with_alpha(success, status_soft_hover_alpha),
            warning,
            warning_foreground,
            warning_hover: mix_rgba(warning, warning_foreground, 0.90),
            warning_soft: with_alpha(warning, status_soft_alpha),
            warning_soft_foreground: mix_rgba(warning, foreground, status_soft_fg_weight),
            warning_soft_hover: with_alpha(warning, status_soft_hover_alpha),
            danger,
            danger_foreground,
            danger_hover: mix_rgba(danger, danger_foreground, 0.90),
            danger_soft: with_alpha(danger, 0.15),
            danger_soft_foreground: mix_rgba(danger, foreground, accent_soft_fg_weight),
            danger_soft_hover: with_alpha(danger, 0.20),
            field_background,
            field_foreground,
            field_placeholder,
            field_border,
            field_hover: mix_rgba(field_background, field_foreground, 0.90),
            field_focus: field_background,
            field_border_hover: mix_rgba(border, field_foreground, 0.88),
            field_border_focus: mix_rgba(border, field_foreground, 0.74),
            segment,
            segment_foreground: foreground,
            fill: with_alpha(foreground, fill_alpha),
            fill_hover: with_alpha(foreground, fill_hover_alpha),
            border,
            border_secondary: mix_rgba(surface, foreground, 0.78),
            border_tertiary: mix_rgba(surface, foreground, 0.66),
            separator,
            separator_secondary: mix_rgba(surface, foreground, 0.85),
            separator_tertiary: mix_rgba(surface, foreground, 0.81),
            focus: accent,
            link: foreground,
            backdrop,
            spacing: 4.0,
            border_width: 1.0,
            field_border_width: 0.0,
            disabled_opacity: 0.5,
            radius: 8.0,
            field_radius: 12.0,
        }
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

thread_local! {
    static THEME_SIGNAL: RefCell<Option<(nsh_core::element::reactive::Owner, Signal<HeroTheme>)>> = const { RefCell::new(None) };
    static PREF_SIGNAL: RefCell<Option<(nsh_core::element::reactive::Owner, Signal<HeroThemePreference>)>> = const { RefCell::new(None) };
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

fn system_mode() -> HeroThemeMode {
    if nsh_core::element::dark() {
        HeroThemeMode::Dark
    } else {
        HeroThemeMode::Light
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

/// Read the active user appearance preference (`System`, `Light`, or `Dark`).
pub fn theme_preference() -> HeroThemePreference {
    ensure_pref_signal().get()
}

/// Read the active reactive [`HeroTheme`].
/// Automatically tracks both the selected preference and OS/browser dark mode when set to `System`.
pub fn active_theme() -> HeroTheme {
    let base = ensure_theme_signal().get();
    let mode = match ensure_pref_signal().get() {
        HeroThemePreference::System => system_mode(),
        HeroThemePreference::Light => HeroThemeMode::Light,
        HeroThemePreference::Dark => HeroThemeMode::Dark,
    };
    if base.mode == mode {
        base
    } else {
        HeroTheme::build(mode, base.accent, base.accent_foreground)
    }
}

/// Set the appearance preference (`System`, `Light`, or `Dark`) and sync NSH's surface appearance.
pub fn set_theme_preference(pref: HeroThemePreference) {
    ensure_pref_signal().set(pref);
    let mode = match pref {
        HeroThemePreference::System => {
            nsh_core::element::set_color_scheme(Appearance::System);
            system_mode()
        }
        HeroThemePreference::Light => {
            nsh_core::element::set_color_scheme(Appearance::Light);
            HeroThemeMode::Light
        }
        HeroThemePreference::Dark => {
            nsh_core::element::set_color_scheme(Appearance::Dark);
            HeroThemeMode::Dark
        }
    };
    let sig = ensure_theme_signal();
    let cur = sig.get_untracked();
    sig.set(HeroTheme::build(mode, cur.accent, cur.accent_foreground));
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

/// Switch between [`HeroThemeMode::Light`] and [`HeroThemeMode::Dark`], preserving custom accent.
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

/// Update the active brand accent color across every HeroUI component.
pub fn set_accent(accent: Rgba, accent_foreground: Rgba) {
    let sig = ensure_theme_signal();
    let mode = match ensure_pref_signal().get_untracked() {
        HeroThemePreference::System => system_mode(),
        HeroThemePreference::Light => HeroThemeMode::Light,
        HeroThemePreference::Dark => HeroThemeMode::Dark,
    };
    sig.set(HeroTheme::build(mode, accent, accent_foreground));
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

#[cfg(test)]
mod tests {
    use super::*;

    fn approx_eq(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn hex_rgba_and_parse_hex_color() {
        let parsed = parse_hex_color("#0485f7").unwrap();
        assert_eq!(parsed, HERO_DEFAULT_ACCENT);
        let with_a = parse_hex_color("0485f780").unwrap();
        assert!(approx_eq(with_a.a, 0x80 as f32 / 255.0));
        assert!(parse_hex_color("#12345").is_none());
        assert!(parse_hex_color("zzzzzz").is_none());
    }

    #[test]
    fn mix_rgba_and_with_alpha_clamp() {
        let a = hex_rgba(0xff0000ff);
        let b = hex_rgba(0x0000ffff);
        let mid = mix_rgba(a, b, 0.5);
        assert!(approx_eq(mid.r, 0.5));
        assert!(approx_eq(mid.g, 0.0));
        assert!(approx_eq(mid.b, 0.5));
        assert!(approx_eq(mid.a, 1.0));
        assert_eq!(mix_rgba(a, b, 2.0), a);
        assert_eq!(mix_rgba(a, b, -1.0), b);

        let alpha = with_alpha(a, 0.25);
        assert!(approx_eq(alpha.a, 0.25));
        assert!(approx_eq(with_alpha(a, 5.0).a, 1.0));
        assert!(approx_eq(with_alpha(a, -2.0).a, 0.0));
    }

    #[test]
    fn light_and_dark_theme_tokens_and_radii() {
        let light = HeroTheme::light();
        let dark = HeroTheme::dark();
        assert_eq!(light.mode, HeroThemeMode::Light);
        assert_eq!(dark.mode, HeroThemeMode::Dark);
        assert_eq!(light.accent, HERO_DEFAULT_ACCENT);
        assert_eq!(dark.accent, HERO_DEFAULT_ACCENT);
        assert!(light.background.r > dark.background.r);
        assert!(light.foreground.r < dark.foreground.r);
        assert!(approx_eq(light.radius_xl(), 12.0));
        assert!(approx_eq(light.radius_2xl(), 16.0));
        assert!(approx_eq(light.radius_4xl(), 32.0));

        let custom = parse_hex_color("#10b981").unwrap();
        let themed = HeroTheme::build(HeroThemeMode::Dark, custom, light.white);
        assert_eq!(themed.accent, custom);
        assert_eq!(themed.focus, custom);
    }
}
