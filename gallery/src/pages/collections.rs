//! Collections & Pickers category demos (7 groups: Dropdown, ListBox, TagGroup, Autocomplete, ComboBox, Select, Table).

use hero::{FilterPickerEvent, PickerEvent, active_theme};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::preview_section;

pub fn dropdown() -> impl IntoElement {
    let open = signal(false);
    let last = signal("None".to_string());
    preview_section(
        "Action Menu",
        r#"hero::dropdown()
    .open(move || open.get())
    .trigger_label("Actions")
    .child(hero::list_box_item("Edit").on_press(...))"#,
        r#"<Dropdown open={open()} triggerLabel="Actions">
  <ListBoxItem label="Edit" />
  <ListBoxItem label="Duplicate" />
</Dropdown>"#,
        move || {
            view()
                .flex_row()
                .items_start()
                .gap_3()
                .child(
                    hero::dropdown()
                        .open(move || open.get())
                        .trigger_label("Actions")
                        .on_toggle(move || open.update(|o| *o = !*o))
                        .child(hero::list_box_item("Edit").on_press(move || {
                            last.set("Edit".to_string());
                            open.set(false);
                        }))
                        .child(hero::list_box_item("Duplicate").on_press(move || {
                            last.set("Duplicate".to_string());
                            open.set(false);
                        }))
                        .child(hero::list_box_item("Archive").on_press(move || {
                            last.set("Archive".to_string());
                            open.set(false);
                        })),
                )
                .child(
                    text(move || format!("Selected: {}", last.get()))
                        .text_size(px(12.5))
                        .text_color(move || active_theme().muted),
                )
        },
    )
}

pub fn list_box() -> impl IntoElement {
    let sel = signal("overview".to_string());
    preview_section(
        "Sections & Items",
        r#"hero::list_box()
    .child(hero::list_box_section("Workspace")
        .child(hero::list_box_item("Overview").selected(true))
        .child(hero::list_box_item("Analytics")))"#,
        r#"<ListBox>
  <ListBoxSection title="Workspace">
    <ListBoxItem label="Overview" selected />
    <ListBoxItem label="Analytics" />
  </ListBoxSection>
</ListBox>"#,
        move || {
            view().w(px(260.0)).child(
                hero::list_box().child(
                    hero::list_box_section("Workspace")
                        .child(
                            hero::list_box_item("Overview")
                                .selected(move || sel.get() == "overview")
                                .on_press(move || sel.set("overview".to_string())),
                        )
                        .child(
                            hero::list_box_item("Analytics")
                                .selected(move || sel.get() == "analytics")
                                .on_press(move || sel.set("analytics".to_string())),
                        )
                        .child(
                            hero::list_box_item("Settings")
                                .selected(move || sel.get() == "settings")
                                .on_press(move || sel.set("settings".to_string())),
                        ),
                ),
            )
        },
    )
}

pub fn tag_group() -> impl IntoElement {
    let tags = signal(vec!["Rust", "TypeScript", "HeroUI", "Native Shell"]);
    let chosen = signal("Rust".to_string());
    preview_section(
        "Removable Tags",
        r#"hero::tag_group()
    .child(hero::tag("Rust").selected(true).removable(true).on_remove(...))"#,
        r#"<TagGroup>
  <Tag label="Rust" selected removable onRemove={() => remove("Rust")} />
</TagGroup>"#,
        move || {
            view()
                .flex_col()
                .items_center()
                .gap_3()
                .child(dynamic(move || {
                    let cur = tags.get();
                    if cur.is_empty() {
                        return hero::button("Reset Tags")
                            .size(hero::ButtonSize::Sm)
                            .variant(hero::ButtonVariant::Secondary)
                            .on_press(move || {
                                tags.set(vec!["Rust", "TypeScript", "HeroUI", "Native Shell"]);
                            })
                            .into_element();
                    }
                    let mut group = hero::tag_group();
                    for item in cur {
                        let key = item.to_string();
                        let sel_key = key.clone();
                        let rem_key = item;
                        group = group.child(
                            hero::tag(item)
                                .selected(move || chosen.get() == sel_key)
                                .removable(true)
                                .on_press(move || chosen.set(key.clone()))
                                .on_remove(move || {
                                    tags.update(|list| list.retain(|&x| x != rem_key));
                                }),
                        );
                    }
                    group.into_element()
                }))
        },
    )
}

