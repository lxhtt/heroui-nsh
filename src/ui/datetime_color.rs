//! Batch 6: 1:1 ports of date/time and color components from `@heroui/styles` 3.2.9:
//! `calendar`, `range-calendar`, `date-field`, `date-picker`, `date-range-picker`, `time-field`,
//! `color-swatch`, `color-swatch-picker`, `color-slider`, `color-area`, `color-field`, `color-picker`.

use nsh_core::prelude::*;

use crate::theme::{active_theme, parse_hex_color};
use crate::ui::helpers::{clear, icon_chevron_down, icon_chevron_right, pct, rgba_hex};

// ---------------------------------------------------------------------------
// Pure-Rust Gregorian calendar helpers (unit-tested)
// ---------------------------------------------------------------------------

pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

/// Sakamoto's algorithm returning `0 = Sunday ..= 6 = Saturday`.
pub fn weekday_of_ymd(year: i32, month: u32, day: u32) -> u32 {
    const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if month < 3 { year - 1 } else { year };
    let m = month.clamp(1, 12) as usize;
    ((y + y / 4 - y / 100 + y / 400 + T[m - 1] + day as i32).rem_euclid(7)) as u32
}

pub fn month_name(month: u32) -> &'static str {
    match month {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        12 => "December",
        _ => "January",
    }
}

pub fn format_ymd(year: i32, month: u32, day: u32) -> String {
    format!("{year:04}-{month:02}-{day:02}")
}

pub fn step_month(year: i32, month: u32, delta: i32) -> (i32, u32) {
    let total = year * 12 + (month as i32 - 1) + delta;
    let ny = total.div_euclid(12);
    let nm = (total.rem_euclid(12) + 1) as u32;
    (ny, nm)
}

// ---------------------------------------------------------------------------
// Pure-Rust HSV <-> RGB <-> Hex helpers (unit-tested)
// ---------------------------------------------------------------------------

pub fn hsv_to_rgba(h_deg: f32, s: f32, v: f32) -> Rgba {
    let h = h_deg.rem_euclid(360.0);
    let s = s.clamp(0.0, 1.0);
    let v = v.clamp(0.0, 1.0);
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r1, g1, b1) = match h as u32 {
        0..=59 => (c, x, 0.0),
        60..=119 => (x, c, 0.0),
        120..=179 => (0.0, c, x),
        180..=239 => (0.0, x, c),
        240..=299 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    Rgba {
        r: r1 + m,
        g: g1 + m,
        b: b1 + m,
        a: 1.0,
    }
}

pub fn rgba_to_hsv(c: Rgba) -> (f32, f32, f32) {
    let max = c.r.max(c.g).max(c.b);
    let min = c.r.min(c.g).min(c.b);
    let delta = max - min;
    let h = if delta <= 1e-6 {
        0.0
    } else if (max - c.r).abs() <= 1e-6 {
        60.0 * (((c.g - c.b) / delta).rem_euclid(6.0))
    } else if (max - c.g).abs() <= 1e-6 {
        60.0 * (((c.b - c.r) / delta) + 2.0)
    } else {
        60.0 * (((c.r - c.g) / delta) + 4.0)
    };
    let s = if max <= 1e-6 { 0.0 } else { delta / max };
    (h, s, max)
}

