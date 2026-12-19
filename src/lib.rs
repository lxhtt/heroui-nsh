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
pub use ui::display::{
    Alert, AlertElement, AlertStatus, Avatar, AvatarElement, AvatarGroup, AvatarGroupElement,
    AvatarVariant, Badge, BadgeAnchor, BadgeAnchorElement, BadgeElement, BadgePlacement,
    BadgeVariant, CloseButton, CloseButtonElement, CloseButtonEvent, EmptyState, EmptyStateElement,
    Header, HeaderElement, Kbd, KbdElement, Link, LinkElement, LinkEvent, LinkUnderline, Meter,
    MeterElement, ProgressBar, ProgressBarElement, ProgressCircle, ProgressCircleElement, Skeleton,
    SkeletonElement, Spinner, SpinnerElement, TextVariant, Typography, TypographyElement,
};
pub use ui::forms::{
    Checkbox, CheckboxElement, CheckboxGroup, CheckboxGroupElement, Description,
    DescriptionElement, ErrorMessage, ErrorMessageElement, FieldError, FieldErrorElement, Fieldset,
    FieldsetElement, Form, FormElement, FormEvent, Input, InputElement, InputEvent, InputGroup,
    InputGroupElement, InputVariant, Label, LabelElement, Radio, RadioElement, RadioGroup,
    RadioGroupElement, SearchField, SearchFieldElement, SearchFieldEvent, SelectEvent, Switch,
    SwitchElement, TextArea, TextAreaElement, TextField, TextFieldElement, ToggleChangeEvent,
};
pub use ui::helpers::{HeroColor, HeroSize};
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

// Batch 2 constructors
pub fn badge<M>(label: impl IntoProp<SharedString, M>) -> BadgeElement {
    ui::display::badge().label(label)
}
pub fn badge_anchor() -> BadgeAnchorElement {
    ui::display::badge_anchor()
}
pub fn avatar<M>(name: impl IntoProp<SharedString, M>) -> AvatarElement {
    ui::display::avatar().name(name)
}
pub fn avatar_group() -> AvatarGroupElement {
    ui::display::avatar_group()
}
pub fn alert<M>(title: impl IntoProp<SharedString, M>) -> AlertElement {
    ui::display::alert().title(title)
}
pub fn close_button() -> CloseButtonElement {
    ui::display::close_button()
}
pub fn link<M>(label: impl IntoProp<SharedString, M>) -> LinkElement {
    ui::display::link().label(label)
}
pub fn kbd<M>(keys: impl IntoProp<SharedString, M>) -> KbdElement {
    ui::display::kbd().keys(keys)
}
pub fn skeleton() -> SkeletonElement {
    ui::display::skeleton()
}
pub fn spinner() -> SpinnerElement {
    ui::display::spinner()
}
pub fn empty_state<M>(title: impl IntoProp<SharedString, M>) -> EmptyStateElement {
    ui::display::empty_state().title(title)
}
pub fn typography<M>(content: impl IntoProp<SharedString, M>) -> TypographyElement {
    ui::display::typography().content(content)
}
pub fn header<M>(title: impl IntoProp<SharedString, M>) -> HeaderElement {
    ui::display::header().title(title)
}
pub fn progress_bar() -> ProgressBarElement {
    ui::display::progress_bar()
}
pub fn progress_circle() -> ProgressCircleElement {
    ui::display::progress_circle()
}
pub fn meter() -> MeterElement {
    ui::display::meter()
}

// Batch 3 constructors
pub fn label<M>(text: impl IntoProp<SharedString, M>) -> LabelElement {
    ui::forms::label().text(text)
}
pub fn description<M>(text: impl IntoProp<SharedString, M>) -> DescriptionElement {
    ui::forms::description().text(text)
}
pub fn error_message<M>(text: impl IntoProp<SharedString, M>) -> ErrorMessageElement {
    ui::forms::error_message().text(text)
}
pub fn field_error<M>(text: impl IntoProp<SharedString, M>) -> FieldErrorElement {
    ui::forms::field_error().text(text)
}
pub fn fieldset() -> FieldsetElement {
    ui::forms::fieldset()
}
pub fn form() -> FormElement {
    ui::forms::form()
}
pub fn input_field() -> InputElement {
    ui::forms::input()
}
pub fn text_area() -> TextAreaElement {
    ui::forms::text_area()
}
pub fn text_field() -> TextFieldElement {
    ui::forms::text_field()
}
pub fn input_group() -> InputGroupElement {
    ui::forms::input_group()
}
pub fn search_field() -> SearchFieldElement {
    ui::forms::search_field()
}
pub fn checkbox<M>(label: impl IntoProp<SharedString, M>) -> CheckboxElement {
    ui::forms::checkbox().label(label)
}
pub fn checkbox_group() -> CheckboxGroupElement {
    ui::forms::checkbox_group()
}
pub fn radio<M>(label: impl IntoProp<SharedString, M>) -> RadioElement {
    ui::forms::radio().label(label)
}
pub fn radio_group() -> RadioGroupElement {
    ui::forms::radio_group()
}
pub fn switch<M>(label: impl IntoProp<SharedString, M>) -> SwitchElement {
    ui::forms::switch().label(label)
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
