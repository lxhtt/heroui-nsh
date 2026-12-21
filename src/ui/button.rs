//! 1:1 port of `@heroui/styles` `button.css` (3.2.9) usable from both Rust and TSX.

use nsh_core::prelude::*;

use crate::motion::{DUR_PRESS, style_smooth};
use crate::theme::{HeroTheme, active_theme, with_alpha};

/// Visual variants matching official HeroUI v3 `Button`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Tertiary,
    Outline,
    Ghost,
    Danger,
    #[prop(rename = "danger-soft")]
    DangerSoft,
}

/// Sizes matching official HeroUI v3 `Button` (`sm` = 32px, `md` = 36px, `lg` = 40px).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ButtonSize {
    Sm,
    #[default]
    Md,
    Lg,
}

#[derive(Debug, Clone, Copy)]
struct ButtonColors {
    bg: Rgba,
    bg_hover: Rgba,
    bg_pressed: Rgba,
    fg: Rgba,
    border: Rgba,
    has_border: bool,
}

fn button_colors(theme: HeroTheme, variant: ButtonVariant) -> ButtonColors {
    let clear = with_alpha(theme.default, 0.0);
    match variant {
        ButtonVariant::Primary => ButtonColors {
            bg: theme.accent,
            bg_hover: theme.accent_hover,
            bg_pressed: theme.accent_hover,
            fg: theme.accent_foreground,
            border: clear,
            has_border: false,
        },
        ButtonVariant::Secondary => ButtonColors {
            bg: theme.default,
            bg_hover: theme.default_hover,
            bg_pressed: theme.default_hover,
            fg: theme.accent_soft_foreground,
            border: clear,
            has_border: false,
        },
        ButtonVariant::Tertiary => ButtonColors {
            bg: theme.default,
            bg_hover: theme.default_hover,
            bg_pressed: theme.default_hover,
            fg: theme.default_foreground,
            border: clear,
            has_border: false,
        },
        ButtonVariant::Outline => ButtonColors {
            bg: clear,
            bg_hover: with_alpha(theme.default, 0.60),
            bg_pressed: theme.default,
            fg: theme.default_foreground,
            border: theme.border,
            has_border: true,
        },
        ButtonVariant::Ghost => ButtonColors {
            bg: clear,
            bg_hover: theme.default,
            bg_pressed: theme.default,
            fg: theme.default_foreground,
            border: clear,
            has_border: false,
        },
        ButtonVariant::Danger => ButtonColors {
            bg: theme.danger,
            bg_hover: theme.danger_hover,
            bg_pressed: theme.danger_hover,
            fg: theme.danger_foreground,
            border: clear,
            has_border: false,
        },
        ButtonVariant::DangerSoft => ButtonColors {
            bg: theme.danger_soft,
            bg_hover: theme.danger_soft_hover,
            bg_pressed: theme.danger_soft_hover,
            fg: theme.danger_soft_foreground,
            border: clear,
            has_border: false,
        },
    }
}

/// Props of [`Button`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ButtonProps {
    /// Visible label text (optional when using `children`).
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Visual variant (`primary`, `secondary`, `tertiary`, `outline`, `ghost`, `danger`, `danger-soft`).
    #[prop(default)]
    pub variant: Prop<ButtonVariant>,
    /// Size (`sm`, `md`, `lg`).
    #[prop(default)]
    pub size: Prop<ButtonSize>,
    /// Square icon-only button.
    #[prop(default)]
    pub icon_only: Prop<bool>,
    /// Stretch to container width.
    #[prop(default)]
    pub full_width: Prop<bool>,
    /// Disable interaction and reduce opacity to `0.5`.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Pending/loading state (disables presses and dims).
    #[prop(default)]
    pub pending: Prop<bool>,
    /// Accessible name for icon-only buttons. Falls back to `label` when empty.
    #[prop(default)]
    pub aria_label: Prop<SharedString>,
    /// Optional child content rendered alongside the label.
    pub children: Prop<Children>,
}

/// Events emitted by [`Button`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ButtonEvent {
    Press,
}

/// HeroUI v3 `Button` — works identically in Rust (`heroui_nsh::button(...)`) and TSX (`<Button />`).
#[component]
pub fn Button(props: ButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let variant = props.variant;
    let size = props.size;
    let disabled = props.disabled;
    let pending = props.pending;
    let icon_only = props.icon_only;
    let full_width = props.full_width;
    let label = props.label;
    let aria_label = props.aria_label;

    let is_off = move || disabled.get() || pending.get();
    let colors = move || button_colors(active_theme(), variant.get());

    style_smooth(
        view()
            .role(AccessibilityRole::Button)
            .disabled(is_off)
            .h(move || match size.get() {
                ButtonSize::Sm => px(32.0),
                ButtonSize::Md => px(36.0),
                ButtonSize::Lg => px(40.0),
            })
            .w(move || {
                if full_width.get() {
                    Length::Definite(DefiniteLength::Fraction(Percentage(1.0)))
                } else if icon_only.get() {
                    Length::from(match size.get() {
                        ButtonSize::Sm => px(32.0),
                        ButtonSize::Md => px(36.0),
                        ButtonSize::Lg => px(40.0),
                    })
                } else {
                    auto()
                }
            })
            .px(move || {
                if icon_only.get() {
                    px(0.0)
                } else {
                    match size.get() {
                        ButtonSize::Sm => px(12.0),
                        ButtonSize::Md | ButtonSize::Lg => px(16.0),
                    }
                }
            })
            .flex_row()
            .items_center()
            .justify_center()
            .gap_2()
            .rounded(move || px(active_theme().radius_3xl()))
            .bg(move || colors().bg)
            .border(move || px(if colors().has_border { 1.0 } else { 0.0 }))
            .border_color(move || colors().border)
            .opacity(move || {
                if is_off() {
                    active_theme().disabled_opacity
                } else {
                    1.0
                }
            })
            .transition_all()
            .hover(move |s| s.bg(move || colors().bg_hover))
            .active(move |s| {
                let scale = match size.get() {
                    ButtonSize::Sm => 0.98,
                    ButtonSize::Md => 0.97,
                    ButtonSize::Lg => 0.96,
                };
                s.bg(move || colors().bg_pressed).scale(scale)
            })
            .focus_visible(|s| {
                s.outline(px(2.0))
                    .outline_offset(px(2.0))
                    .outline_color(move || active_theme().focus)
            })
            .cursor_pointer()
            .label(move || {
                let accessible = aria_label.get();
                if accessible.is_empty() {
                    label.get()
                } else {
                    accessible
                }
            })
            .on_press(move || cx.emit(ButtonEvent::Press))
            .child(dynamic(move || {
                let txt = label.get();
                if txt.is_empty() || icon_only.get() {
                    None
                } else {
                    let text_size = match size.get() {
                        ButtonSize::Lg => 16.0,
                        ButtonSize::Sm | ButtonSize::Md => 14.0,
                    };
                    Some(
                        text(txt)
                            .text_size(px(text_size))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(move || colors().fg)
                            .into_element(),
                    )
                }
            }))
            .child(props.children),
        DUR_PRESS,
    )
}