// ---------------------------------------------------------------------------
// Calendar & RangeCalendar (calendar.css, range-calendar.css)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Props)]
pub struct CalendarProps {
    #[prop(default = 2026)]
    pub year: Prop<i32>,
    #[prop(default = 12)]
    pub month: Prop<u32>,
    #[prop(default)]
    pub value: Prop<SharedString>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum DateEvent {
    Change { value: String },
    Navigate { year: i32, month: u32 },
}

#[component]
pub fn Calendar(props: CalendarProps, cx: Scope<DateEvent>) -> impl IntoElement {
    let year = props.year;
    let month = props.month;
    let value = props.value;

    view()
        .w(px(280.0))
        .flex_col()
        .gap_3()
        .p_4()
        .rounded(move || px(active_theme().radius_3xl()))
        .bg(move || active_theme().surface)
        .border(px(1.0))
        .border_color(move || active_theme().border)
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    view()
                        .role(AccessibilityRole::Button)
                        .w(px(28.0))
                        .h(px(28.0))
                        .items_center()
                        .justify_center()
                        .rounded(px(999.0))
                        .bg(move || active_theme().default_soft)
                        .on_press(move || {
                            let (ny, nm) = step_month(year.get(), month.get(), -1);
                            cx.emit(DateEvent::Navigate {
                                year: ny,
                                month: nm,
                            });
                        })
                        .child(text("‹").text_size(px(16.0))),
                )
                .child(
                    text(move || format!("{} {}", month_name(month.get()), year.get()))
                        .text_size(px(14.0))
                        .text_color(move || active_theme().foreground),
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
                        .on_press(move || {
                            let (ny, nm) = step_month(year.get(), month.get(), 1);
                            cx.emit(DateEvent::Navigate {
                                year: ny,
                                month: nm,
                            });
                        })
                        .child(text("›").text_size(px(16.0))),
                ),
        )
        .child(
            view()
                .flex_row()
                .justify_between()
                .child(weekday_cell("Su"))
                .child(weekday_cell("Mo"))
                .child(weekday_cell("Tu"))
                .child(weekday_cell("We"))
                .child(weekday_cell("Th"))
                .child(weekday_cell("Fr"))
                .child(weekday_cell("Sa")),
        )
        .child(dynamic(move || {
            let y = year.get();
            let m = month.get().clamp(1, 12);
            let sel = value.get();
            let offset = weekday_of_ymd(y, m, 1);
            let total_days = days_in_month(y, m);
            let mut grid = view().flex_col().gap_1();
            let mut day = 1u32;
            for week in 0..6 {
                if day > total_days {
                    break;
                }
                let mut row = view().flex_row().justify_between();
                for col in 0..7u32 {
                    if (week == 0 && col < offset) || day > total_days {
                        row = row.child(view().w(px(32.0)).h(px(32.0)));
                    } else {
                        let d = day;
                        let iso = format_ymd(y, m, d);
                        let is_sel = sel.as_ref() == iso.as_str();
                        row = row.child(
                            view()
                                .role(AccessibilityRole::Button)
                                .w(px(32.0))
                                .h(px(32.0))
                                .items_center()
                                .justify_center()
                                .rounded(px(999.0))
                                .bg(move || {
                                    if is_sel {
                                        active_theme().accent
                                    } else {
                                        clear()
                                    }
                                })
                                .hover(move |s| {
                                    s.bg(move || {
                                        let t = active_theme();
                                        if is_sel {
                                            t.accent_hover
                                        } else {
                                            t.default_soft
                                        }
                                    })
                                })
                                .transition_colors()
                                .duration(120.0)
                                .cursor_pointer()
                                .on_press(move || cx.emit(DateEvent::Change { value: iso.clone() }))
                                .child(text(d.to_string()).text_size(px(12.0)).text_color(
                                    move || {
                                        let t = active_theme();
                                        if is_sel {
                                            t.accent_foreground
                                        } else {
                                            t.foreground
                                        }
                                    },
                                )),
                        );
                        day += 1;
                    }
                }
                grid = grid.child(row);
            }
            Some(grid.into_element())
        }))
}

