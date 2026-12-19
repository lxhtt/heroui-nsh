//! 1:1 port of `@heroui/styles` `chip.css` (3.2.9) usable from both Rust and TSX.

use nsh_core::prelude::*;

use crate::theme::{active_theme, with_alpha};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ChipColor {
    #[default]
    Default,
    Accent,
    Success,
    Warning,
    Danger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ChipVariant {
    Primary,
    #[default]
    Secondary,
    Tertiary,
    Soft,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ChipSize {
    Sm,
    #[default]
    Md,
    Lg,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChipProps {
    #[prop(default)]
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub color: Prop<ChipColor>,
    #[prop(default)]
    pub variant: Prop<ChipVariant>,
    #[prop(default)]
    pub size: Prop<ChipSize>,
    pub children: Prop<Children>,
}

fn chip_colors(variant: ChipVariant, color: ChipColor) -> (Rgba, Rgba) {
    let t = active_theme();
    match (variant, color) {
        (ChipVariant::Primary, ChipColor::Accent) => (t.accent, t.accent_foreground),
        (ChipVariant::Primary, ChipColor::Success) => (t.success, t.success_foreground),
        (ChipVariant::Primary, ChipColor::Warning) => (t.warning, t.warning_foreground),
        (ChipVariant::Primary, ChipColor::Danger) => (t.danger, t.danger_foreground),
        (ChipVariant::Soft, ChipColor::Accent) => (t.accent_soft, t.accent_soft_foreground),
        (ChipVariant::Soft, ChipColor::Success) => (t.success_soft, t.success_soft_foreground),
        (ChipVariant::Soft, ChipColor::Warning) => (t.warning_soft, t.warning_soft_foreground),
        (ChipVariant::Soft, ChipColor::Danger) => (t.danger_soft, t.danger_soft_foreground),
        (ChipVariant::Soft, ChipColor::Default) => (t.default_soft, t.default_soft_foreground),
        (ChipVariant::Tertiary, c) => (
            with_alpha(t.default, 0.0),
            match c {
                ChipColor::Accent => t.accent_soft_foreground,
                ChipColor::Success => t.success_soft_foreground,
                ChipColor::Warning => t.warning_soft_foreground,
                ChipColor::Danger => t.danger_soft_foreground,
                ChipColor::Default => t.default_foreground,
            },
        ),
        (_, c) => (
            t.default,
            match c {
                ChipColor::Accent => t.accent_soft_foreground,
                ChipColor::Success => t.success_soft_foreground,
                ChipColor::Warning => t.warning_soft_foreground,
                ChipColor::Danger => t.danger_soft_foreground,
                ChipColor::Default => t.default_foreground,
            },
        ),
    }
}

/// HeroUI v3 `Chip` — works identically in Rust and TSX.
#[component]
pub fn Chip(props: ChipProps) -> impl IntoElement {
    let label = props.label;
    let color = props.color;
    let variant = props.variant;
    let size = props.size;

    view()
        .self_start()
        .flex_shrink_0()
        .flex_row()
        .items_center()
        .gap(px(2.0))
        .px(move || match size.get() {
            ChipSize::Sm => px(6.0),
            ChipSize::Md => px(8.0),
            ChipSize::Lg => px(12.0),
        })
        .py(move || match size.get() {
            ChipSize::Sm => px(1.0),
            ChipSize::Md => px(2.0),
            ChipSize::Lg => px(4.0),
        })
        .rounded(move || px(active_theme().radius_2xl()))
        .bg(move || chip_colors(variant.get(), color.get()).0)
        .child(
            text(move || label.get())
                .text_size(move || match size.get() {
                    ChipSize::Lg => px(14.0),
                    ChipSize::Sm | ChipSize::Md => px(12.0),
                })
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || chip_colors(variant.get(), color.get()).1),
        )
        .child(props.children)
}
