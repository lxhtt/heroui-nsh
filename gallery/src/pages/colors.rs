//! Colors category demos (6 groups: ColorArea, ColorField, ColorPicker, ColorSlider, ColorSwatch, ColorSwatchPicker).

use hero::{
    ButtonSize, ButtonVariant, HueChangeEvent, PickerToggleEvent, StringChangeEvent, active_theme,
};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::preview_section;

pub fn color_area() -> impl IntoElement {
    let hex = signal("#0485f7".to_string());
    let linked_hue = signal(208.0_f32);
    let linked_hex = signal("#0485f7".to_string());
    let area_hue = signal(208.0_f32);
    view()
        .flex_col()
        .gap_6()
        .child(crate::components::preview_section_with_controls(
            "2D Color Area",
            move || {
                format!(
                    "hero::color_area()\n    .hue({:.0})\n    .on_change(...)",
                    area_hue.get()
                )
            },
            move || {
                format!(
                    "<ColorArea hue={{{:.0}}} onChange={{(e) => setHex(e.value)}} />",
                    area_hue.get()
                )
            },
            move || (area_hue.get() - 208.0).abs() > 1.0,
            move || area_hue.set(208.0),
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_4()
                    .child(hero::color_area().hue(move || area_hue.get()).on_change(
                        move |ev: &StringChangeEvent| {
                            let StringChangeEvent::Change { value } = ev;
                            hex.set(value.to_string());
                        },
                    ))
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
            move || {
                view().flex_col().gap_4().child(
                    hero::color_slider()
                        .label("hue")
                        .hue(move || area_hue.get())
                        .on_change(move |ev: &HueChangeEvent| {
                            let HueChangeEvent::Change { hue: h } = ev;
                            area_hue.set(*h);
                        }),
                )
            },
        ))
        .child(preview_section(
            "Controlled",
            r#"hero::color_area().hue(move || linked_hue.get())
hero::color_slider().hue(move || linked_hue.get())"#,
            r#"<ColorArea hue={hue} onChange={setHex} />
<ColorSlider hue={hue} onChange={setHue} />"#,
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .w(px(260.0))
                    .items_center()
                    .child(hero::color_area().hue(move || linked_hue.get()).on_change(
                        move |ev: &StringChangeEvent| {
                            let StringChangeEvent::Change { value } = ev;
                            linked_hex.set(value.to_string());
                        },
                    ))
                    .child(
                        hero::color_slider()
                            .label("Hue")
                            .hue(move || linked_hue.get())
                            .on_change(move |ev: &HueChangeEvent| {
                                let HueChangeEvent::Change { hue: h } = ev;
                                linked_hue.set(*h);
                            }),
                    )
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(
                                hero::color_swatch()
                                    .color(move || linked_hex.get())
                                    .size(28.0),
                            )
                            .child(
                                text(move || linked_hex.get())
                                    .text_size(px(12.5))
                                    .text_color(move || active_theme().muted),
                            ),
                    )
            },
        ))
}

pub fn color_field() -> impl IntoElement {
    let hex = signal("#0485f7".to_string());
    let accent = signal("#7c3aed".to_string());
    let cf_label = signal(true);
    view()
        .flex_col()
        .gap_6()
        .child(crate::components::preview_section_with_controls(
            "Hex Input",
            move || {
                format!(
                    "hero::color_field().label(\"{}\").value(\"{}\")",
                    if cf_label.get() { "Brand color" } else { "" },
                    hex.get(),
                )
            },
            move || {
                format!(
                    "<ColorField label=\"{}\" value=\"{}\" />",
                    if cf_label.get() { "Brand color" } else { "" },
                    hex.get(),
                )
            },
            move || !cf_label.get() || hex.get() != "#0485f7",
            move || {
                cf_label.set(true);
                hex.set("#0485f7".to_string());
            },
            move || {
                view().w(px(260.0)).child(
                    hero::color_field()
                        .label(move || if cf_label.get() { "Brand color" } else { "" })
                        .value(move || hex.get())
                        .on_change(move |ev: &StringChangeEvent| {
                            let StringChangeEvent::Change { value } = ev;
                            hex.set(value.to_string());
                        }),
                )
            },
            move || {
                view()
                    .flex_col()
                    .gap_4()
                    .child(crate::components::control_switch("showLabel", cf_label))
            },
        ))
        .child(preview_section(
            "Controlled Presets",
            r#"hero::color_field().label("Accent").value(move || accent.get())"#,
            r#"<ColorField label="Accent" value={accent} onChange={setAccent} />"#,
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .w(px(280.0))
                    .child(
                        hero::color_field()
                            .label("Accent")
                            .value(move || accent.get())
                            .on_change(move |ev: &StringChangeEvent| {
                                let StringChangeEvent::Change { value } = ev;
                                accent.set(value.to_string());
                            }),
                    )
                    .child(
                        view()
                            .flex_row()
                            .gap_2()
                            .child(
                                hero::button("Blue")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || accent.set("#0485f7".to_string())),
                            )
                            .child(
                                hero::button("Violet")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || accent.set("#7c3aed".to_string())),
                            )
                            .child(
                                hero::button("Rose")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || accent.set("#e11d48".to_string())),
                            ),
                    )
            },
        ))
}

