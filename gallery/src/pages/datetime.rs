//! Date and Time category demos (6 groups).

use hero::{
    ButtonSize, ButtonVariant, DateEvent, PickerToggleEvent, RangeDateEvent, RangePickerEvent,
    StringChangeEvent, active_theme,
};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::{
    control_segmented, control_switch, preview_section, preview_section_with_controls,
};

pub fn calendar() -> impl IntoElement {
    let selected = signal("2026-04-15".to_string());
    let controlled = signal("2026-12-25".to_string());
    let month = signal(4_u32);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section_with_controls(
            "Interactive Calendar",
            move || {
                format!(
                    "hero::calendar()\n    .year(2026).month({})\n    .value(\"{}\")\n    .on_change(...)",
                    month.get(),
                    selected.get(),
                )
            },
            move || {
                format!(
                    "<Calendar value=\"{}\" focusedValue=\"2026-{:02}-01\" />",
                    selected.get(),
                    month.get(),
                )
            },
            move || month.get() != 4 || selected.get() != "2026-04-15",
            move || {
                month.set(4);
                selected.set("2026-04-15".to_string());
            },
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .items_center()
                    .child(
                        hero::calendar()
                            .year(2026)
                            .month(move || month.get())
                            .value(move || selected.get())
                            .on_change(move |ev: &DateEvent| {
                                if let DateEvent::Change { value } = ev {
                                    selected.set(value.to_string());
                                }
                            }),
                    )
                    .child(
                        text(move || format!("Selected: {}", selected.get()))
                            .text_size(px(12.5))
                            .text_color(move || active_theme().muted),
                    )
            },
            move || {
                view().flex_col().gap_4().child(control_segmented(
                    "month",
                    month,
                    &[("Apr", 4), ("Jul", 7), ("Dec", 12)],
                ))
            },
        ))
        .child(preview_section(
            "Controlled",
            r#"hero::calendar().year(2026).month(12).value(move || controlled.get())"#,
            r#"<Calendar value={date} onChange={setDate} focusedValue={date} />"#,
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .items_center()
                    .child(
                        hero::calendar()
                            .year(2026)
                            .month(12)
                            .value(move || controlled.get())
                            .on_change(move |ev: &DateEvent| {
                                if let DateEvent::Change { value } = ev {
                                    controlled.set(value.to_string());
                                }
                            }),
                    )
                    .child(
                        view()
                            .flex_row()
                            .gap_2()
                            .child(
                                hero::button("Dec 1")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || controlled.set("2026-12-01".to_string())),
                            )
                            .child(
                                hero::button("Dec 25")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || controlled.set("2026-12-25".to_string())),
                            )
                            .child(
                                hero::button("Dec 31")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || controlled.set("2026-12-31".to_string())),
                            ),
                    )
            },
        ))
}

