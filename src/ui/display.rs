//! Batch 2: 1:1 ports of display, feedback, and basic action components from `@heroui/styles` 3.2.9:
//! `badge`, `avatar`, `avatar-group`, `alert`, `close-button`, `link`, `kbd`, `skeleton`,
//! `spinner`, `empty-state`, `typography`, `header`, `progress-bar`, `progress-circle`, `meter`.

use nsh_core::prelude::*;

use crate::motion::{indeterminate_sweep, shimmer_sweep};
use crate::theme::{HeroThemeMode, active_theme, with_alpha};
use crate::ui::helpers::{
    HeroColor, HeroSize, clear, icon_x, inline_svg, pct, rgba_hex, ring_svg, soft_colors, soft_fg,
    solid_colors,
};

// ---------------------------------------------------------------------------
// Badge (badge.css)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BadgeVariant {
    #[default]
    Primary,
    Secondary,
    Soft,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BadgePlacement {
    #[default]
    #[prop(rename = "top-right")]
    TopRight,
    #[prop(rename = "top-left")]
    TopLeft,
    #[prop(rename = "bottom-right")]
    BottomRight,
    #[prop(rename = "bottom-left")]
    BottomLeft,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct BadgeProps {
    #[prop(default)]
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub color: Prop<HeroColor>,
    #[prop(default)]
    pub variant: Prop<BadgeVariant>,
    #[prop(default)]
    pub size: Prop<HeroSize>,
    #[prop(default)]
    pub placement: Prop<BadgePlacement>,
    #[prop(default)]
    pub min_width: Prop<f32>,
    #[prop(default)]
    pub emphasized: Prop<bool>,
    pub children: Prop<Children>,
}

#[derive(Clone, Copy)]
struct BadgeAnchorContext;

#[derive(Clone, Copy)]
struct BadgeLabelContext {
    color: Prop<HeroColor>,
    variant: Prop<BadgeVariant>,
    size: Prop<HeroSize>,
    emphasized: Prop<bool>,
}

fn badge_colors(color: HeroColor, variant: BadgeVariant) -> (Rgba, Rgba) {
    let t = active_theme();
    match variant {
        BadgeVariant::Primary => solid_colors(t, color),
        BadgeVariant::Soft => soft_colors(t, color),
        BadgeVariant::Secondary => (t.default, soft_fg(t, color)),
    }
}

#[component]
pub fn Badge(props: BadgeProps) -> impl IntoElement {
    let label = props.label;
    let color = props.color;
    let variant = props.variant;
    let size = props.size;

    provide_context(BadgeLabelContext {
        color,
        variant,
        size,
        emphasized: props.emphasized,
    });
    let colors = move || badge_colors(color.get(), variant.get());

    let dimension = move || match size.get() {
        HeroSize::Sm => 16.0_f32,
        HeroSize::Md => 28.0,
        HeroSize::Lg => 32.0,
    };
    let placement = props.placement;
    let root = view().self_start().flex_shrink_0();
    let root = if use_context::<BadgeAnchorContext>().is_some() {
        let left = move || {
            matches!(
                placement.get(),
                BadgePlacement::TopLeft | BadgePlacement::BottomLeft
            )
        };
        let top = move || {
            matches!(
                placement.get(),
                BadgePlacement::TopLeft | BadgePlacement::TopRight
            )
        };
        let edge = |active| if active { px(0.0).into() } else { Length::Auto };
        root.absolute()
            .left(move || edge(left()))
            .right(move || edge(!left()))
            .top(move || edge(top()))
            .bottom(move || edge(!top()))
            .translate_x(move || relative(if left() { -0.25 } else { 0.25 }))
            .translate_y(move || relative(if top() { -0.25 } else { 0.25 }))
    } else {
        root
    };

    root.flex_row()
        .items_center()
        .justify_center()
        .gap(px(2.0))
        .min_h(move || px(dimension()))
        .min_w(move || px(dimension().max(props.min_width.get())))
        .rounded(move || {
            let t = active_theme();
            match size.get() {
                HeroSize::Sm => px(t.radius_xl()),
                HeroSize::Md => px(t.radius_3xl()),
                HeroSize::Lg => px(t.radius_2xl()),
            }
        })
        .bg(move || colors().0)
        .border(px(1.0))
        .border_color(move || active_theme().background)
        .child(dynamic(move || {
            let label = label.get();
            (!label.is_empty()).then(|| badge_label().text(label))
        }))
        .child(props.children)
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct BadgeLabelProps {
    #[prop(default)]
    pub text: Prop<SharedString>,
    pub children: Prop<Children>,
}

#[component]
pub fn BadgeLabel(props: BadgeLabelProps) -> impl IntoElement {
    let badge = use_context::<BadgeLabelContext>();
    let size = move || badge.map_or(HeroSize::Md, |ctx| ctx.size.get());
    view()
        .px(px(2.0))
        .child(dynamic(move || {
            let label = props.text.get();
            (!label.is_empty()).then(|| {
                text(label)
                    .text_size(move || {
                        px(match size() {
                            HeroSize::Sm => 10.0,
                            HeroSize::Md => 12.0,
                            HeroSize::Lg => 14.0,
                        })
                    })
                    .line_height(move || {
                        px(match size() {
                            HeroSize::Sm => 13.4,
                            HeroSize::Md => 16.08,
                            HeroSize::Lg => 20.02,
                        })
                    })
                    .font_weight(if badge.is_some_and(|ctx| ctx.emphasized.get()) {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .text_color(move || {
                        badge.map_or_else(
                            || active_theme().foreground,
                            |ctx| badge_colors(ctx.color.get(), ctx.variant.get()).1,
                        )
                    })
            })
        }))
        .child(props.children)
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct BadgeAnchorProps {
    pub children: Prop<Children>,
}

#[component]
pub fn BadgeAnchor(props: BadgeAnchorProps) -> impl IntoElement {
    provide_context(BadgeAnchorContext);
    view()
        .relative()
        .flex_shrink_0()
        .flex_row()
        .child(props.children)
}

// ---------------------------------------------------------------------------
// Avatar & AvatarGroup (avatar.css, avatar-group.css)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AvatarVariant {
    #[default]
    Default,
    Soft,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct AvatarProps {
    #[prop(default)]
    pub name: Prop<SharedString>,
    #[prop(default)]
    pub src: Prop<SharedString>,
    #[prop(default)]
    pub color: Prop<HeroColor>,
    #[prop(default)]
    pub variant: Prop<AvatarVariant>,
    #[prop(default)]
    pub size: Prop<HeroSize>,
    pub children: Prop<Children>,
}

fn avatar_initials(name: &str) -> String {
    let parts: Vec<&str> = name.split_whitespace().collect();
    if parts.is_empty() {
        return "?".into();
    }
    if parts.len() == 1 {
        return parts[0].chars().take(2).collect::<String>().to_uppercase();
    }
    format!(
        "{}{}",
        parts[0].chars().next().unwrap_or('?'),
        parts[parts.len() - 1].chars().next().unwrap_or(' ')
    )
    .trim()
    .to_uppercase()
}

#[component]
pub fn Avatar(props: AvatarProps) -> impl IntoElement {
    let name = props.name;
    let src = props.src;
    let color = props.color;
    let variant = props.variant;
    let size = props.size;

    let dim = move || match size.get() {
        HeroSize::Sm => 32.0,
        HeroSize::Md => 40.0,
        HeroSize::Lg => 48.0,
    };

    let colors = move || {
        let t = active_theme();
        match variant.get() {
            AvatarVariant::Soft => soft_colors(t, color.get()),
            AvatarVariant::Default => (t.default, soft_fg(t, color.get())),
        }
    };

    view()
        .relative()
        .overflow_hidden()
        .items_center()
        .justify_center()
        .w(move || px(dim()))
        .h(move || px(dim()))
        .rounded(move || {
            let t = active_theme();
            match size.get() {
                HeroSize::Sm => px(t.radius_2xl()),
                HeroSize::Md | HeroSize::Lg => px(t.radius_3xl()),
            }
        })
        .bg(move || colors().0)
        .child(dynamic(move || {
            let url = src.get();
            if !url.is_empty() {
                Some(
                    image(url.to_string())
                        .w(pct(1.0))
                        .h(pct(1.0))
                        .into_element(),
                )
            } else {
                Some(
                    text(avatar_initials(&name.get()))
                        .text_size(move || match size.get() {
                            HeroSize::Sm => px(12.0),
                            HeroSize::Md => px(14.0),
                            HeroSize::Lg => px(16.0),
                        })
                        .text_color(move || colors().1)
                        .into_element(),
                )
            }
        }))
        .child(props.children)
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct AvatarGroupProps {
    #[prop(default)]
    pub grid: Prop<bool>,
    #[prop(default)]
    pub max_count: Prop<u32>,
    #[prop(default)]
    pub total: Prop<u32>,
    pub children: Prop<Children>,
}

#[component]
pub fn AvatarGroup(props: AvatarGroupProps) -> impl IntoElement {
    let grid = props.grid;
    let total = props.total;
    let max_count = props.max_count;
    view()
        .flex_row()
        .items_center()
        .gap(move || if grid.get() { px(12.0) } else { px(4.0) })
        .child(props.children)
        .child(dynamic(move || {
            let max = max_count.get();
            let tot = total.get();
            if max > 0 && tot > max {
                let extra = tot - max;
                Some(
                    view()
                        .w(px(36.0))
                        .h(px(36.0))
                        .items_center()
                        .justify_center()
                        .rounded(move || px(active_theme().radius_3xl()))
                        .bg(move || active_theme().default)
                        .border(px(2.0))
                        .border_color(move || active_theme().background)
                        .child(
                            text(format!("+{extra}"))
                                .text_size(px(12.0))
                                .text_color(move || active_theme().foreground),
                        )
                        .into_element(),
                )
            } else {
                None
            }
        }))
}

// ---------------------------------------------------------------------------
// Alert (alert.css)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AlertStatus {
    #[default]
    Default,
    Accent,
    Success,
    Warning,
    Danger,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertProps {
    #[prop(default)]
    pub status: Prop<AlertStatus>,
    #[prop(default)]
    pub title: Prop<SharedString>,
    #[prop(default)]
    pub description: Prop<SharedString>,
    pub children: Prop<Children>,
}

fn alert_accent(status: AlertStatus) -> Rgba {
    let t = active_theme();
    match status {
        AlertStatus::Default => t.foreground,
        AlertStatus::Accent => t.accent_soft_foreground,
        AlertStatus::Success => t.success_soft_foreground,
        AlertStatus::Warning => t.warning_soft_foreground,
        AlertStatus::Danger => t.danger_soft_foreground,
    }
}

#[component]
pub fn Alert(props: AlertProps) -> impl IntoElement {
    let status = props.status;
    let title = props.title;
    let desc = props.description;

    // Official alert.css: bg-surface + shadow-surface, no colored border, gap-4, min(32px, radius-3xl),
    // indicator & title use `*-soft-foreground` (or `foreground` for default), description uses `muted`.
    crate::styles::apply_shadow(
        view()
            .flex_row()
            .items_start()
            .gap_4()
            .px_4()
            .py_3()
            .rounded(move || px(active_theme().radius_3xl().min(32.0)))
            .bg(move || active_theme().surface),
        crate::styles::ShadowTier::Surface,
        active_theme().mode,
    )
    .child(
        view()
            .p(px(4.0))
            .items_center()
            .justify_center()
            .child(dynamic(move || {
                let color = rgba_hex(alert_accent(status.get()));
                let markup = format!(
                    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="{color}" stroke-width="2" stroke-linecap="round"><circle cx="12" cy="12" r="10"/><path d="M12 8v4M12 16h.01"/></svg>"#
                );
                Some(inline_svg(markup, 16.0).into_element())
            })),
    )
    .child(
        view()
            .flex_1()
            .flex_col()
            .gap(px(2.0))
            .child(dynamic(move || {
                let s = title.get();
                if s.is_empty() {
                    None
                } else {
                    Some(
                        text(s)
                            .text_size(px(14.0))
                            .line_height(px(22.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(move || alert_accent(status.get()))
                            .into_element(),
                    )
                }
            }))
            .child(dynamic(move || {
                let s = desc.get();
                if s.is_empty() {
                    None
                } else {
                    Some(
                        text(s)
                            .text_size(px(14.0))
                            .text_color(move || active_theme().muted)
                            .into_element(),
                    )
                }
            }))
            .child(props.children),
    )
}

// ---------------------------------------------------------------------------
// CloseButton (close-button.css)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Props)]
pub struct CloseButtonProps {
    #[prop(default = SharedString::from("Close"))]
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub disabled: Prop<bool>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum CloseButtonEvent {
    Press,
}

#[component]
pub fn CloseButton(props: CloseButtonProps, cx: Scope<CloseButtonEvent>) -> impl IntoElement {
    let disabled = props.disabled;
    let label = props.label;
    crate::styles::apply_focus_ring(
        view()
            .role(AccessibilityRole::Button)
            .label(move || label.get())
            .disabled(move || disabled.get())
            .w(px(28.0))
            .h(px(28.0))
            .items_center()
            .justify_center()
            .rounded(px(999.0))
            .bg(move || active_theme().default_soft)
            .hover(|s| s.bg(move || active_theme().default))
            .active(|s| s.scale(0.95))
            .transition_all()
            .duration(150.0)
            .cursor_pointer()
            .opacity(move || {
                if disabled.get() {
                    active_theme().disabled_opacity
                } else {
                    1.0
                }
            })
            .on_press(move || cx.emit(CloseButtonEvent::Press))
            .child(dynamic(move || {
                Some(icon_x(active_theme().muted, 14.0).into_element())
            })),
    )
}

// ---------------------------------------------------------------------------
// Link (link.css)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LinkUnderline {
    #[default]
    Hover,
    Always,
    None,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct LinkProps {
    #[prop(default)]
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub href: Prop<SharedString>,
    #[prop(default)]
    pub underline: Prop<LinkUnderline>,
    #[prop(default)]
    pub disabled: Prop<bool>,
    pub children: Prop<Children>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum LinkEvent {
    Press,
}

#[component]
pub fn Link(props: LinkProps, cx: Scope<LinkEvent>) -> impl IntoElement {
    let label = props.label;
    let href = props.href;
    let disabled = props.disabled;
    let underline = props.underline;

    crate::styles::apply_focus_ring(
        view()
            .role(AccessibilityRole::Link)
            .disabled(move || disabled.get())
            .flex_row()
            .items_center()
            .gap_1()
            .rounded(px(4.0))
            .cursor_pointer()
            .transition_colors()
            .duration(100.0)
            .opacity(move || {
                if disabled.get() {
                    active_theme().disabled_opacity
                } else {
                    1.0
                }
            })
            .hover(|s| s.opacity(0.75))
            .on_press(move || {
                let url = href.get();
                if !url.is_empty() {
                    let target = url.to_string();
                    spawn(async move {
                        let _ = open_url(target).await;
                    });
                }
                cx.emit(LinkEvent::Press);
            })
            .child(
                text(move || label.get())
                    .text_size(px(14.0))
                    .text_color(move || active_theme().link),
            )
            .child(dynamic(move || {
                if underline.get() == LinkUnderline::Always {
                    Some(
                        view()
                            .w(px(4.0))
                            .h(px(4.0))
                            .rounded(px(2.0))
                            .bg(move || active_theme().link)
                            .into_element(),
                    )
                } else {
                    None
                }
            }))
            .child(props.children),
    )
}

// ---------------------------------------------------------------------------
// Kbd (kbd.css)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Props)]
pub struct KbdProps {
    #[prop(default)]
    pub keys: Prop<SharedString>,
    pub children: Prop<Children>,
}

#[component]
pub fn Kbd(props: KbdProps) -> impl IntoElement {
    let keys = props.keys;
    view()
        .flex_row()
        .items_center()
        .gap(px(2.0))
        .px_2()
        .h(px(24.0))
        .rounded(move || px(active_theme().radius_lg()))
        .bg(move || active_theme().default)
        .child(
            text(move || keys.get())
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || active_theme().muted),
        )
        .child(props.children)
}

// ---------------------------------------------------------------------------
// Skeleton (skeleton.css)
// ---------------------------------------------------------------------------

/// Animation mode matching official HeroUI v3 `skeleton.css` (`.skeleton--shimmer`, `.skeleton--pulse`, `.skeleton--none`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SkeletonAnimationType {
    #[default]
    Shimmer,
    Pulse,
    None,
}

#[derive(Clone, Copy)]
struct SkeletonParentShimmer;

#[derive(Debug, Clone, PartialEq, Props)]
pub struct SkeletonProps {
    #[prop(default = 16.0)]
    pub height: Prop<f32>,
    #[prop(default = 0.0)]
    pub width: Prop<f32>,
    #[prop(default = true)]
    pub loaded: Prop<bool>,
    #[prop(default)]
    pub animation_type: Prop<SkeletonAnimationType>,
    pub children: Prop<Children>,
}

#[component]
pub fn Skeleton(props: SkeletonProps) -> impl IntoElement {
    let height = props.height;
    let width = props.width;
    let loaded = props.loaded;
    let animation_type = props.animation_type;

    let has_children = !props.children.get_untracked().is_empty();
    let in_parent = use_context::<SkeletonParentShimmer>().is_some();
    let track_width = signal(220.0_f32);

    if has_children {
        provide_context(SkeletonParentShimmer);
    }

    let shimmer_layer = move |is_parent_overlay: bool| {
        let w = track_width.get();
        let rtl = nsh_core::element::locale().right_to_left();
        let band_w = (w * 0.55).max(88.0);
        let t = active_theme();
        let peak = if t.mode == HeroThemeMode::Dark {
            Rgba {
                r: 1.0,
                g: 1.0,
                b: 1.0,
                a: if is_parent_overlay { 0.14 } else { 0.18 },
            }
        } else if is_parent_overlay {
            Rgba {
                r: 1.0,
                g: 1.0,
                b: 1.0,
                a: 0.62,
            }
        } else {
            Rgba {
                r: 1.0,
                g: 1.0,
                b: 1.0,
                a: 0.68,
            }
        };
        let edge = with_alpha(peak, 0.0);
        shimmer_sweep(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .left(px(0.0))
                .w(px(band_w))
                .flex_row()
                .pointer_events(PointerEvents::None)
                .child(
                    view()
                        .flex_1()
                        .h(pct(1.0))
                        .bg_linear_to_r()
                        .gradient_from(AdaptiveColor::from(edge))
                        .gradient_to(AdaptiveColor::from(peak)),
                )
                .child(
                    view()
                        .flex_1()
                        .h(pct(1.0))
                        .bg_linear_to_r()
                        .gradient_from(AdaptiveColor::from(peak))
                        .gradient_to(AdaptiveColor::from(edge)),
                ),
            w,
            rtl,
        )
    };

    view()
        .relative()
        .overflow_hidden()
        .pointer_events(move || {
            if loaded.get() {
                PointerEvents::Auto
            } else {
                PointerEvents::None
            }
        })
        .rounded(move || px(active_theme().radius_sm()))
        .h(move || {
            if loaded.get() || has_children {
                auto()
            } else {
                Length::from(px(height.get()))
            }
        })
        .w(move || {
            let w = width.get();
            if w > 0.0 {
                Length::from(px(w))
            } else {
                pct(1.0)
            }
        })
        .bg(move || {
            if loaded.get() || has_children {
                clear()
            } else {
                with_alpha(active_theme().surface_tertiary, 0.70)
            }
        })
        .on_layout(move |frame: &Bounds<Points>| {
            let w = frame.size.width.0;
            if w > 1.0 && (w - track_width.get_untracked()).abs() > 8.0 {
                track_width.set(w);
            }
        })
        .child(props.children)
        .child(dynamic(move || {
            if loaded.get() || in_parent {
                return None;
            }
            match animation_type.get() {
                SkeletonAnimationType::None => None,
                SkeletonAnimationType::Pulse => Some(
                    view()
                        .absolute()
                        .inset_0()
                        .bg(move || with_alpha(active_theme().default, 0.45))
                        .animate_pulse()
                        .into_element(),
                ),
                SkeletonAnimationType::Shimmer => Some(shimmer_layer(has_children).into_element()),
            }
        }))
}

// ---------------------------------------------------------------------------
// Spinner (spinner.css)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Props)]
pub struct SpinnerProps {
    #[prop(default)]
    pub size: Prop<HeroSize>,
    #[prop(default = HeroColor::Accent)]
    pub color: Prop<HeroColor>,
    #[prop(default)]
    pub label: Prop<SharedString>,
}

#[component]
pub fn Spinner(props: SpinnerProps) -> impl IntoElement {
    let size = props.size;
    let color = props.color;
    let label = props.label;

    let dim = move || match size.get() {
        HeroSize::Sm => 16.0,
        HeroSize::Md => 24.0,
        HeroSize::Lg => 32.0,
    };

    view()
        .flex_col()
        .items_center()
        .gap_2()
        .child(dynamic(move || {
            let t = active_theme();
            let fg = solid_colors(t, color.get()).0;
            let track = with_alpha(fg, 0.2);
            let s: f32 = dim();
            let stroke = (s / 8.0).max(2.0);
            Some(
                inline_svg(ring_svg(s, stroke, track, fg, 0.28), s)
                    .animate_spin()
                    .into_element(),
            )
        }))
        .child(dynamic(move || {
            let l = label.get();
            if l.is_empty() {
                None
            } else {
                Some(
                    text(l)
                        .text_size(px(12.0))
                        .text_color(move || active_theme().muted)
                        .into_element(),
                )
            }
        }))
}

// ---------------------------------------------------------------------------
// EmptyState (empty-state.css)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Props)]
pub struct EmptyStateProps {
    #[prop(default)]
    pub title: Prop<SharedString>,
    #[prop(default)]
    pub description: Prop<SharedString>,
    pub children: Prop<Children>,
}

#[component]
pub fn EmptyState(props: EmptyStateProps) -> impl IntoElement {
    let title = props.title;
    let desc = props.description;

    view()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_2()
        .p_6()
        .rounded(move || px(active_theme().radius_2xl()))
        .bg(move || active_theme().surface_secondary)
        .child(dynamic(move || {
            let s = title.get();
            if s.is_empty() {
                None
            } else {
                Some(
                    text(s)
                        .text_size(px(15.0))
                        .text_color(move || active_theme().foreground)
                        .into_element(),
                )
            }
        }))
        .child(dynamic(move || {
            let s = desc.get();
            if s.is_empty() {
                None
            } else {
                Some(
                    text(s)
                        .text_size(px(13.0))
                        .text_color(move || active_theme().muted)
                        .into_element(),
                )
            }
        }))
        .child(props.children)
}

// ---------------------------------------------------------------------------
// Typography & Header (typography.css, header.css)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TextVariant {
    Display,
    Title,
    Subtitle,
    #[default]
    Body,
    Caption,
    Muted,
    Code,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct TypographyProps {
    #[prop(default)]
    pub content: Prop<SharedString>,
    #[prop(default)]
    pub variant: Prop<TextVariant>,
}

#[component]
pub fn Typography(props: TypographyProps) -> impl IntoElement {
    let content = props.content;
    let variant = props.variant;

    text(move || content.get())
        .text_size(move || match variant.get() {
            TextVariant::Display => px(32.0),
            TextVariant::Title => px(22.0),
            TextVariant::Subtitle => px(16.0),
            TextVariant::Body => px(14.0),
            TextVariant::Caption | TextVariant::Muted => px(12.0),
            TextVariant::Code => px(13.0),
        })
        .text_color(move || {
            let t = active_theme();
            match variant.get() {
                TextVariant::Muted | TextVariant::Caption => t.muted,
                _ => t.foreground,
            }
        })
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct HeaderProps {
    #[prop(default)]
    pub title: Prop<SharedString>,
    pub children: Prop<Children>,
}

#[component]
pub fn Header(props: HeaderProps) -> impl IntoElement {
    let title = props.title;
    view()
        .flex_row()
        .items_center()
        .justify_between()
        .px_2()
        .py_1()
        .child(
            text(move || title.get())
                .text_size(px(12.0))
                .text_color(move || active_theme().muted),
        )
        .child(props.children)
}

// ---------------------------------------------------------------------------
// ProgressBar, ProgressCircle, Meter (progress-bar.css, progress-circle.css, meter.css)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ProgressBarProps {
    #[prop(default = 0.0)]
    pub value: Prop<f32>,
    #[prop(default = 100.0)]
    pub max: Prop<f32>,
    #[prop(default = HeroColor::Accent)]
    pub color: Prop<HeroColor>,
    #[prop(default)]
    pub size: Prop<HeroSize>,
    #[prop(default)]
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub show_value: Prop<bool>,
    #[prop(default)]
    pub indeterminate: Prop<bool>,
}

#[component]
pub fn ProgressBar(props: ProgressBarProps) -> impl IntoElement {
    let value = props.value;
    let max = props.max;
    let color = props.color;
    let size = props.size;
    let label = props.label;
    let show_value = props.show_value;
    let indeterminate = props.indeterminate;
    let track_w = signal(240.0_f32);

    let ratio = move || {
        let m = max.get().max(0.001);
        (value.get() / m).clamp(0.0, 1.0)
    };
    let bar_h = move || match size.get() {
        HeroSize::Sm => 4.0,
        HeroSize::Md => 8.0,
        HeroSize::Lg => 12.0,
    };

    view()
        .flex_col()
        .gap(px(6.0))
        .w(pct(1.0))
        .child(dynamic(move || {
            let l = label.get();
            if l.is_empty() && !show_value.get() {
                None
            } else {
                Some(
                    view()
                        .flex_row()
                        .justify_between()
                        .items_center()
                        .child(
                            text(l)
                                .text_size(px(14.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(move || active_theme().foreground),
                        )
                        .child(dynamic(move || {
                            if show_value.get() {
                                Some(
                                    text(format!("{}%", (ratio() * 100.0).round() as u32))
                                        .text_size(px(14.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(move || active_theme().foreground)
                                        .into_element(),
                                )
                            } else {
                                None
                            }
                        }))
                        .into_element(),
                )
            }
        }))
        .child(
            view()
                .relative()
                .w(pct(1.0))
                .h(move || px(bar_h()))
                .overflow_hidden()
                .rounded(move || px(active_theme().radius_sm()))
                .bg(move || active_theme().default)
                .on_layout(move |frame: &Bounds<Points>| {
                    let w = frame.size.width.0;
                    if w > 1.0 && (w - track_w.get_untracked()).abs() > 8.0 {
                        track_w.set(w);
                    }
                })
                .child(dynamic(move || {
                    if indeterminate.get() {
                        let w = track_w.get();
                        let seg_w = (w * 0.40).max(48.0);
                        Some(
                            indeterminate_sweep(
                                view()
                                    .absolute()
                                    .top(px(0.0))
                                    .bottom(px(0.0))
                                    .left(px(0.0))
                                    .w(px(seg_w))
                                    .rounded(move || px(active_theme().radius_sm()))
                                    .bg(move || solid_colors(active_theme(), color.get()).0),
                                w,
                            )
                            .into_element(),
                        )
                    } else {
                        Some(
                            view()
                                .h(pct(1.0))
                                .w(move || pct(ratio()))
                                .rounded(px(999.0))
                                .bg(move || solid_colors(active_theme(), color.get()).0)
                                .transition_all()
                                .duration(250.0)
                                .ease_out()
                                .into_element(),
                        )
                    }
                })),
        )
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ProgressCircleProps {
    #[prop(default = 0.0)]
    pub value: Prop<f32>,
    #[prop(default = 100.0)]
    pub max: Prop<f32>,
    #[prop(default = HeroColor::Accent)]
    pub color: Prop<HeroColor>,
    #[prop(default)]
    pub size: Prop<HeroSize>,
    #[prop(default)]
    pub show_value: Prop<bool>,
    #[prop(default)]
    pub indeterminate: Prop<bool>,
}

#[component]
pub fn ProgressCircle(props: ProgressCircleProps) -> impl IntoElement {
    let value = props.value;
    let max = props.max;
    let color = props.color;
    let size = props.size;
    let show_value = props.show_value;
    let indeterminate = props.indeterminate;

    let ratio = move || (value.get() / max.get().max(0.001)).clamp(0.0, 1.0);
    let dim = move || match size.get() {
        HeroSize::Sm => 32.0,
        HeroSize::Md => 48.0,
        HeroSize::Lg => 64.0,
    };

    view()
        .relative()
        .items_center()
        .justify_center()
        .w(move || px(dim()))
        .h(move || px(dim()))
        .child(dynamic(move || {
            let t = active_theme();
            let fg = solid_colors(t, color.get()).0;
            let s = dim();
            let stroke = match size.get() {
                HeroSize::Sm => 3.0,
                HeroSize::Md => 4.0,
                HeroSize::Lg => 5.0,
            };
            if indeterminate.get() {
                Some(
                    inline_svg(ring_svg(s, stroke, t.default, fg, 0.25), s)
                        .animate_spin()
                        .into_element(),
                )
            } else {
                Some(inline_svg(ring_svg(s, stroke, t.default, fg, ratio()), s).into_element())
            }
        }))
        .child(dynamic(move || {
            if show_value.get() {
                Some(
                    view()
                        .absolute()
                        .items_center()
                        .justify_center()
                        .child(
                            text(format!("{}%", (ratio() * 100.0).round() as u32))
                                .text_size(move || match size.get() {
                                    HeroSize::Sm => px(9.0),
                                    HeroSize::Md => px(11.0),
                                    HeroSize::Lg => px(13.0),
                                })
                                .text_color(move || active_theme().foreground),
                        )
                        .into_element(),
                )
            } else {
                None
            }
        }))
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct MeterProps {
    #[prop(default = 0.0)]
    pub value: Prop<f32>,
    #[prop(default = 100.0)]
    pub max: Prop<f32>,
    #[prop(default)]
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub value_label: Prop<SharedString>,
    #[prop(default = HeroColor::Success)]
    pub color: Prop<HeroColor>,
}

#[component]
pub fn Meter(props: MeterProps) -> impl IntoElement {
    let value = props.value;
    let max = props.max;
    let label = props.label;
    let value_label = props.value_label;
    let color = props.color;

    let ratio = move || (value.get() / max.get().max(0.001)).clamp(0.0, 1.0);

    view()
        .flex_col()
        .gap(px(6.0))
        .w(pct(1.0))
        .child(
            view()
                .flex_row()
                .justify_between()
                .items_center()
                .child(
                    text(move || label.get())
                        .text_size(px(14.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || active_theme().foreground),
                )
                .child(
                    text(move || {
                        let vl = value_label.get();
                        if vl.is_empty() {
                            SharedString::from(format!("{}%", (ratio() * 100.0).round() as u32))
                        } else {
                            vl
                        }
                    })
                    .text_size(px(14.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(move || active_theme().foreground),
                ),
        )
        .child(
            view()
                .w(pct(1.0))
                .h(px(8.0))
                .overflow_hidden()
                .rounded(move || px(active_theme().radius_sm()))
                .bg(move || active_theme().default)
                .child(
                    view()
                        .h(pct(1.0))
                        .w(move || pct(ratio()))
                        .rounded(move || px(active_theme().radius_sm()))
                        .bg(move || solid_colors(active_theme(), color.get()).0)
                        .transition_all()
                        .duration(250.0)
                        .ease_out(),
                ),
        )
}
