//! Inline official MDX `<ComponentPreview name="..." />` slots for the remaining 42 components:
//! Batch 4 (Collections & Pickers: 7), Batch 5 (Date & Time: 6), Batch 6 (Colors: 6),
//! Batch 7 (Navigation, Layout, Feedback, Media, Typography, Data Display, Utilities: 23).
//! Together with `buttons::button_demo_slot`, `demo_slots_b1`, and `demo_slots_b2_b3`,
//! ALL 73/73 official component pages render inline inside exact official MDX slots.

use hero::{
    AlertStatus, BadgePlacement, BadgeVariant, ButtonSize, ButtonVariant, CardVariant, ChipColor,
    ChipVariant, DateEvent, ExpandedEvent, FilterPickerEvent, HeroColor, HeroSize, HueChangeEvent,
    LinkUnderline, PageChangeEvent, PickerEvent, PickerToggleEvent, RangeDateEvent,
    RangePickerEvent, SeparatorOrientation, SeparatorVariant, StringChangeEvent, SurfaceVariant,
    TextVariant, ValueNumberEvent, active_theme,
};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::{
    control_segmented, control_switch, preview_section, preview_section_with_controls,
};
use crate::i18n::tr;

pub fn demo_slot_b4_b7(slug: &str, demo: &str) -> Option<AnyElement> {
    match slug {
        // Batch 4: Collections & Pickers (7)
        "dropdown" => dropdown_slot(demo),
        "list-box" => list_box_slot(demo),
        "tag-group" => tag_group_slot(demo),
        "autocomplete" => autocomplete_slot(demo),
        "combo-box" => combo_box_slot(demo),
        "select" => select_slot(demo),
        "table" => table_slot(demo),
        // Batch 5: Date & Time (6)
        "calendar" => calendar_slot(demo),
        "range-calendar" => range_calendar_slot(demo),
        "date-field" => date_field_slot(demo),
        "date-picker" => date_picker_slot(demo),
        "date-range-picker" => date_range_picker_slot(demo),
        "time-field" => time_field_slot(demo),
        // Batch 6: Colors (6)
        "color-area" => color_area_slot(demo),
        "color-field" => color_field_slot(demo),
        "color-picker" => color_picker_slot(demo),
        "color-slider" => color_slider_slot(demo),
        "color-swatch" => color_swatch_slot(demo),
        "color-swatch-picker" => color_swatch_picker_slot(demo),
        // Batch 7: Feedback (5 remaining; skeleton is in b1)
        "alert" => alert_slot(demo),
        "meter" => meter_slot(demo),
        "progress-bar" => progress_bar_slot(demo),
        "progress-circle" => progress_circle_slot(demo),
        "spinner" => spinner_slot(demo),
        // Layout & Utilities (5)
        "card" => card_slot(demo),
        "separator" => separator_slot(demo),
        "surface" => surface_slot(demo),
        "toolbar" => toolbar_slot(demo),
        "scroll-shadow" => scroll_shadow_slot(demo),
        // Media, Typography, Data Display (6 remaining; table is above)
        "avatar" => avatar_slot(demo),
        "avatar-group" => avatar_group_slot(demo),
        "badge" => badge_slot(demo),
        "chip" => chip_slot(demo),
        "kbd" => kbd_slot(demo),
        "typography" => typography_slot(demo),
        // Navigation (7)
        "accordion" => accordion_slot(demo),
        "breadcrumbs" => breadcrumbs_slot(demo),
        "disclosure" => disclosure_slot(demo),
        "disclosure-group" => disclosure_group_slot(demo),
        "link" => link_slot(demo),
        "pagination" => pagination_slot(demo),
        "tabs" => tabs_slot(demo),
        _ => None,
    }
}

fn dropdown_slot(demo: &str) -> Option<AnyElement> {
    if demo != "dropdown-default" {
        return None;
    }
    let open = signal(false);
    let last = signal("None".to_string());
    Some(
        preview_section(
            "",
            r#"hero::dropdown().trigger_label("Actions").open(move || open.get())..."#,
            r#"<Dropdown><Button>Actions</Button><Dropdown.Popover>...</Dropdown.Popover></Dropdown>"#,
            move || {
                view()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .child(
                        hero::dropdown()
                            .trigger_label(move || tr("Actions", "操作菜单"))
                            .open(move || open.get())
                            .on_toggle(move || open.update(|o| *o = !*o))
                            .child(hero::list_box_item("Edit").on_press(move || {
                                last.set("Edit".to_string());
                                open.set(false);
                            }))
                            .child(hero::list_box_item("Duplicate").on_press(move || {
                                last.set("Duplicate".to_string());
                                open.set(false);
                            }))
                            .child(hero::list_box_item("Delete").on_press(move || {
                                last.set("Delete".to_string());
                                open.set(false);
                            })),
                    )
                    .child(
                        text(move || format!("{}: {}", tr("Action", "操作"), last.get()))
                            .text_size(px(12.0))
                            .text_color(move || active_theme().muted),
                    )
            },
        )
        .into_element(),
    )
}