pub fn color_picker() -> impl IntoElement {
    let open = signal(false);
    let hex = signal("#0485f7".to_string());
    let synced_open = signal(false);
    let synced = signal("#10b981".to_string());
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Complete Picker",
            r#"hero::color_picker().open(move || open.get()).value(move || hex.get())"#,
            r#"<ColorPicker open={open()} value={hex()} />"#,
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
        ))
        .child(preview_section(
            "Controlled",
            r#"hero::color_picker().value(move || synced.get())
hero::color_swatch_picker().value(move || synced.get())"#,
            r#"<ColorPicker value={color} onChange={setColor} />
<ColorSwatchPicker value={color} onChange={setColor} />"#,
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .items_center()
                    .child(
                        hero::color_picker()
                            .open(move || synced_open.get())
                            .value(move || synced.get())
                            .on_toggle(move || synced_open.update(|o| *o = !*o))
                            .on_change(move |ev: &PickerToggleEvent| {
                                if let PickerToggleEvent::Change { value } = ev {
                                    synced.set(value.to_string());
                                }
                            }),
                    )
                    .child(
                        hero::color_swatch_picker()
                            .colors("#0485f7,#7c3aed,#10b981,#f59e0b,#e11d48")
                            .value(move || synced.get())
                            .on_change(move |ev: &StringChangeEvent| {
                                let StringChangeEvent::Change { value: v } = ev;
                                synced.set(v.to_string());
                            }),
                    )
            },
        ))
}

pub fn color_slider() -> impl IntoElement {
    let hue = signal(208.0_f32);
    let preset = signal(340.0_f32);
    view()
        .flex_col()
        .gap_6()
        .child(crate::components::preview_section_with_controls(
            "Hue Slider",
            move || format!("hero::color_slider().label(\"Hue\").hue({:.0})", hue.get()),
            move || format!("<ColorSlider label=\"Hue\" hue={{{:.0}}} />", hue.get()),
            move || (hue.get() - 208.0).abs() > 1.0,
            move || hue.set(208.0),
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
            move || {
                view()
                    .flex_col()
                    .gap_4()
                    .child(crate::components::control_segmented(
                        "hue",
                        hue,
                        &[("0°", 0.0), ("120°", 120.0), ("208°", 208.0)],
                    ))
            },
        ))
        .child(preview_section(
            "Controlled Presets",
            r#"hero::color_slider().label("Spectrum").hue(move || preset.get())"#,
            r#"<ColorSlider label="Spectrum" hue={hue} onChange={setHue} />"#,
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .w(px(320.0))
                    .child(
                        hero::color_slider()
                            .label("Spectrum")
                            .hue(move || preset.get())
                            .on_change(move |ev: &HueChangeEvent| {
                                let HueChangeEvent::Change { hue: h } = ev;
                                preset.set(*h);
                            }),
                    )
                    .child(
                        view()
                            .flex_row()
                            .gap_2()
                            .child(
                                hero::button("Red (0°)")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || preset.set(0.0)),
                            )
                            .child(
                                hero::button("Green (120°)")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || preset.set(120.0)),
                            )
                            .child(
                                hero::button("Blue (210°)")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || preset.set(210.0)),
                            ),
                    )
            },
        ))
}

