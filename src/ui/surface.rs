//! 1:1 port of `@heroui/styles` `surface.css` and `separator.css` (3.2.9).

use nsh_core::prelude::*;

use crate::theme::{active_theme, with_alpha};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SurfaceVariant {
    Transparent,
    #[default]
    Default,
    Secondary,
    Tertiary,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct SurfaceProps {
    #[prop(default)]
    pub variant: Prop<SurfaceVariant>,
    pub children: Prop<Children>,
}

#[component]
pub fn Surface(props: SurfaceProps) -> impl IntoElement {
    let variant = props.variant;
    let tier = match variant.get_untracked() {
        SurfaceVariant::Transparent => 0,
        SurfaceVariant::Default => 1,
        SurfaceVariant::Secondary => 2,
        SurfaceVariant::Tertiary => 3,
    };
    provide_context(crate::ui::composition::SurfaceContext { tier });
    view()
        .p_4()
        .rounded(move || px(active_theme().radius_2xl()))
        .bg(move || {
            let t = active_theme();
            match variant.get() {
                SurfaceVariant::Transparent => with_alpha(t.surface, 0.0),
                SurfaceVariant::Default => t.surface,
                SurfaceVariant::Secondary => t.surface_secondary,
                SurfaceVariant::Tertiary => t.surface_tertiary,
            }
        })
        .text_color(move || active_theme().surface_foreground)
        .child(props.children)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SeparatorOrientation {
    #[default]
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SeparatorVariant {
    #[default]
    Default,
    Secondary,
    Tertiary,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct SeparatorProps {
    #[prop(default)]
    pub orientation: Prop<SeparatorOrientation>,
    #[prop(default)]
    pub variant: Prop<SeparatorVariant>,
}

#[component]
pub fn Separator(props: SeparatorProps) -> impl IntoElement {
    let orientation = props.orientation;
    let variant = props.variant;
    view()
        .bg(move || {
            let t = active_theme();
            match variant.get() {
                SeparatorVariant::Default => t.separator,
                SeparatorVariant::Secondary => t.separator_secondary,
                SeparatorVariant::Tertiary => t.separator_tertiary,
            }
        })
        .h(move || match orientation.get() {
            SeparatorOrientation::Horizontal => Length::from(px(1.0)),
            SeparatorOrientation::Vertical => {
                Length::Definite(DefiniteLength::Fraction(Percentage(1.0)))
            }
        })
        .w(move || match orientation.get() {
            SeparatorOrientation::Horizontal => {
                Length::Definite(DefiniteLength::Fraction(Percentage(1.0)))
            }
            SeparatorOrientation::Vertical => Length::from(px(1.0)),
        })
}
