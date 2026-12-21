//! Shared NSH Context structs mirroring HeroUI v3's **Composition** architecture
//! (`packages/react/src/components/*`).
//!
//! Compound components (`Root` / `Trigger` / `Content` / `Item` / `Label` / `Description` /
//! `FieldError` / `Indicator`) exchange state through these contexts without prop-drilling.

use nsh_core::prelude::*;

use crate::ui::helpers::HeroSize;

/// Shared context propagated by `Surface` / `Card` so nested inputs, fields, and separators
/// automatically adapt to `on-surface` styling (`data-surface` equivalent).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SurfaceContext {
    /// `0` = transparent, `1` = default, `2` = secondary, `3` = tertiary.
    pub tier: u8,
}

/// Shared context propagated by `TextField`, `NumberField`, `SearchField`, `DateField`,
/// `TimeField`, `ComboBox`, `Select`, `ColorField`, and `Fieldset` so nested `Label`,
/// `Input`, `Description`, and `FieldError` stay synchronized.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FieldContext {
    pub disabled: Signal<bool>,
    pub invalid: Signal<bool>,
    pub required: Signal<bool>,
    pub read_only: Signal<bool>,
    pub on_surface: bool,
}

/// Read the nearest enclosing [`FieldContext`], if any.
pub fn use_field_context() -> Option<FieldContext> {
    nsh_core::element::reactive::use_context::<FieldContext>()
}

/// Read whether the current subtree sits inside a `Surface` / `Card`.
pub fn in_surface() -> bool {
    nsh_core::element::reactive::use_context::<SurfaceContext>().is_some_and(|c| c.tier > 0)
}

/// Read the nearest enclosing [`SurfaceContext`], if any.
pub fn use_surface_context() -> Option<SurfaceContext> {
    nsh_core::element::reactive::use_context::<SurfaceContext>()
}

/// Separator configuration shared by a Breadcrumbs root and its items.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BreadcrumbsContext {
    pub separator: SharedString,
}
/// Shared context propagated by `ButtonGroup` to style connected child buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ButtonGroupContext {
    pub size: HeroSize,
    pub disabled: bool,
    pub full_width: bool,
    pub vertical: bool,
}

/// Shared context propagated by `ToggleButtonGroup`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToggleGroupContext {
    pub disabled: bool,
    pub multiple: bool,
}

/// Shared context propagated by `Disclosure` / `AccordionItem`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DisclosureContext {
    pub expanded: Signal<bool>,
    pub disabled: Signal<bool>,
}

/// Shared context propagated by `Tabs`.
#[derive(Debug, Clone, PartialEq)]
pub struct TabsContext {
    pub selected: Signal<SharedString>,
    pub disabled: bool,
    pub orientation_vertical: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn context_structs_copy_and_eq() {
        let s = SurfaceContext { tier: 2 };
        let s2 = s;
        assert_eq!(s, s2);
        let bg = ButtonGroupContext {
            size: HeroSize::Md,
            disabled: false,
            full_width: false,
            vertical: false,
        };
        assert_eq!(bg.size, HeroSize::Md);
    }
}