pub fn color_swatch() -> impl IntoElement {
    let sw_size = signal(36.0_f32);
    view()
        .flex_col()
        .gap_6()
        .child(crate::components::preview_section_with_controls(
            "Swatches",
            move || {
                format!(
                    "hero::color_swatch().color(\"#0485f7\").size({:.0})",
                    sw_size.get()
                )
            },
            move || {
                format!(
                    "<ColorSwatch color=\"#0485f7\" size={{{:.0}}} />",
                    sw_size.get()
                )
            },
            move || (sw_size.get() - 36.0).abs() > 0.5,
            move || sw_size.set(36.0),
            move || {
                view()
                    .flex_row()
                    .gap_3()
                    .child(
                        hero::color_swatch()
                            .color("#0485f7")
                            .size(move || sw_size.get()),
                    )
                    .child(
                        hero::color_swatch()
                            .color("#7c3aed")
                            .size(move || sw_size.get()),
                    )
                    .child(
                        hero::color_swatch()
                            .color("#10b981")
                            .size(move || sw_size.get()),
                    )
                    .child(
                        hero::color_swatch()
                            .color("#f59e0b")
                            .size(move || sw_size.get()),
                    )
                    .child(
                        hero::color_swatch()
                            .color("#e11d48")
                            .size(move || sw_size.get()),
                    )
            },
            move || {
                view()
                    .flex_col()
                    .gap_4()
                    .child(crate::components::control_segmented(
                        "size",
                        sw_size,
                        &[("24", 24.0), ("36", 36.0), ("48", 48.0)],
                    ))
            },
        ))
        .child(preview_section(
            "Sizes",
            r##"hero::color_swatch().color("#0485f7").size(20.0)
hero::color_swatch().color("#0485f7").size(32.0)
hero::color_swatch().color("#0485f7").size(48.0)"##,
            r##"<ColorSwatch size="sm" /> <ColorSwatch size="md" /> <ColorSwatch size="lg" />"##,
            || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(hero::color_swatch().color("#0485f7").size(20.0))
                    .child(hero::color_swatch().color("#0485f7").size(28.0))
                    .child(hero::color_swatch().color("#0485f7").size(36.0))
                    .child(hero::color_swatch().color("#0485f7").size(48.0))
            },
        ))
}

pub fn color_swatch_picker() -> impl IntoElement {
    let value = signal("#0485f7".to_string());
    let mono = signal("#52525b".to_string());
    let palette_idx = signal(0_u8);
    let palette_for = |idx: u8| match idx {
        1 => "#18181b,#52525b,#a1a1aa,#d4d4d8,#f4f4f5",
        2 => "#0ea5e9,#06b6d4,#14b8a6,#10b981,#22c55e",
        _ => "#0485f7,#7c3aed,#10b981,#f59e0b,#e11d48",
    };
    view()
        .flex_col()
        .gap_6()
        .child(crate::components::preview_section_with_controls(
            "Preset Palette",
            move || {
                format!(
                    "hero::color_swatch_picker()\n    .colors(\"{}\")\n    .value(\"{}\")",
                    palette_for(palette_idx.get()),
                    value.get(),
                )
            },
            move || {
                format!(
                    "<ColorSwatchPicker colors=\"{}\" value=\"{}\" />",
                    palette_for(palette_idx.get()),
                    value.get(),
                )
            },
            move || palette_idx.get() != 0 || value.get() != "#0485f7",
            move || {
                palette_idx.set(0);
                value.set("#0485f7".to_string());
            },
            move || {
                view()
                    .flex_col()
                    .gap_2()
                    .items_center()
                    .child(
                        hero::color_swatch_picker()
                            .colors(move || palette_for(palette_idx.get()))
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
            move || {
                view()
                    .flex_col()
                    .gap_4()
                    .child(crate::components::control_segmented(
                        "palette",
                        palette_idx,
                        &[("Vibrant", 0), ("Neutral", 1), ("Ocean", 2)],
                    ))
            },
        ))
        .child(preview_section(
            "Variants",
            r##"hero::color_swatch_picker().colors("#18181b,#52525b,#a1a1aa,#d4d4d8,#f4f4f5")"##,
            r##"<ColorSwatchPicker colors="neutral scale" />"##,
            move || {
                view()
                    .flex_col()
                    .gap_2()
                    .items_center()
                    .child(
                        hero::color_swatch_picker()
                            .colors("#18181b,#52525b,#a1a1aa,#d4d4d8,#f4f4f5")
                            .value(move || mono.get())
                            .on_change(move |ev: &StringChangeEvent| {
                                let StringChangeEvent::Change { value: v } = ev;
                                mono.set(v.to_string());
                            }),
                    )
                    .child(
                        text(move || format!("Neutral: {}", mono.get()))
                            .text_size(px(12.5))
                            .text_color(move || active_theme().muted),
                    )
            },
        ))
}