pub fn autocomplete() -> impl IntoElement {
    let query = signal(String::new());
    preview_section(
        "Filter Suggestions",
        r#"hero::autocomplete()
    .placeholder("Search framework...")
    .query(move || query.get())
    .options("Native Shell,React,Solid,Vue,Svelte")"#,
        r#"<Autocomplete placeholder="Search framework..." options="Native Shell,React,Solid,Vue,Svelte" />"#,
        move || {
            view().w(px(300.0)).child(
                hero::autocomplete()
                    .placeholder("Search framework...")
                    .query(move || query.get())
                    .options("Native Shell,React,Solid,Vue,Svelte")
                    .on_query_change(move |ev: &FilterPickerEvent| {
                        if let FilterPickerEvent::QueryChange { query: q } = ev {
                            query.set(q.to_string());
                        }
                    })
                    .on_select(move |ev: &FilterPickerEvent| {
                        if let FilterPickerEvent::Select { value } = ev {
                            query.set(value.to_string());
                        }
                    }),
            )
        },
    )
}

pub fn combo_box() -> impl IntoElement {
    let query = signal(String::new());
    preview_section(
        "Search & Select",
        r#"hero::combo_box()
    .label("Region")
    .options("US East,US West,EU Central,AP Northeast")"#,
        r#"<ComboBox label="Region" options="US East,US West,EU Central,AP Northeast" />"#,
        move || {
            view().w(px(300.0)).child(
                hero::combo_box()
                    .label("Region")
                    .placeholder("Select a region")
                    .query(move || query.get())
                    .options("US East,US West,EU Central,AP Northeast")
                    .on_query_change(move |ev: &FilterPickerEvent| {
                        if let FilterPickerEvent::QueryChange { query: q } = ev {
                            query.set(q.to_string());
                        }
                    })
                    .on_select(move |ev: &FilterPickerEvent| {
                        if let FilterPickerEvent::Select { value } = ev {
                            query.set(value.to_string());
                        }
                    }),
            )
        },
    )
}

pub fn select() -> impl IntoElement {
    let value = signal("HeroUI v3".to_string());
    let open = signal(false);
    preview_section(
        "Single Select",
        r#"hero::select()
    .label("Theme")
    .value(move || value.get())
    .options("HeroUI v3,Default Light,Default Dark")"#,
        r#"<Select label="Theme" value={value()} options="HeroUI v3,Default Light,Default Dark" />"#,
        move || {
            view().w(px(280.0)).child(
                hero::select()
                    .label("Theme")
                    .value(move || value.get())
                    .open(move || open.get())
                    .options("HeroUI v3,Default Light,Default Dark")
                    .on_toggle(move || open.update(|o| *o = !*o))
                    .on_select(move |ev: &PickerEvent| {
                        if let PickerEvent::Select { value: v } = ev {
                            value.set(v.to_string());
                            open.set(false);
                        }
                    }),
            )
        },
    )
}

pub fn table() -> impl IntoElement {
    preview_section(
        "Data Table",
        r#"hero::table()
    .child(hero::table_row().header(true)
        .child(hero::table_cell("Component"))
        .child(hero::table_cell("Category"))
        .child(hero::table_cell("Status")))"#,
        r#"<Table>
  <TableRow header>
    <TableCell text="Component" />
    <TableCell text="Category" />
    <TableCell text="Status" />
  </TableRow>
</Table>"#,
        || {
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
                        .child(hero::table_cell("Ready")),
                )
                .child(
                    hero::table_row()
                        .child(hero::table_cell("Calendar"))
                        .child(hero::table_cell("Date and Time"))
                        .child(hero::table_cell("Ready")),
                )
                .child(
                    hero::table_row()
                        .child(hero::table_cell("ColorPicker"))
                        .child(hero::table_cell("Colors"))
                        .child(hero::table_cell("Ready")),
                )
        },
    )
}
