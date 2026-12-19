//! Collections & Pickers category demos (7 groups: Dropdown, ListBox, TagGroup, Autocomplete, ComboBox, Select, Table).

use hero::{
    ButtonSize, ButtonVariant, ChipColor, ChipSize, ChipVariant, FilterPickerEvent, PickerEvent,
    active_theme,
};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::preview_section;

pub fn dropdown() -> impl IntoElement {
    let open = signal(false);
    let sec_open = signal(false);
    let last = signal("None".to_string());
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Action Menu",
            r#"hero::dropdown()
    .open(move || open.get())
    .trigger_label("Actions")
    .child(hero::list_box_item("Edit").on_press(...))"#,
            r#"<Dropdown>
  <Button>Actions</Button>
  <Dropdown.Menu>
    <Dropdown.Item id="edit">Edit</Dropdown.Item>
    <Dropdown.Item id="duplicate">Duplicate</Dropdown.Item>
    <Dropdown.Item id="archive">Archive</Dropdown.Item>
  </Dropdown.Menu>
</Dropdown>"#,
            move || {
                view()
                    .flex_row()
                    .items_center()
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
        ))
        .child(preview_section(
            "Sections & Items",
            r#"hero::dropdown().trigger_label("File Menu")
    .child(hero::list_box_section("File")
        .child(hero::list_box_item("New file").description("Create a blank file")))
    .child(hero::list_box_section("Danger Zone")
        .child(hero::list_box_item("Delete").disabled(true)))"#,
            r#"<Dropdown.Menu>
  <Dropdown.Section title="File">
    <Dropdown.Item description="Create a blank file">New file</Dropdown.Item>
  </Dropdown.Section>
  <Dropdown.Section title="Danger Zone">
    <Dropdown.Item isDisabled>Delete</Dropdown.Item>
  </Dropdown.Section>
</Dropdown.Menu>"#,
            move || {
                hero::dropdown()
                    .open(move || sec_open.get())
                    .trigger_label("File Menu")
                    .on_toggle(move || sec_open.update(|o| *o = !*o))
                    .child(
                        hero::list_box_section("File")
                            .child(
                                hero::list_box_item("New file")
                                    .description("Create a blank file")
                                    .on_press(move || {
                                        last.set("New file".to_string());
                                        sec_open.set(false);
                                    }),
                            )
                            .child(
                                hero::list_box_item("Open recent")
                                    .description("Browse recently edited")
                                    .on_press(move || {
                                        last.set("Open recent".to_string());
                                        sec_open.set(false);
                                    }),
                            ),
                    )
                    .child(
                        hero::list_box_section("Danger Zone").child(
                            hero::list_box_item("Delete file")
                                .description("Requires admin role")
                                .disabled(true),
                        ),
                    )
            },
        ))
}

pub fn list_box() -> impl IntoElement {
    let sel = signal("overview".to_string());
    let multi = signal(0b001_u8);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Sections & Items",
            r#"hero::list_box()
    .child(hero::list_box_section("Workspace")
        .child(hero::list_box_item("Overview").selected(true))
        .child(hero::list_box_item("Analytics")))"#,
            r#"<ListBox>
  <ListBox.Section title="Workspace">
    <ListBox.Item id="overview">Overview</ListBox.Item>
    <ListBox.Item id="analytics">Analytics</ListBox.Item>
  </ListBox.Section>
</ListBox>"#,
            move || {
                view().w(px(280.0)).child(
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
        ))
        .child(preview_section(
            "With Description",
            r#"hero::list_box()
    .child(hero::list_box_item("New file").description("Create a blank document"))
    .child(hero::list_box_item("Archive").disabled(true))"#,
            r#"<ListBox selectionMode="multiple">
  <ListBox.Item description="Create a blank document">New file</ListBox.Item>
  <ListBox.Item description="Copy link to share">Share</ListBox.Item>
  <ListBox.Item isDisabled>Archive</ListBox.Item>
</ListBox>"#,
            move || {
                view().w(px(300.0)).child(
                    hero::list_box()
                        .child(
                            hero::list_box_item("New file")
                                .description("Create a blank document")
                                .selected(move || multi.get() & 1 != 0)
                                .on_press(move || multi.update(|m| *m ^= 1)),
                        )
                        .child(
                            hero::list_box_item("Share")
                                .description("Copy link to collaborate")
                                .selected(move || multi.get() & 2 != 0)
                                .on_press(move || multi.update(|m| *m ^= 2)),
                        )
                        .child(
                            hero::list_box_item("Download")
                                .description("Export as archive")
                                .selected(move || multi.get() & 4 != 0)
                                .on_press(move || multi.update(|m| *m ^= 4)),
                        )
                        .child(
                            hero::list_box_item("Archive")
                                .description("Disabled item")
                                .disabled(true),
                        ),
                )
            },
        ))
}

