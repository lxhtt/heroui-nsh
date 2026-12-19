//! Colors category demos (6 groups: ColorArea, ColorField, ColorPicker, ColorSlider, ColorSwatch, ColorSwatchPicker).

use hero::{HueChangeEvent, PickerToggleEvent, StringChangeEvent, active_theme};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::{note_banner, preview_section};

pub fn color_area() -> impl IntoElement {
    let hex = signal("#0485f7".to_string());
    view()
        .flex_col()
        .gap_4()
        .child(preview_section(
            "2D Picker Grid",
            r#"hero::color_area().hue(208.0).on_change(...)"#,
            r#"<ColorArea hue={208} onChange={(e) => setHex(e.value)} />"#,
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_4()
                    .child(hero::color_area().hue(208.0).on_change(move |ev: &StringChangeEvent| {
                        let StringChangeEvent::Change { value } = ev;
                        hex.set(value.to_string());
                    }))
                    .child(
                        view()
                            .flex_col()
                            .gap_2()
                            .child(hero::color_swatch().color(move || hex.get()).size(40.0))
                            .child(
                                text(move || hex.get())
                                    .text_size(px(12.5))
                                    .text_color(move || active_theme().muted),
                            ),
                    )
            },
        ))
        .child(note_banner(
            "ColorArea renders a discrete clickable saturation/brightness grid due to NSH 0.10.1 gesture primitives.",
        ))
}

pub fn color_field() -> impl IntoElement {
    let hex = signal("#0485f7".to_string());
    preview_section(
        "Hex Input",
        r#"hero::color_field().label("Brand color").value(move || hex.get())"#,
        r#"<ColorField label="Brand color" value={hex()} />"#,
        move || {
            hero::color_field()
                .label("Brand color")
                .value(move || hex.get())
                .on_change(move |ev: &StringChangeEvent| {
                    let StringChangeEvent::Change { value } = ev;
                    hex.set(value.to_string());
                })
        },
    )
}

pub fn color_picker() -> impl IntoElement {
    let open = signal(false);
    let hex = signal("#0485f7".to_string());
    preview_section(
        "Complete Picker",
        r#"hero::color_picker().label("Accent").open(move || open.get()).value(move || hex.get())"#,
        r#"<ColorPicker label="Accent" open={open()} value={hex()} />"#,
        move || {
            hero::color_picker()
                .open(move || open.get())
                .value(move || hex.get())
                .on_toggle(move || open.update(|o| *o = !*o))
                .on_change(move |ev: &PickerToggleEvent| {
                    if let PickerToggleEvent::Change { value } = ev {
                        hex.set(value.to_string());
                    }
                })
        },
    )
}

pub fn color_slider() -> impl IntoElement {
    let hue = signal(208.0_f32);
    view()
        .flex_col()
        .gap_4()
        .child(preview_section(
            "Hue Slider",
            r#"hero::color_slider().label("Hue").hue(move || hue.get()).on_change(...)"#,
            r#"<ColorSlider label="Hue" hue={hue()} onChange={(e) => hue.set(e.hue)} />"#,
            move || {
                view().w(px(320.0)).child(
                    hero::color_slider()
                        .label("Hue")
                        .hue(move || hue.get())
                        .on_change(move |ev: &HueChangeEvent| {
                            let HueChangeEvent::Change { hue: h } = ev;
                            hue.set(*h);
                        }),
                )
            },
        ))
        .child(note_banner(
            "ColorSlider uses discrete clickable hue segments because NSH 0.10.1 lacks continuous drag gesture capture.",
        ))
}

pub fn color_swatch() -> impl IntoElement {
    preview_section(
        "Swatches",
        r##"hero::color_swatch().color("#0485f7").size(36.0)"##,
        r##"<ColorSwatch color="#0485f7" size={36} />"##,
        || {
            view()
                .flex_row()
                .gap_3()
                .child(hero::color_swatch().color("#0485f7").size(36.0))
                .child(hero::color_swatch().color("#7c3aed").size(36.0))
                .child(hero::color_swatch().color("#10b981").size(36.0))
                .child(hero::color_swatch().color("#f59e0b").size(36.0))
                .child(hero::color_swatch().color("#e11d48").size(36.0))
        },
    )
}

pub fn color_swatch_picker() -> impl IntoElement {
    let value = signal("#0485f7".to_string());
    preview_section(
        "Preset Palette",
        r##"hero::color_swatch_picker()
    .colors("#0485f7,#7c3aed,#10b981,#f59e0b,#e11d48")
    .value(move || value.get())"##,
        r##"<ColorSwatchPicker colors="#0485f7,#7c3aed,#10b981,#f59e0b,#e11d48" value={value()} />"##,
        move || {
            view()
                .flex_col()
                .gap_2()
                .child(
                    hero::color_swatch_picker()
                        .colors("#0485f7,#7c3aed,#10b981,#f59e0b,#e11d48")
                        .value(move || value.get())
                        .on_change(move |ev: &StringChangeEvent| {
                            let StringChangeEvent::Change { value: v } = ev;
                            value.set(v.to_string());
                        }),
                )
                .child(
                    text(move || format!("Selected: {}", value.get()))
                        .text_size(px(12.5))
                        .text_color(move || active_theme().muted),
                )
        },
    )
}