pub fn range_calendar() -> impl IntoElement {
    let start = signal("2026-04-10".to_string());
    let end = signal("2026-04-18".to_string());
    let trip_s = signal("2026-05-01".to_string());
    let trip_e = signal("2026-05-05".to_string());
    let month = signal(4_u32);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section_with_controls(
            "Date Range",
            move || {
                format!(
                    "hero::range_calendar()\n    .year(2026).month({})\n    .start(\"{}\").end(\"{}\")",
                    month.get(),
                    start.get(),
                    end.get(),
                )
            },
            move || {
                format!(
                    "<RangeCalendar value={{{{ start: \"{}\", end: \"{}\" }}}} />",
                    start.get(),
                    end.get(),
                )
            },
            move || month.get() != 4 || start.get() != "2026-04-10" || end.get() != "2026-04-18",
            move || {
                month.set(4);
                start.set("2026-04-10".to_string());
                end.set("2026-04-18".to_string());
            },
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .items_center()
                    .child(
                        hero::range_calendar()
                            .year(2026)
                            .month(move || month.get())
                            .start(move || start.get())
                            .end(move || end.get())
                            .on_select(move |ev: &RangeDateEvent| {
                                if let RangeDateEvent::Select { start: s, end: e } = ev {
                                    start.set(s.to_string());
                                    end.set(e.to_string());
                                }
                            }),
                    )
                    .child(
                        text(move || format!("Range: {} → {}", start.get(), end.get()))
                            .text_size(px(12.5))
                            .text_color(move || active_theme().muted),
                    )
            },
            move || {
                view().flex_col().gap_4().child(control_segmented(
                    "month",
                    month,
                    &[("Apr", 4), ("Jul", 7), ("Dec", 12)],
                ))
            },
        ))
        .child(preview_section(
            "Controlled Presets",
            r#"hero::range_calendar().year(2026).month(5).start(move || trip_s.get()).end(move || trip_e.get())"#,
            r#"<RangeCalendar value={trip} onChange={setTrip} />"#,
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .items_center()
                    .child(
                        hero::range_calendar()
                            .year(2026)
                            .month(5)
                            .start(move || trip_s.get())
                            .end(move || trip_e.get())
                            .on_select(move |ev: &RangeDateEvent| {
                                if let RangeDateEvent::Select { start: s, end: e } = ev {
                                    trip_s.set(s.to_string());
                                    trip_e.set(e.to_string());
                                }
                            }),
                    )
                    .child(
                        view()
                            .flex_row()
                            .gap_2()
                            .child(
                                hero::button("1 Week")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || {
                                        trip_s.set("2026-05-01".to_string());
                                        trip_e.set("2026-05-07".to_string());
                                    }),
                            )
                            .child(
                                hero::button("2 Weeks")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || {
                                        trip_s.set("2026-05-01".to_string());
                                        trip_e.set("2026-05-14".to_string());
                                    }),
                            ),
                    )
            },
        ))
}

pub fn date_field() -> impl IntoElement {
    let val = signal("2026-04-15".to_string());
    let iso = signal("2026-12-19".to_string());
    let show_label = signal(true);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section_with_controls(
            "Date Entry",
            move || {
                format!(
                    "hero::date_field().label(\"{}\").value(\"{}\")",
                    if show_label.get() { "Birth date" } else { "" },
                    val.get(),
                )
            },
            move || {
                format!(
                    "<DateField value=\"{}\">{}<DateInput /></DateField>",
                    val.get(),
                    if show_label.get() {
                        "<Label>Birth date</Label>"
                    } else {
                        ""
                    },
                )
            },
            move || !show_label.get() || val.get() != "2026-04-15",
            move || {
                show_label.set(true);
                val.set("2026-04-15".to_string());
            },
            move || {
                view().w(px(260.0)).child(
                    hero::date_field()
                        .label(move || if show_label.get() { "Birth date" } else { "" })
                        .value(move || val.get())
                        .on_change(move |ev: &StringChangeEvent| {
                            let StringChangeEvent::Change { value } = ev;
                            val.set(value.to_string());
                        }),
                )
            },
            move || {
                view()
                    .flex_col()
                    .gap_4()
                    .child(control_switch("showLabel", show_label))
            },
        ))
        .child(preview_section(
            "Controlled",
            r#"hero::date_field().label("Release date").value(move || iso.get())"#,
            r#"<DateField value={date} onChange={setDate} />"#,
            move || {
                view()
                    .flex_col()
                    .gap_2()
                    .w(px(260.0))
                    .child(
                        hero::date_field()
                            .label("Release date")
                            .value(move || iso.get())
                            .on_change(move |ev: &StringChangeEvent| {
                                let StringChangeEvent::Change { value } = ev;
                                iso.set(value.to_string());
                            }),
                    )
                    .child(
                        text(move || format!("ISO: {}", iso.get()))
                            .text_size(px(12.0))
                            .text_color(move || active_theme().muted),
                    )
            },
        ))
}