pub fn tag_group() -> impl IntoElement {
    let tags = signal(vec!["Rust", "TypeScript", "HeroUI", "Native Shell"]);
    let chosen = signal("Rust".to_string());
    let sel_multi = signal(0b0101_u8);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Removable Tags",
            r#"hero::tag_group()
    .child(hero::tag("Rust").selected(true).removable(true).on_remove(...))"#,
            r#"<TagGroup onRemove={handleRemove}>
  <Tag id="rust">Rust</Tag>
  <Tag id="ts">TypeScript</Tag>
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
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Secondary)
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
        ))
        .child(preview_section(
            "Selection Mode",
            r#"hero::tag_group()
    .child(hero::tag("News").selected(move || sel.get() & 1 != 0).on_press(...))"#,
            r#"<TagGroup selectionMode="multiple">
  <Tag id="news">News</Tag>
  <Tag id="travel">Travel</Tag>
  <Tag id="gaming">Gaming</Tag>
  <Tag id="music">Music</Tag>
</TagGroup>"#,
            move || {
                hero::tag_group()
                    .child(
                        hero::tag("News")
                            .selected(move || sel_multi.get() & 1 != 0)
                            .on_press(move || sel_multi.update(|m| *m ^= 1)),
                    )
                    .child(
                        hero::tag("Travel")
                            .selected(move || sel_multi.get() & 2 != 0)
                            .on_press(move || sel_multi.update(|m| *m ^= 2)),
                    )
                    .child(
                        hero::tag("Gaming")
                            .selected(move || sel_multi.get() & 4 != 0)
                            .on_press(move || sel_multi.update(|m| *m ^= 4)),
                    )
                    .child(
                        hero::tag("Music")
                            .selected(move || sel_multi.get() & 8 != 0)
                            .on_press(move || sel_multi.update(|m| *m ^= 8)),
                    )
            },
        ))
}

pub fn autocomplete() -> impl IntoElement {
    let query = signal(String::new());
    let picked = signal("None".to_string());
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Filter Suggestions",
            r#"hero::autocomplete()
    .placeholder("Search framework...")
    .query(move || query.get())
    .options("Native Shell,React,Solid,Vue,Svelte")"#,
            r#"<Autocomplete placeholder="Search framework..." options="Native Shell,React,Solid,Vue,Svelte" />"#,
            move || {
                view()
                    .flex_col()
                    .gap_2()
                    .w(px(300.0))
                    .child(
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
                                    picked.set(value.to_string());
                                }
                            }),
                    )
                    .child(
                        text(move || format!("Selected: {}", picked.get()))
                            .text_size(px(12.0))
                            .text_color(move || active_theme().muted),
                    )
            },
        ))
        .child(preview_section(
            "With Description",
            r#"hero::autocomplete()
    .placeholder("Pick country...")
    .options("United States,Canada,Germany,Japan,China")"#,
            r#"<Autocomplete fullWidth>
  <Label>Country</Label>
  <Description>Start typing to filter results.</Description>
</Autocomplete>"#,
            || {
                let q = signal(String::new());
                view()
                    .flex_col()
                    .gap_2()
                    .w(px(300.0))
                    .child(hero::label(move || crate::i18n::tr("Country", "国家 / 地区")))
                    .child(
                        hero::autocomplete()
                            .placeholder(move || {
                                crate::i18n::tr("Pick a country...", "搜索国家或地区...")
                            })
                            .query(move || q.get())
                            .options("United States,Canada,Germany,Japan,China")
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
                    .child(hero::description(move || {
                        crate::i18n::tr(
                            "Start typing to filter suggestions.",
                            "输入关键词即可筛选建议列表。",
                        )
                    }))
            },
        ))
}

