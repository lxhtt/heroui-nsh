//! 1:1 port of `@heroui/styles` `card.css` (3.2.9) usable from both Rust and TSX.

use nsh_core::prelude::*;

use crate::theme::{active_theme, with_alpha};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CardVariant {
    Transparent,
    #[default]
    Default,
    Secondary,
    Tertiary,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardProps {
    #[prop(default)]
    pub variant: Prop<CardVariant>,
    pub children: Prop<Children>,
}

/// HeroUI v3 `Card` container (`p-4`, `gap-3`, `rounded: min(32px, radius-3xl)`).
#[component]
pub fn Card(props: CardProps) -> impl IntoElement {
    let variant = props.variant;
    let tier = match variant.get_untracked() {
        CardVariant::Transparent => 0,
        CardVariant::Default => 1,
        CardVariant::Secondary => 2,
        CardVariant::Tertiary => 3,
    };
    provide_context(crate::ui::composition::SurfaceContext { tier });
    view()
        .flex_col()
        .gap_3()
        .p_4()
        .rounded(move || px(active_theme().radius_3xl().min(32.0)))
        .bg(move || {
            let t = active_theme();
            match variant.get() {
                CardVariant::Transparent => with_alpha(t.surface, 0.0),
                CardVariant::Default => t.surface,
                CardVariant::Secondary => t.surface_secondary,
                CardVariant::Tertiary => t.surface_tertiary,
            }
        })
        // Official card.css: default uses shadow-surface (no heavy border); secondary/tertiary/transparent are flat shadow-none.
        .when(variant.get() == CardVariant::Default, |v| {
            crate::styles::apply_shadow(v, crate::styles::ShadowTier::Surface, active_theme().mode)
        })
        .text_color(move || active_theme().surface_foreground)
        .child(props.children)
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardSlotProps {
    pub children: Prop<Children>,
}

#[component]
pub fn CardHeader(props: CardSlotProps) -> impl IntoElement {
    view().flex_col().gap(px(2.0)).child(props.children)
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardTextProps {
    #[prop(default)]
    pub text: Prop<SharedString>,
    pub children: Prop<Children>,
}

#[component]
pub fn CardTitle(props: CardTextProps) -> impl IntoElement {
    let label = props.text;
    view()
        .child(
            text(move || label.get())
                .text_size(px(14.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || active_theme().foreground),
        )
        .child(props.children)
}

#[component]
pub fn CardDescription(props: CardTextProps) -> impl IntoElement {
    let label = props.text;
    view()
        .child(
            text(move || label.get())
                .text_size(px(14.0))
                .text_color(move || active_theme().muted),
        )
        .child(props.children)
}

#[component]
pub fn CardContent(props: CardSlotProps) -> impl IntoElement {
    view().flex_1().flex_col().gap_1().child(props.children)
}

#[component]
pub fn CardFooter(props: CardSlotProps) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .gap_2()
        .child(props.children)
}