fn list_box_slot(demo: &str) -> Option<AnyElement> {
    if demo != "list-box-default" {
        return None;
    }
    let sel = signal("Inbox".to_string());
    Some(
        preview_section(
            "",
            r#"hero::list_box().child(hero::list_box_item("Inbox"))..."#,
            r#"<ListBox aria-label="Folders"><ListBox.Item id="inbox">Inbox</ListBox.Item></ListBox>"#,
            move || {
                view().w(px(240.0)).child(
                    hero::list_box()
                        .child(hero::list_box_item("Inbox").selected(move || sel.get() == "Inbox").on_press(move || sel.set("Inbox".to_string())))
                        .child(hero::list_box_item("Drafts").selected(move || sel.get() == "Drafts").on_press(move || sel.set("Drafts".to_string())))
                        .child(hero::list_box_item("Sent").selected(move || sel.get() == "Sent").on_press(move || sel.set("Sent".to_string()))),
                )
            },
        )
        .into_element(),
    )
}

fn tag_group_slot(demo: &str) -> Option<AnyElement> {
    if demo != "tag-group-basic" {
        return None;
    }
    let tags = signal(vec!["Rust", "NSH", "HeroUI", "WASM"]);
    Some(
        preview_section(
            "",
            r#"hero::tag_group().child(hero::tag("Rust").removable(true))..."#,
            r#"<TagGroup><Tag>Rust</Tag><Tag>NSH</Tag><Tag>HeroUI</Tag></TagGroup>"#,
            move || {
                dynamic(move || {
                    let mut g = hero::tag_group();
                    for item in tags.get() {
                        g = g.child(hero::tag(item).removable(true).on_remove(move || {
                            tags.update(|v| v.retain(|x| *x != item));
                        }));
                    }
                    g.into_element()
                })
            },
        )
        .into_element(),
    )
}

fn autocomplete_slot(demo: &str) -> Option<AnyElement> {
    if demo != "autocomplete-default" {
        return None;
    }
    let q = signal(String::new());
    Some(
        preview_section(
            "",
            r#"hero::autocomplete().options("Native Shell,React,Solid,Vue,Svelte")"#,
            r#"<Autocomplete placeholder="Search framework..." />"#,
            move || {
                view().w(px(300.0)).child(
                    hero::autocomplete()
                        .placeholder(move || tr("Search framework...", "搜索框架..."))
                        .query(move || q.get())
                        .options("Native Shell,React,Solid,Vue,Svelte")
                        .on_query_change(move |ev: &FilterPickerEvent| {
                            if let FilterPickerEvent::QueryChange { query } = ev {
                                q.set(query.to_string());
                            }
                        })
                        .on_select(move |ev: &FilterPickerEvent| {
                            if let FilterPickerEvent::Select { value } = ev {
                                q.set(value.to_string());
                            }
                        }),
                )
            },
        )
        .into_element(),
    )
}

fn combo_box_slot(demo: &str) -> Option<AnyElement> {
    if demo != "combo-box-default" {
        return None;
    }
    let q = signal(String::new());
    Some(
        preview_section(
            "",
            r#"hero::combo_box().label("Region").options("US East,US West,EU Central,AP Northeast")"#,
            r#"<ComboBox label="Region" />"#,
            move || {
                view().w(px(300.0)).child(
                    hero::combo_box()
                        .label(move || tr("Region", "区域"))
                        .placeholder(move || tr("Select a region", "选择区域"))
                        .query(move || q.get())
                        .options("US East,US West,EU Central,AP Northeast")
                        .on_query_change(move |ev: &FilterPickerEvent| {
                            if let FilterPickerEvent::QueryChange { query } = ev {
                                q.set(query.to_string());
                            }
                        })
                        .on_select(move |ev: &FilterPickerEvent| {
                            if let FilterPickerEvent::Select { value } = ev {
                                q.set(value.to_string());
                            }
                        }),
                )
            },
        )
        .into_element(),
    )
}

fn select_slot(demo: &str) -> Option<AnyElement> {
    if demo != "select-default" {
        return None;
    }
    let val = signal("HeroUI v3".to_string());
    let open = signal(false);
    Some(
        preview_section(
            "",
            r#"hero::select().label("Framework").options("HeroUI v3,Native Shell,Tailwind")"#,
            r#"<Select><Label>Framework</Label><Select.Trigger /></Select>"#,
            move || {
                view().w(px(280.0)).child(
                    hero::select()
                        .label(move || tr("Framework", "框架"))
                        .value(move || val.get())
                        .open(move || open.get())
                        .options("HeroUI v3,Native Shell,Tailwind CSS")
                        .on_toggle(move || open.update(|o| *o = !*o))
                        .on_select(move |ev: &PickerEvent| {
                            if let PickerEvent::Select { value } = ev {
                                val.set(value.to_string());
                                open.set(false);
                            }
                        }),
                )
            },
        )
        .into_element(),
    )
}