pub fn combo_box() -> impl IntoElement {
    let query = signal(String::new());
    let region = signal("US East".to_string());
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Search & Select",
            r#"hero::combo_box()
    .label("Region")
    .options("US East,US West,EU Central,AP Northeast")"#,
            r#"<ComboBox label="Region" options="US East,US West,EU Central,AP Northeast" />"#,
            move || {
                view()
                    .flex_col()
                    .gap_2()
                    .w(px(300.0))
                    .child(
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
                                    region.set(value.to_string());
                                }
                            }),
                    )
                    .child(
                        text(move || format!("Region: {}", region.get()))
                            .text_size(px(12.0))
                            .text_color(move || active_theme().muted),
                    )
            },
        ))
        .child(preview_section(
            "With Description",
            r#"hero::combo_box()
    .label("Timezone")
    .options("UTC,America/New_York,Europe/London,Asia/Shanghai,Asia/Tokyo")"#,
            r#"<ComboBox>
  <Label>Timezone</Label>
  <Description>Used for scheduled notifications.</Description>
</ComboBox>"#,
            || {
                let tz_q = signal(String::new());
                view()
                    .flex_col()
                    .gap_2()
                    .w(px(300.0))
                    .child(
                        hero::combo_box()
                            .label(move || crate::i18n::tr("Timezone", "时区"))
                            .placeholder(move || crate::i18n::tr("Select timezone", "选择时区"))
                            .query(move || tz_q.get())
                            .options("UTC,America/New_York,Europe/London,Asia/Shanghai,Asia/Tokyo")
                            .on_query_change(move |ev: &FilterPickerEvent| {
                                if let FilterPickerEvent::QueryChange { query } = ev {
                                    tz_q.set(query.to_string());
                                }
                            })
                            .on_select(move |ev: &FilterPickerEvent| {
                                if let FilterPickerEvent::Select { value } = ev {
                                    tz_q.set(value.to_string());
                                }
                            }),
                    )
                    .child(hero::description(move || {
                        crate::i18n::tr(
                            "Used for scheduled reminders.",
                            "用于定时提醒与通知时间显示。",
                        )
                    }))
            },
        ))
}

pub fn select() -> impl IntoElement {
    let value = signal("HeroUI v3".to_string());
    let open = signal(false);
    let role = signal("Maintainer".to_string());
    let role_open = signal(false);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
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
        ))
        .child(preview_section(
            "Controlled",
            r#"hero::select().label("Role").value(move || role.get()).options("Admin,Maintainer,Viewer")"#,
            r#"<Select selectedKey={role} onSelectionChange={setRole} />"#,
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .w(px(280.0))
                    .child(
                        hero::select()
                            .label("Role")
                            .value(move || role.get())
                            .open(move || role_open.get())
                            .options("Admin,Maintainer,Viewer")
                            .on_toggle(move || role_open.update(|o| *o = !*o))
                            .on_select(move |ev: &PickerEvent| {
                                if let PickerEvent::Select { value: v } = ev {
                                    role.set(v.to_string());
                                    role_open.set(false);
                                }
                            }),
                    )
                    .child(
                        view()
                            .flex_row()
                            .gap_2()
                            .child(
                                hero::button("Set Admin")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || role.set("Admin".to_string())),
                            )
                            .child(
                                hero::button("Set Viewer")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || role.set("Viewer".to_string())),
                            ),
                    )
            },
        ))
}

pub fn table() -> impl IntoElement {
    let filter = signal("All");
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Data Table",
            r#"hero::table()
    .child(hero::table_row().header(true)
        .child(hero::table_cell("Component"))
        .child(hero::table_cell("Category"))
        .child(hero::table_cell("Status")))"#,
            r#"<Table>
  <Table.Header>
    <Table.Column>Component</Table.Column>
    <Table.Column>Category</Table.Column>
    <Table.Column>Status</Table.Column>
  </Table.Header>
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
        ))
        .child(preview_section(
            "Interactive",
            r#"// Filter table rows by status chip
hero::table().child(...)"#,
            r#"<Table aria-label="Filtered deployments">...</Table>"#,
            move || {
                let rows = [
                    ("api-gateway", "Production", "Healthy"),
                    ("auth-service", "Production", "Healthy"),
                    ("billing-worker", "Staging", "Degraded"),
                    ("docs-site", "Production", "Healthy"),
                ];
                view()
                    .flex_col()
                    .gap_3()
                    .w(pct_full())
                    .child(
                        view()
                            .flex_row()
                            .gap_2()
                            .child(
                                hero::button("All")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || filter.set("All")),
                            )
                            .child(
                                hero::button("Healthy")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || filter.set("Healthy")),
                            )
                            .child(
                                hero::button("Degraded")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || filter.set("Degraded")),
                            ),
                    )
                    .child(dynamic(move || {
                        let f = filter.get();
                        let mut tbl = hero::table().child(
                            hero::table_row()
                                .header(true)
                                .child(hero::table_cell("Service"))
                                .child(hero::table_cell("Environment"))
                                .child(hero::table_cell("Status")),
                        );
                        for (name, env, status) in rows {
                            if f != "All" && status != f {
                                continue;
                            }
                            let chip_color = if status == "Healthy" {
                                ChipColor::Success
                            } else {
                                ChipColor::Warning
                            };
                            tbl = tbl.child(
                                hero::table_row()
                                    .child(hero::table_cell(name))
                                    .child(hero::table_cell(env))
                                    .child(
                                        hero::chip(status)
                                            .color(chip_color)
                                            .variant(ChipVariant::Soft)
                                            .size(ChipSize::Sm),
                                    ),
                            );
                        }
                        tbl.into_element()
                    }))
            },
        ))
}

fn pct_full() -> Length {
    Length::Definite(DefiniteLength::Fraction(Percentage(1.0)))
}