pub fn time_field() -> impl IntoElement {
    let val = signal("09:30".to_string());
    let alarm = signal("07:00".to_string());
    let show_label = signal(true);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section_with_controls(
            "Time Entry",
            move || {
                format!(
                    "hero::time_field().label(\"{}\").value(\"{}\")",
                    if show_label.get() { "Meeting time" } else { "" },
                    val.get(),
                )
            },
            move || {
                format!(
                    "<TimeField value=\"{}\">{}<TimeField.Input /></TimeField>",
                    val.get(),
                    if show_label.get() {
                        "<Label>Meeting time</Label>"
                    } else {
                        ""
                    },
                )
            },
            move || !show_label.get() || val.get() != "09:30",
            move || {
                show_label.set(true);
                val.set("09:30".to_string());
            },
            move || {
                view().w(px(220.0)).child(
                    hero::time_field()
                        .label(move || if show_label.get() { "Meeting time" } else { "" })
                        .value(move || val.get())
                        .on_change(move |ev: &StringChangeEvent| {
                            let StringChangeEvent::Change { value } = ev;
                            val.set(value.to_string());
                        }),
                )
            },
            move || {
                view()
                    .flex_col()
                    .gap_4()
                    .child(control_switch("showLabel", show_label))
            },
        ))
        .child(preview_section(
            "Controlled Presets",
            r#"hero::time_field().label("Alarm").value(move || alarm.get())"#,
            r#"<TimeField value={alarm} onChange={setAlarm} />"#,
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .w(px(240.0))
                    .child(
                        hero::time_field()
                            .label("Alarm")
                            .value(move || alarm.get())
                            .on_change(move |ev: &StringChangeEvent| {
                                let StringChangeEvent::Change { value } = ev;
                                alarm.set(value.to_string());
                            }),
                    )
                    .child(
                        view()
                            .flex_row()
                            .gap_2()
                            .child(
                                hero::button("07:00")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || alarm.set("07:00".to_string())),
                            )
                            .child(
                                hero::button("12:30")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || alarm.set("12:30".to_string())),
                            )
                            .child(
                                hero::button("22:00")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || alarm.set("22:00".to_string())),
                            ),
                    )
            },
        ))
}

pub fn date_picker() -> impl IntoElement {
    let open = signal(false);
    let val = signal("2026-04-15".to_string());
    let due_open = signal(false);
    let due = signal("2026-12-31".to_string());
    let show_label = signal(true);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section_with_controls(
            "Popover Picker",
            move || {
                format!(
                    "hero::date_picker().label(\"{}\").open({}).value(\"{}\")",
                    if show_label.get() { "Event date" } else { "" },
                    open.get(),
                    val.get(),
                )
            },
            move || {
                format!(
                    "<DatePicker label=\"{}\" isOpen={{{}}} value=\"{}\" />",
                    if show_label.get() { "Event date" } else { "" },
                    open.get(),
                    val.get(),
                )
            },
            move || !show_label.get() || val.get() != "2026-04-15",
            move || {
                show_label.set(true);
                val.set("2026-04-15".to_string());
                open.set(false);
            },
            move || {
                hero::date_picker()
                    .label(move || if show_label.get() { "Event date" } else { "" })
                    .open(move || open.get())
                    .value(move || val.get())
                    .on_toggle(move || open.update(|o| *o = !*o))
                    .on_change(move |ev: &PickerToggleEvent| {
                        if let PickerToggleEvent::Change { value } = ev {
                            val.set(value.to_string());
                            open.set(false);
                        }
                    })
            },
            move || {
                view()
                    .flex_col()
                    .gap_4()
                    .child(control_switch("showLabel", show_label))
            },
        ))
        .child(preview_section(
            "Controlled",
            r#"hero::date_picker().label("Due date").value(move || due.get())"#,
            r#"<DatePicker value={due} onChange={setDue} />"#,
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .items_center()
                    .child(
                        hero::date_picker()
                            .label("Due date")
                            .open(move || due_open.get())
                            .value(move || due.get())
                            .on_toggle(move || due_open.update(|o| *o = !*o))
                            .on_change(move |ev: &PickerToggleEvent| {
                                if let PickerToggleEvent::Change { value } = ev {
                                    due.set(value.to_string());
                                    due_open.set(false);
                                }
                            }),
                    )
                    .child(
                        view()
                            .flex_row()
                            .gap_2()
                            .child(
                                hero::button("New Year")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || due.set("2027-01-01".to_string())),
                            )
                            .child(
                                hero::button("Today")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || due.set("2026-12-19".to_string())),
                            ),
                    )
            },
        ))
}