fn table_slot(demo: &str) -> Option<AnyElement> {
    if demo != "table-basic" {
        return None;
    }
    Some(
        preview_section(
            "",
            r#"hero::table().child(hero::table_row().header(true)...).child(hero::table_row()...)"#,
            r#"<Table><Table.Header>...</Table.Header><Table.Body>...</Table.Body></Table>"#,
            || {
                view().w(px(460.0)).child(
                    hero::table()
                        .child(
                            hero::table_row()
                                .header(true)
                                .child(hero::table_cell("Component"))
                                .child(hero::table_cell("Category"))
                                .child(hero::table_cell("Status")),
                        )
                        .child(
                            hero::table_row()
                                .child(hero::table_cell("Button"))
                                .child(hero::table_cell("Buttons"))
                                .child(hero::table_cell("Stable")),
                        )
                        .child(
                            hero::table_row()
                                .child(hero::table_cell("Skeleton"))
                                .child(hero::table_cell("Feedback"))
                                .child(hero::table_cell("Shimmer")),
                        )
                        .child(
                            hero::table_row()
                                .child(hero::table_cell("Toast"))
                                .child(hero::table_cell("Overlays"))
                                .child(hero::table_cell("Sonner")),
                        ),
                )
            },
        )
        .into_element(),
    )
}

fn calendar_slot(demo: &str) -> Option<AnyElement> {
    if demo != "calendar-basic" {
        return None;
    }
    let selected = signal("2026-04-15".to_string());
    let month = signal(4_u32);
    Some(
        preview_section_with_controls(
            "",
            move || {
                format!(
                    "hero::calendar().year(2026).month({}).value(\"{}\")",
                    month.get(),
                    selected.get()
                )
            },
            move || format!("<Calendar value=\"{}\" />", selected.get()),
            move || month.get() != 4 || selected.get() != "2026-04-15",
            move || {
                month.set(4);
                selected.set("2026-04-15".to_string());
            },
            move || {
                hero::calendar()
                    .year(2026)
                    .month(move || month.get())
                    .value(move || selected.get())
                    .on_change(move |ev: &DateEvent| {
                        if let DateEvent::Change { value } = ev {
                            selected.set(value.to_string());
                        }
                    })
            },
            move || {
                view().flex_col().gap_4().child(control_segmented(
                    "month",
                    month,
                    &[("Apr", 4), ("Jul", 7), ("Dec", 12)],
                ))
            },
        )
        .into_element(),
    )
}

fn range_calendar_slot(demo: &str) -> Option<AnyElement> {
    if demo != "range-calendar-basic" {
        return None;
    }
    let s = signal("2026-04-10".to_string());
    let e = signal("2026-04-18".to_string());
    Some(
        preview_section(
            "",
            r#"hero::range_calendar().year(2026).month(4).start(...).end(...)"#,
            r#"<RangeCalendar />"#,
            move || {
                hero::range_calendar()
                    .year(2026)
                    .month(4)
                    .start(move || s.get())
                    .end(move || e.get())
                    .on_select(move |ev: &RangeDateEvent| {
                        if let RangeDateEvent::Select { start, end } = ev {
                            s.set(start.to_string());
                            e.set(end.to_string());
                        }
                    })
            },
        )
        .into_element(),
    )
}

fn date_field_slot(demo: &str) -> Option<AnyElement> {
    if demo != "date-field-basic" {
        return None;
    }
    let v = signal("2026-04-15".to_string());
    Some(
        preview_section(
            "",
            r#"hero::date_field().label("Birth date").value(move || v.get())"#,
            r#"<DateField><Label>Birth date</Label><DateInput /></DateField>"#,
            move || {
                view().w(px(260.0)).child(
                    hero::date_field()
                        .label(move || tr("Birth date", "出生日期"))
                        .value(move || v.get())
                        .on_change(move |ev: &StringChangeEvent| {
                            let StringChangeEvent::Change { value } = ev;
                            v.set(value.to_string());
                        }),
                )
            },
        )
        .into_element(),
    )
}

fn date_picker_slot(demo: &str) -> Option<AnyElement> {
    if demo != "date-picker-basic" {
        return None;
    }
    let open = signal(false);
    let v = signal("2026-04-15".to_string());
    Some(
        preview_section(
            "",
            r#"hero::date_picker().label("Event date").open(move || open.get()).value(move || v.get())"#,
            r#"<DatePicker label="Event date" />"#,
            move || {
                hero::date_picker()
                    .label(move || tr("Event date", "活动日期"))
                    .open(move || open.get())
                    .value(move || v.get())
                    .on_toggle(move || open.update(|o| *o = !*o))
                    .on_change(move |ev: &PickerToggleEvent| {
                        if let PickerToggleEvent::Change { value } = ev {
                            v.set(value.to_string());
                            open.set(false);
                        }
                    })
            },
        )
        .into_element(),
    )
}

fn date_range_picker_slot(demo: &str) -> Option<AnyElement> {
    if demo != "date-range-picker-basic" {
        return None;
    }
    let open = signal(false);
    let s = signal("2026-04-10".to_string());
    let e = signal("2026-04-18".to_string());
    Some(
        preview_section(
            "",
            r#"hero::date_range_picker().label("Trip").start(...).end(...)"#,
            r#"<DateRangePicker label="Trip" />"#,
            move || {
                hero::date_range_picker()
                    .label(move || tr("Trip dates", "行程日期"))
                    .open(move || open.get())
                    .start(move || s.get())
                    .end(move || e.get())
                    .on_toggle(move || open.update(|o| *o = !*o))
                    .on_change(move |ev: &RangePickerEvent| {
                        if let RangePickerEvent::Change { start, end } = ev {
                            s.set(start.to_string());
                            e.set(end.to_string());
                        }
                    })
            },
        )
        .into_element(),
    )
}

