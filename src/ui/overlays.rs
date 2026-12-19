//! Batch 5: 1:1 ports of overlays, pickers, and feedback components from `@heroui/styles` 3.2.9:
//! `modal`, `alert-dialog`, `drawer`, `sheet`, `popover`, `tooltip`, `dropdown`,
//! `select`, `combo-box`, `autocomplete`, `number-field`, `input-otp`, `slider`, `toast`.

use std::cell::{Cell, RefCell};

use nsh_core::prelude::*;

use crate::motion::{
    DUR_CONTROL, DUR_PANEL, drawer_slide_in, overlay_fade_in, overlay_pop_in, toast_enter,
};
use crate::theme::{active_theme, with_alpha};
use crate::ui::helpers::{HeroColor, clear, icon_chevron_down, icon_x, pct, solid_colors};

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

// ---------------------------------------------------------------------------
// Modal & AlertDialog (modal.css, alert-dialog.css)
// ---------------------------------------------------------------------------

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
    pub children: Prop<Children>,
}

#[component]
pub fn Modal(props: ModalProps, cx: Scope<OpenChangeEvent>) -> impl IntoElement {
    let open = props.open;
    let title = props.title;
    let desc = props.description;
    let max_w = props.max_width;

    dynamic(move || {
        if !open.get() {
            return None;
        }
        Some(
            overlay()
                .inset_0()
                .on_cancel(move || cx.emit(OpenChangeEvent::Close))
                .child(
                    overlay_fade_in(
                        view()
                            .absolute()
                            .top(px(0.0))
                            .left(px(0.0))
                            .right(px(0.0))
                            .bottom(px(0.0))
                            .items_center()
                            .justify_center()
                            .p_4()
                            .bg(move || active_theme().backdrop)
                            .backdrop_blur(px(8.0))
                            .on_press(move || cx.emit(OpenChangeEvent::Close)),
                        DUR_CONTROL,
                    )
                    .child(
                        overlay_pop_in(
                            view()
                                .w(move || px(max_w.get()))
                                .flex_col()
                                .gap_4()
                                .p_6()
                                .rounded(move || px(active_theme().radius_3xl()))
                                .bg(move || active_theme().overlay)
                                .border(px(1.0))
                                .border_color(move || active_theme().border)
                                .shadow_xl()
                                .on_press(|| {}),
                            1.05,
                            0.0,
                            4.0,
                            DUR_PANEL,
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
                                        .child(icon_x(active_theme().muted, 14.0)),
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
}

#[component]
pub fn AlertDialog(props: AlertDialogProps, cx: Scope<AlertDialogEvent>) -> impl IntoElement {
    let open = props.open;
    let title = props.title;
    let desc = props.description;
    let cancel = props.cancel_label;
    let confirm = props.confirm_label;
    let status = props.status;

    dynamic(move || {
        if !open.get() {
            return None;
        }
        Some(
            overlay()
                .inset_0()
                .on_cancel(move || cx.emit(AlertDialogEvent::Cancel))
                .child(
                    overlay_fade_in(
                        view()
                            .absolute()
                            .top(px(0.0))
                            .left(px(0.0))
                            .right(px(0.0))
                            .bottom(px(0.0))
                            .items_center()
                            .justify_center()
                            .p_4()
                            .bg(move || active_theme().backdrop)
                            .backdrop_blur(px(8.0))
                            .on_press(move || cx.emit(AlertDialogEvent::Cancel)),
                        DUR_CONTROL,
                    )
                    .child(
                        overlay_pop_in(
                            view()
                                .w(px(400.0))
                                .flex_col()
                                .gap_4()
                                .p_6()
                                .rounded(move || px(active_theme().radius_3xl()))
                                .bg(move || active_theme().overlay)
                                .shadow_xl()
                                .border(px(1.0))
                                .border_color(move || active_theme().border)
                                .on_press(|| {}),
                            1.05,
                            0.0,
                            0.0,
                            DUR_PANEL,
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
    pub children: Prop<Children>,
}

#[component]
pub fn Drawer(props: DrawerProps, cx: Scope<OpenChangeEvent>) -> impl IntoElement {
    let open = props.open;
    let title = props.title;
    let placement = props.placement;
    let size = props.size;

    dynamic(move || {
        if !open.get() {
            return None;
        }
        let p = placement.get();
        let panel = view()
            .flex_col()
            .gap_4()
            .p_5()
            .bg(move || active_theme().overlay)
            .border(px(1.0))
            .border_color(move || active_theme().border)
            .w(move || match p {
                DrawerPlacement::Left | DrawerPlacement::Right => Length::from(px(size.get())),
                DrawerPlacement::Top | DrawerPlacement::Bottom => pct(1.0),
            })
            .h(move || match p {
                DrawerPlacement::Left | DrawerPlacement::Right => pct(1.0),
                DrawerPlacement::Top | DrawerPlacement::Bottom => Length::from(px(size.get())),
            })
            .on_press(|| {})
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
                            .child(icon_x(active_theme().muted, 16.0)),
                    ),
            )
            .child(props.children);

        let mut backdrop = view()
            .absolute()
            .top(px(0.0))
            .left(px(0.0))
            .right(px(0.0))
            .bottom(px(0.0))
            .bg(move || active_theme().backdrop)
            .backdrop_blur(px(6.0))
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
        let panel = drawer_slide_in(panel, dx, dy);
        let backdrop = overlay_fade_in(backdrop, DUR_CONTROL);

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
    pub children: Prop<Children>,
}

#[component]
pub fn Sheet(props: SheetProps, cx: Scope<OpenChangeEvent>) -> impl IntoElement {
    let open = props.open;
    let title = props.title;
    dynamic(move || {
        if !open.get() {
            return None;
        }
        Some(
            overlay()
                .inset_0()
                .on_cancel(move || cx.emit(OpenChangeEvent::Close))
                .child(
                    overlay_fade_in(
                        view()
                            .absolute()
                            .top(px(0.0))
                            .left(px(0.0))
                            .right(px(0.0))
                            .bottom(px(0.0))
                            .flex_col()
                            .justify_end()
                            .bg(move || active_theme().backdrop)
                            .backdrop_blur(px(6.0))
                            .on_press(move || cx.emit(OpenChangeEvent::Close)),
                        DUR_CONTROL,
                    )
                    .child(
                        drawer_slide_in(
                            view()
                                .w(pct(1.0))
                                .flex_col()
                                .gap_3()
                                .p_5()
                                .rounded(move || px(active_theme().radius_3xl()))
                                .bg(move || active_theme().overlay)
                                .shadow_xl()
                                .border(px(1.0))
                                .border_color(move || active_theme().border)
                                .on_press(|| {}),
                            0.0,
                            40.0,
                        )
                        .child(
                            view().items_center().child(
                                view()
                                    .w(px(36.0))
                                    .h(px(4.0))
                                    .rounded(px(999.0))
                                    .bg(move || active_theme().border_secondary),
                            ),
                        )
                        .child(
                            view()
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
                                        .cursor_pointer()
                                        .on_press(move || cx.emit(OpenChangeEvent::Close))
                                        .child(icon_x(active_theme().muted, 16.0)),
                                ),
                        )
                        .child(props.children),
                    ),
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
    dynamic(move || {
        open.get().then(|| {
            view()
                .flex_col()
                .gap_2()
                .p_3()
                .rounded(move || px(active_theme().radius_2xl()))
                .bg(move || active_theme().overlay)
                .border(px(1.0))
                .border_color(move || active_theme().border)
                .child(dynamic(move || {
                    let s = title.get();
                    (!s.is_empty()).then(|| {
                        text(s)
                            .text_size(px(13.0))
                            .text_color(move || active_theme().overlay_foreground)
                            .into_element()
                    })
                }))
                .child(props.children)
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

#[derive(Debug, Clone, PartialEq, Props)]
pub struct TooltipProps {
    #[prop(default)]
    pub content: Prop<SharedString>,
    #[prop(default)]
    pub open: Prop<bool>,
    #[prop(default)]
    pub placement: Prop<TooltipPlacement>,
    pub children: Prop<Children>,
}

/// HeroUI v3 `Tooltip`: wraps any trigger child with real hover (`on_mouse_enter`/`on_mouse_leave`)
/// and an anchored native `overlay()` portal; falls back to controlled `open` when used without children.
#[component]
pub fn Tooltip(props: TooltipProps) -> impl IntoElement {
    let content = props.content;
    let open = props.open;
    let placement = props.placement;
    let hovered = signal(false);
    let trigger_ref = element_ref();

    let has_trigger = !props.children.get_untracked().is_empty();
    let bubble = move || {
        let (dx, dy) = match placement.get() {
            TooltipPlacement::Top => (0.0, 4.0),
            TooltipPlacement::Bottom => (0.0, -4.0),
            TooltipPlacement::Left => (4.0, 0.0),
            TooltipPlacement::Right => (-4.0, 0.0),
        };
        overlay_pop_in(
            view()
                .px_3()
                .py(px(6.0))
                .rounded(move || px(active_theme().radius_lg()))
                .bg(move || active_theme().background_inverse)
                .shadow_md()
                .child(
                    text(move || content.get())
                        .text_size(px(12.0))
                        .text_color(move || active_theme().background),
                ),
            0.95,
            dx,
            dy,
            DUR_CONTROL,
        )
    };

    if has_trigger {
        view()
            .child(
                view()
                    .element_ref(&trigger_ref)
                    .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
                    .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
                    .child(props.children),
            )
            .child(dynamic(move || {
                (hovered.get() || open.get()).then(|| {
                    overlay()
                        .anchor(&trigger_ref)
                        .placement(placement.get().to_nsh())
                        .align(Align::Center)
                        .offset(px(8.0))
                        .pointer_events(PointerEvents::None)
                        .child(bubble())
                        .into_element()
                })
            }))
            .into_element()
    } else {
        dynamic(move || open.get().then(|| bubble().into_element())).into_element()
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

    view()
        .flex_col()
        .gap_1()
        .child(
            view()
                .element_ref(&trigger_ref)
                .role(AccessibilityRole::Button)
                .h(px(36.0))
                .px_4()
                .flex_row()
                .items_center()
                .gap_2()
                .rounded(move || px(active_theme().radius_3xl()))
                .bg(move || active_theme().default)
                .hover(|s| s.bg(move || active_theme().default_hover))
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
        .child(dynamic(move || {
            open.get().then(|| {
                overlay()
                    .anchor(&trigger_ref)
                    .placement(Placement::Bottom)
                    .align(Align::Start)
                    .offset(px(6.0))
                    .on_press_outside(move |_: &Point<Points>| cx.emit(DropdownEvent::Toggle))
                    .on_cancel(move || cx.emit(DropdownEvent::Toggle))
                    .child(overlay_pop_in(
                        view()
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
                        0.95,
                        0.0,
                        -4.0,
                        DUR_CONTROL,
                    ))
                    .into_element()
            })
        }))
}

// ---------------------------------------------------------------------------
// Select, ComboBox, Autocomplete
// ---------------------------------------------------------------------------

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
    let trigger_ref = element_ref();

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
                .element_ref(&trigger_ref)
                .role(AccessibilityRole::Button)
                .h(px(40.0))
                .px_3()
                .flex_row()
                .items_center()
                .justify_between()
                .rounded(move || px(active_theme().field_radius))
                .bg(move || active_theme().field_background)
                .border(px(1.0))
                .border_color(move || active_theme().border)
                .cursor_pointer()
                .hover(|s| s.bg(move || active_theme().field_hover))
                .transition_colors()
                .duration(150.0)
                .on_press(move || cx.emit(PickerEvent::Toggle))
                .child(
                    text(move || {
                        let v = value.get();
                        if v.is_empty() { placeholder.get() } else { v }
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
                    Some(icon_chevron_down(active_theme().muted, 15.0).into_element())
                })),
        )
        .child(dynamic(move || {
            if !open.get() {
                return None;
            }
            let opts = parse_csv_options(&options.get());
            let cur = value.get();
            let mut list = view()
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
                let is_sel = cur.as_ref() == opt.as_str();
                let emitted = opt.clone();
                list = list.child(
                    view()
                        .role(AccessibilityRole::Button)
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
                        .on_press(move || {
                            cx.emit(PickerEvent::Select {
                                value: emitted.clone(),
                            })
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
                    .on_press_outside(move |_: &Point<Points>| cx.emit(PickerEvent::Toggle))
                    .on_cancel(move || cx.emit(PickerEvent::Toggle))
                    .child(overlay_pop_in(list, 0.95, 0.0, -4.0, DUR_CONTROL))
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
            if !open.get() {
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
                    .child(overlay_pop_in(box_view, 0.95, 0.0, -4.0, DUR_CONTROL))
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
            if !open.get() {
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
                    .child(overlay_pop_in(box_view, 0.95, 0.0, -4.0, DUR_CONTROL))
                    .into_element(),
            )
        }))
}

// ---------------------------------------------------------------------------
// NumberField, InputOTP, Slider
// ---------------------------------------------------------------------------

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
}

#[component]
pub fn NumberField(props: NumberFieldProps, cx: Scope<ValueNumberEvent>) -> impl IntoElement {
    let value = props.value;
    let min = props.min;
    let max = props.max;
    let step = props.step;
    let label = props.label;

    view()
        .flex_col()
        .gap(px(6.0))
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
                .flex_row()
                .items_center()
                .h(px(40.0))
                .rounded(move || px(active_theme().field_radius))
                .bg(move || active_theme().field_background)
                .border(px(1.0))
                .border_color(move || active_theme().border)
                .overflow_hidden()
                .child(
                    view()
                        .role(AccessibilityRole::Button)
                        .w(px(38.0))
                        .h(pct(1.0))
                        .items_center()
                        .justify_center()
                        .bg(move || active_theme().default_soft)
                        .on_press(move || {
                            let next = (value.get() - step.get()).max(min.get());
                            cx.emit(ValueNumberEvent::Change { value: next });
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
                            text(move || format!("{:.0}", value.get()))
                                .text_size(px(14.0))
                                .text_color(move || active_theme().field_foreground),
                        ),
                )
                .child(
                    view()
                        .role(AccessibilityRole::Button)
                        .w(px(38.0))
                        .h(pct(1.0))
                        .items_center()
                        .justify_center()
                        .bg(move || active_theme().default_soft)
                        .on_press(move || {
                            let next = (value.get() + step.get()).min(max.get());
                            cx.emit(ValueNumberEvent::Change { value: next });
                        })
                        .child(
                            text("+")
                                .text_size(px(16.0))
                                .text_color(move || active_theme().foreground),
                        ),
                ),
        )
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
                    view()
                        .w(px(42.0))
                        .h(px(48.0))
                        .items_center()
                        .justify_center()
                        .rounded(move || px(active_theme().field_radius))
                        .bg(move || active_theme().field_background)
                        .border(px(if is_active { 2.0 } else { 1.0 }))
                        .border_color(move || {
                            let t = active_theme();
                            if is_active { t.accent } else { t.border }
                        })
                        .shadow_xs()
                        .transition_colors()
                        .duration(120.0)
                        .child(
                            text(ch.map(|c| c.to_string()).unwrap_or_default())
                                .text_size(px(18.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(move || active_theme().foreground),
                        ),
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
                .opacity(0.01)
                .max_length(move || length.get())
                .value(move || value.get().to_string())
                .on_change(move |v: &str| {
                    let trimmed: String = v.chars().take(length.get() as usize).collect();
                    cx.emit(ValueStringEvent::Change { value: trimmed });
                }),
        )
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
}

/// HeroUI v3 `Slider` with native continuous pointer/touch dragging via NSH responder events.
#[component]
pub fn Slider(props: SliderProps, cx: Scope<ValueNumberEvent>) -> impl IntoElement {
    let value = props.value;
    let min = props.min;
    let max = props.max;
    let step = props.step;
    let label = props.label;
    let disabled = props.disabled;

    let rail_width = stored(0.0_f32);
    let drag_from = stored(None::<f32>);
    let dragging = signal(false);
    let pending = signal(None::<f32>);

    let shown = move || pending.get().unwrap_or_else(|| value.get());
    let ratio = move || {
        let lo = min.get();
        let hi = max.get();
        let span = (hi - lo).max(0.001);
        ((shown() - lo) / span).clamp(0.0, 1.0)
    };

    let apply_at = move |at_px: f32| {
        if disabled.get_untracked() {
            return;
        }
        let width = rail_width.get();
        if width <= 0.0 {
            return;
        }
        let frac = (at_px / width).clamp(0.0, 1.0);
        let lo = min.get_untracked();
        let hi = max.get_untracked().max(lo);
        let raw = lo + (hi - lo) * frac;
        let st = step.get_untracked();
        let next = if st > 0.0 {
            (((raw - lo) / st).round() * st + lo).clamp(lo, hi)
        } else {
            raw.clamp(lo, hi)
        };
        if pending.get_untracked() != Some(next) {
            pending.set(Some(next));
            cx.emit(ValueNumberEvent::Change { value: next });
        }
    };

    let end_drag = move || {
        drag_from.replace(None);
        dragging.set(false);
        pending.set(None);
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
                        let v = shown();
                        let st = step.get();
                        if st > 0.0 && (st - st.round()).abs() > 1e-4 {
                            format!("{v:.1}")
                        } else {
                            format!("{v:.0}")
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
                    .accessible(true)
                    .role(AccessibilityRole::Adjustable)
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
                            .h(px(8.0))
                            .rounded(px(999.0))
                            .bg(move || active_theme().default)
                            .overflow_hidden()
                            .pointer_events(PointerEvents::None)
                            .child(
                                view()
                                    .h(pct(1.0))
                                    .w(move || pct(ratio()))
                                    .rounded(px(999.0))
                                    .bg(move || active_theme().accent),
                            ),
                    )
                    .child(
                        view()
                            .absolute()
                            .top(relative(0.5))
                            .w(px(20.0))
                            .h(px(20.0))
                            .rounded(px(999.0))
                            .bg(move || active_theme().white)
                            .border(px(2.5))
                            .border_color(move || active_theme().accent)
                            .shadow_sm()
                            .pointer_events(PointerEvents::None)
                            .translate_x(relative(-0.5))
                            .translate_y(relative(-0.5))
                            .style_with(move |s| {
                                let s = s.left(relative(ratio()));
                                if dragging.get() { s.scale(1.1) } else { s }
                            }),
                    ),
            ),
        )
}

// ---------------------------------------------------------------------------
// Toast Queue & Toaster (toast.css)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct ToastItem {
    pub id: u64,
    pub title: String,
    pub description: String,
    pub color: HeroColor,
}

thread_local! {
    static TOAST_SIGNAL: RefCell<Option<(nsh_core::element::reactive::Owner, Signal<Vec<ToastItem>>)>> = const { RefCell::new(None) };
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

pub fn push_toast(
    title: impl Into<String>,
    description: impl Into<String>,
    color: HeroColor,
) -> u64 {
    let id = NEXT_TOAST_ID.with(|c| {
        let v = c.get();
        c.set(v + 1);
        v
    });
    let sig = ensure_toast_signal();
    let mut items = sig.get_untracked();
    items.push(ToastItem {
        id,
        title: title.into(),
        description: description.into(),
        color,
    });
    sig.set(items);
    id
}

pub fn dismiss_toast(id: u64) {
    let sig = ensure_toast_signal();
    let mut items = sig.get_untracked();
    items.retain(|t| t.id != id);
    sig.set(items);
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToasterProps {}

#[component]
pub fn Toaster(_props: ToasterProps) -> impl IntoElement {
    let sig = ensure_toast_signal();
    dynamic(move || {
        let items = sig.get();
        if items.is_empty() {
            return None;
        }
        let mut stack = view()
            .absolute()
            .bottom(px(20.0))
            .right(px(20.0))
            .w(px(320.0))
            .flex_col()
            .gap_2();
        for item in items {
            let id = item.id;
            let accent = solid_colors(active_theme(), item.color).0;
            stack = stack.child(
                toast_enter(
                    view()
                        .flex_row()
                        .items_start()
                        .justify_between()
                        .gap_3()
                        .p_3()
                        .rounded(move || px(active_theme().radius_2xl()))
                        .bg(move || active_theme().overlay)
                        .border(px(1.0))
                        .border_color(with_alpha(accent, 0.35)),
                )
                .child(
                    view()
                        .flex_1()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            text(item.title)
                                .text_size(px(13.0))
                                .text_color(move || active_theme().overlay_foreground),
                        )
                        .child(dynamic(move || {
                            (!item.description.is_empty()).then(|| {
                                text(item.description.clone())
                                    .text_size(px(12.0))
                                    .text_color(move || active_theme().muted)
                                    .into_element()
                            })
                        })),
                )
                .child(
                    view()
                        .role(AccessibilityRole::Button)
                        .on_press(move || dismiss_toast(id))
                        .child(icon_x(active_theme().muted, 13.0)),
                ),
            );
        }
        Some(
            overlay()
                .inset_0()
                .pointer_events(PointerEvents::BoxNone)
                .escape_only(true)
                .child(stack.pointer_events(PointerEvents::Auto).shadow_xl())
                .into_element(),
        )
    })
}