pub fn date_range_picker() -> impl IntoElement {
    let open = signal(false);
    let start = signal("2026-04-10".to_string());
    let end = signal("2026-04-18".to_string());
    let show_label = signal(true);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section_with_controls(
            "Range Picker",
            move || {
                format!(
                    "hero::date_range_picker().label(\"{}\").start(\"{}\").end(\"{}\")",
                    if show_label.get() { "Trip" } else { "" },
                    start.get(),
                    end.get(),
                )
            },
            move || {
                format!(
                    "<DateRangePicker label=\"{}\" value={{{{ start: \"{}\", end: \"{}\" }}}} />",
                    if show_label.get() { "Trip" } else { "" },
                    start.get(),
                    end.get(),
                )
            },
            move || !show_label.get() || start.get() != "2026-04-10" || end.get() != "2026-04-18",
            move || {
                show_label.set(true);
                start.set("2026-04-10".to_string());
                end.set("2026-04-18".to_string());
                open.set(false);
            },
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .items_center()
                    .child(
                        hero::date_range_picker()
                            .label(move || if show_label.get() { "Trip" } else { "" })
                            .open(move || open.get())
                            .start(move || start.get())
                            .end(move || end.get())
                            .on_toggle(move || open.update(|o| *o = !*o))
                            .on_change(move |ev: &RangePickerEvent| {
                                if let RangePickerEvent::Change { start: s, end: e } = ev {
                                    start.set(s.to_string());
                                    end.set(e.to_string());
                                }
                            }),
                    )
                    .child(
                        text(move || format!("Selected: {} → {}", start.get(), end.get()))
                            .text_size(px(12.5))
                            .text_color(move || active_theme().muted),
                    )
            },
            move || {
                view()
                    .flex_col()
                    .gap_4()
                    .child(control_switch("showLabel", show_label))
            },
        ))
        .child(preview_section(
            "Controlled",
            r#"hero::date_range_picker()
    .label("Sprint")
    .start(move || s2.get())
    .end(move || e2.get())"#,
            r#"<DateRangePicker value={{ start, end }} onChange={setRange} />"#,
            || {
                let s2 = signal("2026-06-01".to_string());
                let e2 = signal("2026-06-14".to_string());
                let o2 = signal(false);
                view()
                    .flex_col()
                    .gap_3()
                    .items_center()
                    .child(
                        hero::date_range_picker()
                            .label(move || crate::i18n::tr("Sprint window", "迭代周期"))
                            .open(move || o2.get())
                            .start(move || s2.get())
                            .end(move || e2.get())
                            .on_toggle(move || o2.update(|v| *v = !*v))
                            .on_change(move |ev: &RangePickerEvent| {
                                if let RangePickerEvent::Change { start: s, end: e } = ev {
                                    s2.set(s.to_string());
                                    e2.set(e.to_string());
                                }
                            }),
                    )
                    .child(
                        view()
                            .flex_row()
                            .gap_2()
                            .child(
                                hero::button(move || crate::i18n::tr("1 Week", "1 周"))
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || {
                                        s2.set("2026-06-01".to_string());
                                        e2.set("2026-06-07".to_string());
                                    }),
                            )
                            .child(
                                hero::button(move || crate::i18n::tr("2 Weeks", "2 周"))
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || {
                                        s2.set("2026-06-01".to_string());
                                        e2.set("2026-06-14".to_string());
                                    }),
                            ),
                    )
            },
        ))
}