fn time_field_slot(demo: &str) -> Option<AnyElement> {
    if demo != "time-field-basic" {
        return None;
    }
    let v = signal("09:30".to_string());
    Some(
        preview_section(
            "",
            r#"hero::time_field().label("Meeting time").value(move || v.get())"#,
            r#"<TimeField><Label>Meeting time</Label><TimeField.Input /></TimeField>"#,
            move || {
                view().w(px(220.0)).child(
                    hero::time_field()
                        .label(move || tr("Meeting time", "会议时间"))
                        .value(move || v.get())
                        .on_change(move |ev: &StringChangeEvent| {
                            let StringChangeEvent::Change { value } = ev;
                            v.set(value.to_string());
                        }),
                )
            },
        )
        .into_element(),
    )
}

fn color_area_slot(demo: &str) -> Option<AnyElement> {
    if demo != "color-area-basic" {
        return None;
    }
    let hue = signal(208.0_f32);
    let hex = signal("#0485f7".to_string());
    Some(
        preview_section_with_controls(
            "",
            move || format!("hero::color_area().hue({:.0})", hue.get()),
            move || format!("<ColorArea value=\"{}\" />", hex.get()),
            move || (hue.get() - 208.0).abs() > 1.0,
            move || hue.set(208.0),
            move || {
                hero::color_area().hue(move || hue.get()).on_change(
                    move |ev: &StringChangeEvent| {
                        let StringChangeEvent::Change { value } = ev;
                        hex.set(value.to_string());
                    },
                )
            },
            move || {
                view().flex_col().gap_4().child(
                    hero::color_slider()
                        .label("Hue")
                        .hue(move || hue.get())
                        .on_change(move |ev: &HueChangeEvent| {
                            let HueChangeEvent::Change { hue: h } = ev;
                            hue.set(*h);
                        }),
                )
            },
        )
        .into_element(),
    )
}

fn color_field_slot(demo: &str) -> Option<AnyElement> {
    if demo != "color-field-basic" {
        return None;
    }
    let hex = signal("#0485f7".to_string());
    Some(
        preview_section(
            "",
            r#"hero::color_field().label("Brand color").value(move || hex.get())"#,
            r#"<ColorField label="Brand color" />"#,
            move || {
                view().w(px(260.0)).child(
                    hero::color_field()
                        .label(move || tr("Brand color", "品牌色"))
                        .value(move || hex.get())
                        .on_change(move |ev: &StringChangeEvent| {
                            let StringChangeEvent::Change { value } = ev;
                            hex.set(value.to_string());
                        }),
                )
            },
        )
        .into_element(),
    )
}

fn color_picker_slot(demo: &str) -> Option<AnyElement> {
    if demo != "color-picker-basic" {
        return None;
    }
    let open = signal(false);
    let hex = signal("#0485f7".to_string());
    Some(
        preview_section(
            "",
            r#"hero::color_picker().value(move || hex.get()).open(move || open.get())"#,
            r#"<ColorPicker />"#,
            move || {
                hero::color_picker()
                    .value(move || hex.get())
                    .open(move || open.get())
                    .on_toggle(move || open.update(|o| *o = !*o))
                    .on_change(move |ev: &PickerToggleEvent| {
                        if let PickerToggleEvent::Change { value } = ev {
                            hex.set(value.to_string());
                        }
                    })
            },
        )
        .into_element(),
    )
}

fn color_slider_slot(demo: &str) -> Option<AnyElement> {
    if demo != "color-slider-basic" {
        return None;
    }
    let hue = signal(208.0_f32);
    Some(
        preview_section(
            "",
            r#"hero::color_slider().label("Hue").hue(move || hue.get())"#,
            r#"<ColorSlider label="Hue" />"#,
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
        )
        .into_element(),
    )
}

fn color_swatch_slot(demo: &str) -> Option<AnyElement> {
    if demo != "color-swatch-basic" {
        return None;
    }
    let sz = signal(36.0_f32);
    Some(
        preview_section_with_controls(
            "",
            move || {
                format!(
                    "hero::color_swatch().color(\"#0485f7\").size({:.0})",
                    sz.get()
                )
            },
            move || format!("<ColorSwatch color=\"#0485f7\" size={{{:.0}}} />", sz.get()),
            move || (sz.get() - 36.0).abs() > 0.5,
            move || sz.set(36.0),
            move || {
                view()
                    .flex_row()
                    .gap_3()
                    .child(hero::color_swatch().color("#0485f7").size(move || sz.get()))
                    .child(hero::color_swatch().color("#7c3aed").size(move || sz.get()))
                    .child(hero::color_swatch().color("#10b981").size(move || sz.get()))
            },
            move || {
                view().flex_col().gap_4().child(control_segmented(
                    "size",
                    sz,
                    &[("24", 24.0), ("36", 36.0), ("48", 48.0)],
                ))
            },
        )
        .into_element(),
    )
}