fn weekday_cell(label: &'static str) -> impl IntoElement {
    view().w(px(32.0)).items_center().justify_center().child(
        text(label)
            .text_size(px(11.0))
            .text_color(move || active_theme().muted),
    )
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct RangeCalendarProps {
    #[prop(default = 2026)]
    pub year: Prop<i32>,
    #[prop(default = 12)]
    pub month: Prop<u32>,
    #[prop(default)]
    pub start: Prop<SharedString>,
    #[prop(default)]
    pub end: Prop<SharedString>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum RangeDateEvent {
    Select { start: String, end: String },
    Navigate { year: i32, month: u32 },
}

#[component]
pub fn RangeCalendar(props: RangeCalendarProps, cx: Scope<RangeDateEvent>) -> impl IntoElement {
    let year = props.year;
    let month = props.month;
    let start = props.start;
    let end = props.end;

    view()
        .w(px(280.0))
        .flex_col()
        .gap_3()
        .p_4()
        .rounded(move || px(active_theme().radius_3xl()))
        .bg(move || active_theme().surface)
        .border(px(1.0))
        .border_color(move || active_theme().border)
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    view()
                        .role(AccessibilityRole::Button)
                        .w(px(28.0))
                        .h(px(28.0))
                        .items_center()
                        .justify_center()
                        .rounded(px(999.0))
                        .bg(move || active_theme().default_soft)
                        .on_press(move || {
                            let (ny, nm) = step_month(year.get(), month.get(), -1);
                            cx.emit(RangeDateEvent::Navigate {
                                year: ny,
                                month: nm,
                            });
                        })
                        .child(text("‹").text_size(px(16.0))),
                )
                .child(
                    text(move || format!("{} {}", month_name(month.get()), year.get()))
                        .text_size(px(14.0))
                        .text_color(move || active_theme().foreground),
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
                        .on_press(move || {
                            let (ny, nm) = step_month(year.get(), month.get(), 1);
                            cx.emit(RangeDateEvent::Navigate {
                                year: ny,
                                month: nm,
                            });
                        })
                        .child(text("›").text_size(px(16.0))),
                ),
        )
        .child(
            view()
                .flex_row()
                .justify_between()
                .child(weekday_cell("Su"))
                .child(weekday_cell("Mo"))
                .child(weekday_cell("Tu"))
                .child(weekday_cell("We"))
                .child(weekday_cell("Th"))
                .child(weekday_cell("Fr"))
                .child(weekday_cell("Sa")),
        )
        .child(dynamic(move || {
            let y = year.get();
            let m = month.get().clamp(1, 12);
            let s_val = start.get();
            let e_val = end.get();
            let offset = weekday_of_ymd(y, m, 1);
            let total_days = days_in_month(y, m);
            let mut grid = view().flex_col().gap_1();
            let mut day = 1u32;
            for week in 0..6 {
                if day > total_days {
                    break;
                }
                let mut row = view().flex_row().justify_between();
                for col in 0..7u32 {
                    if (week == 0 && col < offset) || day > total_days {
                        row = row.child(view().w(px(32.0)).h(px(32.0)));
                    } else {
                        let d = day;
                        let iso = format_ymd(y, m, d);
                        let is_edge =
                            iso.as_str() == s_val.as_ref() || iso.as_str() == e_val.as_ref();
                        let in_range = !s_val.is_empty()
                            && !e_val.is_empty()
                            && iso.as_str() >= s_val.as_ref()
                            && iso.as_str() <= e_val.as_ref();
                        row = row.child(
                            view()
                                .role(AccessibilityRole::Button)
                                .w(px(32.0))
                                .h(px(32.0))
                                .items_center()
                                .justify_center()
                                .rounded(px(999.0))
                                .bg(move || {
                                    let t = active_theme();
                                    if is_edge {
                                        t.accent
                                    } else if in_range {
                                        t.accent_soft
                                    } else {
                                        clear()
                                    }
                                })
                                .hover(move |s| {
                                    s.bg(move || {
                                        let t = active_theme();
                                        if is_edge {
                                            t.accent_hover
                                        } else {
                                            t.accent_soft_hover
                                        }
                                    })
                                })
                                .transition_colors()
                                .duration(120.0)
                                .cursor_pointer()
                                .on_press(move || {
                                    let cur_s = start.get();
                                    let cur_e = end.get();
                                    if cur_s.is_empty() || !cur_e.is_empty() {
                                        cx.emit(RangeDateEvent::Select {
                                            start: iso.clone(),
                                            end: String::new(),
                                        });
                                    } else if iso.as_str() < cur_s.as_ref() {
                                        cx.emit(RangeDateEvent::Select {
                                            start: iso.clone(),
                                            end: cur_s.to_string(),
                                        });
                                    } else {
                                        cx.emit(RangeDateEvent::Select {
                                            start: cur_s.to_string(),
                                            end: iso.clone(),
                                        });
                                    }
                                })
                                .child(text(d.to_string()).text_size(px(12.0)).text_color(
                                    move || {
                                        let t = active_theme();
                                        if is_edge {
                                            t.accent_foreground
                                        } else if in_range {
                                            t.accent_soft_foreground
                                        } else {
                                            t.foreground
                                        }
                                    },
                                )),
                        );
                        day += 1;
                    }
                }
                grid = grid.child(row);
            }
            Some(grid.into_element())
        }))
}

