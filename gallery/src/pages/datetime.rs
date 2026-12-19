//! Date and Time category demos (6 groups).

use hero::{
    DateEvent, PickerToggleEvent, RangeDateEvent, RangePickerEvent, StringChangeEvent, active_theme,
};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::preview_section;

pub fn calendar() -> impl IntoElement {
    let selected = signal("2026-04-15".to_string());
    preview_section(
        "Interactive Calendar",
        r#"hero::calendar()
    .year(2026).month(4)
    .value(move || selected.get())
    .on_change(...)"#,
        r#"<Calendar year={2026} month={4} value={selected()} />"#,
        move || {
            view()
                .flex_col()
                .gap_3()
                .child(
                    hero::calendar()
                        .year(2026)
                        .month(4)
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
    )
}

pub fn range_calendar() -> impl IntoElement {
    let start = signal("2026-04-10".to_string());
    let end = signal("2026-04-18".to_string());
    preview_section(
        "Date Range",
        r#"hero::range_calendar()
    .year(2026).month(4)
    .start(move || start.get()).end(move || end.get())"#,
        r#"<RangeCalendar year={2026} month={4} start={start()} end={end()} />"#,
        move || {
            view()
                .flex_col()
                .gap_3()
                .child(
                    hero::range_calendar()
                        .year(2026)
                        .month(4)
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
    )
}

pub fn date_field() -> impl IntoElement {
    let val = signal("2026-04-15".to_string());
    preview_section(
        "Date Entry",
        r#"hero::date_field().label("Birth date").value(move || val.get())"#,
        r#"<DateField label="Birth date" value={val()} />"#,
        move || {
            hero::date_field()
                .label("Birth date")
                .value(move || val.get())
                .on_change(move |ev: &StringChangeEvent| {
                    let StringChangeEvent::Change { value } = ev;
                    val.set(value.to_string());
                })
        },
    )
}

pub fn time_field() -> impl IntoElement {
    let val = signal("09:30".to_string());
    preview_section(
        "Time Entry",
        r#"hero::time_field().label("Meeting time").value(move || val.get())"#,
        r#"<TimeField label="Meeting time" value={val()} />"#,
        move || {
            hero::time_field()
                .label("Meeting time")
                .value(move || val.get())
                .on_change(move |ev: &StringChangeEvent| {
                    let StringChangeEvent::Change { value } = ev;
                    val.set(value.to_string());
                })
        },
    )
}

pub fn date_picker() -> impl IntoElement {
    let open = signal(false);
    let val = signal("2026-04-15".to_string());
    preview_section(
        "Popover Picker",
        r#"hero::date_picker().label("Event date").open(move || open.get()).value(move || val.get())"#,
        r#"<DatePicker label="Event date" open={open()} value={val()} />"#,
        move || {
            hero::date_picker()
                .label("Event date")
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
    )
}

pub fn date_range_picker() -> impl IntoElement {
    let open = signal(false);
    let start = signal("2026-04-10".to_string());
    let end = signal("2026-04-18".to_string());
    preview_section(
        "Range Picker",
        r#"hero::date_range_picker().label("Trip").start(move || start.get()).end(move || end.get())"#,
        r#"<DateRangePicker label="Trip" start={start()} end={end()} />"#,
        move || {
            hero::date_range_picker()
                .label("Trip")
                .open(move || open.get())
                .start(move || start.get())
                .end(move || end.get())
                .on_toggle(move || open.update(|o| *o = !*o))
                .on_change(move |ev: &RangePickerEvent| {
                    if let RangePickerEvent::Change { start: s, end: e } = ev {
                        start.set(s.to_string());
                        end.set(e.to_string());
                    }
                })
        },
    )
}