fn color_swatch_picker_slot(demo: &str) -> Option<AnyElement> {
    if demo != "color-swatch-picker-basic" {
        return None;
    }
    let v = signal("#0485f7".to_string());
    Some(
        preview_section(
            "",
            r##"hero::color_swatch_picker().colors("#0485f7,#7c3aed,#10b981,#f59e0b,#e11d48")"##,
            r#"<ColorSwatchPicker />"#,
            move || {
                hero::color_swatch_picker()
                    .colors("#0485f7,#7c3aed,#10b981,#f59e0b,#e11d48")
                    .value(move || v.get())
                    .on_change(move |ev: &StringChangeEvent| {
                        let StringChangeEvent::Change { value } = ev;
                        v.set(value.to_string());
                    })
            },
        )
        .into_element(),
    )
}

fn alert_slot(demo: &str) -> Option<AnyElement> {
    if demo != "alert-basic" {
        return None;
    }
    Some(
        preview_section(
            "",
            r#"hero::alert("Information").description("Updates are available.").status(AlertStatus::Accent)"#,
            r#"<Alert status="accent"><Alert.Title>Information</Alert.Title></Alert>"#,
            || {
                view()
                    .flex_col()
                    .gap_3()
                    .w(Length::Definite(DefiniteLength::Fraction(Percentage(1.0))))
                    .child(hero::alert(move || tr("Information", "提示")).description(move || tr("New release v3.2.9 tokens are active.", "HeroUI v3.2.9 令牌已生效。")).status(AlertStatus::Accent))
                    .child(hero::alert(move || tr("Success", "成功")).description(move || tr("All unit tests passed.", "所有单元测试已通过。")).status(AlertStatus::Success))
                    .child(hero::alert(move || tr("Warning", "警告")).description(move || tr("Approaching rate limit.", "即将达到速率限制。")).status(AlertStatus::Warning))
                    .child(hero::alert(move || tr("Danger", "危险")).description(move || tr("Unable to save changes.", "无法保存更改。")).status(AlertStatus::Danger))
            },
        )
        .into_element(),
    )
}

fn meter_slot(demo: &str) -> Option<AnyElement> {
    if demo != "meter-basic" {
        return None;
    }
    let v = signal(64.0_f32);
    Some(
        preview_section_with_controls(
            "",
            move || format!("hero::meter().label(\"Storage\").value({:.0})", v.get()),
            move || format!("<Meter label=\"Storage\" value={{{:.0}}} />", v.get()),
            move || (v.get() - 64.0).abs() > 0.5,
            move || v.set(64.0),
            move || {
                view().w(px(320.0)).child(
                    hero::meter()
                        .label(move || tr("Storage used", "已用存储"))
                        .value(move || v.get()),
                )
            },
            move || {
                view().flex_col().gap_4().child(
                    hero::slider()
                        .label("value")
                        .value(move || v.get())
                        .min(0.0)
                        .max(100.0)
                        .on_change(move |ev: &ValueNumberEvent| {
                            let ValueNumberEvent::Change { value } = ev;
                            v.set(*value);
                        }),
                )
            },
        )
        .into_element(),
    )
}

fn progress_bar_slot(demo: &str) -> Option<AnyElement> {
    if demo != "progress-bar-basic" {
        return None;
    }
    let ind = signal(false);
    Some(
        preview_section_with_controls(
            "",
            move || {
                format!(
                    "hero::progress_bar().label(\"Downloading\").value(45.0).indeterminate({})",
                    ind.get()
                )
            },
            move || {
                format!(
                    "<ProgressBar label=\"Downloading\" value={{45}} isIndeterminate={{{}}} />",
                    ind.get()
                )
            },
            move || ind.get(),
            move || ind.set(false),
            move || {
                view().w(px(320.0)).child(
                    hero::progress_bar()
                        .label(move || tr("Downloading", "下载中"))
                        .value(45.0)
                        .indeterminate(move || ind.get()),
                )
            },
            move || {
                view()
                    .flex_col()
                    .gap_4()
                    .child(control_switch("isIndeterminate", ind))
            },
        )
        .into_element(),
    )
}

fn progress_circle_slot(demo: &str) -> Option<AnyElement> {
    if demo != "progress-circle-basic" {
        return None;
    }
    let ind = signal(false);
    Some(
        preview_section_with_controls(
            "",
            move || {
                format!(
                    "hero::progress_circle().value(68.0).indeterminate({})",
                    ind.get()
                )
            },
            move || {
                format!(
                    "<ProgressCircle value={{68}} isIndeterminate={{{}}} />",
                    ind.get()
                )
            },
            move || ind.get(),
            move || ind.set(false),
            move || {
                hero::progress_circle()
                    .value(68.0)
                    .size(HeroSize::Lg)
                    .show_value(move || !ind.get())
                    .indeterminate(move || ind.get())
            },
            move || {
                view()
                    .flex_col()
                    .gap_4()
                    .child(control_switch("isIndeterminate", ind))
            },
        )
        .into_element(),
    )
}

fn spinner_slot(demo: &str) -> Option<AnyElement> {
    if demo != "spinner-basic" {
        return None;
    }
    let sz = signal(HeroSize::Md);
    Some(
        preview_section_with_controls(
            "",
            move || format!("hero::spinner().size(HeroSize::{:?})", sz.get()),
            move || "<Spinner />".to_string(),
            move || sz.get() != HeroSize::Md,
            move || sz.set(HeroSize::Md),
            move || hero::spinner().size(move || sz.get()),
            move || {
                view().flex_col().gap_4().child(control_segmented(
                    "size",
                    sz,
                    &[
                        ("sm", HeroSize::Sm),
                        ("md", HeroSize::Md),
                        ("lg", HeroSize::Lg),
                    ],
                ))
            },
        )
        .into_element(),
    )
}