// ---------------------------------------------------------------------------
// DateField, TimeField, DatePicker, DateRangePicker
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Props)]
pub struct DateTimeFieldProps {
    #[prop(default)]
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub value: Prop<SharedString>,
    #[prop(default = SharedString::from("YYYY-MM-DD"))]
    pub placeholder: Prop<SharedString>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum StringChangeEvent {
    Change { value: String },
}

#[component]
pub fn DateField(props: DateTimeFieldProps, cx: Scope<StringChangeEvent>) -> impl IntoElement {
    let label = props.label;
    let value = props.value;
    let placeholder = props.placeholder;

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
            nsh_core::element::input()
                .h(px(40.0))
                .px_3()
                .w(px(180.0))
                .rounded(move || px(active_theme().field_radius))
                .bg(move || active_theme().field_background)
                .border(px(1.0))
                .border_color(move || active_theme().border)
                .value(move || value.get().to_string())
                .placeholder(move || placeholder.get().to_string())
                .text_size(px(14.0))
                .text_color(move || active_theme().field_foreground)
                .on_change(move |v: &str| {
                    cx.emit(StringChangeEvent::Change {
                        value: v.to_owned(),
                    })
                }),
        )
}

#[component]
pub fn TimeField(props: DateTimeFieldProps, cx: Scope<StringChangeEvent>) -> impl IntoElement {
    let label = props.label;
    let value = props.value;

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
            nsh_core::element::input()
                .h(px(40.0))
                .px_3()
                .w(px(120.0))
                .rounded(move || px(active_theme().field_radius))
                .bg(move || active_theme().field_background)
                .border(px(1.0))
                .border_color(move || active_theme().border)
                .value(move || value.get().to_string())
                .placeholder("HH:MM")
                .text_size(px(14.0))
                .text_color(move || active_theme().field_foreground)
                .on_change(move |v: &str| {
                    cx.emit(StringChangeEvent::Change {
                        value: v.to_owned(),
                    })
                }),
        )
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct DatePickerProps {
    #[prop(default)]
    pub label: Prop<SharedString>,
    #[prop(default = SharedString::from("2026-12-19"))]
    pub value: Prop<SharedString>,
    #[prop(default)]
    pub open: Prop<bool>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum PickerToggleEvent {
    Toggle,
    Change { value: String },
}

#[component]
pub fn DatePicker(props: DatePickerProps, cx: Scope<PickerToggleEvent>) -> impl IntoElement {
    let label = props.label;
    let value = props.value;
    let open = props.open;
    let trigger_ref = element_ref();
    let initial_ym = parse_iso_ym(&value.get()).unwrap_or((2026, 4));
    let view_ym = signal(initial_ym);

    view()
        .flex_col()
        .gap_2()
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
                .w(px(200.0))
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
                .on_press(move || {
                    if !open.get()
                        && let Some(ym) = parse_iso_ym(&value.get())
                    {
                        view_ym.set(ym);
                    }
                    cx.emit(PickerToggleEvent::Toggle);
                })
                .child(
                    text(move || value.get())
                        .text_size(px(14.0))
                        .text_color(move || active_theme().field_foreground),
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
                    .on_press_outside(move |_: &Point<Points>| cx.emit(PickerToggleEvent::Toggle))
                    .on_cancel(move || cx.emit(PickerToggleEvent::Toggle))
                    .child(
                        view()
                            .shadow_xl()
                            .rounded(move || px(active_theme().radius_3xl()))
                            .child(
                                calendar()
                                    .year(move || view_ym.get().0)
                                    .month(move || view_ym.get().1)
                                    .value(move || value.get())
                                    .on_change(move |ev: &DateEvent| match ev {
                                        DateEvent::Change { value: v } => {
                                            cx.emit(PickerToggleEvent::Change { value: v.clone() });
                                        }
                                        DateEvent::Navigate { year, month } => {
                                            view_ym.set((*year, *month));
                                        }
                                    }),
                            ),
                    )
                    .into_element()
            })
        }))
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct DateRangePickerProps {
    #[prop(default)]
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub start: Prop<SharedString>,
    #[prop(default)]
    pub end: Prop<SharedString>,
    #[prop(default)]
    pub open: Prop<bool>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum RangePickerEvent {
    Toggle,
    Change { start: String, end: String },
}

#[component]
pub fn DateRangePicker(
    props: DateRangePickerProps,
    cx: Scope<RangePickerEvent>,
) -> impl IntoElement {
    let label = props.label;
    let start = props.start;
    let end = props.end;
    let open = props.open;
    let trigger_ref = element_ref();
    let initial_ym = parse_iso_ym(&start.get()).unwrap_or((2026, 4));
    let view_ym = signal(initial_ym);

    view()
        .flex_col()
        .gap_2()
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
                .w(px(260.0))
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
                .on_press(move || {
                    if !open.get()
                        && let Some(ym) = parse_iso_ym(&start.get())
                    {
                        view_ym.set(ym);
                    }
                    cx.emit(RangePickerEvent::Toggle);
                })
                .child(
                    text(move || {
                        let s = start.get();
                        let e = end.get();
                        if s.is_empty() {
                            SharedString::from("Select date range")
                        } else if e.is_empty() {
                            s
                        } else {
                            SharedString::from(format!("{s} → {e}"))
                        }
                    })
                    .text_size(px(13.0))
                    .text_color(move || active_theme().field_foreground),
                )
                .child(dynamic(move || {
                    Some(icon_chevron_right(active_theme().muted, 14.0).into_element())
                })),
        )
        .child(dynamic(move || {
            open.get().then(|| {
                overlay()
                    .anchor(&trigger_ref)
                    .placement(Placement::Bottom)
                    .align(Align::Start)
                    .offset(px(6.0))
                    .on_press_outside(move |_: &Point<Points>| cx.emit(RangePickerEvent::Toggle))
                    .on_cancel(move || cx.emit(RangePickerEvent::Toggle))
                    .child(
                        view()
                            .shadow_xl()
                            .rounded(move || px(active_theme().radius_3xl()))
                            .child(
                                range_calendar()
                                    .year(move || view_ym.get().0)
                                    .month(move || view_ym.get().1)
                                    .start(move || start.get())
                                    .end(move || end.get())
                                    .on_select(move |ev: &RangeDateEvent| match ev {
                                        RangeDateEvent::Select { start: s, end: e } => {
                                            cx.emit(RangePickerEvent::Change {
                                                start: s.clone(),
                                                end: e.clone(),
                                            });
                                        }
                                        RangeDateEvent::Navigate { year, month } => {
                                            view_ym.set((*year, *month));
                                        }
                                    }),
                            ),
                    )
                    .into_element()
            })
        }))
}

