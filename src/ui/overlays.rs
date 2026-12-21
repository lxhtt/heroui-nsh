//! Batch 5: 1:1 ports of overlays, pickers, and feedback components from `@heroui/styles` 3.2.9:
//! `modal`, `alert-dialog`, `drawer`, `sheet`, `popover`, `tooltip`, `dropdown`,
//! `select`, `combo-box`, `autocomplete`, `number-field`, `input-otp`, `slider`, `toast`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use nsh_core::element::{Animation, Timing, animated_value, timer};
use nsh_core::prelude::*;
use nsh_core::{AccessibilityValue, KeyCapture, KeyEvent, TransformKind};

use crate::motion::{
    DUR_CONTROL, DUR_FAST, DUR_PANEL, EASE_OUT_FLUID, bezier, caret_blink, drawer_slide_reactive,
    effective_reduce_motion, indicator_swap_in, overlay_fade_reactive, overlay_pop,
    overlay_pop_reactive, slot_pop_in, use_presence, use_presence_signal,
};
use crate::theme::{active_theme, with_alpha};
use crate::ui::helpers::{
    HeroColor, clear, icon_chevron_down, icon_chevron_right, icon_x, inline_svg, pct, rgba_hex,
    soft_fg, solid_colors,
};

// ---------------------------------------------------------------------------
// Shared overlay events
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Event)]
pub enum OpenChangeEvent {
    Close,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum AlertDialogEvent {
    Cancel,
    Confirm,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum ValueStringEvent {
    Change { value: String },
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum ValueNumberEvent {
    Change { value: f32 },
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum SliderEvent {
    /// Changed slider value. `thumb` is None for a single slider or Some(0 | 1) for a range endpoint.
    Change { value: f32, thumb: Option<u32> },
}

// ---------------------------------------------------------------------------
// Modal & AlertDialog (modal.css, alert-dialog.css)
// ---------------------------------------------------------------------------

/// Official HeroUI backdrop modifier (`packages/styles/components/{modal,alert-dialog,drawer,sheet}.css`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
#[prop(rename_all = "kebab-case")]
pub enum BackdropVariant {
    #[default]
    Opaque,
    Blur,
    Transparent,
}

fn apply_backdrop(el: View, variant: BackdropVariant, is_sheet: bool) -> View {
    match (variant, is_sheet) {
        (BackdropVariant::Opaque, _) => el.bg(move || active_theme().backdrop),
        (BackdropVariant::Blur, false) => el
            .bg(move || active_theme().backdrop)
            .backdrop_blur(px(12.0)),
        (BackdropVariant::Blur, true) => el
            .bg(move || with_alpha(active_theme().background, 0.01))
            .backdrop_blur(px(4.0)),
        (BackdropVariant::Transparent, _) => el.bg(clear()),
    }
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ModalProps {
    #[prop(default)]
    pub open: Prop<bool>,
    #[prop(default)]
    pub title: Prop<SharedString>,
    #[prop(default)]
    pub description: Prop<SharedString>,
    #[prop(default = 460.0)]
    pub max_width: Prop<f32>,
    #[prop(default)]
    pub backdrop: Prop<BackdropVariant>,
    pub children: Prop<Children>,
}

#[component]
pub fn Modal(props: ModalProps, cx: Scope<OpenChangeEvent>) -> impl IntoElement {
    let open = props.open;
    let title = props.title;
    let desc = props.description;
    let max_w = props.max_width;
    let backdrop_variant = props.backdrop;

    let (mounted, exiting) = use_presence(open, DUR_FAST);

    dynamic(move || {
        if !mounted.get() {
            return None;
        }
        let bd = backdrop_variant.get_untracked();
        Some(
            overlay()
                .inset_0()
                .on_cancel(move || cx.emit(OpenChangeEvent::Close))
                .child(
                    overlay_fade_reactive(
                        apply_backdrop(
                            view()
                                .absolute()
                                .top(px(0.0))
                                .left(px(0.0))
                                .right(px(0.0))
                                .bottom(px(0.0))
                                .items_center()
                                .justify_center()
                                .p_4(),
                            bd,
                            false,
                        )
                        .on_press(move || cx.emit(OpenChangeEvent::Close)),
                        exiting,
                        DUR_CONTROL,
                        DUR_FAST,
                    )
                    .child(
                        overlay_pop_reactive(
                            crate::styles::apply_shadow(
                                view()
                                    .w(move || px(max_w.get()))
                                    .flex_col()
                                    .gap_4()
                                    .p_6()
                                    .rounded(move || px(active_theme().radius_3xl().min(32.0)))
                                    .bg(move || active_theme().overlay)
                                    .on_press(|| {}),
                                crate::styles::ShadowTier::Overlay,
                                active_theme().mode,
                            ),
                            exiting,
                            1.05,
                            0.0,
                            4.0,
                            DUR_PANEL,
                            DUR_FAST,
                        )
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap_3()
                                .child(
                                    text(move || title.get())
                                        .text_size(px(17.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(move || active_theme().overlay_foreground),
                                )
                                .child(
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .w(px(28.0))
                                        .h(px(28.0))
                                        .items_center()
                                        .justify_center()
                                        .rounded(px(999.0))
                                        .bg(move || active_theme().default_soft)
                                        .hover(|s| s.bg(move || active_theme().default_hover))
                                        .cursor_pointer()
                                        .on_press(move || cx.emit(OpenChangeEvent::Close))
                                        .child(dynamic(move || icon_x(active_theme().muted, 14.0))),
                                ),
                        )
                        .child(dynamic(move || {
                            let d = desc.get();
                            (!d.is_empty()).then(|| {
                                text(d)
                                    .text_size(px(13.0))
                                    .text_color(move || active_theme().muted)
                                    .into_element()
                            })
                        }))
                        .child(view().flex_col().gap_3().child(props.children)),
                    ),
                )
                .into_element(),
        )
    })
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertDialogProps {
    #[prop(default)]
    pub open: Prop<bool>,
    #[prop(default)]
    pub title: Prop<SharedString>,
    #[prop(default)]
    pub description: Prop<SharedString>,
    #[prop(default = SharedString::from("Cancel"))]
    pub cancel_label: Prop<SharedString>,
    #[prop(default = SharedString::from("Confirm"))]
    pub confirm_label: Prop<SharedString>,
    #[prop(default = HeroColor::Danger)]
    pub status: Prop<HeroColor>,
    #[prop(default)]
    pub backdrop: Prop<BackdropVariant>,
}

#[component]
pub fn AlertDialog(props: AlertDialogProps, cx: Scope<AlertDialogEvent>) -> impl IntoElement {
    let open = props.open;
    let title = props.title;
    let desc = props.description;
    let cancel = props.cancel_label;
    let confirm = props.confirm_label;
    let status = props.status;
    let backdrop_variant = props.backdrop;

    let (mounted, exiting) = use_presence(open, DUR_FAST);

    dynamic(move || {
        if !mounted.get() {
            return None;
        }
        let bd = backdrop_variant.get_untracked();
        Some(
            overlay()
                .inset_0()
                .on_cancel(move || cx.emit(AlertDialogEvent::Cancel))
                .child(
                    overlay_fade_reactive(
                        apply_backdrop(
                            view()
                                .absolute()
                                .top(px(0.0))
                                .left(px(0.0))
                                .right(px(0.0))
                                .bottom(px(0.0))
                                .items_center()
                                .justify_center()
                                .p_4(),
                            bd,
                            false,
                        )
                        .on_press(move || cx.emit(AlertDialogEvent::Cancel)),
                        exiting,
                        DUR_CONTROL,
                        DUR_FAST,
                    )
                    .child(
                        overlay_pop_reactive(
                            crate::styles::apply_shadow(
                                view()
                                    .w(px(400.0))
                                    .flex_col()
                                    .gap_4()
                                    .p_6()
                                    .rounded(move || px(active_theme().radius_3xl().min(32.0)))
                                    .bg(move || active_theme().overlay)
                                    .on_press(|| {}),
                                crate::styles::ShadowTier::Overlay,
                                active_theme().mode,
                            ),
                            exiting,
                            1.05,
                            0.0,
                            0.0,
                            DUR_PANEL,
                            DUR_FAST,
                        )
                        .child(
                            view()
                                .flex_col()
                                .gap_1()
                                .child(
                                    text(move || title.get())
                                        .text_size(px(17.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(move || active_theme().overlay_foreground),
                                )
                                .child(
                                    text(move || desc.get())
                                        .text_size(px(13.0))
                                        .text_color(move || active_theme().muted),
                                ),
                        )
                        .child(
                            view()
                                .flex_row()
                                .justify_end()
                                .gap_2()
                                .child(
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .h(px(36.0))
                                        .px_4()
                                        .items_center()
                                        .justify_center()
                                        .rounded(move || px(active_theme().radius_3xl()))
                                        .bg(move || active_theme().default)
                                        .hover(|s| s.bg(move || active_theme().default_hover))
                                        .cursor_pointer()
                                        .on_press(move || cx.emit(AlertDialogEvent::Cancel))
                                        .child(
                                            text(move || cancel.get())
                                                .text_size(px(14.0))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(move || {
                                                    active_theme().default_foreground
                                                }),
                                        ),
                                )
                                .child(
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .h(px(36.0))
                                        .px_4()
                                        .items_center()
                                        .justify_center()
                                        .rounded(move || px(active_theme().radius_3xl()))
                                        .bg(move || solid_colors(active_theme(), status.get()).0)
                                        .cursor_pointer()
                                        .on_press(move || cx.emit(AlertDialogEvent::Confirm))
                                        .child(
                                            text(move || confirm.get())
                                                .text_size(px(14.0))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(move || {
                                                    solid_colors(active_theme(), status.get()).1
                                                }),
                                        ),
                                ),
                        ),
                    ),
                )
                .into_element(),
        )
    })
}

// ---------------------------------------------------------------------------
// Drawer & Sheet (drawer.css, sheet.css)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DrawerPlacement {
    #[default]
    Right,
    Left,
    Top,
    Bottom,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct DrawerProps {
    #[prop(default)]
    pub open: Prop<bool>,
    #[prop(default)]
    pub title: Prop<SharedString>,
    #[prop(default)]
    pub placement: Prop<DrawerPlacement>,
    #[prop(default = 340.0)]
    pub size: Prop<f32>,
    #[prop(default)]
    pub backdrop: Prop<BackdropVariant>,
    pub children: Prop<Children>,
}

#[component]
pub fn Drawer(props: DrawerProps, cx: Scope<OpenChangeEvent>) -> impl IntoElement {
    let open = props.open;
    let title = props.title;
    let placement = props.placement;
    let size = props.size;
    let backdrop_variant = props.backdrop;

    let (mounted, exiting) = use_presence(open, 220.0);

    dynamic(move || {
        if !mounted.get() {
            return None;
        }
        let p = placement.get_untracked();
        let bd = backdrop_variant.get_untracked();
        let has_title = !title.get_untracked().is_empty();
        let mut panel = view()
            .relative()
            .flex_col()
            .gap(if has_title { px(16.0) } else { px(0.0) })
            .p(if has_title { px(20.0) } else { px(0.0) })
            .bg(move || active_theme().overlay)
            .shadow_xl()
            .w(move || match p {
                DrawerPlacement::Left | DrawerPlacement::Right => Length::from(px(size.get())),
                DrawerPlacement::Top | DrawerPlacement::Bottom => pct(1.0),
            })
            .h(move || match p {
                DrawerPlacement::Left | DrawerPlacement::Right => pct(1.0),
                DrawerPlacement::Top | DrawerPlacement::Bottom => Length::from(px(size.get())),
            })
            .on_press(|| {});

        if has_title {
            panel = panel
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            text(move || title.get())
                                .text_size(px(16.0))
                                .text_color(move || active_theme().overlay_foreground),
                        )
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .on_press(move || cx.emit(OpenChangeEvent::Close))
                                .child(dynamic(move || icon_x(active_theme().muted, 16.0))),
                        ),
                )
                .child(props.children);
        } else {
            panel = panel.child(props.children).child(
                view()
                    .role(AccessibilityRole::Button)
                    .absolute()
                    .top(px(14.0))
                    .right(px(14.0))
                    .w(px(30.0))
                    .h(px(30.0))
                    .items_center()
                    .justify_center()
                    .rounded(px(999.0))
                    .bg(move || active_theme().default)
                    .hover(move |s| s.bg(move || active_theme().default_hover))
                    .cursor_pointer()
                    .on_press(move || cx.emit(OpenChangeEvent::Close))
                    .child(dynamic(move || icon_x(active_theme().foreground, 14.0))),
            );
        }

        let mut backdrop = apply_backdrop(
            view()
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .bottom(px(0.0)),
            bd,
            false,
        )
        .on_press(move || cx.emit(OpenChangeEvent::Close));

        backdrop = match p {
            DrawerPlacement::Right => backdrop.flex_row().justify_end(),
            DrawerPlacement::Left => backdrop.flex_row(),
            DrawerPlacement::Top => backdrop.flex_col(),
            DrawerPlacement::Bottom => backdrop.flex_col().justify_end(),
        };

        let (dx, dy) = match p {
            DrawerPlacement::Right => (32.0, 0.0),
            DrawerPlacement::Left => (-32.0, 0.0),
            DrawerPlacement::Top => (0.0, -32.0),
            DrawerPlacement::Bottom => (0.0, 32.0),
        };
        let panel = drawer_slide_reactive(panel, exiting, dx, dy);
        let backdrop = overlay_fade_reactive(backdrop, exiting, DUR_CONTROL, 180.0);

        Some(
            overlay()
                .inset_0()
                .on_cancel(move || cx.emit(OpenChangeEvent::Close))
                .child(backdrop.child(panel))
                .into_element(),
        )
    })
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct SheetProps {
    #[prop(default)]
    pub open: Prop<bool>,
    #[prop(default)]
    pub title: Prop<SharedString>,
    #[prop(default)]
    pub backdrop: Prop<BackdropVariant>,
    #[prop(default = DrawerPlacement::Bottom)]
    pub placement: Prop<DrawerPlacement>,
    #[prop(default)]
    pub detached: Prop<bool>,
    pub children: Prop<Children>,
}

/// 1:1 port of `@heroui/styles` `sheet.css` (4 placements, detached mode, edge rounding,
/// grabber handle, official `bg-background/[0.01] backdrop-blur-sm` blur backdrop).
#[component]
pub fn Sheet(props: SheetProps, cx: Scope<OpenChangeEvent>) -> impl IntoElement {
    let open = props.open;
    let title = props.title;
    let backdrop_variant = props.backdrop;
    let placement = props.placement;
    let detached = props.detached;
    let (mounted, exiting) = use_presence(open, 220.0);
    dynamic(move || {
        if !mounted.get() {
            return None;
        }
        let bd = backdrop_variant.get_untracked();
        let pl = placement.get_untracked();
        let is_detached = detached.get_untracked();
        let (dx, dy) = match pl {
            DrawerPlacement::Bottom => (0.0, 44.0),
            DrawerPlacement::Top => (0.0, -44.0),
            DrawerPlacement::Left => (-44.0, 0.0),
            DrawerPlacement::Right => (44.0, 0.0),
        };
        let is_vertical = matches!(pl, DrawerPlacement::Bottom | DrawerPlacement::Top);
        let grabber = view().items_center().justify_center().child(
            view()
                .w(px(if is_vertical { 36.0 } else { 4.0 }))
                .h(px(if is_vertical { 4.0 } else { 36.0 }))
                .rounded(px(999.0))
                .bg(move || active_theme().border_secondary),
        );

        let mut panel = view()
            .flex_col()
            .gap_3()
            .p_5()
            .bg(move || active_theme().overlay)
            .shadow_xl()
            .border(px(1.0))
            .border_color(move || active_theme().border)
            .on_press(|| {});

        panel = if is_vertical {
            let mut p = panel.w(pct(1.0));
            if is_detached {
                p = p.rounded(move || px(active_theme().radius_2xl()));
            } else {
                p = match pl {
                    DrawerPlacement::Bottom => p
                        .rounded_tl(move || px(active_theme().radius_2xl()))
                        .rounded_tr(move || px(active_theme().radius_2xl())),
                    DrawerPlacement::Top => p
                        .rounded_bl(move || px(active_theme().radius_2xl()))
                        .rounded_br(move || px(active_theme().radius_2xl())),
                    _ => p,
                };
            }
            p
        } else {
            let mut p = panel.h(pct(1.0)).w(px(340.0)).max_w(pct(0.92));
            if is_detached {
                p = p.rounded(move || px(active_theme().radius_2xl()));
            } else {
                p = match pl {
                    DrawerPlacement::Left => p
                        .rounded_tr(move || px(active_theme().radius_2xl()))
                        .rounded_br(move || px(active_theme().radius_2xl())),
                    DrawerPlacement::Right => p
                        .rounded_tl(move || px(active_theme().radius_2xl()))
                        .rounded_bl(move || px(active_theme().radius_2xl())),
                    _ => p,
                };
            }
            p
        };

        let header = view()
            .flex_row()
            .items_center()
            .justify_between()
            .child(
                text(move || title.get())
                    .text_size(px(16.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(move || active_theme().overlay_foreground),
            )
            .child(
                view()
                    .role(AccessibilityRole::Button)
                    .w(px(28.0))
                    .h(px(28.0))
                    .items_center()
                    .justify_center()
                    .rounded(px(999.0))
                    .bg(move || active_theme().default_soft)
                    .hover(|s| s.bg(move || active_theme().default_hover))
                    .cursor_pointer()
                    .on_press(move || cx.emit(OpenChangeEvent::Close))
                    .child(icon_x(active_theme().muted, 14.0)),
            );

        panel = if pl == DrawerPlacement::Top {
            panel.child(header).child(props.children).child(grabber)
        } else if is_vertical {
            panel.child(grabber).child(header).child(props.children)
        } else {
            panel.child(header).child(props.children)
        };

        let animated_panel = drawer_slide_reactive(panel, exiting, dx, dy);

        let mut backdrop = apply_backdrop(
            view()
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .bottom(px(0.0)),
            bd,
            true,
        )
        .on_press(move || cx.emit(OpenChangeEvent::Close));
        if is_detached {
            backdrop = backdrop.p_2();
        }
        backdrop = match pl {
            DrawerPlacement::Bottom => backdrop.flex_col().justify_end(),
            DrawerPlacement::Top => backdrop.flex_col().justify_start(),
            DrawerPlacement::Left => backdrop.flex_row().justify_start(),
            DrawerPlacement::Right => backdrop.flex_row().justify_end(),
        };

        Some(
            overlay()
                .inset_0()
                .on_cancel(move || cx.emit(OpenChangeEvent::Close))
                .child(
                    overlay_fade_reactive(backdrop, exiting, DUR_CONTROL, 180.0)
                        .child(animated_panel),
                )
                .into_element(),
        )
    })
}

// ---------------------------------------------------------------------------
// Popover, Tooltip, Dropdown (popover.css, tooltip.css, dropdown.css)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Props)]
pub struct PopoverProps {
    #[prop(default)]
    pub open: Prop<bool>,
    #[prop(default)]
    pub title: Prop<SharedString>,
    pub children: Prop<Children>,
}

#[component]
pub fn Popover(props: PopoverProps) -> impl IntoElement {
    let open = props.open;
    let title = props.title;
    let (mounted, exiting) = use_presence(open, DUR_FAST);
    dynamic(move || {
        mounted.get().then(|| {
            overlay_pop(
                crate::styles::apply_shadow(
                    view()
                        .flex_col()
                        .gap_2()
                        .p_4()
                        .rounded(move || px(active_theme().radius_3xl().min(32.0)))
                        .bg(move || active_theme().overlay),
                    crate::styles::ShadowTier::Overlay,
                    active_theme().mode,
                )
                .child(dynamic(move || {
                    let s = title.get();
                    (!s.is_empty()).then(|| {
                        text(s)
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(move || active_theme().overlay_foreground)
                            .into_element()
                    })
                }))
                .child(props.children),
                exiting.get(),
                0.90,
                0.0,
                -4.0,
                DUR_CONTROL,
                DUR_FAST,
            )
            .into_element()
        })
    })
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TooltipPlacement {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
}

impl TooltipPlacement {
    fn to_nsh(self) -> Placement {
        match self {
            Self::Top => Placement::Top,
            Self::Bottom => Placement::Bottom,
            Self::Left => Placement::Left,
            Self::Right => Placement::Right,
        }
    }
}

fn tooltip_arrow_svg(placement: TooltipPlacement, fill: Rgba, stroke: Rgba) -> Svg {
    let f = rgba_hex(fill);
    let s = rgba_hex(stroke);
    let sa = stroke.a;
    let markup = match placement {
        TooltipPlacement::Top => format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="12" height="6" viewBox="0 0 12 6"><path d="M0 0 L6 6 L12 0 Z" fill="{f}"/><path d="M0 0 L6 6 L12 0" fill="none" stroke="{s}" stroke-opacity="{sa:.2}" stroke-width="1"/></svg>"#
        ),
        TooltipPlacement::Bottom => format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="12" height="6" viewBox="0 0 12 6"><path d="M0 6 L6 0 L12 6 Z" fill="{f}"/><path d="M0 6 L6 0 L12 6" fill="none" stroke="{s}" stroke-opacity="{sa:.2}" stroke-width="1"/></svg>"#
        ),
        TooltipPlacement::Left => format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="6" height="12" viewBox="0 0 6 12"><path d="M0 0 L6 6 L0 12 Z" fill="{f}"/><path d="M0 0 L6 6 L0 12" fill="none" stroke="{s}" stroke-opacity="{sa:.2}" stroke-width="1"/></svg>"#
        ),
        TooltipPlacement::Right => format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="6" height="12" viewBox="0 0 6 12"><path d="M6 0 L0 6 L6 12 Z" fill="{f}"/><path d="M6 0 L0 6 L6 12" fill="none" stroke="{s}" stroke-opacity="{sa:.2}" stroke-width="1"/></svg>"#
        ),
    };
    let (w, h) = match placement {
        TooltipPlacement::Top | TooltipPlacement::Bottom => (12.0, 6.0),
        TooltipPlacement::Left | TooltipPlacement::Right => (6.0, 12.0),
    };
    svg(nsh_core::element::ImageSrc::svg_markup(&markup))
        .w(px(w))
        .h(px(h))
        .flex_shrink_0()
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct TooltipProps {
    #[prop(default)]
    pub content: Prop<SharedString>,
    #[prop(default)]
    pub open: Prop<bool>,
    #[prop(default)]
    pub placement: Prop<TooltipPlacement>,
    #[prop(default)]
    pub show_arrow: Prop<bool>,
    /// Hover open delay in ms (`< 0` inherits `--tooltip-delay` from theme, default `0` for immediate preview or explicit ms).
    #[prop(default = 0.0)]
    pub delay: Prop<f32>,
    /// Hover close delay in ms (`< 0` inherits `--tooltip-close-delay` from theme).
    #[prop(default = 0.0)]
    pub close_delay: Prop<f32>,
    /// Stretch the trigger and its anchor to the available width.
    #[prop(default)]
    pub full_width: Prop<bool>,
    pub children: Prop<Children>,
}

/// Complete from-scratch 1:1 port of `@heroui/styles` `tooltip.css` (3.2.9).
/// Zero NSH built-in tooltip/alert: pure anchored `overlay()` portal with `bg-overlay`,
/// `--overlay-shadow`, `rounded-xl`, `0.90` scale enter / `0.95` exit reactive motion,
/// optional rotated arrow SVG, and configurable hover open/close delays.
#[component]
pub fn Tooltip(props: TooltipProps) -> impl IntoElement {
    let content = props.content;
    let open = props.open;
    let placement = props.placement;
    let show_arrow = props.show_arrow;
    let delay = props.delay;
    let close_delay = props.close_delay;

    let hovered = signal(false);
    let shown = signal(open.get_untracked());
    let hover_gen = stored(0_u64);

    effect(move || {
        let is_open = open.get();
        let is_hovered = hovered.get();
        let cur_gen = hover_gen.get().wrapping_add(1);
        hover_gen.replace(cur_gen);

        if is_open {
            shown.set(true);
            return;
        }
        if is_hovered {
            let ms = delay.get_untracked();
            let resolved = if ms < 0.0 {
                active_theme().tooltip_delay_ms
            } else {
                ms
            };
            if resolved <= 0.0 {
                shown.set(true);
            } else {
                spawn(async move {
                    timer(Duration::from_millis(resolved.round() as u64)).await;
                    if hover_gen.get() == cur_gen && hovered.get_untracked() {
                        shown.set(true);
                    }
                });
            }
        } else {
            let ms = close_delay.get_untracked();
            let resolved = if ms < 0.0 {
                active_theme().tooltip_close_delay_ms
            } else {
                ms
            };
            if resolved <= 0.0 {
                shown.set(false);
            } else {
                spawn(async move {
                    timer(Duration::from_millis(resolved.round() as u64)).await;
                    if hover_gen.get() == cur_gen
                        && !hovered.get_untracked()
                        && !open.get_untracked()
                    {
                        shown.set(false);
                    }
                });
            }
        }
    });

    let (mounted, exiting) = use_presence_signal(shown, DUR_FAST);
    let trigger_ref = element_ref();
    let has_trigger = !props.children.get_untracked().is_empty();

    let make_bubble = move || {
        let pl = placement.get_untracked();
        let with_arrow = show_arrow.get_untracked();
        let (dx, dy) = match pl {
            TooltipPlacement::Top => (0.0, 4.0),
            TooltipPlacement::Bottom => (0.0, -4.0),
            TooltipPlacement::Left => (4.0, 0.0),
            TooltipPlacement::Right => (-4.0, 0.0),
        };
        let card = view()
            .max_w(px(320.0))
            .px_2()
            .py_2()
            .rounded(move || px(active_theme().radius_xl().min(32.0)))
            .bg(move || active_theme().overlay)
            .border(px(1.0))
            .border_color(move || with_alpha(active_theme().border, 0.5))
            .shadow_xl()
            .child(
                text(move || content.get())
                    .text_size(px(12.0))
                    .line_height(px(16.0))
                    .text_color(move || active_theme().overlay_foreground),
            );

        let wrapped = if with_arrow {
            let arrow = move || {
                let t = active_theme();
                tooltip_arrow_svg(pl, t.overlay, with_alpha(t.border, 0.45))
            };
            match pl {
                TooltipPlacement::Top => view()
                    .flex_col()
                    .items_center()
                    .child(card)
                    .child(dynamic(move || Some(arrow().into_element()))),
                TooltipPlacement::Bottom => view()
                    .flex_col()
                    .items_center()
                    .child(dynamic(move || Some(arrow().into_element())))
                    .child(card),
                TooltipPlacement::Left => view()
                    .flex_row()
                    .items_center()
                    .child(card)
                    .child(dynamic(move || Some(arrow().into_element()))),
                TooltipPlacement::Right => view()
                    .flex_row()
                    .items_center()
                    .child(dynamic(move || Some(arrow().into_element())))
                    .child(card),
            }
        } else {
            card
        };

        overlay_pop_reactive(wrapped, exiting, 0.90, dx, dy, DUR_CONTROL, DUR_FAST)
    };

    if has_trigger {
        let mut root = view();
        let mut anchor = view();
        if props.full_width.get() {
            root = root.w_full();
            anchor = anchor.w_full();
        } else {
            root = root.self_start();
        }
        root.child(
            anchor
                .element_ref(&trigger_ref)
                .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
                .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
                .child(props.children),
        )
        .child(dynamic(move || {
            mounted.get().then(|| {
                overlay()
                    .anchor(&trigger_ref)
                    .placement(placement.get_untracked().to_nsh())
                    .align(Align::Center)
                    .offset(px(8.0))
                    .pointer_events(PointerEvents::None)
                    .child(make_bubble())
                    .into_element()
            })
        }))
        .into_element()
    } else {
        dynamic(move || mounted.get().then(|| make_bubble().into_element())).into_element()
    }
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownProps {
    #[prop(default)]
    pub open: Prop<bool>,
    #[prop(default = SharedString::from("Actions"))]
    pub trigger_label: Prop<SharedString>,
    pub children: Prop<Children>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownEvent {
    Toggle,
}

#[component]
pub fn Dropdown(props: DropdownProps, cx: Scope<DropdownEvent>) -> impl IntoElement {
    let open = props.open;
    let trigger = props.trigger_label;
    let trigger_ref = element_ref();
    let overlay_ref = element_ref();
    let was_open = Rc::new(Cell::new(open.get_untracked()));
    let (mounted, exiting) = use_presence(open, DUR_FAST);

    view()
        .flex_col()
        .gap_1()
        .child(
            view()
                .element_ref(&trigger_ref)
                .role(AccessibilityRole::Button)
                .accessibility_state(move || AccessibilityState {
                    expanded: Some(open.get()),
                    has_popup: true,
                    ..AccessibilityState::default()
                })
                .h(px(36.0))
                .px_4()
                .flex_row()
                .items_center()
                .gap_2()
                .rounded(move || px(active_theme().radius_3xl()))
                .bg(move || active_theme().default)
                .hover(|s| s.bg(move || active_theme().default_hover))
                .focus_visible(|s| {
                    s.outline(px(2.0))
                        .outline_color(move || active_theme().focus)
                        .outline_offset(move || px(active_theme().ring_offset_width))
                })
                .transition_colors()
                .duration(150.0)
                .cursor_pointer()
                .on_press(move || cx.emit(DropdownEvent::Toggle))
                .child(
                    text(move || trigger.get())
                        .text_size(px(14.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || active_theme().default_foreground),
                )
                .child(dynamic(move || {
                    Some(icon_chevron_down(active_theme().muted, 14.0).into_element())
                })),
        )
        .child(dynamic({
            let focus_ref = trigger_ref;
            let was_open = was_open.clone();
            move || {
                let current = open.get();
                if was_open.replace(current) && !current {
                    focus_ref.focus();
                }
                None::<AnyElement>
            }
        }))
        .child(dynamic(move || {
            mounted.get().then(|| {
                overlay()
                    .element_ref(&overlay_ref)
                    .anchor(&trigger_ref)
                    .placement(Placement::Bottom)
                    .align(Align::Start)
                    .offset(px(6.0))
                    .on_press_outside(move |_: &Point<Points>| {
                        cx.emit(DropdownEvent::Toggle);
                        trigger_ref.focus_back(overlay_ref);
                    })
                    .on_cancel(move || {
                        cx.emit(DropdownEvent::Toggle);
                        trigger_ref.focus_back(overlay_ref);
                    })
                    .child(overlay_pop(
                        view()
                            .role(AccessibilityRole::Menu)
                            .flex_col()
                            .min_w(px(168.0))
                            .p(px(6.0))
                            .gap(px(2.0))
                            .rounded(move || px(active_theme().radius_2xl()))
                            .bg(move || active_theme().overlay)
                            .shadow_xl()
                            .border(px(1.0))
                            .border_color(move || active_theme().border)
                            .child(props.children),
                        exiting.get(),
                        0.95,
                        0.0,
                        -4.0,
                        DUR_CONTROL,
                        DUR_FAST,
                    ))
                    .into_element()
            })
        }))
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownSubmenuEvent {
    Toggle,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownSubmenuProps {
    #[prop(default)]
    pub open: Prop<bool>,
    #[prop(default)]
    pub label: Prop<SharedString>,
    pub children: Prop<Children>,
}

/// A nested Dropdown menu anchored to a semantic menuitem trigger.
///
/// The submenu owns its dismissal boundary so Escape and outside press close the
/// deepest open menu first and return focus to that submenu trigger.
#[component]
pub fn DropdownSubmenu(
    props: DropdownSubmenuProps,
    cx: Scope<DropdownSubmenuEvent>,
) -> impl IntoElement {
    let open = props.open;
    let label = props.label;
    let trigger_ref = element_ref();
    let overlay_ref = element_ref();
    let (mounted, exiting) = use_presence(open, DUR_FAST);

    view()
        .element_ref(&trigger_ref)
        .role(AccessibilityRole::Menuitem)
        .accessibility_state(move || AccessibilityState {
            expanded: Some(open.get()),
            has_popup: true,
            ..AccessibilityState::default()
        })
        .flex_row()
        .items_center()
        .justify_between()
        .gap_4()
        .w(pct(1.0))
        .min_h(px(36.0))
        .px_3()
        .rounded(move || px(active_theme().radius_xl()))
        .hover(|s| s.bg(move || active_theme().default_soft))
        .focus_visible(|s| {
            s.outline(px(2.0))
                .outline_color(move || active_theme().focus)
                .outline_offset(move || px(active_theme().ring_offset_width))
        })
        .cursor_pointer()
        .on_press(move || cx.emit(DropdownSubmenuEvent::Toggle))
        .child(
            text(move || label.get())
                .text_size(px(14.0))
                .text_color(move || active_theme().foreground),
        )
        .child(dynamic(move || {
            Some(icon_chevron_right(active_theme().muted, 14.0).into_element())
        }))
        .child(dynamic(move || {
            mounted.get().then(|| {
                overlay()
                    .element_ref(&overlay_ref)
                    .anchor(&trigger_ref)
                    .placement(Placement::Right)
                    .align(Align::Start)
                    .offset(px(4.0))
                    .on_press_outside(move |_: &Point<Points>| {
                        cx.emit(DropdownSubmenuEvent::Toggle);
                        trigger_ref.focus_back(overlay_ref);
                    })
                    .on_cancel(move || {
                        cx.emit(DropdownSubmenuEvent::Toggle);
                        trigger_ref.focus_back(overlay_ref);
                    })
                    .child(overlay_pop(
                        view()
                            .role(AccessibilityRole::Menu)
                            .flex_col()
                            .min_w(px(168.0))
                            .p(px(6.0))
                            .gap(px(2.0))
                            .rounded(move || px(active_theme().radius_2xl()))
                            .bg(move || active_theme().overlay)
                            .shadow_xl()
                            .border(px(1.0))
                            .border_color(move || active_theme().border)
                            .child(props.children),
                        exiting.get(),
                        0.95,
                        -4.0,
                        0.0,
                        DUR_CONTROL,
                        DUR_FAST,
                    ))
                    .into_element()
            })
        }))
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownItemEvent {
    Press,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownItemProps {
    #[prop(default)]
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// A semantic leaf item for a [`Dropdown`].
#[component]
pub fn DropdownItem(props: DropdownItemProps, cx: Scope<DropdownItemEvent>) -> impl IntoElement {
    let label = props.label;
    let disabled = props.disabled;

    view()
        .role(AccessibilityRole::Menuitem)
        .disabled(move || disabled.get())
        .flex_row()
        .items_center()
        .w(pct(1.0))
        .min_h(px(36.0))
        .px_3()
        .rounded(move || px(active_theme().radius_xl()))
        .hover(|s| s.bg(move || active_theme().default_soft))
        .focus_visible(|s| {
            s.outline(px(2.0))
                .outline_color(move || active_theme().focus)
                .outline_offset(move || px(active_theme().ring_offset_width))
        })
        .opacity(move || {
            if disabled.get() {
                active_theme().disabled_opacity
            } else {
                1.0
            }
        })
        .cursor_pointer()
        .on_press(move || {
            if !disabled.get() {
                cx.emit(DropdownItemEvent::Press);
            }
        })
        .child(
            text(move || label.get())
                .text_size(px(14.0))
                .text_color(move || active_theme().foreground),
        )
}

// ---------------------------------------------------------------------------
// Select, ComboBox, Autocomplete
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SelectVariant {
    #[default]
    Primary,
    Secondary,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectProps {
    #[prop(default)]
    pub label: Prop<SharedString>,
    #[prop(default = SharedString::from("Select an option"))]
    pub placeholder: Prop<SharedString>,
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Comma-separated options for dual Rust/TSX portability.
    #[prop(default)]
    pub options: Prop<SharedString>,
    #[prop(default)]
    pub open: Prop<bool>,
    #[prop(default)]
    pub variant: Prop<SelectVariant>,
    #[prop(default)]
    pub full_width: Prop<bool>,
    #[prop(default)]
    pub multiple: Prop<bool>,
    #[prop(default)]
    pub disabled: Prop<bool>,
    #[prop(default)]
    pub disabled_options: Prop<SharedString>,
    #[prop(default)]
    pub clearable: Prop<bool>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum PickerEvent {
    Toggle,
    Select { value: String },
}

fn parse_csv_options(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

#[component]
pub fn Select(props: SelectProps, cx: Scope<PickerEvent>) -> impl IntoElement {
    let label = props.label;
    let placeholder = props.placeholder;
    let value = props.value;
    let options = props.options;
    let open = props.open;
    let variant = props.variant;
    let full_width = props.full_width;
    let multiple = props.multiple;
    let disabled = props.disabled;
    let disabled_options = props.disabled_options;
    let clearable = props.clearable;
    let trigger_ref = element_ref();
    let (mounted, exiting) = use_presence(open, DUR_FAST);

    view()
        .flex_col()
        .gap(px(6.0))
        .w(move || {
            if full_width.get() {
                pct(1.0)
            } else {
                Length::from(px(256.0))
            }
        })
        .child(dynamic(move || {
            let l = label.get();
            (!l.is_empty()).then(|| {
                text(l)
                    .text_size(px(13.0))
                    .text_color(move || active_theme().foreground)
                    .into_element()
            })
        }))
        .child(
            view()
                .element_ref(&trigger_ref)
                .role(AccessibilityRole::Combobox)
                .accessibility_state(move || AccessibilityState {
                    disabled: disabled.get(),
                    expanded: Some(open.get()),
                    has_popup: true,
                    ..AccessibilityState::default()
                })
                .disabled(move || disabled.get())
                .opacity(move || {
                    if disabled.get() {
                        active_theme().disabled_opacity
                    } else {
                        1.0
                    }
                })
                .h(px(36.0))
                .px_3()
                .flex_row()
                .items_center()
                .justify_between()
                .rounded(move || px(active_theme().field_radius))
                .bg(move || {
                    let t = active_theme();
                    if variant.get() == SelectVariant::Secondary {
                        t.fill
                    } else {
                        t.field_background
                    }
                })
                .border(move || px(active_theme().field_border_width))
                .border_color(move || active_theme().field_border)
                .when(variant.get_untracked() == SelectVariant::Primary, |v| {
                    v.shadow_xs()
                })
                .cursor_pointer()
                .hover(|s| s.bg(move || active_theme().field_hover))
                .focus_visible(|s| {
                    s.outline(px(2.0))
                        .outline_color(move || active_theme().focus)
                        .outline_offset(px(0.0))
                })
                .transition_colors()
                .duration(150.0)
                .on_press(move || {
                    if disabled.get() {
                        return;
                    }
                    if clearable.get() && !value.get().is_empty() {
                        cx.emit(PickerEvent::Select {
                            value: String::new(),
                        });
                    } else {
                        cx.emit(PickerEvent::Toggle);
                    }
                })
                .child(
                    text(move || {
                        let v = value.get();
                        if v.is_empty() {
                            placeholder.get()
                        } else if multiple.get() {
                            parse_csv_options(&v).join(", ").into()
                        } else {
                            v
                        }
                    })
                    .text_size(px(14.0))
                    .text_color(move || {
                        let t = active_theme();
                        if value.get().is_empty() {
                            t.field_placeholder
                        } else {
                            t.field_foreground
                        }
                    }),
                )
                .child(dynamic(move || {
                    if clearable.get() && !value.get().is_empty() {
                        Some(icon_x(active_theme().muted, 14.0).into_element())
                    } else {
                        Some(icon_chevron_down(active_theme().muted, 15.0).into_element())
                    }
                })),
        )
        .child(dynamic(move || {
            if !mounted.get() {
                return None;
            }
            let opts = parse_csv_options(&options.get());
            let disabled = parse_csv_options(&disabled_options.get());
            let cur = value.get();
            let selected_values = parse_csv_options(&cur);
            let mut list = view()
                .role(AccessibilityRole::Listbox)
                .flex_col()
                .min_w(px(220.0))
                .p(px(4.0))
                .gap(px(2.0))
                .rounded(move || px(active_theme().radius_2xl()))
                .bg(move || active_theme().overlay)
                .shadow_xl()
                .border(px(1.0))
                .border_color(move || active_theme().border);
            for opt in opts {
                let is_sel = if multiple.get() {
                    selected_values.iter().any(|v| v == &opt)
                } else {
                    cur.as_ref() == opt.as_str()
                };
                let is_disabled = disabled.iter().any(|v| v == &opt);
                let emitted = opt.clone();
                let selected_for_press = selected_values.clone();
                list = list.child(
                    view()
                        .role(AccessibilityRole::Option)
                        .accessibility_state(move || AccessibilityState {
                            selected: is_sel,
                            disabled: is_disabled,
                            ..AccessibilityState::default()
                        })
                        .px_3()
                        .py_2()
                        .rounded(move || px(active_theme().radius_xl()))
                        .cursor_pointer()
                        .bg(move || {
                            if is_sel {
                                active_theme().accent_soft
                            } else {
                                clear()
                            }
                        })
                        .hover(move |s| {
                            s.bg(move || {
                                let t = active_theme();
                                if is_sel {
                                    t.accent_soft_hover
                                } else {
                                    t.default_soft
                                }
                            })
                        })
                        .opacity(if is_disabled { 0.45 } else { 1.0 })
                        .disabled(is_disabled)
                        .cursor_pointer()
                        .on_press(move || {
                            if is_disabled {
                                return;
                            }
                            if multiple.get() {
                                let mut next = selected_for_press.clone();
                                if let Some(index) = next.iter().position(|v| v == &emitted) {
                                    next.remove(index);
                                } else {
                                    next.push(emitted.clone());
                                }
                                cx.emit(PickerEvent::Select {
                                    value: next.join(","),
                                });
                            } else {
                                cx.emit(PickerEvent::Select {
                                    value: emitted.clone(),
                                });
                            }
                            trigger_ref.focus();
                        })
                        .child(text(opt).text_size(px(14.0)).text_color(move || {
                            let t = active_theme();
                            if is_sel {
                                t.accent_soft_foreground
                            } else {
                                t.foreground
                            }
                        })),
                );
            }
            Some(
                overlay()
                    .anchor(&trigger_ref)
                    .placement(Placement::Bottom)
                    .align(Align::Start)
                    .offset(px(6.0))
                    .on_press_outside(move |_: &Point<Points>| {
                        cx.emit(PickerEvent::Toggle);
                        trigger_ref.focus();
                    })
                    .on_cancel(move || {
                        cx.emit(PickerEvent::Toggle);
                        trigger_ref.focus();
                    })
                    .child(overlay_pop(
                        list,
                        exiting.get(),
                        0.95,
                        0.0,
                        -4.0,
                        DUR_CONTROL,
                        DUR_FAST,
                    ))
                    .into_element(),
            )
        }))
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct FilterPickerProps {
    #[prop(default)]
    pub label: Prop<SharedString>,
    #[prop(default = SharedString::from("Type to filter..."))]
    pub placeholder: Prop<SharedString>,
    #[prop(default)]
    pub query: Prop<SharedString>,
    #[prop(default)]
    pub options: Prop<SharedString>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum FilterPickerEvent {
    QueryChange { query: String },
    Select { value: String },
}

#[component]
pub fn ComboBox(props: FilterPickerProps, cx: Scope<FilterPickerEvent>) -> impl IntoElement {
    let label = props.label;
    let placeholder = props.placeholder;
    let query = props.query;
    let options = props.options;
    let open = signal(false);
    let input_ref = element_ref();
    let (mounted, exiting) = use_presence_signal(open, DUR_FAST);

    view()
        .flex_col()
        .gap(px(6.0))
        .w(pct(1.0))
        .child(dynamic(move || {
            let l = label.get();
            (!l.is_empty()).then(|| {
                text(l)
                    .text_size(px(13.0))
                    .text_color(move || active_theme().foreground)
                    .into_element()
            })
        }))
        .child(
            view()
                .element_ref(&input_ref)
                .flex_row()
                .items_center()
                .h(px(40.0))
                .px_3()
                .w(pct(1.0))
                .rounded(move || px(active_theme().field_radius))
                .bg(move || active_theme().field_background)
                .border(px(1.0))
                .border_color(move || active_theme().border)
                .child(
                    nsh_core::element::input()
                        .flex_1()
                        .h(pct(1.0))
                        .value(move || query.get().to_string())
                        .placeholder(move || placeholder.get().to_string())
                        .text_size(px(14.0))
                        .text_color(move || active_theme().field_foreground)
                        .on_focus(move || open.set(true))
                        .on_change(move |v: &str| {
                            open.set(true);
                            cx.emit(FilterPickerEvent::QueryChange {
                                query: v.to_owned(),
                            });
                        }),
                )
                .child(
                    view()
                        .role(AccessibilityRole::Button)
                        .cursor_pointer()
                        .on_press(move || open.update(|o| *o = !*o))
                        .child(dynamic(move || {
                            Some(icon_chevron_down(active_theme().muted, 14.0).into_element())
                        })),
                ),
        )
        .child(dynamic(move || {
            if !mounted.get() {
                return None;
            }
            let q = query.get().to_lowercase();
            let filtered: Vec<String> = parse_csv_options(&options.get())
                .into_iter()
                .filter(|o| q.is_empty() || o.to_lowercase().contains(&q))
                .collect();
            if filtered.is_empty() {
                return None;
            }
            let mut box_view = view()
                .flex_col()
                .min_w(px(240.0))
                .p(px(4.0))
                .gap(px(2.0))
                .rounded(move || px(active_theme().radius_2xl()))
                .bg(move || active_theme().overlay)
                .shadow_xl()
                .border(px(1.0))
                .border_color(move || active_theme().border);
            for item in filtered {
                let emitted = item.clone();
                box_view = box_view.child(
                    view()
                        .role(AccessibilityRole::Button)
                        .px_3()
                        .py_2()
                        .rounded(move || px(active_theme().radius_xl()))
                        .cursor_pointer()
                        .hover(|s| s.bg(move || active_theme().default_soft))
                        .on_press(move || {
                            open.set(false);
                            cx.emit(FilterPickerEvent::Select {
                                value: emitted.clone(),
                            });
                        })
                        .child(
                            text(item)
                                .text_size(px(13.0))
                                .text_color(move || active_theme().foreground),
                        ),
                );
            }
            Some(
                overlay()
                    .anchor(&input_ref)
                    .placement(Placement::Bottom)
                    .align(Align::Start)
                    .offset(px(6.0))
                    .on_press_outside(move |_: &Point<Points>| open.set(false))
                    .on_cancel(move || open.set(false))
                    .child(overlay_pop(
                        box_view,
                        exiting.get(),
                        0.95,
                        0.0,
                        -4.0,
                        DUR_CONTROL,
                        DUR_FAST,
                    ))
                    .into_element(),
            )
        }))
}

#[component]
pub fn Autocomplete(props: FilterPickerProps, cx: Scope<FilterPickerEvent>) -> impl IntoElement {
    let label = props.label;
    let placeholder = props.placeholder;
    let query = props.query;
    let options = props.options;
    let open = signal(false);
    let input_ref = element_ref();
    let (mounted, exiting) = use_presence_signal(open, DUR_FAST);

    view()
        .flex_col()
        .gap(px(6.0))
        .w(pct(1.0))
        .child(dynamic(move || {
            let l = label.get();
            (!l.is_empty()).then(|| {
                text(l)
                    .text_size(px(13.0))
                    .text_color(move || active_theme().foreground)
                    .into_element()
            })
        }))
        .child(
            view()
                .element_ref(&input_ref)
                .flex_row()
                .items_center()
                .h(px(40.0))
                .px_3()
                .w(pct(1.0))
                .rounded(move || px(active_theme().radius_3xl()))
                .bg(move || active_theme().field_background)
                .border(px(1.0))
                .border_color(move || active_theme().border)
                .child(
                    nsh_core::element::input()
                        .flex_1()
                        .h(pct(1.0))
                        .value(move || query.get().to_string())
                        .placeholder(move || placeholder.get().to_string())
                        .text_size(px(14.0))
                        .text_color(move || active_theme().field_foreground)
                        .on_focus(move || open.set(true))
                        .on_change(move |v: &str| {
                            open.set(true);
                            cx.emit(FilterPickerEvent::QueryChange {
                                query: v.to_owned(),
                            });
                        }),
                ),
        )
        .child(dynamic(move || {
            if !mounted.get() {
                return None;
            }
            let q = query.get().to_lowercase();
            let filtered: Vec<String> = parse_csv_options(&options.get())
                .into_iter()
                .filter(|o| q.is_empty() || o.to_lowercase().contains(&q))
                .collect();
            if filtered.is_empty() {
                return None;
            }
            let mut box_view = view()
                .flex_col()
                .min_w(px(240.0))
                .p(px(4.0))
                .gap(px(2.0))
                .rounded(move || px(active_theme().radius_2xl()))
                .bg(move || active_theme().overlay)
                .shadow_xl()
                .border(px(1.0))
                .border_color(move || active_theme().border);
            for item in filtered {
                let emitted = item.clone();
                box_view = box_view.child(
                    view()
                        .role(AccessibilityRole::Button)
                        .px_3()
                        .py_2()
                        .rounded(move || px(active_theme().radius_xl()))
                        .cursor_pointer()
                        .hover(|s| s.bg(move || active_theme().accent_soft))
                        .on_press(move || {
                            open.set(false);
                            cx.emit(FilterPickerEvent::Select {
                                value: emitted.clone(),
                            });
                        })
                        .child(
                            text(item)
                                .text_size(px(13.0))
                                .text_color(move || active_theme().foreground),
                        ),
                );
            }
            Some(
                overlay()
                    .anchor(&input_ref)
                    .placement(Placement::Bottom)
                    .align(Align::Start)
                    .offset(px(6.0))
                    .on_press_outside(move |_: &Point<Points>| open.set(false))
                    .on_cancel(move || open.set(false))
                    .child(overlay_pop(
                        box_view,
                        exiting.get(),
                        0.95,
                        0.0,
                        -4.0,
                        DUR_CONTROL,
                        DUR_FAST,
                    ))
                    .into_element(),
            )
        }))
}

// ---------------------------------------------------------------------------
// NumberField, InputOTP, Slider
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum NumberFieldVariant {
    #[default]
    Primary,
    Secondary,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct NumberFieldProps {
    #[prop(default = 0.0)]
    pub value: Prop<f32>,
    #[prop(default = 0.0)]
    pub min: Prop<f32>,
    #[prop(default = 100.0)]
    pub max: Prop<f32>,
    #[prop(default = 1.0)]
    pub step: Prop<f32>,
    #[prop(default)]
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub description: Prop<SharedString>,
    #[prop(default)]
    pub disabled: Prop<bool>,
    #[prop(default)]
    pub invalid: Prop<bool>,
    #[prop(default)]
    pub required: Prop<bool>,
    #[prop(default)]
    pub variant: Prop<NumberFieldVariant>,
    #[prop(default)]
    pub full_width: Prop<bool>,
}

#[component]
pub fn NumberField(props: NumberFieldProps, cx: Scope<ValueNumberEvent>) -> impl IntoElement {
    let value = props.value;
    let min = props.min;
    let max = props.max;
    let step = props.step;
    let label = props.label;
    let description = props.description;
    let disabled = props.disabled;
    let invalid = props.invalid;
    let required = props.required;
    let variant = props.variant;
    let full_width = props.full_width;

    view()
        .flex_col()
        .gap_1()
        .child(dynamic(move || {
            let l = label.get();
            (!l.is_empty()).then(|| {
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(3.0))
                    .child(
                        text(l)
                            .text_size(px(13.0))
                            .text_color(move || active_theme().foreground),
                    )
                    .child(dynamic(move || {
                        required.get().then(|| {
                            text("*")
                                .text_color(move || active_theme().danger)
                                .into_element()
                        })
                    }))
                    .into_element()
            })
        }))
        .child(
            crate::styles::apply_shadow(
                view()
                    .flex_row()
                    .items_center()
                    .h(px(36.0))
                    .w(move || {
                        if full_width.get() {
                            pct(1.0)
                        } else {
                            Length::Auto
                        }
                    })
                    .disabled(move || disabled.get())
                    .accessibility_state(move || AccessibilityState {
                        disabled: disabled.get(),
                        invalid: invalid.get(),
                        ..AccessibilityState::default()
                    })
                    .opacity(move || {
                        if disabled.get() {
                            active_theme().disabled_opacity
                        } else {
                            1.0
                        }
                    })
                    .rounded(move || px(active_theme().field_radius))
                    .bg(move || match variant.get() {
                        NumberFieldVariant::Primary => active_theme().field_background,
                        NumberFieldVariant::Secondary => active_theme().fill,
                    })
                    .hover(|s| {
                        s.bg(move || match variant.get() {
                            NumberFieldVariant::Primary => active_theme().field_hover,
                            NumberFieldVariant::Secondary => active_theme().fill_hover,
                        })
                    })
                    .focus_within(|s| {
                        s.bg(move || match variant.get() {
                            NumberFieldVariant::Primary => active_theme().field_focus,
                            NumberFieldVariant::Secondary => active_theme().fill,
                        })
                        .border_color(move || {
                            if invalid.get() {
                                active_theme().danger
                            } else {
                                active_theme().field_border_focus
                            }
                        })
                    })
                    .border(move || {
                        px(if invalid.get() {
                            1.0
                        } else {
                            active_theme().field_border_width
                        })
                    })
                    .border_color(move || {
                        if invalid.get() {
                            active_theme().danger
                        } else {
                            active_theme().field_border
                        }
                    })
                    .overflow_hidden(),
                crate::styles::ShadowTier::Field,
                active_theme().mode,
            )
            .when(variant.get() == NumberFieldVariant::Secondary, |element| {
                element.shadow_none()
            })
            .child(
                view()
                    .role(AccessibilityRole::Button)
                    .w(px(40.0))
                    .h(pct(1.0))
                    .disabled(move || disabled.get())
                    .items_center()
                    .justify_center()
                    .bg(move || with_alpha(active_theme().field_foreground, 0.0))
                    .hover(|s| s.bg(move || with_alpha(active_theme().field_foreground, 0.1)))
                    .active(|s| s.scale(0.97))
                    .transition_colors()
                    .duration(150.0)
                    .cursor_pointer()
                    .on_press(move || {
                        if !disabled.get() {
                            let next = (value.get() - step.get()).max(min.get());
                            cx.emit(ValueNumberEvent::Change { value: next });
                        }
                    })
                    .child(
                        text("−")
                            .text_size(px(16.0))
                            .text_color(move || active_theme().foreground),
                    ),
            )
            .child(
                view()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .px_3()
                    .child(
                        text(move || format_number(value.get(), step.get()))
                            .text_size(px(14.0))
                            .text_color(move || active_theme().field_foreground),
                    ),
            )
            .child(
                view()
                    .role(AccessibilityRole::Button)
                    .w(px(40.0))
                    .h(pct(1.0))
                    .disabled(move || disabled.get())
                    .items_center()
                    .justify_center()
                    .bg(move || with_alpha(active_theme().field_foreground, 0.0))
                    .hover(|s| s.bg(move || with_alpha(active_theme().field_foreground, 0.1)))
                    .active(|s| s.scale(0.97))
                    .transition_colors()
                    .duration(150.0)
                    .cursor_pointer()
                    .on_press(move || {
                        if !disabled.get() {
                            let next = (value.get() + step.get()).min(max.get());
                            cx.emit(ValueNumberEvent::Change { value: next });
                        }
                    })
                    .child(
                        text("+")
                            .text_size(px(16.0))
                            .text_color(move || active_theme().foreground),
                    ),
            ),
        )
        .child(dynamic(move || {
            let value = description.get();
            (!value.is_empty() && !invalid.get()).then(|| {
                text(value)
                    .text_size(px(12.0))
                    .text_color(move || {
                        if invalid.get() {
                            active_theme().danger
                        } else {
                            active_theme().muted
                        }
                    })
                    .into_element()
            })
        }))
}

fn format_number(value: f32, step: f32) -> String {
    let mut precision = 0;
    let mut scaled = step.abs();
    while precision < 6 && (scaled - scaled.round()).abs() > f32::EPSILON {
        scaled *= 10.0;
        precision += 1;
    }
    format!("{value:.precision$}")
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputOtpProps {
    #[prop(default = 6)]
    pub length: Prop<u32>,
    #[prop(default)]
    pub value: Prop<SharedString>,
}

#[component]
pub fn InputOtp(props: InputOtpProps, cx: Scope<ValueStringEvent>) -> impl IntoElement {
    let length = props.length;
    let value = props.value;

    view()
        .relative()
        .items_start()
        .child(dynamic(move || {
            let n = length.get().clamp(1, 12) as usize;
            let chars: Vec<char> = value.get().chars().collect();
            let mut row = view().flex_row().gap_2();
            for i in 0..n {
                let ch = chars.get(i).copied();
                let is_active = i == chars.len().min(n.saturating_sub(1));
                row = row.child(
                    crate::styles::apply_shadow(
                        view()
                            .w(px(38.0))
                            .h(px(40.0))
                            .items_center()
                            .justify_center()
                            .rounded(move || px(active_theme().field_radius))
                            .bg(move || active_theme().field_background)
                            .hover(|s| s.bg(move || active_theme().field_hover))
                            .border(move || {
                                if is_active {
                                    px(2.0)
                                } else {
                                    px(active_theme().field_border_width)
                                }
                            })
                            .border_color(move || {
                                let t = active_theme();
                                if is_active { t.accent } else { t.field_border }
                            })
                            .transition_colors()
                            .duration(150.0),
                        crate::styles::ShadowTier::Field,
                        active_theme().mode,
                    )
                    .child(match ch {
                        Some(c) => slot_pop_in(
                            text(c.to_string())
                                .text_size(px(14.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(move || active_theme().field_foreground),
                        )
                        .into_element(),
                        None if is_active => caret_blink(
                            view()
                                .w(px(2.0))
                                .h(px(18.0))
                                .rounded(px(999.0))
                                .bg(move || active_theme().accent),
                        )
                        .into_element(),
                        None => view().into_element(),
                    }),
                );
            }
            Some(row.into_element())
        }))
        .child(
            nsh_core::element::input()
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .bottom(px(0.0))
                .text_color(Rgba {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 0.0,
                })
                .opacity(0.01)
                .max_length(move || length.get())
                .value(move || value.get().to_string())
                .on_change(move |v: &str| {
                    let trimmed: String = v.chars().take(length.get() as usize).collect();
                    cx.emit(ValueStringEvent::Change { value: trimmed });
                }),
        )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
#[prop(rename_all = "kebab-case")]
pub enum SliderFormat {
    #[default]
    Number,
    Currency,
    Percent,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct SliderProps {
    #[prop(default = 50.0)]
    pub value: Prop<f32>,
    #[prop(default = 0.0)]
    pub min: Prop<f32>,
    #[prop(default = 100.0)]
    pub max: Prop<f32>,
    #[prop(default = 5.0)]
    pub step: Prop<f32>,
    #[prop(default)]
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub disabled: Prop<bool>,
    #[prop(default)]
    pub output_format: Prop<SliderFormat>,
    #[prop(default = "USD".into())]
    pub currency: Prop<SharedString>,
    #[prop(default)]
    pub range_start: Prop<Option<f32>>,
    #[prop(default)]
    pub range_end: Prop<Option<f32>>,
    #[prop(default)]
    pub show_steps: Prop<bool>,
    #[prop(default)]
    pub marks: Prop<Vec<f32>>,
    #[prop(default)]
    pub mark_labels: Prop<Vec<SharedString>>,
}

fn format_slider_value(value: f32, step: f32, format: SliderFormat, currency: &str) -> String {
    match format {
        SliderFormat::Currency => {
            let symbol = match currency {
                "USD" | "CAD" | "AUD" => "$",
                "CNY" | "JPY" => "¥",
                "EUR" => "€",
                "GBP" => "£",
                _ => return format!("{currency} {value:.2}"),
            };
            format!("{symbol}{value:.2}")
        }
        SliderFormat::Percent => format!("{value:.0}%"),
        SliderFormat::Number => {
            if step > 0.0 && (step - step.round()).abs() > 1e-4 {
                format!("{value:.1}")
            } else {
                format!("{value:.0}")
            }
        }
    }
}

fn update_slider_range(start: f32, end: f32, next: f32, thumb: u32) -> (f32, f32) {
    if thumb == 0 {
        (next.min(end), end)
    } else {
        (start, next.max(start))
    }
}

fn quantize_slider_value(raw: f32, min: f32, max: f32, step: f32) -> f32 {
    let max = max.max(min);
    if step > 0.0 {
        (((raw - min) / step).round() * step + min).clamp(min, max)
    } else {
        raw.clamp(min, max)
    }
}

/// HeroUI v3 slider with controlled single-value or dual-thumb range interaction.
#[component]
pub fn Slider(props: SliderProps, cx: Scope<SliderEvent>) -> impl IntoElement {
    let value = props.value;
    let min = props.min;
    let max = props.max;
    let step = props.step;
    let label = props.label;
    let disabled = props.disabled;
    let output_format = props.output_format;
    let currency = props.currency;
    let range_start = props.range_start;
    let range_end = props.range_end;
    let show_steps = props.show_steps;
    let marks = props.marks;
    let mark_labels = props.mark_labels;

    let rail_width = stored(0.0_f32);
    let drag_from = stored(None::<f32>);
    let active_thumb = signal(0_u32);
    let dragging = signal(false);
    let pending = signal(None::<f32>);
    let pending_range = signal(None::<(f32, f32)>);

    let range_enabled = move || range_start.get().is_some() && range_end.get().is_some();
    let shown = move || pending.get().unwrap_or_else(|| value.get());
    let start_value = move || {
        pending_range
            .get()
            .map(|v| v.0)
            .or_else(|| range_start.get())
            .unwrap_or_else(|| value.get())
    };
    let end_value = move || {
        pending_range
            .get()
            .map(|v| v.1)
            .or_else(|| range_end.get())
            .unwrap_or_else(|| value.get())
    };
    let ratio_for = move |v: f32| {
        let lo = min.get();
        let hi = max.get();
        ((v - lo) / (hi - lo).max(0.001)).clamp(0.0, 1.0)
    };
    let ratio = move || ratio_for(shown());
    let start_ratio = move || ratio_for(start_value());
    let end_ratio = move || ratio_for(end_value());
    let filled = move |v| {
        let (lo, hi) = if range_enabled() {
            (start_value(), end_value())
        } else {
            (min.get(), shown())
        };
        v >= lo - 1e-5 && v <= hi + 1e-5
    };

    let apply_value = move |next: f32| {
        if disabled.get_untracked() {
            return;
        }
        let lo = min.get_untracked();
        let hi = max.get_untracked().max(lo);
        let next = next.clamp(lo, hi);
        if range_enabled() {
            let old_start = start_value();
            let old_end = end_value();
            let thumb = active_thumb.get();
            let (next_start, next_end) = update_slider_range(old_start, old_end, next, thumb);
            if (next_start, next_end) != (old_start, old_end) {
                pending_range.set(Some((next_start, next_end)));
                cx.emit(SliderEvent::Change {
                    value: if thumb == 0 { next_start } else { next_end },
                    thumb: Some(thumb),
                });
            }
        } else if pending.get_untracked() != Some(next) {
            pending.set(Some(next));
            cx.emit(SliderEvent::Change {
                value: next,
                thumb: None,
            });
        }
    };

    let apply_at = move |at_px: f32| {
        if disabled.get_untracked() {
            return;
        }
        let width = rail_width.get();
        if width <= 0.0 {
            return;
        }
        let lo = min.get_untracked();
        let hi = max.get_untracked().max(lo);
        let raw = lo + (hi - lo) * (at_px / width).clamp(0.0, 1.0);
        apply_value(quantize_slider_value(raw, lo, hi, step.get_untracked()));
    };
    let end_drag = move || {
        drag_from.replace(None);
        dragging.set(false);
        pending.set(None);
        pending_range.set(None);
    };

    let thumb = move |index| {
        let current_value = move || {
            if index == 1 {
                end_value()
            } else if range_enabled() {
                start_value()
            } else {
                shown()
            }
        };
        view()
            .absolute()
            .top(relative(0.5))
            .w(px(24.0))
            .h(px(16.0))
            .rounded(move || px(active_theme().radius_lg()))
            .bg(move || active_theme().accent_foreground)
            .shadow_sm()
            .pointer_events(PointerEvents::None)
            .translate_x(relative(-0.5))
            .translate_y(relative(-0.5))
            .style_with(move |s| {
                let s = s.left(relative(ratio_for(current_value())));
                if dragging.get() && active_thumb.get() == index && !effective_reduce_motion() {
                    s.scale(0.9)
                } else {
                    s
                }
            })
            .accessible(true)
            .role(AccessibilityRole::Adjustable)
            .focusable(move || !disabled.get())
            .disabled(move || disabled.get())
            .label(move || label.get())
            .accessibility_value(move || {
                Some(AccessibilityValue {
                    min: Some(if index == 1 { start_value() } else { min.get() }),
                    max: Some(if index == 0 && range_enabled() {
                        end_value()
                    } else {
                        max.get()
                    }),
                    now: Some(current_value()),
                    ..AccessibilityValue::default()
                })
            })
            .focus_visible(|s| {
                s.outline(px(2.0))
                    .outline_offset(px(2.0))
                    .outline_color(move || active_theme().focus)
            })
            .capture_keys(KeyCapture::keys(
                [
                    "left", "right", "up", "down", "pageup", "pagedown", "home", "end",
                ]
                .map(|key| {
                    nsh_core::keymap::Keystroke::parse_with(key, false).expect("valid slider key")
                }),
            ))
            .on_key_down(move |event: &KeyEvent| {
                if disabled.get_untracked() {
                    return;
                }
                let current = current_value();
                let lo = min.get_untracked();
                let hi = max.get_untracked().max(lo);
                let amount = if step.get_untracked() > 0.0 {
                    step.get_untracked()
                } else {
                    (hi - lo).max(0.01) / 100.0
                };
                let next = match event.key.as_str() {
                    "ArrowRight" | "ArrowUp" => Some(current + amount),
                    "ArrowLeft" | "ArrowDown" => Some(current - amount),
                    "PageUp" => Some(current + amount * 10.0),
                    "PageDown" => Some(current - amount * 10.0),
                    "Home" => Some(lo),
                    "End" => Some(hi),
                    _ => None,
                };
                if let Some(next) = next {
                    active_thumb.set(index);
                    apply_value(quantize_slider_value(next, lo, hi, step.get_untracked()));
                    pending.set(None);
                    pending_range.set(None);
                }
            })
    };

    view()
        .flex_col()
        .gap_2()
        .w(pct(1.0))
        .opacity(move || {
            if disabled.get() {
                active_theme().disabled_opacity
            } else {
                1.0
            }
        })
        .child(
            view()
                .flex_row()
                .justify_between()
                .items_center()
                .child(
                    text(move || label.get())
                        .text_size(px(13.0))
                        .text_color(move || active_theme().foreground),
                )
                .child(
                    text(move || {
                        let format = output_format.get();
                        let step = step.get();
                        let code = currency.get();
                        if range_enabled() {
                            format!(
                                "{} – {}",
                                format_slider_value(start_value(), step, format, code.as_str()),
                                format_slider_value(end_value(), step, format, code.as_str())
                            )
                        } else {
                            format_slider_value(shown(), step, format, code.as_str())
                        }
                    })
                    .text_size(px(12.0))
                    .text_color(move || active_theme().muted),
                ),
        )
        .child(
            view().w(pct(1.0)).px(px(10.0)).child(
                view()
                    .relative()
                    .w(pct(1.0))
                    .h(px(28.0))
                    .flex_row()
                    .items_center()
                    .cursor_pointer()
                    .on_layout(move |frame: &Bounds<Points>| {
                        rail_width.replace(frame.size.width.0.max(0.0));
                    })
                    .claim_touches(TouchClaim::on_start().ask(move |request: &ClaimRequest| {
                        if !disabled.get_untracked() {
                            request.claim();
                        }
                    }))
                    .keep_touches(true)
                    .on_responder_grant(move |e: &ResponderEvent| {
                        let at = e.location.x.0;
                        drag_from.replace(Some(at));
                        if range_enabled() {
                            let point = (at / rail_width.get().max(1.0)).clamp(0.0, 1.0);
                            active_thumb.set(
                                if (point - start_ratio()).abs() <= (point - end_ratio()).abs() {
                                    if start_ratio() == end_ratio() && point > end_ratio() {
                                        1
                                    } else {
                                        0
                                    }
                                } else {
                                    1
                                },
                            );
                        }
                        dragging.set(true);
                        apply_at(at);
                    })
                    .on_responder_move(move |e: &ResponderEvent| {
                        if let Some(from) = drag_from.get() {
                            apply_at(from + e.gesture.delta.x.0);
                        }
                    })
                    .on_responder_release(move |_: &ResponderEvent| end_drag())
                    .on_responder_terminate(move |_: &ResponderEvent| end_drag())
                    .child(
                        view()
                            .relative()
                            .w(pct(1.0))
                            .h(px(20.0))
                            .rounded(move || px(active_theme().radius_xl()))
                            .bg(move || active_theme().default)
                            .overflow_hidden()
                            .pointer_events(PointerEvents::None)
                            .child(
                                view()
                                    .h(pct(1.0))
                                    .ml(move || {
                                        pct(if range_enabled() { start_ratio() } else { 0.0 })
                                    })
                                    .w(move || {
                                        pct(if range_enabled() {
                                            (end_ratio() - start_ratio()).max(0.0)
                                        } else {
                                            ratio()
                                        })
                                    })
                                    .rounded(px(999.0))
                                    .bg(move || active_theme().accent),
                            ),
                    )
                    .child(dynamic(move || {
                        let lo = min.get();
                        let hi = max.get();
                        let increment = step.get();
                        let count = ((hi - lo) / increment + 1e-5).floor();
                        if !show_steps.get() || increment <= 0.0 || !(0.0..1000.0).contains(&count)
                        {
                            return None;
                        }
                        let mut dots = view()
                            .absolute()
                            .inset_0()
                            .pointer_events(PointerEvents::None);
                        for index in 0..=count as u32 {
                            let value = lo + increment * index as f32;
                            dots = dots.child(
                                view()
                                    .absolute()
                                    .top(relative(0.5))
                                    .left(relative(ratio_for(value)))
                                    .translate_x(relative(-0.5))
                                    .translate_y(relative(-0.5))
                                    .w(px(3.0))
                                    .h(px(3.0))
                                    .rounded(px(99.0))
                                    .bg(move || {
                                        let theme = active_theme();
                                        with_alpha(
                                            if filled(value) {
                                                theme.accent_foreground
                                            } else {
                                                theme.muted
                                            },
                                            0.25,
                                        )
                                    }),
                            );
                        }
                        Some(dots)
                    }))
                    .child(thumb(0))
                    .child(dynamic(move || range_enabled().then(|| thumb(1)))),
            ),
        )
        .child(dynamic(move || {
            let marks = marks.get();
            let labels = mark_labels.get();
            let lo = min.get();
            let hi = max.get();
            let mut values = marks
                .into_iter()
                .enumerate()
                .filter(|(_, value)| value.is_finite() && *value >= lo && *value <= hi)
                .peekable();
            values.peek()?;
            let mut row = view().relative().h(px(16.0)).mx(px(10.0));
            for (index, value) in values {
                let label = labels.get(index).cloned();
                row = row.child(
                    text(move || {
                        label.clone().unwrap_or_else(|| {
                            format_slider_value(
                                value,
                                step.get(),
                                output_format.get(),
                                currency.get().as_str(),
                            )
                            .into()
                        })
                    })
                    .absolute()
                    .left(relative(ratio_for(value)))
                    .translate_x(relative(-0.5))
                    .text_size(px(12.0))
                    .whitespace_nowrap()
                    .text_color(move || {
                        if filled(value) {
                            active_theme().foreground
                        } else {
                            active_theme().muted
                        }
                    }),
                );
            }
            Some(row)
        }))
}

// ---------------------------------------------------------------------------
// Toast Queue & Toaster (1:1 port of official `toast.css`)
// ---------------------------------------------------------------------------

/// All 6 official HeroUI v3 `ToastRegion` placements.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ToastPlacement {
    Top,
    #[prop(rename = "top-start")]
    TopStart,
    #[prop(rename = "top-end")]
    TopEnd,
    Bottom,
    #[prop(rename = "bottom-start")]
    BottomStart,
    #[default]
    #[prop(rename = "bottom-end")]
    BottomEnd,
}

#[derive(Clone)]
pub struct ToastItem {
    pub id: u64,
    pub title: String,
    pub description: String,
    pub color: HeroColor,
    pub loading: bool,
    pub swapped: bool,
    pub exiting: bool,
    pub timeout_ms: u64,
    pub action_label: Option<String>,
    pub on_action: Option<Rc<dyn Fn()>>,
}

impl std::fmt::Debug for ToastItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ToastItem")
            .field("id", &self.id)
            .field("title", &self.title)
            .field("description", &self.description)
            .field("color", &self.color)
            .field("loading", &self.loading)
            .field("exiting", &self.exiting)
            .finish()
    }
}

impl PartialEq for ToastItem {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
            && self.title == other.title
            && self.description == other.description
            && self.color == other.color
            && self.loading == other.loading
            && self.swapped == other.swapped
            && self.exiting == other.exiting
            && self.timeout_ms == other.timeout_ms
            && self.action_label == other.action_label
    }
}

/// Optional settings when pushing a toast.
#[derive(Default)]
pub struct ToastOptions {
    pub timeout_ms: Option<u64>,
    pub loading: bool,
    pub action_label: Option<String>,
    pub on_action: Option<Rc<dyn Fn()>>,
}

const DEFAULT_TOAST_TIMEOUT_MS: u64 = 4000;
const MAX_VISIBLE_TOASTS: usize = 3;

thread_local! {
    static TOAST_SIGNAL: RefCell<Option<(nsh_core::element::reactive::Owner, Signal<Vec<ToastItem>>)>> = const { RefCell::new(None) };
    static TOAST_PLACEMENT: RefCell<Option<(nsh_core::element::reactive::Owner, Signal<ToastPlacement>)>> = const { RefCell::new(None) };
    static TOAST_HOVERED: RefCell<Option<(nsh_core::element::reactive::Owner, Signal<bool>)>> = const { RefCell::new(None) };
    static NEXT_TOAST_ID: Cell<u64> = const { Cell::new(1) };
}

fn ensure_toast_signal() -> Signal<Vec<ToastItem>> {
    TOAST_SIGNAL.with(|cell| {
        if let Some((owner, sig)) = *cell.borrow()
            && owner.is_live()
        {
            return sig;
        }
        let (owner, sig) = nsh_core::element::reactive::create_root(|| signal(Vec::new()));
        *cell.borrow_mut() = Some((owner, sig));
        sig
    })
}

fn ensure_toast_placement() -> Signal<ToastPlacement> {
    TOAST_PLACEMENT.with(|cell| {
        if let Some((owner, sig)) = *cell.borrow()
            && owner.is_live()
        {
            return sig;
        }
        let (owner, sig) =
            nsh_core::element::reactive::create_root(|| signal(ToastPlacement::BottomEnd));
        *cell.borrow_mut() = Some((owner, sig));
        sig
    })
}

fn ensure_toast_hovered() -> Signal<bool> {
    TOAST_HOVERED.with(|cell| {
        if let Some((owner, sig)) = *cell.borrow()
            && owner.is_live()
        {
            return sig;
        }
        let (owner, sig) = nsh_core::element::reactive::create_root(|| signal(false));
        *cell.borrow_mut() = Some((owner, sig));
        sig
    })
}

/// Update the active [`ToastPlacement`] for the global [`Toaster`].
pub fn set_toast_placement(placement: ToastPlacement) {
    ensure_toast_placement().set(placement);
}

/// Read the active [`ToastPlacement`].
pub fn toast_placement() -> ToastPlacement {
    ensure_toast_placement().get()
}

fn schedule_auto_dismiss(id: u64, timeout_ms: u64) {
    if timeout_ms == 0 {
        return;
    }
    let hovered = ensure_toast_hovered();
    let sig = ensure_toast_signal();
    spawn(async move {
        let mut remaining = timeout_ms;
        while remaining > 0 {
            timer(Duration::from_millis(100)).await;
            let alive = sig
                .get_untracked()
                .iter()
                .find(|t| t.id == id && !t.exiting && !t.loading)
                .is_some();
            if !alive {
                return;
            }
            if !hovered.get_untracked() {
                remaining = remaining.saturating_sub(100);
            }
        }
        dismiss_toast(id);
    });
}

pub fn push_toast_with(
    title: impl Into<String>,
    description: impl Into<String>,
    color: HeroColor,
    options: ToastOptions,
) -> u64 {
    let id = NEXT_TOAST_ID.with(|c| {
        let v = c.get();
        c.set(v + 1);
        v
    });
    let timeout_ms = if options.loading {
        0
    } else {
        options.timeout_ms.unwrap_or(DEFAULT_TOAST_TIMEOUT_MS)
    };
    let sig = ensure_toast_signal();
    let mut items = sig.get_untracked();
    items.push(ToastItem {
        id,
        title: title.into(),
        description: description.into(),
        color,
        loading: options.loading,
        swapped: false,
        exiting: false,
        timeout_ms,
        action_label: options.action_label,
        on_action: options.on_action,
    });
    sig.set(items);
    if timeout_ms > 0 {
        schedule_auto_dismiss(id, timeout_ms);
    }
    id
}

pub fn push_toast(
    title: impl Into<String>,
    description: impl Into<String>,
    color: HeroColor,
) -> u64 {
    push_toast_with(title, description, color, ToastOptions::default())
}

/// Update an existing toast (used for promise/async loading -> success/danger transitions).
pub fn update_toast(
    id: u64,
    title: impl Into<String>,
    description: impl Into<String>,
    color: HeroColor,
    loading: bool,
    timeout_ms: Option<u64>,
) {
    let sig = ensure_toast_signal();
    let mut items = sig.get_untracked();
    let mut should_schedule = None;
    if let Some(item) = items.iter_mut().find(|t| t.id == id) {
        let was_loading = item.loading;
        item.title = title.into();
        item.description = description.into();
        item.color = color;
        item.loading = loading;
        if was_loading && !loading {
            item.swapped = true;
        }
        let next_timeout = if loading {
            0
        } else {
            timeout_ms.unwrap_or(DEFAULT_TOAST_TIMEOUT_MS)
        };
        item.timeout_ms = next_timeout;
        if next_timeout > 0 {
            should_schedule = Some(next_timeout);
        }
    }
    sig.set(items);
    if let Some(ms) = should_schedule {
        schedule_auto_dismiss(id, ms);
    }
}

/// Gracefully dismiss a toast with official exit animation (`250ms` frontmost / `200ms` behind).
pub fn dismiss_toast(id: u64) {
    let sig = ensure_toast_signal();
    let mut items = sig.get_untracked();
    let Some(pos) = items.iter().position(|t| t.id == id && !t.exiting) else {
        return;
    };
    let is_front = pos + 1 == items.len();
    if effective_reduce_motion() {
        items.remove(pos);
        sig.set(items);
        return;
    }
    items[pos].exiting = true;
    sig.set(items);
    let wait_ms = if is_front { 250 } else { 200 };
    spawn(async move {
        timer(Duration::from_millis(wait_ms)).await;
        let mut cur = sig.get_untracked();
        cur.retain(|t| t.id != id);
        sig.set(cur);
    });
}

fn toast_indicator_icon(color: HeroColor, tint: Rgba) -> impl IntoElement {
    let hex = rgba_hex(tint);
    let path = match color {
        HeroColor::Success => {
            r#"<circle cx="12" cy="12" r="9"/><path d="m8.5 12.5 2.2 2.2 4.8-5.2"/>"#
        }
        HeroColor::Warning => {
            r#"<path d="M12 3 2.5 19.5h19L12 3Z"/><path d="M12 9v4.5M12 16.5h.01"/>"#
        }
        HeroColor::Danger => {
            r#"<circle cx="12" cy="12" r="9"/><path d="m9.5 9.5 5 5M14.5 9.5l-5 5"/>"#
        }
        HeroColor::Accent | HeroColor::Default => {
            r#"<circle cx="12" cy="12" r="9"/><path d="M12 8h.01M12 11.5v5"/>"#
        }
    };
    let markup = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="{hex}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">{path}</svg>"#
    );
    inline_svg(markup, 16.0)
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToasterProps {}

#[component]
pub fn Toaster(_props: ToasterProps) -> impl IntoElement {
    let sig = ensure_toast_signal();
    let placement_sig = ensure_toast_placement();
    let hovered = ensure_toast_hovered();
    let entered_ids = stored(Vec::<u64>::new());

    dynamic(move || {
        let items = sig.get();
        if items.is_empty() {
            hovered.set(false);
            entered_ids.replace(Vec::new());
            return None;
        }
        let prev_entered = entered_ids.get();
        let next_entered: Vec<u64> = items.iter().map(|t| t.id).collect();
        entered_ids.replace(next_entered);
        let placement = placement_sig.get();
        let is_top = matches!(
            placement,
            ToastPlacement::Top | ToastPlacement::TopStart | ToastPlacement::TopEnd
        );
        let dir: f32 = if is_top { 1.0 } else { -1.0 };
        let vw = nsh_core::element::window().width.0;
        let is_mobile = vw < 640.0;
        let card_w = if is_mobile {
            (vw - 32.0).max(240.0)
        } else {
            356.0
        };
        let is_expanded = hovered.get();
        let total = items.len();
        let card_est_h = 70.0_f32;
        let container_h = if is_expanded {
            (total.min(MAX_VISIBLE_TOASTS + 2) as f32) * (card_est_h + 12.0)
        } else {
            card_est_h + ((total.min(MAX_VISIBLE_TOASTS) - 1) as f32) * 14.0
        };

        let mut region = view()
            .absolute()
            .w(px(card_w))
            .h(px(container_h))
            .pointer_events(PointerEvents::Auto)
            .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
            .on_mouse_leave(move |_: &MouseEvent| hovered.set(false));

        region = match placement {
            ToastPlacement::BottomEnd => region.bottom(px(16.0)).right(px(16.0)),
            ToastPlacement::BottomStart => region.bottom(px(16.0)).left(px(16.0)),
            ToastPlacement::Bottom => region
                .bottom(px(16.0))
                .left(px(((vw - card_w) * 0.5).max(16.0))),
            ToastPlacement::TopEnd => region.top(px(16.0)).right(px(16.0)),
            ToastPlacement::TopStart => region.top(px(16.0)).left(px(16.0)),
            ToastPlacement::Top => region
                .top(px(16.0))
                .left(px(((vw - card_w) * 0.5).max(16.0))),
        };

        // Render oldest first so frontmost paints on top in stacking order.
        for (i, item) in items.iter().enumerate() {
            let depth = total - 1 - i;
            let is_front = depth == 0;
            let hidden = depth >= MAX_VISIBLE_TOASTS && !is_expanded;
            let id = item.id;
            let color = item.color;
            let is_loading = item.loading;
            let is_swapped = item.swapped;
            let is_exiting = item.exiting;
            let title_str = item.title.clone();
            let desc_str = item.description.clone();
            let action_lbl = item.action_label.clone();
            let action_cb = item.on_action.clone();

            let target_y = if is_expanded {
                (depth as f32) * (card_est_h + 10.0) * dir
            } else {
                (depth.min(MAX_VISIBLE_TOASTS - 1) as f32) * 12.0 * dir
            };
            let target_scale = if is_expanded {
                1.0
            } else {
                (1.0 - (depth as f32) * 0.05).max(0.85)
            };
            let target_opacity = if hidden || is_exiting { 0.0 } else { 1.0 };

            let enter_y = if is_exiting {
                if is_front {
                    target_y - 36.0 * dir
                } else {
                    target_y
                }
            } else {
                target_y
            };
            let anim_scale = if is_exiting && !is_front {
                target_scale * 0.96
            } else {
                target_scale
            };

            let already_entered = prev_entered.contains(&id);
            let start_y = if is_exiting || already_entered {
                target_y
            } else {
                target_y - 32.0 * dir
            };
            let ty = animated_value(start_y);
            let sc = animated_value(if is_exiting { target_scale } else { anim_scale });
            let op = animated_value(if is_exiting || already_entered {
                target_opacity
            } else {
                0.0
            });
            if !effective_reduce_motion() && (is_exiting || !already_entered) {
                let dur_pos = if is_exiting {
                    if is_front { 250.0 } else { 200.0 }
                } else {
                    350.0
                };
                let _ = Animation::parallel([
                    Animation::timing(&ty, enter_y, Timing::new(dur_pos, bezier(EASE_OUT_FLUID))),
                    Animation::timing(
                        &sc,
                        anim_scale,
                        Timing::new(dur_pos, bezier(EASE_OUT_FLUID)),
                    ),
                    Animation::timing(
                        &op,
                        target_opacity,
                        Timing::new(150.0, bezier(EASE_OUT_FLUID)),
                    ),
                ])
                .start();
            } else {
                ty.set(enter_y);
                sc.set(anim_scale);
                op.set(target_opacity);
            }

            let t = active_theme();
            let tint = match color {
                HeroColor::Default => t.overlay_foreground,
                c => soft_fg(t, c),
            };
            let title_color = match color {
                HeroColor::Default => t.overlay_foreground,
                c => soft_fg(t, c),
            };

            let indicator_el = if is_loading {
                view()
                    .w(px(16.0))
                    .h(px(16.0))
                    .items_center()
                    .justify_center()
                    .child(
                        inline_svg(
                            format!(
                                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="{}" stroke-width="2.5" stroke-linecap="round"><path d="M12 3a9 9 0 1 0 9 9"/></svg>"#,
                                rgba_hex(t.muted)
                            ),
                            16.0,
                        )
                        .animate_spin(),
                    )
                    .into_element()
            } else if is_swapped {
                indicator_swap_in(view().child(toast_indicator_icon(color, tint))).into_element()
            } else {
                toast_indicator_icon(color, tint).into_element()
            };

            let action_el = action_lbl.map(|lbl| {
                let cb = action_cb.clone();
                view()
                    .role(AccessibilityRole::Button)
                    .h(px(28.0))
                    .px_3()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .rounded(px(999.0))
                    .bg(move || active_theme().default)
                    .hover(|s| s.bg(move || active_theme().default_hover))
                    .transition_colors()
                    .duration(150.0)
                    .cursor_pointer()
                    .on_press(move || {
                        if let Some(f) = &cb {
                            f();
                        }
                        dismiss_toast(id);
                    })
                    .child(
                        text(lbl)
                            .text_size(px(12.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(move || active_theme().default_foreground),
                    )
            });

            let show_content = is_front || is_expanded;
            let show_close = (is_front || is_expanded) && is_expanded && !is_exiting;
            let radius = t.radius_3xl().min(32.0);

            let content_col = view()
                .flex_1()
                .min_w(px(0.0))
                .flex_col()
                .gap(px(2.0))
                .opacity(if show_content { 1.0 } else { 0.0 })
                .child(
                    text(title_str)
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(title_color),
                )
                .child((!desc_str.is_empty()).then(|| {
                    text(desc_str)
                        .text_size(px(13.0))
                        .line_height(px(18.0))
                        .text_color(move || active_theme().muted)
                }))
                .child(
                    is_mobile
                        .then_some(action_el.clone())
                        .flatten()
                        .map(|a| view().pt_2().child(a)),
                );

            let mut card = view()
                .absolute()
                .left(px(0.0))
                .right(px(0.0))
                .px_4()
                .py_3()
                .rounded(px(radius))
                .bg(move || active_theme().surface)
                .border(px(1.0))
                .border_color(move || with_alpha(active_theme().border, 0.7))
                .shadow_lg()
                .flex_row()
                .items_start()
                .gap_2()
                .pointer_events(if hidden || is_exiting {
                    PointerEvents::None
                } else {
                    PointerEvents::Auto
                })
                .child(view().p(px(2.0)).flex_shrink_0().child(indicator_el))
                .child(content_col)
                .child((!is_mobile).then_some(action_el).flatten())
                // Floating circular close button at `-end-1 -top-1` revealed on hover
                .child(
                    view()
                        .role(AccessibilityRole::Button)
                        .label("Dismiss notification")
                        .absolute()
                        .top(px(-5.0))
                        .right(px(-5.0))
                        .w(px(20.0))
                        .h(px(20.0))
                        .items_center()
                        .justify_center()
                        .rounded(px(999.0))
                        .bg(move || active_theme().overlay)
                        .border(px(1.0))
                        .border_color(move || active_theme().border)
                        .shadow_sm()
                        .opacity(if show_close { 1.0 } else { 0.0 })
                        .transition_opacity()
                        .duration(150.0)
                        .cursor_pointer()
                        .pointer_events(if show_close {
                            PointerEvents::Auto
                        } else {
                            PointerEvents::None
                        })
                        .hover(|s| s.bg(move || active_theme().default))
                        .on_press(move || dismiss_toast(id))
                        .child(icon_x(active_theme().muted, 11.0)),
                )
                .bind_transform(TransformKind::TranslateY, &ty)
                .bind_transform(TransformKind::Scale, &sc)
                .bind_opacity(&op);

            card = if is_top {
                card.top(px(0.0))
            } else {
                card.bottom(px(0.0))
            };

            region = region.child(card);
        }

        let front_id = items.last().map(|t| t.id);
        Some(
            overlay()
                .inset_0()
                .pointer_events(PointerEvents::BoxNone)
                .escape_only(true)
                .on_cancel(move || {
                    if let Some(fid) = front_id {
                        dismiss_toast(fid);
                    }
                })
                .child(region)
                .into_element(),
        )
    })
}

#[cfg(test)]
mod slider_tests {
    use super::{
        SliderFormat, format_number, format_slider_value, quantize_slider_value,
        update_slider_range,
    };

    #[test]
    fn number_field_respects_fractional_step_precision() {
        assert_eq!(format_number(1.5, 0.1), "1.5");
        assert_eq!(format_number(1.25, 0.01), "1.25");
        assert_eq!(format_number(2.0, 1.0), "2");
    }

    #[test]
    fn slider_output_formats_number_currency_and_percent() {
        assert_eq!(
            format_slider_value(60.0, 1.0, SliderFormat::Number, "USD"),
            "60"
        );
        assert_eq!(
            format_slider_value(60.0, 0.1, SliderFormat::Number, "USD"),
            "60.0"
        );
        assert_eq!(
            format_slider_value(60.0, 1.0, SliderFormat::Currency, "USD"),
            "$60.00"
        );
        assert_eq!(
            format_slider_value(42.0, 1.0, SliderFormat::Percent, "USD"),
            "42%"
        );
        assert_eq!(
            format_slider_value(42.0, 1.0, SliderFormat::Currency, "CHF"),
            "CHF 42.00"
        );
    }

    #[test]
    fn slider_values_snap_to_steps_and_clamp_to_bounds() {
        assert_eq!(quantize_slider_value(14.0, 0.0, 100.0, 10.0), 10.0);
        assert_eq!(quantize_slider_value(19.0, 0.0, 95.0, 10.0), 20.0);
        assert_eq!(quantize_slider_value(111.0, 0.0, 100.0, 10.0), 100.0);
        assert_eq!(quantize_slider_value(-11.0, -20.0, 20.0, 0.0), -11.0);
    }

    #[test]
    fn range_thumb_updates_cannot_cross_the_other_thumb() {
        assert_eq!(update_slider_range(25.0, 75.0, 80.0, 0), (75.0, 75.0));
        assert_eq!(update_slider_range(25.0, 75.0, 20.0, 1), (25.0, 25.0));
        assert_eq!(update_slider_range(25.0, 75.0, 50.0, 0), (50.0, 75.0));
        assert_eq!(update_slider_range(25.0, 75.0, 50.0, 1), (25.0, 50.0));
    }
}