fn card_slot(demo: &str) -> Option<AnyElement> {
    if demo != "card-default" {
        return None;
    }
    Some(
        preview_section(
            "",
            r#"hero::card().child(hero::card_header()...).child(hero::card_content()...)"#,
            r#"<Card><Card.Header>...</Card.Header><Card.Content>...</Card.Content></Card>"#,
            || {
                view().w(px(360.0)).child(
                    hero::card()
                        .variant(CardVariant::Default)
                        .child(
                            hero::card_header()
                                .child(hero::card_title(move || tr("Default Card", "默认卡片")))
                                .child(hero::card_description(move || {
                                    tr("Semantic surface with border.", "带边框的语义表面容器。")
                                })),
                        )
                        .child(hero::card_footer().child(
                            hero::button(move || tr("Confirm", "确认")).size(ButtonSize::Sm),
                        )),
                )
            },
        )
        .into_element(),
    )
}

fn separator_slot(demo: &str) -> Option<AnyElement> {
    if demo != "separator-basic" {
        return None;
    }
    Some(
        preview_section(
            "",
            r#"hero::separator().variant(SeparatorVariant::Default)"#,
            r#"<Separator />"#,
            || {
                view()
                    .flex_col()
                    .gap_3()
                    .w(px(340.0))
                    .child(hero::separator().variant(SeparatorVariant::Default))
                    .child(hero::separator().variant(SeparatorVariant::Secondary))
            },
        )
        .into_element(),
    )
}

fn surface_slot(demo: &str) -> Option<AnyElement> {
    if demo != "surface-basic" {
        return None;
    }
    Some(
        preview_section(
            "",
            r#"hero::surface().variant(SurfaceVariant::Default)"#,
            r#"<Surface variant="default">...</Surface>"#,
            || {
                view()
                    .flex_col()
                    .gap_3()
                    .w(px(340.0))
                    .child(
                        hero::surface()
                            .variant(SurfaceVariant::Default)
                            .child(text("Surface Default")),
                    )
                    .child(
                        hero::surface()
                            .variant(SurfaceVariant::Secondary)
                            .child(text("Surface Secondary")),
                    )
                    .child(
                        hero::surface()
                            .variant(SurfaceVariant::Tertiary)
                            .child(text("Surface Tertiary")),
                    )
            },
        )
        .into_element(),
    )
}

fn toolbar_slot(demo: &str) -> Option<AnyElement> {
    if demo != "toolbar-basic" {
        return None;
    }
    Some(
        preview_section(
            "",
            r#"hero::toolbar().child(hero::button("Cut"))..."#,
            r#"<Toolbar><Button>Cut</Button><Button>Copy</Button></Toolbar>"#,
            || {
                hero::toolbar()
                    .child(
                        hero::button(move || tr("Cut", "剪切"))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm),
                    )
                    .child(
                        hero::button(move || tr("Copy", "复制"))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm),
                    )
                    .child(hero::separator().orientation(SeparatorOrientation::Vertical))
                    .child(
                        hero::button(move || tr("Paste", "粘贴"))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm),
                    )
            },
        )
        .into_element(),
    )
}

fn scroll_shadow_slot(demo: &str) -> Option<AnyElement> {
    if demo != "scroll-shadow-default" {
        return None;
    }
    Some(
        preview_section(
            "",
            r#"hero::scroll_shadow().max_height(140.0).child(...)"#,
            r#"<ScrollShadow className="h-[140px]">...</ScrollShadow>"#,
            || {
                let mut rows = view().flex_col().gap_2().p_3();
                for i in 1..=10 {
                    rows = rows.child(text(format!("Scrollable item #{i}")).text_size(px(13.5)));
                }
                view()
                    .w(px(320.0))
                    .child(hero::scroll_shadow().max_height(140.0).child(rows))
            },
        )
        .into_element(),
    )
}

fn avatar_slot(demo: &str) -> Option<AnyElement> {
    if demo != "avatar-basic" {
        return None;
    }
    Some(
        preview_section(
            "",
            r#"hero::avatar("Ada Lovelace").color(HeroColor::Accent)"#,
            r#"<Avatar name="Ada Lovelace" />"#,
            || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(hero::avatar("Ada Lovelace").size(HeroSize::Sm))
                    .child(hero::avatar("Grace Hopper").color(HeroColor::Accent))
                    .child(
                        hero::avatar("Linus Torvalds")
                            .size(HeroSize::Lg)
                            .color(HeroColor::Success),
                    )
            },
        )
        .into_element(),
    )
}

fn avatar_group_slot(demo: &str) -> Option<AnyElement> {
    if demo != "avatar-group-basic" {
        return None;
    }
    Some(
        preview_section(
            "",
            r#"hero::avatar_group().max_count(3).total(6)..."#,
            r#"<AvatarGroup><Avatar />...</AvatarGroup>"#,
            || {
                hero::avatar_group()
                    .max_count(3)
                    .total(6)
                    .child(hero::avatar("AL").color(HeroColor::Accent))
                    .child(hero::avatar("GH").color(HeroColor::Success))
                    .child(hero::avatar("LT").color(HeroColor::Warning))
            },
        )
        .into_element(),
    )
}