fn parse_iso_ym(iso: &str) -> Option<(i32, u32)> {
    let mut parts = iso.split('-');
    let y = parts.next()?.parse::<i32>().ok()?;
    let m = parts.next()?.parse::<u32>().ok()?;
    if (1..=12).contains(&m) {
        Some((y, m))
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// Color components: ColorSwatch, ColorSwatchPicker, ColorSlider, ColorArea, ColorField, ColorPicker
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ColorSwatchProps {
    #[prop(default = SharedString::from("#0485f7"))]
    pub color: Prop<SharedString>,
    #[prop(default = 28.0)]
    pub size: Prop<f32>,
}

#[component]
pub fn ColorSwatch(props: ColorSwatchProps) -> impl IntoElement {
    let color = props.color;
    let size = props.size;
    view()
        .w(move || px(size.get()))
        .h(move || px(size.get()))
        .rounded(move || px(active_theme().radius_lg()))
        .bg(move || parse_hex_color(&color.get()).unwrap_or_else(|| active_theme().accent))
        .border(px(1.0))
        .border_color(move || active_theme().border)
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ColorSwatchPickerProps {
    #[prop(default = SharedString::from("#0485f7,#17c964,#f5a524,#ff383c,#7828c8,#18181b"))]
    pub colors: Prop<SharedString>,
    #[prop(default = SharedString::from("#0485f7"))]
    pub value: Prop<SharedString>,
}

#[component]
pub fn ColorSwatchPicker(
    props: ColorSwatchPickerProps,
    cx: Scope<StringChangeEvent>,
) -> impl IntoElement {
    let colors = props.colors;
    let value = props.value;

    dynamic(move || {
        let cur = value.get().to_lowercase();
        let mut row = view().flex_row().flex_wrap().gap_2();
        for hex in colors
            .get()
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let hex_owned = hex.to_owned();
            let active = cur == hex.to_lowercase();
            let rgba = parse_hex_color(hex).unwrap_or_else(|| active_theme().accent);
            row = row.child(
                view()
                    .role(AccessibilityRole::Button)
                    .w(px(28.0))
                    .h(px(28.0))
                    .rounded(move || px(active_theme().radius_lg()))
                    .bg(rgba)
                    .border(px(if active { 2.0 } else { 1.0 }))
                    .border_color(move || {
                        if active {
                            active_theme().foreground
                        } else {
                            active_theme().border
                        }
                    })
                    .on_press(move || {
                        cx.emit(StringChangeEvent::Change {
                            value: hex_owned.clone(),
                        })
                    }),
            );
        }
        Some(row.into_element())
    })
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ColorSliderProps {
    #[prop(default = 210.0)]
    pub hue: Prop<f32>,
    #[prop(default = SharedString::from("Hue"))]
    pub label: Prop<SharedString>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum HueChangeEvent {
    Change { hue: f32 },
}

#[component]
pub fn ColorSlider(props: ColorSliderProps, cx: Scope<HueChangeEvent>) -> impl IntoElement {
    let hue = props.hue;
    let label = props.label;

    view()
        .flex_col()
        .gap_2()
        .w(pct(1.0))
        .child(
            view()
                .flex_row()
                .justify_between()
                .child(
                    text(move || label.get())
                        .text_size(px(13.0))
                        .text_color(move || active_theme().foreground),
                )
                .child(
                    text(move || format!("{:.0}°", hue.get()))
                        .text_size(px(12.0))
                        .text_color(move || active_theme().muted),
                ),
        )
        .child(dynamic(move || {
            let cur_hue = hue.get().rem_euclid(360.0);
            let active_idx = ((cur_hue / 30.0).round() as usize) % 12;
            let mut strip = view()
                .relative()
                .flex_row()
                .items_center()
                .h(px(22.0))
                .w(pct(1.0))
                .rounded(px(999.0))
                .overflow_hidden();
            for i in 0..12 {
                let h = (i as f32) * 30.0;
                let is_active = i == active_idx;
                strip = strip.child(
                    view()
                        .role(AccessibilityRole::Button)
                        .flex_1()
                        .h(pct(1.0))
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .bg(hsv_to_rgba(h, 0.9, 0.95))
                        .on_press(move || cx.emit(HueChangeEvent::Change { hue: h }))
                        .child(is_active.then(|| {
                            view()
                                .w(px(16.0))
                                .h(px(16.0))
                                .rounded(px(999.0))
                                .border(px(2.5))
                                .border_color(Rgba {
                                    r: 1.0,
                                    g: 1.0,
                                    b: 1.0,
                                    a: 1.0,
                                })
                                .shadow_sm()
                        })),
                );
            }
            strip.into_element()
        }))
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ColorAreaProps {
    #[prop(default = 210.0)]
    pub hue: Prop<f32>,
}

#[component]
pub fn ColorArea(props: ColorAreaProps, cx: Scope<StringChangeEvent>) -> impl IntoElement {
    let hue = props.hue;
    dynamic(move || {
        let h = hue.get();
        let mut grid = view()
            .flex_col()
            .w(px(192.0))
            .h(px(144.0))
            .rounded(move || px(active_theme().radius_xl()))
            .overflow_hidden()
            .border(px(1.0))
            .border_color(move || active_theme().border);
        for row_idx in 0..6 {
            let v = 1.0 - (row_idx as f32) / 5.0;
            let mut row = view().flex_row().flex_1();
            for col_idx in 0..8 {
                let s = (col_idx as f32) / 7.0;
                let c = hsv_to_rgba(h, s, v);
                let hex = rgba_hex(c);
                row = row.child(
                    view()
                        .role(AccessibilityRole::Button)
                        .flex_1()
                        .h(pct(1.0))
                        .bg(c)
                        .on_press(move || {
                            cx.emit(StringChangeEvent::Change { value: hex.clone() })
                        }),
                );
            }
            grid = grid.child(row);
        }
        Some(grid.into_element())
    })
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ColorFieldProps {
    #[prop(default)]
    pub label: Prop<SharedString>,
    #[prop(default = SharedString::from("#0485f7"))]
    pub value: Prop<SharedString>,
}

#[component]
pub fn ColorField(props: ColorFieldProps, cx: Scope<StringChangeEvent>) -> impl IntoElement {
    let label = props.label;
    let value = props.value;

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
                .gap_2()
                .h(px(40.0))
                .px_3()
                .rounded(move || px(active_theme().field_radius))
                .bg(move || active_theme().field_background)
                .border(px(1.0))
                .border_color(move || active_theme().border)
                .child(color_swatch().color(move || value.get()).size(22.0))
                .child(
                    nsh_core::element::input()
                        .flex_1()
                        .h(pct(1.0))
                        .value(move || value.get().to_string())
                        .placeholder("#0485f7")
                        .text_size(px(14.0))
                        .text_color(move || active_theme().field_foreground)
                        .on_change(move |v: &str| {
                            cx.emit(StringChangeEvent::Change {
                                value: v.to_owned(),
                            })
                        }),
                ),
        )
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ColorPickerProps {
    #[prop(default = SharedString::from("#0485f7"))]
    pub value: Prop<SharedString>,
    #[prop(default)]
    pub open: Prop<bool>,
}

#[component]
pub fn ColorPicker(props: ColorPickerProps, cx: Scope<PickerToggleEvent>) -> impl IntoElement {
    let value = props.value;
    let open = props.open;

    let hue = signal(
        parse_hex_color(&value.get_untracked())
            .map(|c| rgba_to_hsv(c).0)
            .unwrap_or(210.0),
    );
    let trigger_ref = element_ref();

    view()
        .flex_col()
        .gap_2()
        .child(
            view()
                .element_ref(&trigger_ref)
                .role(AccessibilityRole::Button)
                .flex_row()
                .items_center()
                .gap_2()
                .h(px(40.0))
                .px_3()
                .rounded(move || px(active_theme().field_radius))
                .bg(move || active_theme().field_background)
                .border(px(1.0))
                .border_color(move || active_theme().border)
                .cursor_pointer()
                .hover(|s| s.bg(move || active_theme().field_hover))
                .transition_colors()
                .duration(150.0)
                .on_press(move || cx.emit(PickerToggleEvent::Toggle))
                .child(color_swatch().color(move || value.get()).size(22.0))
                .child(
                    text(move || value.get())
                        .text_size(px(13.0))
                        .text_color(move || active_theme().foreground),
                ),
        )
        .child(dynamic(move || {
            open.get().then(|| {
                overlay()
                    .anchor(&trigger_ref)
                    .placement(Placement::Bottom)
                    .align(Align::Start)
                    .offset(px(6.0))
                    .on_press_outside(move |_: &Point<Points>| cx.emit(PickerToggleEvent::Toggle))
                    .on_cancel(move || cx.emit(PickerToggleEvent::Toggle))
                    .child(
                        view()
                            .flex_col()
                            .gap_3()
                            .p_3()
                            .w(px(236.0))
                            .rounded(move || px(active_theme().radius_2xl()))
                            .bg(move || active_theme().overlay)
                            .border(px(1.0))
                            .border_color(move || active_theme().border)
                            .shadow_xl()
                            .child(color_area().hue(move || hue.get()).on_change(
                                move |ev: &StringChangeEvent| {
                                    let StringChangeEvent::Change { value: v } = ev;
                                    cx.emit(PickerToggleEvent::Change { value: v.clone() });
                                },
                            ))
                            .child(color_slider().hue(move || hue.get()).on_change(
                                move |ev: &HueChangeEvent| {
                                    let HueChangeEvent::Change { hue: h } = ev;
                                    hue.set(*h);
                                    let hex = rgba_hex(hsv_to_rgba(*h, 0.9, 0.95));
                                    cx.emit(PickerToggleEvent::Change { value: hex });
                                },
                            ))
                            .child(color_field().value(move || value.get()).on_change(
                                move |ev: &StringChangeEvent| {
                                    let StringChangeEvent::Change { value: v } = ev;
                                    cx.emit(PickerToggleEvent::Change { value: v.clone() });
                                },
                            )),
                    )
                    .into_element()
            })
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leap_years_and_days_in_month() {
        assert!(is_leap_year(2000));
        assert!(is_leap_year(2024));
        assert!(!is_leap_year(1900));
        assert!(!is_leap_year(2026));
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2026, 2), 28);
        assert_eq!(days_in_month(2026, 4), 30);
        assert_eq!(days_in_month(2026, 12), 31);
    }

    #[test]
    fn weekday_and_month_rollover() {
        // 2026-01-01 was a Thursday (4 where Sunday=0).
        assert_eq!(weekday_of_ymd(2026, 1, 1), 4);
        assert_eq!(step_month(2026, 1, -1), (2025, 12));
        assert_eq!(step_month(2026, 12, 1), (2027, 1));
        assert_eq!(step_month(2026, 6, 3), (2026, 9));
        assert_eq!(format_ymd(2026, 3, 5), "2026-03-05");
        assert_eq!(month_name(1), "January");
        assert_eq!(month_name(12), "December");
    }

    #[test]
    fn hsv_rgba_round_trip() {
        for &hue in &[0.0_f32, 45.0, 120.0, 210.0, 300.0] {
            let rgba = hsv_to_rgba(hue, 0.8, 0.9);
            let (h2, s2, v2) = rgba_to_hsv(rgba);
            let dh = (h2 - hue).abs().min(360.0 - (h2 - hue).abs());
            assert!(dh < 1.0, "hue mismatch: {hue} vs {h2}");
            assert!((s2 - 0.8).abs() < 0.02);
            assert!((v2 - 0.9).abs() < 0.02);
        }
    }
}
