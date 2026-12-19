//! Dual Rust + TSX 1:1 port of HeroUI v3 (`@heroui/styles` 3.2.9) for Native Shell (NSH).
//!
//! - **From Rust**: `use heroui_nsh as hero;` and call `hero::button("Save")`, `hero::card()`, etc.
//! - **From TSX**: `nsh add` this crate and `import { Button, Card, Chip, Surface, Separator, HeroUI } from "heroui-nsh";`

pub mod theme;
mod ui;

use nsh_core::element::IntoProp;
use nsh_core::prelude::*;

pub use theme::{
    HERO_DEFAULT_ACCENT, HERO_DEFAULT_ACCENT_FG, HeroTheme, HeroThemeMode, active_theme, hex_rgba,
    mix_rgba, parse_hex_color, set_accent, set_theme_mode, toggle_theme_mode, with_alpha,
};
pub use ui::button::{Button, ButtonElement, ButtonEvent, ButtonSize, ButtonVariant};
pub use ui::card::{
    Card, CardContent, CardContentElement, CardDescription, CardDescriptionElement, CardElement,
    CardFooter, CardFooterElement, CardHeader, CardHeaderElement, CardTitle, CardTitleElement,
    CardVariant,
};
pub use ui::chip::{Chip, ChipColor, ChipElement, ChipSize, ChipVariant};
pub use ui::surface::{
    Separator, SeparatorElement, SeparatorOrientation, SeparatorVariant, Surface, SurfaceElement,
    SurfaceVariant,
};

pub fn button<M>(label: impl IntoProp<SharedString, M>) -> ButtonElement {
    ui::button::button().label(label)
}

pub fn card() -> CardElement {
    ui::card::card()
}

pub fn card_header() -> CardHeaderElement {
    ui::card::card_header()
}

pub fn card_title<M>(label: impl IntoProp<SharedString, M>) -> CardTitleElement {
    ui::card::card_title().text(label)
}

pub fn card_description<M>(label: impl IntoProp<SharedString, M>) -> CardDescriptionElement {
    ui::card::card_description().text(label)
}

pub fn card_content() -> CardContentElement {
    ui::card::card_content()
}

pub fn card_footer() -> CardFooterElement {
    ui::card::card_footer()
}

pub fn chip<M>(label: impl IntoProp<SharedString, M>) -> ChipElement {
    ui::chip::chip().label(label)
}

pub fn surface() -> SurfaceElement {
    ui::surface::surface()
}

pub fn separator() -> SeparatorElement {
    ui::surface::separator()
}

pub mod prelude {
    pub use crate::{
        ButtonSize, ButtonVariant, CardVariant, ChipColor, ChipSize, ChipVariant, HeroTheme,
        HeroThemeMode, SeparatorOrientation, SeparatorVariant, SurfaceVariant, active_theme,
        button, card, card_content, card_description, card_footer, card_header, card_title, chip,
        separator, set_accent, set_theme_mode, surface, toggle_theme_mode,
    };
}

/// Exports the HeroUI component set and theme module to TSX apps importing `"heroui-nsh"`.
#[native_module("heroui-nsh")]
fn native(registry: &mut Registry) {
    ui::register(registry);
}