fn badge_slot(demo: &str) -> Option<AnyElement> {
    if demo != "badge-basic" {
        return None;
    }
    Some(
        preview_section(
            "",
            r#"hero::badge_anchor().child(hero::avatar("JD")).child(hero::badge("3").color(HeroColor::Danger))"#,
            r#"<Badge.Anchor><Avatar /><Badge>3</Badge></Badge.Anchor>"#,
            || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_5()
                    .child(hero::badge("New").color(HeroColor::Accent).variant(BadgeVariant::Soft))
                    .child(hero::badge_anchor().child(hero::avatar("JD")).child(hero::badge("3").color(HeroColor::Danger).placement(BadgePlacement::TopRight)))
            },
        )
        .into_element(),
    )
}

fn chip_slot(demo: &str) -> Option<AnyElement> {
    if demo != "chip-basic" {
        return None;
    }
    Some(
        preview_section(
            "",
            r#"hero::chip("Accent").color(ChipColor::Accent).variant(ChipVariant::Soft)"#,
            r#"<Chip color="accent" variant="soft">Accent</Chip>"#,
            || {
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap_2()
                    .child(hero::chip("Default").variant(ChipVariant::Soft))
                    .child(
                        hero::chip("Accent")
                            .color(ChipColor::Accent)
                            .variant(ChipVariant::Soft),
                    )
                    .child(
                        hero::chip("Success")
                            .color(ChipColor::Success)
                            .variant(ChipVariant::Soft),
                    )
                    .child(
                        hero::chip("Warning")
                            .color(ChipColor::Warning)
                            .variant(ChipVariant::Soft),
                    )
                    .child(
                        hero::chip("Danger")
                            .color(ChipColor::Danger)
                            .variant(ChipVariant::Soft),
                    )
            },
        )
        .into_element(),
    )
}

fn kbd_slot(demo: &str) -> Option<AnyElement> {
    if demo != "kbd-basic" {
        return None;
    }
    Some(
        preview_section("", r#"hero::kbd("⌘ K")"#, r#"<Kbd>⌘ K</Kbd>"#, || {
            view()
                .flex_row()
                .gap_3()
                .child(hero::kbd("⌘ K"))
                .child(hero::kbd("⇧ ⌘ P"))
                .child(hero::kbd("Enter"))
        })
        .into_element(),
    )
}

fn typography_slot(demo: &str) -> Option<AnyElement> {
    if demo != "typography-default" {
        return None;
    }
    Some(
        preview_section(
            "",
            r#"hero::typography("Display").variant(TextVariant::Display)"#,
            r#"<Typography>Body text</Typography>"#,
            || {
                view()
                    .flex_col()
                    .gap_2()
                    .child(hero::typography("Display").variant(TextVariant::Display))
                    .child(hero::typography("Title").variant(TextVariant::Title))
                    .child(hero::typography("Body text").variant(TextVariant::Body))
                    .child(hero::typography("let x = 42;").variant(TextVariant::Code))
            },
        )
        .into_element(),
    )
}

fn accordion_slot(demo: &str) -> Option<AnyElement> {
    if demo != "accordion-basic" {
        return None;
    }
    let e1 = signal(true);
    let e2 = signal(false);
    Some(
        preview_section(
            "",
            r#"hero::accordion().child(hero::accordion_item("Overview")...)"#,
            r#"<Accordion><Accordion.Item>...</Accordion.Item></Accordion>"#,
            move || {
                view().w(px(380.0)).child(
                    hero::accordion()
                        .child(
                            hero::accordion_item(move || {
                                tr("What is heroui-nsh?", "什么是 heroui-nsh？")
                            })
                            .expanded(move || e1.get())
                            .on_change(move |ev: &ExpandedEvent| {
                                let ExpandedEvent::Change { expanded } = ev;
                                e1.set(*expanded);
                            })
                            .child(
                                text(move || {
                                    tr(
                                        "A zero-bloat 1:1 Rust + TSX port of HeroUI v3.",
                                        "零冗余依赖的 HeroUI v3 Rust + TSX 双端 1:1 复刻。",
                                    )
                                })
                                .text_size(px(13.0)),
                            ),
                        )
                        .child(
                            hero::accordion_item(move || {
                                tr("Does it support Dark Mode?", "支持暗色模式吗？")
                            })
                            .expanded(move || e2.get())
                            .on_change(move |ev: &ExpandedEvent| {
                                let ExpandedEvent::Change { expanded } = ev;
                                e2.set(*expanded);
                            })
                            .child(
                                text(move || {
                                    tr(
                                        "Yes, including real-time System preference sync.",
                                        "支持，且默认实时跟随系统浅深色。",
                                    )
                                })
                                .text_size(px(13.0)),
                            ),
                        ),
                )
            },
        )
        .into_element(),
    )
}

fn breadcrumbs_slot(demo: &str) -> Option<AnyElement> {
    if demo != "breadcrumbs-basic" {
        return None;
    }
    Some(
        preview_section(
            "",
            r#"hero::breadcrumbs().child(hero::breadcrumb_item("Home"))..."#,
            r#"<Breadcrumbs><Breadcrumbs.Item>Home</Breadcrumbs.Item></Breadcrumbs>"#,
            || {
                hero::breadcrumbs()
                    .child(hero::breadcrumb_item("Home"))
                    .child(hero::breadcrumb_item("Components"))
                    .child(hero::breadcrumb_item("Breadcrumbs").current(true))
            },
        )
        .into_element(),
    )
}

