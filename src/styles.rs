//! 1:1 port of HeroUI v3 (`@heroui/styles` 3.2.9) **Styling** utilities, shadow tiers,
//! status helpers, and slot-override contract (`base/base.css`, `utilities/index.css`,
//! `themes/default/variables.css`, `src/components/*`).

use nsh_core::prelude::*;

use crate::theme::{HeroTheme, HeroThemeMode, active_theme};

/// Canonical shadow tier from `packages/styles/themes/default/variables.css`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShadowTier {
    Surface,
    Field,
    Overlay,
}

/// Apply HeroUI's official `--surface-shadow`, `--field-shadow`, or `--overlay-shadow`.
pub fn apply_shadow(el: View, tier: ShadowTier, mode: HeroThemeMode) -> View {
    match (tier, mode) {
        (ShadowTier::Surface | ShadowTier::Field, HeroThemeMode::Light) => el.shadow_xs(),
        (ShadowTier::Surface | ShadowTier::Field, HeroThemeMode::Dark) => el
            .border(px(1.0))
            .border_color(Rgba {
                r: 1.0,
                g: 1.0,
                b: 1.0,
                a: 0.14,
            })
            .shadow_xs(),
        (ShadowTier::Overlay, HeroThemeMode::Light) => el.shadow_xl(),
        (ShadowTier::Overlay, HeroThemeMode::Dark) => el
            .border(px(1.0))
            .border_color(Rgba {
                r: 1.0,
                g: 1.0,
                b: 1.0,
                a: 0.18,
            })
            .shadow_xl(),
    }
}

/// Apply HeroUI's `@utility focus-ring` (`2px` `--focus` outline with `--ring-offset-width`).
pub fn apply_focus_ring(el: View) -> View {
    el.focus_visible(|s| {
        s.outline(px(2.0))
            .outline_color(move || active_theme().focus)
            .outline_offset(move || px(active_theme().ring_offset_width))
    })
}

/// Apply HeroUI's `@utility focus-field-ring` (`2px` `--focus` ring sitting flush against field).
pub fn apply_focus_field_ring(el: View) -> View {
    el.focus_visible(|s| {
        s.outline(px(2.0))
            .outline_color(move || active_theme().focus)
            .outline_offset(px(0.0))
    })
}

/// Apply HeroUI's `@utility invalid-field-ring` (`1px` danger outline, `2px` on focus).
pub fn apply_invalid_field_ring(el: View, invalid: bool) -> View {
    if !invalid {
        return el;
    }
    el.outline(px(1.0))
        .outline_color(move || active_theme().danger)
        .outline_offset(px(0.0))
        .focus_visible(|s| {
            s.outline(px(2.0))
                .outline_color(move || active_theme().danger)
                .outline_offset(px(0.0))
        })
}

/// Apply HeroUI's `@utility status-disabled` (`opacity: var(--disabled-opacity)`, non-interactive).
pub fn apply_disabled<S: Styled>(el: S, disabled: bool) -> S {
    if disabled {
        el.opacity(move || active_theme().disabled_opacity)
    } else {
        el
    }
}

/// Resolve surface background color for HeroUI's 4 official surface tiers (`transparent`, `default`, `secondary`, `tertiary`).
pub fn surface_tier_bg(t: HeroTheme, tier: u8) -> Rgba {
    match tier {
        0 => Rgba {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.0,
        },
        2 => t.surface_secondary,
        3 => t.surface_tertiary,
        _ => t.surface,
    }
}

/// Lightweight per-slot visual override descriptor mirroring BEM class overrides
/// (`className` / `data-slot="..."`) without disturbing internal state logic.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SlotStyle {
    pub bg: Option<Rgba>,
    pub text_color: Option<Rgba>,
    pub border_color: Option<Rgba>,
    pub border_width: Option<f32>,
    pub radius: Option<f32>,
    pub opacity: Option<f32>,
}

impl SlotStyle {
    pub const fn new() -> Self {
        Self {
            bg: None,
            text_color: None,
            border_color: None,
            border_width: None,
            radius: None,
            opacity: None,
        }
    }

    pub const fn bg(mut self, color: Rgba) -> Self {
        self.bg = Some(color);
        self
    }

    pub const fn text_color(mut self, color: Rgba) -> Self {
        self.text_color = Some(color);
        self
    }

    pub const fn border(mut self, color: Rgba, width: f32) -> Self {
        self.border_color = Some(color);
        self.border_width = Some(width);
        self
    }

    pub const fn radius(mut self, px_val: f32) -> Self {
        self.radius = Some(px_val);
        self
    }

    pub const fn opacity(mut self, alpha: f32) -> Self {
        self.opacity = Some(alpha);
        self
    }

    /// Apply any configured overrides on top of a styled [`View`].
    pub fn apply(self, mut el: View) -> View {
        if let Some(bg) = self.bg {
            el = el.bg(bg);
        }
        if let Some(tc) = self.text_color {
            el = el.text_color(tc);
        }
        if let Some(bc) = self.border_color {
            el = el.border_color(bc);
        }
        if let Some(bw) = self.border_width {
            el = el.border(px(bw));
        }
        if let Some(r) = self.radius {
            el = el.rounded(px(r));
        }
        if let Some(op) = self.opacity {
            el = el.opacity(op.clamp(0.0, 1.0));
        }
        el
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_style_builder_sets_fields() {
        let red = Rgba {
            r: 1.0,
            g: 0.0,
            b: 0.0,
            a: 1.0,
        };
        let s = SlotStyle::new().bg(red).radius(12.0).opacity(0.8);
        assert_eq!(s.bg, Some(red));
        assert_eq!(s.radius, Some(12.0));
        assert_eq!(s.opacity, Some(0.8));
        assert!(s.text_color.is_none());
    }

    #[test]
    fn surface_tier_bg_matches_hierarchy() {
        let t = HeroTheme::dark();
        assert_eq!(surface_tier_bg(t, 0).a, 0.0);
        assert_eq!(surface_tier_bg(t, 1), t.surface);
        assert_eq!(surface_tier_bg(t, 2), t.surface_secondary);
        assert_eq!(surface_tier_bg(t, 3), t.surface_tertiary);
    }
}