fn disclosure_slot(demo: &str) -> Option<AnyElement> {
    if demo != "disclosure-basic" {
        return None;
    }
    let open = signal(true);
    Some(
        preview_section(
            "",
            r#"hero::disclosure("Details").expanded(move || open.get())"#,
            r#"<Disclosure><Disclosure.Heading>Details</Disclosure.Heading></Disclosure>"#,
            move || {
                view().w(px(360.0)).child(
                    hero::disclosure(move || tr("More details", "更多详情"))
                        .expanded(move || open.get())
                        .on_change(move |ev: &ExpandedEvent| {
                            let ExpandedEvent::Change { expanded } = ev;
                            open.set(*expanded);
                        })
                        .child(
                            text(move || {
                                tr(
                                    "Expandable content with smooth reveal animation.",
                                    "带平滑展开动画的折叠内容。",
                                )
                            })
                            .text_size(px(13.0)),
                        ),
                )
            },
        )
        .into_element(),
    )
}

fn disclosure_group_slot(demo: &str) -> Option<AnyElement> {
    if demo != "disclosure-group-basic" {
        return None;
    }
    let a = signal(true);
    let b = signal(false);
    Some(
        preview_section(
            "",
            r#"hero::disclosure_group().child(hero::disclosure("Tokens")...)"#,
            r#"<DisclosureGroup><Disclosure />...</DisclosureGroup>"#,
            move || {
                view().w(px(360.0)).child(
                    hero::disclosure_group()
                        .child(
                            hero::disclosure("Tokens")
                                .expanded(move || a.get())
                                .on_change(move |ev: &ExpandedEvent| {
                                    let ExpandedEvent::Change { expanded } = ev;
                                    a.set(*expanded);
                                })
                                .child(
                                    text("Semantic colors from @heroui/styles 3.2.9.")
                                        .text_size(px(13.0)),
                                ),
                        )
                        .child(
                            hero::disclosure("Motion")
                                .expanded(move || b.get())
                                .on_change(move |ev: &ExpandedEvent| {
                                    let ExpandedEvent::Change { expanded } = ev;
                                    b.set(*expanded);
                                })
                                .child(
                                    text("Official cubic-bezier curves honoring reduce_motion.")
                                        .text_size(px(13.0)),
                                ),
                        ),
                )
            },
        )
        .into_element(),
    )
}

fn link_slot(demo: &str) -> Option<AnyElement> {
    if demo != "link-basic" {
        return None;
    }
    Some(
        preview_section(
            "",
            r#"hero::link("heroui-nsh").href("https://github.com/lxhtt/heroui-nsh")"#,
            r#"<Link href="https://github.com/lxhtt/heroui-nsh">heroui-nsh</Link>"#,
            || {
                view()
                    .flex_row()
                    .gap_4()
                    .child(hero::link("heroui-nsh").href("https://github.com/lxhtt/heroui-nsh"))
                    .child(
                        hero::link("Always")
                            .underline(LinkUnderline::Always)
                            .href("https://github.com/lxhtt/heroui-nsh"),
                    )
            },
        )
        .into_element(),
    )
}

fn pagination_slot(demo: &str) -> Option<AnyElement> {
    if demo != "pagination-basic" {
        return None;
    }
    let page = signal(2_u32);
    Some(
        preview_section(
            "",
            r#"hero::pagination().page(move || page.get()).total(8)"#,
            r#"<Pagination total={8} page={page} onChange={setPage} />"#,
            move || {
                hero::pagination()
                    .page(move || page.get())
                    .total(8)
                    .on_change(move |ev: &PageChangeEvent| {
                        let PageChangeEvent::Change { page: p } = ev;
                        page.set(*p);
                    })
            },
        )
        .into_element(),
    )
}

fn tabs_slot(demo: &str) -> Option<AnyElement> {
    if demo != "tabs-basic" {
        return None;
    }
    let active = signal("overview".to_string());
    Some(
        preview_section(
            "",
            r#"hero::tabs().child(hero::tab("Overview")...)..."#,
            r#"<Tabs><Tabs.List><Tabs.Tab id="overview">Overview</Tabs.Tab></Tabs.List></Tabs>"#,
            move || {
                view()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .child(
                        hero::tabs()
                            .child(
                                hero::tab("Overview")
                                    .selected(move || active.get() == "overview")
                                    .on_press(move || active.set("overview".to_string())),
                            )
                            .child(
                                hero::tab("Tokens")
                                    .selected(move || active.get() == "tokens")
                                    .on_press(move || active.set("tokens".to_string())),
                            )
                            .child(
                                hero::tab("Motion")
                                    .selected(move || active.get() == "motion")
                                    .on_press(move || active.set("motion".to_string())),
                            ),
                    )
                    .child(
                        text(move || format!("{}: {}", tr("Active tab", "当前标签"), active.get()))
                            .text_size(px(12.0))
                            .text_color(move || active_theme().muted),
                    )
            },
        )
        .into_element(),
    )
}
