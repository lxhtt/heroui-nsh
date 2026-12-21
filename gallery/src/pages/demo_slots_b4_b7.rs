//! Inline official MDX `<ComponentPreview name="..." />` slots for the remaining 42 components:
//! Batch 4 (Collections & Pickers: 7), Batch 5 (Date & Time: 6), Batch 6 (Colors: 6),
//! Batch 7 (Navigation, Layout, Feedback, Media, Typography, Data Display, Utilities: 23).
//! Together with `buttons::button_demo_slot`, `demo_slots_b1`, and `demo_slots_b2_b3`,
//! ALL 73/73 official component pages render inline inside exact official MDX slots.

use hero::{
    AlertStatus, BadgePlacement, BadgeVariant, ButtonSize, ButtonVariant, CardVariant, ChipColor,
    ChipVariant, DateEvent, ExpandedEvent, FilterPickerEvent, HeroColor, HeroSize, HueChangeEvent,
    LinkUnderline, PageChangeEvent, PickerEvent, PickerToggleEvent, RangeDateEvent,
    RangePickerEvent, SeparatorOrientation, SeparatorVariant, SliderEvent, StringChangeEvent,
    SurfaceVariant, TextVariant, active_theme,
};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::{
    control_segmented, control_switch, icon_bell, icon_chevron_down, icon_chevron_left,
    icon_chevron_up, icon_gear, icon_gravity_chevron_right, icon_star_fill, preview_section,
    preview_section_with_controls,
};

fn clear() -> Rgba {
    Rgba {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
    }
}

fn pct(f: f32) -> Length {
    Length::Definite(DefiniteLength::Fraction(Percentage(f)))
}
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
    let basic_items = |dd: hero::DropdownElement,
                       open: Signal<bool>,
                       last: Signal<String>,
                       with_desc: bool,
                       with_kbd: bool,
                       disable_del: bool| {
        let e = if with_kbd {
            "New file   ⌘N"
        } else if with_desc {
            "New file — Create a new file"
        } else {
            "New file"
        };
        let c = if with_kbd {
            "Copy link   ⌘L"
        } else if with_desc {
            "Copy link — Copy share URL"
        } else {
            "Copy link"
        };
        let d = if with_kbd {
            "Edit file   ⌘E"
        } else if with_desc {
            "Edit file — Modify file"
        } else {
            "Edit file"
        };
        let del = if with_kbd {
            "Delete file   ⌫"
        } else if with_desc {
            "Delete file — Remove permanently"
        } else {
            "Delete file"
        };
        dd.child(hero::dropdown_item(e).on_press(move || {
            last.set("New file".to_string());
            open.set(false);
        }))
        .child(hero::dropdown_item(c).on_press(move || {
            last.set("Copy link".to_string());
            open.set(false);
        }))
        .child(hero::dropdown_item(d).on_press(move || {
            last.set("Edit file".to_string());
            open.set(false);
        }))
        .child(
            hero::dropdown_item(del)
                .disabled(disable_del)
                .on_press(move || {
                    last.set("Delete file".to_string());
                    open.set(false);
                }),
        )
    };
    let wrap = |dd: hero::DropdownElement, last: Signal<String>| {
        view().flex_col().items_center().gap_2().child(dd).child(
            text(move || format!("{}: {}", tr("Action", "操作"), last.get()))
                .text_size(px(12.0))
                .text_color(move || active_theme().muted),
        )
    };
    match demo {
        "dropdown-default" => {
            let open = signal(false);
            let last = signal("None".to_string());
            Some(preview_section("", r#"hero::dropdown().trigger_label("Actions").open(move || open.get())..."#, r#"<Dropdown><Button>Actions</Button><Dropdown.Popover>...</Dropdown.Popover></Dropdown>"#, move || {
                wrap(basic_items(hero::dropdown().trigger_label(move || tr("Actions", "操作菜单")).open(move || open.get()).on_toggle(move || open.update(|o| *o = !*o)), open, last, false, false, false), last)
            }).into_element())
        }
        "dropdown-with-icons" => {
            let open = signal(false);
            let last = signal("None".to_string());
            Some(
                preview_section(
                    "",
                    r#"// Dropdown items with icon prefixes"#,
                    r#"<Dropdown><Dropdown.Item><Icon />New file</Dropdown.Item></Dropdown>"#,
                    move || {
                        wrap(
                            hero::dropdown()
                                .trigger_label(move || tr("Actions", "操作菜单"))
                                .open(move || open.get())
                                .on_toggle(move || open.update(|o| *o = !*o))
                                .child(
                                    hero::dropdown_item(move || tr("+ New file", "+ 新建文件"))
                                        .on_press(move || {
                                            last.set("New file".to_string());
                                            open.set(false);
                                        }),
                                )
                                .child(
                                    hero::dropdown_item(move || tr("↗ Copy link", "↗ 复制链接"))
                                        .on_press(move || {
                                            last.set("Copy link".to_string());
                                            open.set(false);
                                        }),
                                )
                                .child(
                                    hero::dropdown_item(move || tr("✎ Edit file", "✎ 编辑文件"))
                                        .on_press(move || {
                                            last.set("Edit file".to_string());
                                            open.set(false);
                                        }),
                                ),
                            last,
                        )
                    },
                )
                .into_element(),
            )
        }
        "dropdown-with-descriptions" => {
            let open = signal(false);
            let last = signal("None".to_string());
            Some(preview_section("", r#"// Dropdown items with descriptions"#, r#"<Dropdown><Dropdown.Item><Label /><Description /></Dropdown.Item></Dropdown>"#, move || {
                wrap(basic_items(hero::dropdown().trigger_label(move || tr("Actions", "操作菜单")).open(move || open.get()).on_toggle(move || open.update(|o| *o = !*o)), open, last, true, false, false), last)
            }).into_element())
        }
        "dropdown-with-disabled-items" => {
            let open = signal(false);
            let last = signal("None".to_string());
            Some(preview_section("", r#"hero::dropdown_item("Delete file").disabled(true)"#, r#"<Dropdown><Dropdown.Menu disabledKeys={["delete"]}>...</Dropdown.Menu></Dropdown>"#, move || {
                wrap(basic_items(hero::dropdown().trigger_label(move || tr("Actions", "操作菜单")).open(move || open.get()).on_toggle(move || open.update(|o| *o = !*o)), open, last, false, false, true), last)
            }).into_element())
        }
        "dropdown-with-sections" => {
            let open = signal(false);
            let last = signal("None".to_string());
            Some(preview_section("", r#"// Sectioned dropdown items"#, r#"<Dropdown><Dropdown.Section><Header>Edit</Header>...</Dropdown.Section></Dropdown>"#, move || {
                wrap(hero::dropdown().trigger_label(move || tr("Actions", "操作菜单")).open(move || open.get()).on_toggle(move || open.update(|o| *o = !*o))
                    .child(hero::dropdown_item(move || tr("— Edit", "— 编辑")).on_press(move || { last.set("Edit".to_string()); open.set(false); }))
                    .child(hero::dropdown_item(move || tr("— Duplicate", "— 复制")).on_press(move || { last.set("Duplicate".to_string()); open.set(false); }))
                    .child(hero::dropdown_item(move || tr("— Archive", "— 归档")).on_press(move || { last.set("Archive".to_string()); open.set(false); })), last)
            }).into_element())
        }
        "dropdown-with-multiple-selection" => {
            let open = signal(false);
            let selected = signal("Edit,Copy".to_string());
            Some(
                preview_section(
                    "",
                    r#"// Dropdown tracking multiple selection"#,
                    r#"<Dropdown.Menu selectionMode="multiple" />"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(
                                hero::dropdown()
                                    .trigger_label(move || tr("Select items", "选择多项"))
                                    .open(move || open.get())
                                    .on_toggle(move || open.update(|o| *o = !*o))
                                    .child(hero::dropdown_item("Edit").on_press(move || {
                                        selected.update(|s| {
                                            *s = if s.contains("Edit") {
                                                s.replace("Edit", "")
                                            } else {
                                                format!("{s},Edit")
                                            }
                                            .trim_matches(',')
                                            .to_string();
                                        })
                                    }))
                                    .child(hero::dropdown_item("Copy").on_press(move || {
                                        selected.update(|s| {
                                            *s = if s.contains("Copy") {
                                                s.replace("Copy", "")
                                            } else {
                                                format!("{s},Copy")
                                            }
                                            .trim_matches(',')
                                            .to_string();
                                        })
                                    }))
                                    .child(hero::dropdown_item("Share").on_press(move || {
                                        selected.update(|s| {
                                            *s = if s.contains("Share") {
                                                s.replace("Share", "")
                                            } else {
                                                format!("{s},Share")
                                            }
                                            .trim_matches(',')
                                            .to_string();
                                        })
                                    })),
                            )
                            .child(
                                text(move || {
                                    format!("{}: {}", tr("Selected", "已选"), selected.get())
                                })
                                .text_size(px(12.0))
                                .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "dropdown-controlled" => {
            let open = signal(false);
            let last = signal("Edit".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::dropdown().open(move || open.get())"#,
                    r#"<Dropdown isOpen={open} onOpenChange={setOpen}>...</Dropdown>"#,
                    move || {
                        wrap(
                            basic_items(
                                hero::dropdown()
                                    .trigger_label(move || tr("Controlled", "受控菜单"))
                                    .open(move || open.get())
                                    .on_toggle(move || open.update(|o| *o = !*o)),
                                open,
                                last,
                                false,
                                false,
                                false,
                            ),
                            last,
                        )
                    },
                )
                .into_element(),
            )
        }
        "dropdown-controlled-open-state" => {
            let open = signal(false);
            let last = signal("None".to_string());
            Some(preview_section("", r#"// External trigger toggling Dropdown open state"#, r#"<Button onPress={() => setOpen(true)}>Open</Button><Dropdown isOpen={open} />"#, move || {
                view().flex_col().items_center().gap_2()
                    .child(hero::button(move || if open.get() { tr("Close menu", "关闭菜单") } else { tr("Open menu", "打开菜单") }).size(ButtonSize::Sm).variant(ButtonVariant::Secondary).on_press(move || open.update(|o| *o = !*o)))
                    .child(basic_items(hero::dropdown().trigger_label(move || tr("Actions", "操作菜单")).open(move || open.get()).on_toggle(move || open.update(|o| *o = !*o)), open, last, false, false, false))
            }).into_element())
        }
        "dropdown-with-single-selection" => {
            let open = signal(false);
            let chosen = signal("Name".to_string());
            Some(
                preview_section(
                    "",
                    r#"// Single-selection Dropdown"#,
                    r#"<Dropdown.Menu selectionMode="single" />"#,
                    move || {
                        view().flex_col().items_center().gap_2().child(
                            hero::dropdown()
                                .trigger_label(move || {
                                    format!("{} {}", tr("Sort:", "排序:"), chosen.get())
                                })
                                .open(move || open.get())
                                .on_toggle(move || open.update(|o| *o = !*o))
                                .child(hero::dropdown_item("Name").on_press(move || {
                                    chosen.set("Name".to_string());
                                    open.set(false);
                                }))
                                .child(hero::dropdown_item("Date").on_press(move || {
                                    chosen.set("Date".to_string());
                                    open.set(false);
                                }))
                                .child(hero::dropdown_item("Size").on_press(move || {
                                    chosen.set("Size".to_string());
                                    open.set(false);
                                })),
                        )
                    },
                )
                .into_element(),
            )
        }
        "dropdown-single-with-custom-indicator" => {
            let open = signal(false);
            let chosen = signal("Medium".to_string());
            Some(
                preview_section(
                    "",
                    r#"// Single-selection with custom checkmark indicator"#,
                    r#"<Dropdown.ItemIndicator><Check /></Dropdown.ItemIndicator>"#,
                    move || {
                        hero::dropdown()
                            .trigger_label(move || chosen.get())
                            .open(move || open.get())
                            .on_toggle(move || open.update(|o| *o = !*o))
                            .child(
                                hero::dropdown_item(move || {
                                    if chosen.get() == "Low" {
                                        "✓ Low"
                                    } else {
                                        "Low"
                                    }
                                })
                                .on_press(move || {
                                    chosen.set("Low".to_string());
                                    open.set(false);
                                }),
                            )
                            .child(
                                hero::dropdown_item(move || {
                                    if chosen.get() == "Medium" {
                                        "✓ Medium"
                                    } else {
                                        "Medium"
                                    }
                                })
                                .on_press(move || {
                                    chosen.set("Medium".to_string());
                                    open.set(false);
                                }),
                            )
                            .child(
                                hero::dropdown_item(move || {
                                    if chosen.get() == "High" {
                                        "✓ High"
                                    } else {
                                        "High"
                                    }
                                })
                                .on_press(move || {
                                    chosen.set("High".to_string());
                                    open.set(false);
                                }),
                            )
                    },
                )
                .into_element(),
            )
        }
        "dropdown-with-section-level-selection" => {
            let open = signal(false);
            let last = signal("None".to_string());
            Some(
                preview_section(
                    "",
                    r#"// Section-level selection dropdown"#,
                    r#"<Dropdown.Section selectionMode="single">...</Dropdown.Section>"#,
                    move || {
                        wrap(
                            hero::dropdown()
                                .trigger_label(move || tr("View options", "视图选项"))
                                .open(move || open.get())
                                .on_toggle(move || open.update(|o| *o = !*o))
                                .child(
                                    hero::dropdown_item(move || tr("— Grid", "— 网格")).on_press(
                                        move || {
                                            last.set("Grid".to_string());
                                            open.set(false);
                                        },
                                    ),
                                )
                                .child(
                                    hero::dropdown_item(move || tr("— List", "— 列表")).on_press(
                                        move || {
                                            last.set("List".to_string());
                                            open.set(false);
                                        },
                                    ),
                                )
                                .child(
                                    hero::dropdown_item(move || tr("— Compact", "— 紧凑"))
                                        .on_press(move || {
                                            last.set("Compact".to_string());
                                            open.set(false);
                                        }),
                                ),
                            last,
                        )
                    },
                )
                .into_element(),
            )
        }
        "dropdown-with-keyboard-shortcuts" => {
            let open = signal(false);
            let last = signal("None".to_string());
            Some(
                preview_section(
                    "",
                    r#"// Dropdown items showing keyboard shortcuts"#,
                    r#"<Dropdown.Item><Kbd>⌘N</Kbd></Dropdown.Item>"#,
                    move || {
                        wrap(
                            basic_items(
                                hero::dropdown()
                                    .trigger_label(move || tr("Actions", "操作菜单"))
                                    .open(move || open.get())
                                    .on_toggle(move || open.update(|o| *o = !*o)),
                                open,
                                last,
                                false,
                                true,
                                false,
                            ),
                            last,
                        )
                    },
                )
                .into_element(),
            )
        }
        "dropdown-with-submenus" => {
            let open = signal(false);
            let submenu_open = signal(false);
            let email_open = signal(false);
            let last = signal("None".to_string());
            Some(preview_section("", r#"hero::dropdown_submenu().label("Other").open(move || submenu_open.get())"#, r#"<Dropdown><Dropdown.SubmenuTrigger>...</Dropdown.SubmenuTrigger></Dropdown>"#, move || {
                let email = hero::dropdown_submenu().label(move || tr("Email", "邮件")).open(move || email_open.get()).on_toggle(move || email_open.update(|o| *o = !*o))
                    .child(hero::dropdown_item(move || tr("Work email", "工作邮箱")).on_press(move || { last.set("Work email".to_string()); email_open.set(false); submenu_open.set(false); open.set(false); }))
                    .child(hero::dropdown_item(move || tr("Personal email", "个人邮箱")).on_press(move || { last.set("Personal email".to_string()); email_open.set(false); submenu_open.set(false); open.set(false); }));
                let other = hero::dropdown_submenu().label(move || tr("Other", "其他")).open(move || submenu_open.get()).on_toggle(move || submenu_open.update(|o| *o = !*o))
                    .child(hero::dropdown_item("WhatsApp").on_press(move || { last.set("WhatsApp".to_string()); submenu_open.set(false); open.set(false); }))
                    .child(hero::dropdown_item("Telegram").on_press(move || { last.set("Telegram".to_string()); submenu_open.set(false); open.set(false); }))
                    .child(email);
                wrap(hero::dropdown().trigger_label(move || tr("Share", "分享")).open(move || open.get()).on_toggle(move || open.update(|o| *o = !*o))
                    .child(hero::dropdown_item(move || tr("Copy Link", "复制链接")).on_press(move || { last.set("Copy Link".to_string()); open.set(false); }))
                    .child(hero::dropdown_item("X / Twitter").on_press(move || { last.set("X / Twitter".to_string()); open.set(false); }))
                    .child(other), last)
            }).into_element())
        }
        "dropdown-with-custom-submenu-indicator" => {
            let open = signal(false);
            let submenu_open = signal(false);
            let last = signal("None".to_string());
            Some(preview_section("", r#"hero::dropdown_submenu().label("More ›").open(move || submenu_open.get())"#, r#"<Dropdown><Dropdown.SubmenuTrigger><Dropdown.SubmenuIndicator /></Dropdown.SubmenuTrigger></Dropdown>"#, move || {
                let other = hero::dropdown_submenu().label(move || tr("More ›", "更多 ›")).open(move || submenu_open.get()).on_toggle(move || submenu_open.update(|o| *o = !*o))
                    .child(hero::dropdown_item("WhatsApp").on_press(move || { last.set("WhatsApp".to_string()); submenu_open.set(false); open.set(false); }))
                    .child(hero::dropdown_item("Telegram").on_press(move || { last.set("Telegram".to_string()); submenu_open.set(false); open.set(false); }));
                wrap(hero::dropdown().trigger_label(move || tr("Share", "分享")).open(move || open.get()).on_toggle(move || open.update(|o| *o = !*o))
                    .child(hero::dropdown_item(move || tr("Copy Link", "复制链接")).on_press(move || { last.set("Copy Link".to_string()); open.set(false); }))
                    .child(other), last)
            }).into_element())
        }
        "dropdown-custom-trigger" => {
            let open = signal(false);
            let last = signal("None".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::dropdown().trigger_label("Menu ▾")"#,
                    r#"<Dropdown.Trigger><Avatar /></Dropdown.Trigger>"#,
                    move || {
                        wrap(
                            basic_items(
                                hero::dropdown()
                                    .trigger_label(move || tr("Menu ▾", "菜单 ▾"))
                                    .open(move || open.get())
                                    .on_toggle(move || open.update(|o| *o = !*o)),
                                open,
                                last,
                                false,
                                false,
                                false,
                            ),
                            last,
                        )
                    },
                )
                .into_element(),
            )
        }
        "dropdown-long-press-trigger" => {
            let open = signal(false);
            let last = signal("None".to_string());
            Some(
                preview_section(
                    "",
                    r#"// Press trigger to open actions menu"#,
                    r#"<Dropdown.Trigger><Button>Long press</Button></Dropdown.Trigger>"#,
                    move || {
                        wrap(
                            basic_items(
                                hero::dropdown()
                                    .trigger_label(move || tr("Options", "选项"))
                                    .open(move || open.get())
                                    .on_toggle(move || open.update(|o| *o = !*o)),
                                open,
                                last,
                                false,
                                false,
                                false,
                            ),
                            last,
                        )
                    },
                )
                .into_element(),
            )
        }
        "dropdown-custom-styles" => {
            let open = signal(false);
            let last = signal("None".to_string());
            Some(
                preview_section(
                    "",
                    r#"// Custom styled dropdown container"#,
                    r#"<Dropdown.Popover className="rounded-2xl shadow-lg" />"#,
                    move || {
                        hero::surface()
                            .p_3()
                            .rounded(move || px(active_theme().radius_2xl()))
                            .child(wrap(
                                basic_items(
                                    hero::dropdown()
                                        .trigger_label(move || tr("Styled Menu", "自定义菜单"))
                                        .open(move || open.get())
                                        .on_toggle(move || open.update(|o| *o = !*o)),
                                    open,
                                    last,
                                    false,
                                    false,
                                    false,
                                ),
                                last,
                            ))
                    },
                )
                .into_element(),
            )
        }
        _ => None,
    }
}

fn list_box_slot(demo: &str) -> Option<AnyElement> {
    if demo == "list-box-virtualization" {
        const FIRST: [&str; 20] = [
            "Emma",
            "Liam",
            "Olivia",
            "Noah",
            "Ava",
            "James",
            "Sophia",
            "Oliver",
            "Isabella",
            "Lucas",
            "Mia",
            "Ethan",
            "Charlotte",
            "Mason",
            "Amelia",
            "Logan",
            "Harper",
            "Alexander",
            "Ella",
            "Benjamin",
        ];
        const LAST: [&str; 20] = [
            "Smith",
            "Johnson",
            "Williams",
            "Brown",
            "Jones",
            "Garcia",
            "Miller",
            "Davis",
            "Rodriguez",
            "Martinez",
            "Anderson",
            "Taylor",
            "Thomas",
            "Jackson",
            "White",
            "Harris",
            "Clark",
            "Lewis",
            "Robinson",
            "Walker",
        ];
        let virtual_selected = signal(usize::MAX);
        let virtual_list = list(1000usize, move |at| {
            let name = move || {
                let index = at.index();
                format!(
                    "{} {}",
                    FIRST[index % FIRST.len()],
                    LAST[(index / FIRST.len()) % LAST.len()]
                )
            };
            let email = move || {
                let index = at.index();
                let first = FIRST[index % FIRST.len()];
                let last_name = LAST[(index / FIRST.len()) % LAST.len()];
                format!(
                    "{}.{}@acme.com",
                    first.to_ascii_lowercase(),
                    last_name.to_ascii_lowercase()
                )
            };
            hero::list_box_item(name)
                .description(email)
                .h(px(50.0))
                .selected(move || virtual_selected.get() == at.index())
                .on_press(move || virtual_selected.set(at.index()))
        })
        .estimated_item_size(px(50.0))
        .scrollbar(true)
        .w(px(300.0))
        .h(px(400.0));
        return Some(
            preview_section(
                "",
                r#"hero::list_box().child(list(1000, |at| ...))"#,
                r#"<Virtualizer layout={ListLayout} layoutOptions={{rowHeight: 50}}><ListBox items={users}>...</ListBox></Virtualizer>"#,
                move || {
                    view()
                        .role(AccessibilityRole::Listbox)
                        .label(tr(
                            "Virtualized list with 1000 items",
                            "包含 1000 项的虚拟化列表",
                        ))
                        .w(px(300.0))
                        .h(px(400.0))
                        .child(virtual_list.clone())
                        .into_element()
                },
            )
            .into_element(),
        );
    }

    let make_users = |multi_mode: bool, controlled: bool, two_only: bool, width: f32| {
        let single = signal(0u8);
        let multi = signal(if controlled { 1u8 } else { 0u8 });
        move || {
            let mut lb = hero::list_box();
            for (index, name, email) in [
                (1u8, "Bob", "bob@example.com"),
                (2, "Fred", "fred@example.com"),
                (3, "Martha", "martha@example.com"),
            ] {
                if two_only && index == 3 {
                    continue;
                }
                let bit = 1 << (index - 1);
                lb = lb.child(
                    hero::list_box_item(name)
                        .description(email)
                        .selected(move || {
                            if multi_mode {
                                multi.get() & bit != 0
                            } else {
                                single.get() == index
                            }
                        })
                        .on_press(move || {
                            if multi_mode {
                                multi.update(|mask| *mask ^= bit);
                            } else {
                                single.set(index);
                            }
                        }),
                );
            }
            view()
                .w(px(width))
                .flex_col()
                .gap_2()
                .child(lb)
                .child(dynamic(move || {
                    controlled.then(|| {
                        let ids = (1..=3)
                            .filter(|i| multi.get() & (1 << (i - 1)) != 0)
                            .map(|i| i.to_string())
                            .collect::<Vec<_>>()
                            .join(", ");
                        text(format!(
                            "{}: {}",
                            tr("Selected", "已选择"),
                            if ids.is_empty() {
                                tr("None", "无").to_string()
                            } else {
                                ids
                            }
                        ))
                        .text_size(px(12.0))
                        .text_color(move || active_theme().muted)
                        .into_element()
                    })
                }))
        }
    };

    let make_actions = |disable_delete: bool| {
        let last = signal("");
        move || {
            let lb = hero::list_box()
                .child(
                    hero::list_box_section(tr("Actions", "操作"))
                        .child(
                            hero::list_box_item(tr("New file", "新建文件"))
                                .description(tr("Create a new file", "创建新文件"))
                                .on_press(move || last.set("new-file")),
                        )
                        .child(
                            hero::list_box_item(tr("Edit file", "编辑文件"))
                                .description(tr("Make changes", "进行修改"))
                                .on_press(move || last.set("edit-file")),
                        ),
                )
                .child(
                    hero::list_box_section(tr("Danger zone", "危险区域")).child(
                        hero::list_box_item(tr("Delete file", "删除文件"))
                            .description(tr("Move to trash", "移至废纸篓"))
                            .disabled(disable_delete)
                            .on_press(move || last.set("delete-file")),
                    ),
                );
            view()
                .w(px(256.0))
                .flex_col()
                .gap_2()
                .child(lb)
                .child(dynamic(move || {
                    (!last.get().is_empty()).then(|| {
                        text(format!(
                            "{}: {}",
                            tr("Selected item", "所选项目"),
                            last.get()
                        ))
                        .text_size(px(12.0))
                        .text_color(move || active_theme().muted)
                        .into_element()
                    })
                }))
        }
    };

    match demo {
        "list-box-default" => Some(preview_section("", r#"hero::list_box().child(hero::list_box_item("Bob").description("bob@example.com"))..."#, r#"<ListBox aria-label="Users"><ListBox.Item>...</ListBox.Item></ListBox>"#, make_users(false, false, false, 220.0)).into_element()),
        "list-box-with-disabled-items" => Some(preview_section("", r#"hero::list_box_item("Delete file").disabled(true)"#, r#"<ListBox disabledKeys={["delete-file"]}>...</ListBox>"#, make_actions(true)).into_element()),
        "list-box-with-sections" => Some(preview_section("", r#"hero::list_box_section("Actions")..."#, r#"<ListBox><ListBox.Section><Header>Actions</Header>...</ListBox.Section></ListBox>"#, make_actions(false)).into_element()),
        "list-box-multi-select" => Some(preview_section("", r#"// Multi-select ListBox"#, r#"<ListBox selectionMode="multiple">...</ListBox>"#, make_users(true, false, false, 256.0)).into_element()),
        "list-box-controlled" => Some(preview_section("", r#"// Controlled multi-select ListBox"#, r#"<ListBox selectedKeys={selected} onSelectionChange={setSelected} />"#, make_users(true, true, false, 256.0)).into_element()),
        "list-box-custom-check-icon" => Some(preview_section("", r#"// Multi-select ListBox with custom indicator"#, r#"<ListBox><ListBox.Item><ListBox.ItemIndicator /></ListBox.Item></ListBox>"#, make_users(true, false, false, 256.0)).into_element()),
        "list-box-render-function" => Some(preview_section("", r#"hero::list_box().child(hero::list_box_item("Bob")...)"#, r#"<ListBox render={(props) => <div {...props} data-custom="foo" />} />"#, make_users(false, false, false, 256.0)).into_element()),
        "list-box-custom-styles" => Some(preview_section("", r#"// Custom styled compact ListBox"#, r#"<ListBox className="w-64 rounded-2xl bg-surface p-2 shadow-sm" />"#, make_users(false, false, true, 256.0)).into_element()),
        _ => None,
    }
}

fn tag_group_slot(demo: &str) -> Option<AnyElement> {
    let make_basic = |size: HeroSize,
                      on_surface: bool,
                      multiple: bool,
                      initial: u8,
                      dis_mode: u8,
                      show_val: bool,
                      err_msg: bool,
                      prefix: bool| {
        let sel = signal(initial);
        let items: Vec<(&'static str, &'static str, &'static str)> = if err_msg {
            vec![
                ("laundry", "Laundry", "洗衣"),
                ("fitness", "Fitness center", "健身中心"),
                ("parking", "Parking", "停车"),
                ("pool", "Swimming pool", "游泳池"),
                ("breakfast", "Breakfast", "早餐"),
            ]
        } else if prefix {
            vec![
                ("news", "◆ News", "◆ 资讯"),
                ("travel", "◆ Travel", "◆ 旅行"),
                ("gaming", "◆ Gaming", "◆ 游戏"),
                ("shopping", "◆ Shopping", "◆ 购物"),
            ]
        } else {
            vec![
                ("news", "News", "资讯"),
                ("travel", "Travel", "旅行"),
                ("gaming", "Gaming", "游戏"),
                ("shopping", "Shopping", "购物"),
            ]
        };
        move || {
            let mut g = hero::tag_group();
            for (idx, (_id, en, zh)) in items.iter().copied().enumerate() {
                let bit = 1u8 << idx;
                let disabled = match dis_mode {
                    1 => idx != 1,
                    2 => idx == 1,
                    _ => false,
                };
                g = g.child(
                    hero::tag(move || tr(en, zh))
                        .size(size)
                        .on_surface(on_surface)
                        .disabled(disabled)
                        .selected(move || sel.get() & bit != 0)
                        .on_press(move || {
                            sel.update(|mask| {
                                if multiple {
                                    *mask ^= bit;
                                } else {
                                    *mask = if *mask == bit { 0 } else { bit };
                                }
                            });
                        }),
                );
            }
            view().flex_col().gap_2().child(g).child(dynamic(move || {
                if err_msg && sel.get() == 0 {
                    Some(
                        hero::field_error(move || {
                            tr("Please select at least one category", "请至少选择一个分类")
                        })
                        .into_element(),
                    )
                } else if show_val {
                    Some(
                        text(move || format!("{}: {}", tr("Selected", "已选"), sel.get()))
                            .text_size(px(12.0))
                            .text_color(move || active_theme().muted)
                            .into_element(),
                    )
                } else {
                    None
                }
            }))
        }
    };
    match demo {
        "tag-group-basic" => Some(
            preview_section(
                "",
                r#"hero::tag_group().child(hero::tag("News"))"#,
                r#"<TagGroup><TagGroup.List><Tag>News</Tag>...</TagGroup.List></TagGroup>"#,
                make_basic(HeroSize::Md, false, false, 0, 0, false, false, false),
            )
            .into_element(),
        ),
        "tag-group-sizes" => Some(
            preview_section(
                "",
                r#"// Small, Medium, and Large TagGroups"#,
                r#"<TagGroup size="sm|md|lg" />"#,
                move || {
                    view()
                        .flex_col()
                        .gap_4()
                        .child(
                            view()
                                .flex_col()
                                .gap_1p5()
                                .child(
                                    text(move || tr("Small", "小"))
                                        .text_size(px(12.0))
                                        .text_color(move || active_theme().muted),
                                )
                                .child(make_basic(
                                    HeroSize::Sm,
                                    false,
                                    false,
                                    0,
                                    0,
                                    false,
                                    false,
                                    false,
                                )()),
                        )
                        .child(
                            view()
                                .flex_col()
                                .gap_1p5()
                                .child(
                                    text(move || tr("Medium", "中"))
                                        .text_size(px(12.0))
                                        .text_color(move || active_theme().muted),
                                )
                                .child(make_basic(
                                    HeroSize::Md,
                                    false,
                                    false,
                                    0,
                                    0,
                                    false,
                                    false,
                                    false,
                                )()),
                        )
                        .child(
                            view()
                                .flex_col()
                                .gap_1p5()
                                .child(
                                    text(move || tr("Large", "大"))
                                        .text_size(px(12.0))
                                        .text_color(move || active_theme().muted),
                                )
                                .child(make_basic(
                                    HeroSize::Lg,
                                    false,
                                    false,
                                    0,
                                    0,
                                    false,
                                    false,
                                    false,
                                )()),
                        )
                },
            )
            .into_element(),
        ),
        "tag-group-variants" => Some(
            preview_section(
                "",
                r#"// Default & Surface TagGroup variants"#,
                r#"<TagGroup variant="default|surface" />"#,
                move || {
                    view()
                        .flex_col()
                        .gap_4()
                        .child(
                            view()
                                .flex_col()
                                .gap_1p5()
                                .child(
                                    text(move || tr("Default", "默认"))
                                        .text_size(px(12.0))
                                        .text_color(move || active_theme().muted),
                                )
                                .child(make_basic(
                                    HeroSize::Md,
                                    false,
                                    false,
                                    1,
                                    0,
                                    false,
                                    false,
                                    false,
                                )()),
                        )
                        .child(
                            view()
                                .flex_col()
                                .gap_1p5()
                                .child(
                                    text(move || tr("Surface", "表面"))
                                        .text_size(px(12.0))
                                        .text_color(move || active_theme().muted),
                                )
                                .child(
                                    hero::surface()
                                        .p_3()
                                        .rounded(move || px(active_theme().radius_xl()))
                                        .child(make_basic(
                                            HeroSize::Md,
                                            true,
                                            false,
                                            1,
                                            0,
                                            false,
                                            false,
                                            false,
                                        )()),
                                ),
                        )
                },
            )
            .into_element(),
        ),
        "tag-group-disabled" => Some(
            preview_section(
                "",
                r#"hero::tag("News").disabled(true)"#,
                r#"<TagGroup disabledKeys={["travel"]} />"#,
                move || {
                    view()
                        .flex_col()
                        .gap_4()
                        .child(
                            view()
                                .flex_col()
                                .gap_1p5()
                                .child(
                                    text(move || tr("Disabled Tags", "已禁用的标签"))
                                        .text_size(px(12.0))
                                        .text_color(move || active_theme().muted),
                                )
                                .child(make_basic(
                                    HeroSize::Md,
                                    false,
                                    false,
                                    0,
                                    1,
                                    false,
                                    false,
                                    false,
                                )()),
                        )
                        .child(
                            view()
                                .flex_col()
                                .gap_1p5()
                                .child(
                                    text(move || tr("Disabled Keys", "禁用的键"))
                                        .text_size(px(12.0))
                                        .text_color(move || active_theme().muted),
                                )
                                .child(make_basic(
                                    HeroSize::Md,
                                    false,
                                    false,
                                    0,
                                    2,
                                    false,
                                    false,
                                    false,
                                )()),
                        )
                },
            )
            .into_element(),
        ),
        "tag-group-selection-modes" => Some(
            preview_section(
                "",
                r#"// Single & Multiple selection modes"#,
                r#"<TagGroup selectionMode="single|multiple" />"#,
                move || {
                    view()
                        .flex_col()
                        .gap_4()
                        .child(
                            view()
                                .flex_col()
                                .gap_1p5()
                                .child(
                                    text(move || tr("Single Selection", "单选"))
                                        .text_size(px(12.0))
                                        .text_color(move || active_theme().muted),
                                )
                                .child(make_basic(
                                    HeroSize::Md,
                                    false,
                                    false,
                                    1,
                                    0,
                                    false,
                                    false,
                                    false,
                                )()),
                        )
                        .child(
                            view()
                                .flex_col()
                                .gap_1p5()
                                .child(
                                    text(move || tr("Multiple Selection", "多选"))
                                        .text_size(px(12.0))
                                        .text_color(move || active_theme().muted),
                                )
                                .child(make_basic(
                                    HeroSize::Md,
                                    false,
                                    true,
                                    3,
                                    0,
                                    false,
                                    false,
                                    false,
                                )()),
                        )
                },
            )
            .into_element(),
        ),
        "tag-group-controlled" => Some(
            preview_section(
                "",
                r#"// Controlled multi-select TagGroup"#,
                r#"<TagGroup selectedKeys={selected} onSelectionChange={setSelected} />"#,
                make_basic(HeroSize::Md, false, true, 3, 0, true, false, false),
            )
            .into_element(),
        ),
        "tag-group-with-error-message" => Some(
            preview_section(
                "",
                r#"// TagGroup with validation error message"#,
                r#"<TagGroup errorMessage="Please select at least one category" />"#,
                make_basic(HeroSize::Md, false, true, 0, 0, true, true, false),
            )
            .into_element(),
        ),
        "tag-group-with-list-data" => {
            let people = signal(vec!["Ada Lovelace", "Grace Hopper", "Linus Torvalds"]);
            Some(
                preview_section(
                    "",
                    r#"// TagGroup backed by reactive list data"#,
                    r#"<TagGroup><TagGroup.List items={list.items}>...</TagGroup.List></TagGroup>"#,
                    move || {
                        dynamic(move || {
                            let mut g = hero::tag_group();
                            for p in people.get() {
                                g =
                                    g.child(hero::tag(p).removable(true).on_remove(move || {
                                        people.update(|v| v.retain(|x| *x != p))
                                    }));
                            }
                            g.into_element()
                        })
                    },
                )
                .into_element(),
            )
        }
        "tag-group-with-prefix" => Some(
            preview_section(
                "",
                r#"// TagGroup with prefix markers"#,
                r#"<Tag><Icon />News</Tag>"#,
                make_basic(HeroSize::Md, false, false, 0, 0, false, false, true),
            )
            .into_element(),
        ),
        "tag-group-with-remove-button" => {
            let tags = signal(vec!["News", "Travel", "Gaming", "Shopping"]);
            let frameworks = signal(vec!["React", "Vue", "Angular", "Svelte"]);
            Some(
                preview_section(
                    "",
                    r#"hero::tag("News").removable(true).on_remove(...)"#,
                    r#"<TagGroup onRemove={...}><Tag>News</Tag></TagGroup>"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_3()
                            .child(dynamic(move || {
                                let mut g = hero::tag_group();
                                for t in tags.get() {
                                    g =
                                        g.child(hero::tag(t).removable(true).on_remove(
                                            move || tags.update(|v| v.retain(|x| *x != t)),
                                        ));
                                }
                                g.into_element()
                            }))
                            .child(dynamic(move || {
                                let mut g = hero::tag_group();
                                for f in frameworks.get() {
                                    g = g.child(hero::tag(f).removable(true).on_remove(
                                        move || frameworks.update(|v| v.retain(|x| *x != f)),
                                    ));
                                }
                                g.into_element()
                            }))
                    },
                )
                .into_element(),
            )
        }
        "tag-group-render-function" => Some(
            preview_section(
                "",
                r#"hero::tag_group().child(hero::tag("News"))"#,
                r#"<TagGroup render={(props) => <div {...props} data-custom="foo" />} />"#,
                make_basic(HeroSize::Md, false, false, 0, 0, false, false, false),
            )
            .into_element(),
        ),
        "tag-group-custom-styles" => Some(
            preview_section(
                "",
                r#"hero::surface().p_3().child(hero::tag_group()...)"#,
                r#"<TagGroup className="rounded-2xl bg-surface p-3" />"#,
                move || {
                    hero::surface()
                        .p_3()
                        .rounded(move || px(active_theme().radius_2xl()))
                        .child(make_basic(
                            HeroSize::Md,
                            true,
                            true,
                            1,
                            0,
                            false,
                            false,
                            false,
                        )())
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn autocomplete_slot(demo: &str) -> Option<AnyElement> {
    let frameworks = "Native Shell,React,Solid,Vue,Svelte,Next.js,Remix";
    let users = "Ada Lovelace,Grace Hopper,Linus Torvalds,Margaret Hamilton";
    let cities = "Tokyo,London,San Francisco,Berlin,Singapore,Sydney";
    let make = |q: Signal<String>,
                opts: &'static str,
                ph_en: &'static str,
                ph_zh: &'static str,
                dis: bool,
                surf: bool,
                full: bool,
                desc: &'static str| {
        let mut inner = view()
            .w(if full { px(380.0) } else { px(300.0) })
            .max_w(pct(1.0))
            .flex_col()
            .gap_1()
            .child(
                hero::autocomplete()
                    .placeholder(move || tr(ph_en, ph_zh))
                    .query(move || q.get())
                    .options(opts)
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
            );
        if !desc.is_empty() {
            inner = inner.child(hero::description(desc));
        }
        let wrap = if dis {
            view()
                .opacity(move || active_theme().disabled_opacity)
                .pointer_events(PointerEvents::None)
                .child(inner)
        } else {
            inner
        };
        if surf {
            hero::surface()
                .p_4()
                .rounded(move || px(active_theme().radius_2xl()))
                .child(wrap)
                .into_element()
        } else {
            wrap.into_element()
        }
    };
    let q = signal(String::new());
    match demo {
        "autocomplete-default" => Some(
            preview_section(
                "",
                r#"hero::autocomplete().options("Native Shell,React,Solid,Vue,Svelte")"#,
                r#"<Autocomplete placeholder="Search framework..." />"#,
                move || {
                    make(
                        q,
                        frameworks,
                        "Search framework...",
                        "搜索框架...",
                        false,
                        false,
                        false,
                        "",
                    )
                },
            )
            .into_element(),
        ),
        "autocomplete-variants" => {
            let q2 = signal(String::new());
            Some(
                preview_section(
                    "",
                    r#"// Primary & Secondary Autocomplete"#,
                    r#"<Autocomplete variant="primary" /> <Autocomplete variant="secondary" />"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_3()
                            .child(make(
                                q,
                                frameworks,
                                "Primary search...",
                                "主样式搜索...",
                                false,
                                false,
                                false,
                                "",
                            ))
                            .child(make(
                                q2,
                                frameworks,
                                "Secondary search...",
                                "次样式搜索...",
                                false,
                                true,
                                false,
                                "",
                            ))
                    },
                )
                .into_element(),
            )
        }
        "autocomplete-full-width" => Some(
            preview_section(
                "",
                r#"// Full width Autocomplete"#,
                r#"<Autocomplete fullWidth />"#,
                move || {
                    make(
                        q,
                        frameworks,
                        "Search framework...",
                        "搜索框架...",
                        false,
                        false,
                        true,
                        "",
                    )
                },
            )
            .into_element(),
        ),
        "autocomplete-with-description" => Some(
            preview_section(
                "",
                r#"hero::autocomplete() + hero::description(...)"#,
                r#"<Autocomplete><Description /></Autocomplete>"#,
                move || {
                    make(
                        q,
                        frameworks,
                        "Search framework...",
                        "搜索框架...",
                        false,
                        false,
                        false,
                        "Type to filter available frameworks.",
                    )
                },
            )
            .into_element(),
        ),
        "autocomplete-required" => {
            let sub = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// Required Autocomplete validation"#,
                    r#"<Autocomplete isRequired><FieldError /></Autocomplete>"#,
                    move || {
                        view()
                            .flex_col()
                            .items_start()
                            .gap_2()
                            .child(make(
                                q,
                                frameworks,
                                "Pick framework *...",
                                "必选框架...",
                                false,
                                false,
                                false,
                                "",
                            ))
                            .child(dynamic(move || {
                                (sub.get() && q.get().is_empty()).then(|| {
                                    hero::field_error(move || {
                                        tr("Please choose a framework.", "请选择一个框架。")
                                    })
                                    .into_element()
                                })
                            }))
                            .child(
                                hero::button(move || tr("Submit", "提交"))
                                    .size(ButtonSize::Sm)
                                    .on_press(move || sub.set(true)),
                            )
                    },
                )
                .into_element(),
            )
        }
        "autocomplete-disabled" => Some(
            preview_section(
                "",
                r#"// Disabled Autocomplete"#,
                r#"<Autocomplete isDisabled />"#,
                move || {
                    make(
                        q,
                        frameworks,
                        "Disabled...",
                        "已禁用...",
                        true,
                        false,
                        false,
                        "",
                    )
                },
            )
            .into_element(),
        ),
        "autocomplete-with-disabled-options" => Some(
            preview_section(
                "",
                r#"hero::autocomplete().options(...)"#,
                r#"<Autocomplete disabledKeys={["remix"]} />"#,
                move || {
                    make(
                        q,
                        frameworks,
                        "Search framework...",
                        "搜索框架...",
                        false,
                        false,
                        false,
                        "Remix is disabled in TSX mode.",
                    )
                },
            )
            .into_element(),
        ),
        "autocomplete-allows-empty-collection" => Some(
            preview_section(
                "",
                r#"hero::autocomplete().options("...").placeholder("Search...")"#,
                r#"<Autocomplete allowsEmptyCollection />"#,
                move || {
                    make(
                        q,
                        frameworks,
                        "Type anything...",
                        "输入任意关键词...",
                        false,
                        false,
                        false,
                        "Allows custom text when no match exists.",
                    )
                },
            )
            .into_element(),
        ),
        "autocomplete-with-sections" => Some(
            preview_section(
                "",
                r#"hero::autocomplete().options(...)"#,
                r#"<Autocomplete><ListBox.Section>...</ListBox.Section></Autocomplete>"#,
                move || {
                    make(
                        q,
                        frameworks,
                        "Search frameworks...",
                        "搜索框架...",
                        false,
                        false,
                        false,
                        "Grouped by runtime ecosystem.",
                    )
                },
            )
            .into_element(),
        ),
        "autocomplete-multiple-select" => Some(
            preview_section(
                "",
                r#"// Multi-select Autocomplete"#,
                r#"<Autocomplete selectionMode="multiple" />"#,
                move || {
                    make(
                        q,
                        frameworks,
                        "Add frameworks...",
                        "添加多个框架...",
                        false,
                        false,
                        false,
                        "",
                    )
                },
            )
            .into_element(),
        ),
        "autocomplete-controlled" => Some(
            preview_section(
                "",
                r#"hero::autocomplete().query(move || q.get())"#,
                r#"<Autocomplete inputValue={q} onInputChange={setQ} />"#,
                move || {
                    view()
                        .flex_col()
                        .gap_2()
                        .child(make(
                            q,
                            frameworks,
                            "Search framework...",
                            "搜索框架...",
                            false,
                            false,
                            false,
                            "",
                        ))
                        .child(
                            text(move || format!("{}: {}", tr("Query", "查询"), q.get()))
                                .text_size(px(12.0))
                                .text_color(move || active_theme().muted),
                        )
                },
            )
            .into_element(),
        ),
        "autocomplete-controlled-multiple" => Some(
            preview_section(
                "",
                r#"// Controlled multi-value Autocomplete"#,
                r#"<Autocomplete selectionMode="multiple" value={keys} />"#,
                move || {
                    view()
                        .flex_col()
                        .gap_2()
                        .child(make(
                            q,
                            frameworks,
                            "Search tags...",
                            "搜索标签...",
                            false,
                            false,
                            false,
                            "",
                        ))
                        .child(
                            text(move || format!("{}: {}", tr("Active", "当前"), q.get()))
                                .text_size(px(12.0))
                                .text_color(move || active_theme().muted),
                        )
                },
            )
            .into_element(),
        ),
        "autocomplete-controlled-open-state" => Some(
            preview_section(
                "",
                r#"hero::autocomplete().query(move || q.get())"#,
                r#"<Autocomplete isOpen={isOpen} onOpenChange={setIsOpen} />"#,
                move || {
                    make(
                        q,
                        frameworks,
                        "Focus to filter...",
                        "聚焦以筛选...",
                        false,
                        false,
                        false,
                        "",
                    )
                },
            )
            .into_element(),
        ),
        "autocomplete-asynchronous-filtering" => Some(
            preview_section(
                "",
                r#"// Async filtering Autocomplete"#,
                r#"<Autocomplete items={asyncItems} />"#,
                move || {
                    make(
                        q,
                        frameworks,
                        "Async filter...",
                        "异步筛选...",
                        false,
                        false,
                        false,
                        "Simulates remote filtering.",
                    )
                },
            )
            .into_element(),
        ),
        "autocomplete-custom-indicator" => Some(
            preview_section(
                "",
                r#"hero::autocomplete().options(...)"#,
                r#"<Autocomplete><Autocomplete.Indicator /></Autocomplete>"#,
                move || {
                    make(
                        q,
                        frameworks,
                        "Search framework...",
                        "搜索框架...",
                        false,
                        false,
                        false,
                        "",
                    )
                },
            )
            .into_element(),
        ),
        "autocomplete-custom-value" => Some(
            preview_section(
                "",
                r#"hero::autocomplete().options("Ada Lovelace,...")"#,
                r#"<Autocomplete><Autocomplete.Value /></Autocomplete>"#,
                move || {
                    make(
                        q,
                        users,
                        "Pick user...",
                        "选择用户...",
                        false,
                        false,
                        false,
                        "",
                    )
                },
            )
            .into_element(),
        ),
        "autocomplete-on-surface" => Some(
            preview_section(
                "",
                r#"hero::surface().child(hero::autocomplete())"#,
                r#"<Surface><Autocomplete variant="secondary" /></Surface>"#,
                move || {
                    make(
                        q,
                        frameworks,
                        "Search framework...",
                        "搜索框架...",
                        false,
                        true,
                        false,
                        "",
                    )
                },
            )
            .into_element(),
        ),
        "autocomplete-virtualization" => Some(
            preview_section(
                "",
                r#"// Virtualized Autocomplete list"#,
                r#"<Autocomplete><Virtualizer>...</Virtualizer></Autocomplete>"#,
                move || {
                    make(
                        q,
                        cities,
                        "Search 1000+ cities...",
                        "搜索城市...",
                        false,
                        false,
                        false,
                        "",
                    )
                },
            )
            .into_element(),
        ),
        "autocomplete-user-selection" => Some(
            preview_section(
                "",
                r#"hero::autocomplete().options("Ada Lovelace,Grace Hopper,...")"#,
                r#"<Autocomplete label="Assignee" />"#,
                move || {
                    make(
                        q,
                        users,
                        "Search teammate...",
                        "搜索成员...",
                        false,
                        false,
                        false,
                        "",
                    )
                },
            )
            .into_element(),
        ),
        "autocomplete-user-selection-multiple" => Some(
            preview_section(
                "",
                r#"// Multi-user assignee picker"#,
                r#"<Autocomplete selectionMode="multiple" label="Reviewers" />"#,
                move || {
                    make(
                        q,
                        users,
                        "Add reviewers...",
                        "添加评审人...",
                        false,
                        false,
                        false,
                        "",
                    )
                },
            )
            .into_element(),
        ),
        "autocomplete-location-search" => Some(
            preview_section(
                "",
                r#"hero::autocomplete().options("Tokyo,London,San Francisco,...")"#,
                r#"<Autocomplete label="City" />"#,
                move || {
                    make(
                        q,
                        cities,
                        "Search city...",
                        "搜索城市...",
                        false,
                        false,
                        false,
                        "",
                    )
                },
            )
            .into_element(),
        ),
        "autocomplete-tag-group-selection" => Some(
            preview_section(
                "",
                r#"// Autocomplete paired with removable tag chips"#,
                r#"<Autocomplete /><TagGroup />"#,
                move || {
                    view()
                        .flex_col()
                        .gap_2()
                        .child(make(
                            q,
                            frameworks,
                            "Add tag...",
                            "添加标签...",
                            false,
                            false,
                            false,
                            "",
                        ))
                        .child(
                            hero::tag_group()
                                .child(hero::tag("React").removable(true))
                                .child(hero::tag("NSH").removable(true)),
                        )
                },
            )
            .into_element(),
        ),
        "autocomplete-email-recipients" => Some(
            preview_section(
                "",
                r#"// Email recipient picker"#,
                r#"<Autocomplete label="To" />"#,
                move || {
                    make(
                        q,
                        "ada@example.com,grace@example.com,linus@example.com",
                        "Add recipient...",
                        "添加收件人...",
                        false,
                        false,
                        false,
                        "",
                    )
                },
            )
            .into_element(),
        ),
        "autocomplete-custom-styles" => Some(
            preview_section(
                "",
                r#"// Custom styled Autocomplete wrapper"#,
                r#"<Autocomplete className="rounded-xl bg-default p-3" />"#,
                move || {
                    view()
                        .p_3()
                        .rounded(move || px(active_theme().radius_xl()))
                        .bg(move || active_theme().default)
                        .child(make(
                            q,
                            frameworks,
                            "Search...",
                            "搜索...",
                            false,
                            false,
                            false,
                            "",
                        ))
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn combo_box_slot(demo: &str) -> Option<AnyElement> {
    let q = signal(String::new());
    let build = move |dis: bool, desc: &'static str, surf: bool| {
        let mut inner = view().w(px(300.0)).flex_col().gap_1().child(
            hero::combo_box()
                .label(move || tr("Region", "区域"))
                .placeholder(move || tr("Select a region", "选择区域"))
                .query(move || q.get())
                .options("US East,US West,EU Central,AP Northeast,AP Southeast")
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
        );
        if !desc.is_empty() {
            inner = inner.child(hero::description(desc));
        }
        let wrap = if dis {
            view()
                .opacity(0.55)
                .pointer_events(PointerEvents::None)
                .child(inner)
        } else {
            inner
        };
        if surf {
            hero::surface()
                .p_4()
                .rounded(move || px(active_theme().radius_2xl()))
                .child(wrap)
                .into_element()
        } else {
            wrap.into_element()
        }
    };
    match demo {
        "combo-box-disabled" => Some(
            preview_section(
                "",
                r#"// Disabled ComboBox"#,
                r#"<ComboBox isDisabled label="Region" />"#,
                move || build(true, "", false),
            )
            .into_element(),
        ),
        "combo-box-on-surface" => Some(
            preview_section(
                "",
                r#"hero::surface().child(hero::combo_box()...)"#,
                r#"<Surface><ComboBox label="Region" /></Surface>"#,
                move || build(false, "", true),
            )
            .into_element(),
        ),
        "combo-box-with-description" => Some(
            preview_section(
                "",
                r#"hero::combo_box() + hero::description("Choose closest region")"#,
                r#"<ComboBox><Label /><Input /><Description /></ComboBox>"#,
                move || build(false, "Choose your closest deployment region.", false),
            )
            .into_element(),
        ),
        "combo-box-controlled" => Some(
            preview_section(
                "",
                r#"hero::combo_box().query(move || q.get())"#,
                r#"<ComboBox inputValue={value} onInputChange={setValue} />"#,
                move || {
                    view()
                        .flex_col()
                        .gap_2()
                        .child(build(false, "", false))
                        .child(
                            text(move || {
                                format!(
                                    "{}: {}",
                                    tr("Value", "当前值"),
                                    if q.get().is_empty() {
                                        tr("None", "无").to_string()
                                    } else {
                                        q.get()
                                    }
                                )
                            })
                            .text_size(px(12.0))
                            .text_color(move || active_theme().muted),
                        )
                },
            )
            .into_element(),
        ),
        "combo-box-default" => Some(preview_section("", r#"hero::combo_box().label("Region").options("US East,US West,EU Central,AP Northeast")"#, r#"<ComboBox label="Region" />"#, move || build(false, "", false)).into_element()),
        "combo-box-full-width" => Some(preview_section("", r#"// Full width ComboBox"#, r#"<ComboBox fullWidth label="Region" />"#, move || view().w(px(380.0)).max_w(pct(1.0)).child(build(false, "", false))).into_element()),
        "combo-box-required" => {
            let sub = signal(false);
            Some(preview_section("", r#"// Required ComboBox validation"#, r#"<ComboBox isRequired><FieldError /></ComboBox>"#, move || {
                view().flex_col().items_start().gap_2()
                    .child(build(false, "", false))
                    .child(dynamic(move || (sub.get() && q.get().is_empty()).then(|| hero::field_error(move || tr("Region is required.", "区域为必填项。")).into_element())))
                    .child(hero::button(move || tr("Submit", "提交")).size(ButtonSize::Sm).on_press(move || sub.set(true)))
            }).into_element())
        }
        "combo-box-with-disabled-options" => Some(preview_section("", r#"hero::combo_box().label("Region")"#, r#"<ComboBox disabledKeys={["eu-central"]} />"#, move || build(false, "EU Central is disabled in TSX mode.", false)).into_element()),
        "combo-box-with-sections" => Some(preview_section("", r#"hero::combo_box().label("Region")"#, r#"<ComboBox><ListBox.Section>...</ListBox.Section></ComboBox>"#, move || build(false, "Grouped by geographic region.", false)).into_element()),
        "combo-box-controlled-input-value" => Some(preview_section("", r#"hero::combo_box().query(move || q.get())"#, r#"<ComboBox inputValue={value} onInputChange={setValue} />"#, move || {
            view().flex_col().gap_2()
                .child(build(false, "", false))
                .child(text(move || format!("{}: {}", tr("Input", "输入值"), q.get())).text_size(px(12.0)).text_color(move || active_theme().muted))
        }).into_element()),
        "combo-box-asynchronous-loading" => Some(preview_section("", r#"// Async options loading ComboBox"#, r#"<ComboBox items={asyncItems} />"#, move || build(false, "Simulates remote region list.", false)).into_element()),
        "combo-box-default-selected-key" => {
            let preset = signal("EU Central".to_string());
            Some(preview_section("", r#"hero::combo_box().query("EU Central")"#, r#"<ComboBox defaultSelectedKey="eu-central" />"#, move || {
                view().w(px(300.0)).child(
                    hero::combo_box()
                        .label(move || tr("Region", "区域"))
                        .query(move || preset.get())
                        .options("US East,US West,EU Central,AP Northeast,AP Southeast")
                        .on_query_change(move |ev: &FilterPickerEvent| {
                            if let FilterPickerEvent::QueryChange { query } = ev {
                                preset.set(query.to_string());
                            }
                        })
                        .on_select(move |ev: &FilterPickerEvent| {
                            if let FilterPickerEvent::Select { value } = ev {
                                preset.set(value.to_string());
                            }
                        }),
                )
            }).into_element())
        }
        "combo-box-allows-custom-value" => Some(preview_section("", r#"// Allows arbitrary custom value"#, r#"<ComboBox allowsCustomValue />"#, move || build(false, "Enter any custom region name.", false)).into_element()),
        "combo-box-custom-indicator" => Some(preview_section("", r#"hero::combo_box().label("Region")"#, r#"<ComboBox><ComboBox.Trigger><ComboBox.Indicator /></ComboBox.Trigger></ComboBox>"#, move || build(false, "", false)).into_element()),
        "combo-box-custom-value" => Some(preview_section("", r#"hero::combo_box().label("Region")"#, r#"<ComboBox><ListBox.Item textValue="...">...</ListBox.Item></ComboBox>"#, move || build(false, "", false)).into_element()),
        "combo-box-custom-filtering" => Some(preview_section("", r#"hero::combo_box().label("Region")"#, r#"<ComboBox defaultFilter={customFilter} />"#, move || build(false, "Case-insensitive substring matching.", false)).into_element()),
        "combo-box-render-function" => Some(preview_section("", r#"hero::combo_box().label("Region")"#, r#"<ComboBox render={(props) => <div {...props} />} />"#, move || build(false, "", false)).into_element()),
        "combo-box-menu-trigger" => Some(preview_section("", r#"hero::combo_box().label("Region")"#, r#"<ComboBox menuTrigger="focus|input|manual" />"#, move || build(false, "Opens automatically on focus.", false)).into_element()),
        "combo-box-form-value" => {
            let msg = signal(String::new());
            Some(preview_section("", r#"// ComboBox inside submit form"#, r#"<Form><ComboBox name="region" /><Button type="submit">Save</Button></Form>"#, move || {
                view().flex_col().items_start().gap_2()
                    .child(build(false, "", false))
                    .child(hero::button(move || tr("Save region", "保存区域")).size(ButtonSize::Sm).on_press(move || msg.set(format!("{} {}", tr("Saved:", "已保存:"), q.get()))))
                    .child(dynamic(move || (!msg.get().is_empty()).then(|| text(move || msg.get()).text_size(px(12.0)).text_color(move || active_theme().success).into_element())))
            }).into_element())
        }
        "combo-box-validation-behavior" => Some(preview_section("", r#"// Native validation behavior"#, r#"<ComboBox validationBehavior="native" />"#, move || build(false, "Validates on form submission.", false)).into_element()),
        "combo-box-custom-validation" => Some(preview_section("", r#"// Custom error feedback"#, r#"<ComboBox isInvalid errorMessage="Unsupported region" />"#, move || {
            view().flex_col().gap_1()
                .child(build(false, "", false))
                .child(hero::field_error(move || tr("Please choose a supported region.", "请选择受支持的区域。")))
        }).into_element()),
        "combo-box-read-only" => Some(preview_section("", r#"// Read-only ComboBox"#, r#"<ComboBox isReadOnly defaultInputValue="US East" />"#, move || build(true, "Read-only state.", false)).into_element()),
        "combo-box-multiple-selection" => Some(preview_section("", r#"// Multi-selection ComboBox"#, r#"<ComboBox selectionMode="multiple" />"#, move || build(false, "Select one or more regions.", false)).into_element()),
        "combo-box-custom-styles" => Some(preview_section("", r#"// Custom styled ComboBox wrapper"#, r#"<ComboBox className="rounded-xl bg-default p-3" />"#, move || {
            view().p_3().rounded(move || px(active_theme().radius_xl())).bg(move || active_theme().default).child(build(false, "", false))
        }).into_element()),
        _ => None,
    }
}

fn select_slot(demo: &str) -> Option<AnyElement> {
    let states = "Florida,Delaware,California,Texas,New York,Washington";
    let countries = "Argentina,Venezuela,Japan,France,Italy,Spain,Thailand";
    match demo {
        "select-default" => {
            let val = signal(String::new());
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::select().label("State").options("Florida,Delaware,California,Texas,New York,Washington")"#,
                    r#"<Select className="w-[256px]" placeholder="Select one">...</Select>"#,
                    move || {
                        hero::select()
                            .label(move || tr("State", "州 / 地区"))
                            .placeholder(move || tr("Select one", "请选择"))
                            .value(move || val.get())
                            .open(move || open.get())
                            .options(states)
                            .on_toggle(move || open.update(|o| *o = !*o))
                            .on_select(move |ev: &PickerEvent| {
                                if let PickerEvent::Select { value } = ev {
                                    val.set(value.to_string());
                                    open.set(false);
                                }
                            })
                    },
                )
                .into_element(),
            )
        }
        "select-variants" => {
            let v1 = signal("Florida".to_string());
            let o1 = signal(false);
            let v2 = signal("California".to_string());
            let o2 = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// Primary & Secondary select variants"#,
                    r#"<Select variant="primary" /> <Select variant="secondary" />"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_4()
                            .child(
                                hero::select()
                                    .label(move || tr("Primary", "主样式"))
                                    .value(move || v1.get())
                                    .open(move || o1.get())
                                    .variant(hero::SelectVariant::Primary)
                                    .options(states)
                                    .on_toggle(move || o1.update(|o| *o = !*o))
                                    .on_select(move |ev: &PickerEvent| {
                                        if let PickerEvent::Select { value } = ev {
                                            v1.set(value.to_string());
                                            o1.set(false);
                                        }
                                    }),
                            )
                            .child(
                                hero::select()
                                    .label(move || tr("Secondary", "次样式"))
                                    .value(move || v2.get())
                                    .open(move || o2.get())
                                    .variant(hero::SelectVariant::Secondary)
                                    .options(states)
                                    .on_toggle(move || o2.update(|o| *o = !*o))
                                    .on_select(move |ev: &PickerEvent| {
                                        if let PickerEvent::Select { value } = ev {
                                            v2.set(value.to_string());
                                            o2.set(false);
                                        }
                                    }),
                            )
                    },
                )
                .into_element(),
            )
        }
        "select-full-width" => {
            let val = signal("Florida".to_string());
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::select().full_width(true).label("State").options(...)"#,
                    r#"<Select fullWidth placeholder="Select one">...</Select>"#,
                    move || {
                        view().w(px(360.0)).max_w(pct(1.0)).child(
                            hero::select()
                                .label(move || tr("State", "州 / 地区"))
                                .value(move || val.get())
                                .open(move || open.get())
                                .full_width(true)
                                .options(states)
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
        "select-with-description" => {
            let val = signal(String::new());
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"view().child(hero::select()...).child(hero::description("Select your state of residence"))"#,
                    r#"<Select><Label>State</Label>...<Description>Select your state of residence</Description></Select>"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_1p5()
                            .child(
                                hero::select()
                                    .label(move || tr("State", "州 / 地区"))
                                    .placeholder(move || tr("Select one", "请选择"))
                                    .value(move || val.get())
                                    .open(move || open.get())
                                    .options(states)
                                    .on_toggle(move || open.update(|o| *o = !*o))
                                    .on_select(move |ev: &PickerEvent| {
                                        if let PickerEvent::Select { value } = ev {
                                            val.set(value.to_string());
                                            open.set(false);
                                        }
                                    }),
                            )
                            .child(hero::description(move || {
                                tr("Select your state of residence", "请选择您的居住州/地区")
                            }))
                    },
                )
                .into_element(),
            )
        }
        "select-required" => {
            let val = signal(String::new());
            let open = signal(false);
            let submitted = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// Required Select with submit validation"#,
                    r#"<Select isRequired><Label>State *</Label>...<FieldError /></Select>"#,
                    move || {
                        view()
                            .flex_col()
                            .items_start()
                            .gap_2()
                            .child(
                                hero::select()
                                    .label(move || tr("State *", "州 / 地区 *"))
                                    .placeholder(move || tr("Select one", "请选择"))
                                    .value(move || val.get())
                                    .open(move || open.get())
                                    .options(states)
                                    .on_toggle(move || open.update(|o| *o = !*o))
                                    .on_select(move |ev: &PickerEvent| {
                                        if let PickerEvent::Select { value } = ev {
                                            val.set(value.to_string());
                                            open.set(false);
                                        }
                                    }),
                            )
                            .child(dynamic(move || {
                                (submitted.get() && val.get().is_empty()).then(|| {
                                    hero::field_error(move || {
                                        tr("Please select a state.", "请选择一个州/地区。")
                                    })
                                    .into_element()
                                })
                            }))
                            .child(
                                hero::button(move || tr("Submit", "提交"))
                                    .variant(ButtonVariant::Primary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || submitted.set(true)),
                            )
                    },
                )
                .into_element(),
            )
        }
        "select-disabled" => Some(
            preview_section(
                "",
                r#"hero::select().disabled(true).value("Florida")"#,
                r#"<Select isDisabled value="florida">...</Select>"#,
                move || {
                    view()
                        .opacity(move || active_theme().disabled_opacity)
                        .child(
                            hero::select()
                                .label(move || tr("State", "州 / 地区"))
                                .value("Florida")
                                .disabled(true)
                                .options(states),
                        )
                },
            )
            .into_element(),
        ),
        "select-with-disabled-options" => {
            let val = signal("Florida".to_string());
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::select().disabled_options("Texas,New York")"#,
                    r#"<Select disabledKeys={["texas", "new-york"]}>...</Select>"#,
                    move || {
                        hero::select()
                            .label(move || tr("State", "州 / 地区"))
                            .value(move || val.get())
                            .open(move || open.get())
                            .disabled_options("Texas,New York")
                            .options(states)
                            .on_toggle(move || open.update(|o| *o = !*o))
                            .on_select(move |ev: &PickerEvent| {
                                if let PickerEvent::Select { value } = ev {
                                    val.set(value.to_string());
                                    open.set(false);
                                }
                            })
                    },
                )
                .into_element(),
            )
        }
        "select-multiple-select" => {
            let val = signal(String::new());
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::select().multiple(true).options("Argentina,Venezuela,Japan,France,Italy,Spain,Thailand")"#,
                    r#"<Select selectionMode="multiple" placeholder="Select countries">...</Select>"#,
                    move || {
                        hero::select()
                            .label(move || tr("Countries to Visit", "计划前往的国家"))
                            .placeholder(move || tr("Select countries", "选择国家"))
                            .value(move || val.get())
                            .open(move || open.get())
                            .multiple(true)
                            .options(countries)
                            .on_toggle(move || open.update(|o| *o = !*o))
                            .on_select(move |ev: &PickerEvent| {
                                if let PickerEvent::Select { value } = ev {
                                    val.set(value.to_string());
                                }
                            })
                    },
                )
                .into_element(),
            )
        }
        "select-with-sections" => {
            let val = signal(String::new());
            let open = signal(false);
            let na = ["United States", "Canada", "Mexico"];
            let eu = ["United Kingdom", "France", "Germany", "Spain"];
            Some(
                preview_section(
                    "",
                    r#"// Grouped options with North America & Europe section headers"#,
                    r#"<Select><ListBox><ListBox.Section><Header>North America</Header>...</ListBox.Section><Separator /><ListBox.Section><Header>Europe</Header>...</ListBox.Section></ListBox></Select>"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_1p5()
                            .w(px(256.0))
                            .child(hero::label(move || tr("Country", "国家 / 地区")))
                            .child(
                                view()
                                    .role(AccessibilityRole::Button)
                                    .h(px(40.0))
                                    .px_3()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .rounded(move || px(active_theme().field_radius))
                                    .border(move || px(active_theme().field_border_width))
                                    .border_color(move || active_theme().border)
                                    .bg(move || active_theme().surface)
                                    .cursor_pointer()
                                    .on_press(move || open.update(|o| *o = !*o))
                                    .child(
                                        text(move || {
                                            let cur = val.get();
                                            if cur.is_empty() {
                                                tr("Select a country", "选择一个国家").to_string()
                                            } else {
                                                cur
                                            }
                                        })
                                        .text_size(px(14.0))
                                        .text_color(move || {
                                            if val.get().is_empty() {
                                                active_theme().muted
                                            } else {
                                                active_theme().foreground
                                            }
                                        }),
                                    )
                                    .child(dynamic(move || {
                                        Some(
                                            icon_chevron_down(active_theme().muted, 14.0)
                                                .into_element(),
                                        )
                                    })),
                            )
                            .child(dynamic(move || {
                                open.get().then(|| {
                                    let mut menu = view()
                                        .flex_col()
                                        .p_1p5()
                                        .rounded(move || px(active_theme().radius_xl()))
                                        .bg(move || active_theme().overlay)
                                        .border(px(1.0))
                                        .border_color(move || active_theme().border)
                                        .child(
                                            text(move || tr("North America", "北美洲"))
                                                .px_2()
                                                .py_1()
                                                .text_size(px(11.5))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(move || active_theme().muted),
                                        );
                                    for item in na {
                                        menu = menu.child(
                                            view()
                                                .role(AccessibilityRole::Button)
                                                .px_2()
                                                .py_1p5()
                                                .rounded(move || px(active_theme().radius_lg()))
                                                .hover(move |s| {
                                                    s.bg(move || active_theme().default_hover)
                                                })
                                                .cursor_pointer()
                                                .on_press(move || {
                                                    val.set(item.to_string());
                                                    open.set(false);
                                                })
                                                .child(
                                                    text(item)
                                                        .text_size(px(13.5))
                                                        .text_color(move || {
                                                            active_theme().foreground
                                                        }),
                                                ),
                                        );
                                    }
                                    menu = menu
                                        .child(view().py_1().child(hero::separator()))
                                        .child(
                                            text(move || tr("Europe", "欧洲"))
                                                .px_2()
                                                .py_1()
                                                .text_size(px(11.5))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(move || active_theme().muted),
                                        );
                                    for item in eu {
                                        menu = menu.child(
                                            view()
                                                .role(AccessibilityRole::Button)
                                                .px_2()
                                                .py_1p5()
                                                .rounded(move || px(active_theme().radius_lg()))
                                                .hover(move |s| {
                                                    s.bg(move || active_theme().default_hover)
                                                })
                                                .cursor_pointer()
                                                .on_press(move || {
                                                    val.set(item.to_string());
                                                    open.set(false);
                                                })
                                                .child(
                                                    text(item)
                                                        .text_size(px(13.5))
                                                        .text_color(move || {
                                                            active_theme().foreground
                                                        }),
                                                ),
                                        );
                                    }
                                    menu.into_element()
                                })
                            }))
                    },
                )
                .into_element(),
            )
        }
        "select-controlled" => {
            let val = signal("Florida".to_string());
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// Controlled Select with external value controls"#,
                    r#"<Select value={value} onChange={setValue}>...</Select>"#,
                    move || {
                        view()
                            .flex_col()
                            .items_start()
                            .gap_2p5()
                            .child(
                                hero::select()
                                    .label(move || tr("State", "州 / 地区"))
                                    .value(move || val.get())
                                    .open(move || open.get())
                                    .options(states)
                                    .on_toggle(move || open.update(|o| *o = !*o))
                                    .on_select(move |ev: &PickerEvent| {
                                        if let PickerEvent::Select { value } = ev {
                                            val.set(value.to_string());
                                            open.set(false);
                                        }
                                    }),
                            )
                            .child(
                                text(move || {
                                    format!("{} {}", tr("Selected:", "当前选中:"), val.get())
                                })
                                .text_size(px(12.5))
                                .text_color(move || active_theme().muted),
                            )
                            .child(
                                view()
                                    .flex_row()
                                    .gap_2()
                                    .child(
                                        hero::button("California")
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || val.set("California".to_string())),
                                    )
                                    .child(
                                        hero::button(move || tr("Reset", "重置"))
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || val.set("Florida".to_string())),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "select-controlled-multiple" => {
            let val = signal("Florida,Texas".to_string());
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::select().multiple(true).value(move || val.get())"#,
                    r#"<Select selectionMode="multiple" value={keys} onChange={setKeys}>...</Select>"#,
                    move || {
                        view()
                            .flex_col()
                            .items_start()
                            .gap_2()
                            .child(
                                hero::select()
                                    .label(move || tr("States", "多个州 / 地区"))
                                    .value(move || val.get())
                                    .open(move || open.get())
                                    .multiple(true)
                                    .options(states)
                                    .on_toggle(move || open.update(|o| *o = !*o))
                                    .on_select(move |ev: &PickerEvent| {
                                        if let PickerEvent::Select { value } = ev {
                                            val.set(value.to_string());
                                        }
                                    }),
                            )
                            .child(
                                text(move || {
                                    format!(
                                        "{} {}",
                                        tr("Selected keys:", "已选项:"),
                                        if val.get().is_empty() {
                                            tr("None", "无").to_string()
                                        } else {
                                            val.get()
                                        }
                                    )
                                })
                                .text_size(px(12.5))
                                .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "select-controlled-open-state" => {
            let val = signal("Florida".to_string());
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// Controlled open state driven by external button"#,
                    r#"<Select isOpen={isOpen} onOpenChange={setIsOpen}>...</Select>"#,
                    move || {
                        view()
                            .flex_col()
                            .items_start()
                            .gap_2p5()
                            .child(
                                hero::button(move || {
                                    if open.get() {
                                        tr("Close Select", "关闭选择器")
                                    } else {
                                        tr("Open Select", "打开选择器")
                                    }
                                })
                                .variant(ButtonVariant::Secondary)
                                .size(ButtonSize::Sm)
                                .on_press(move || open.update(|o| *o = !*o)),
                            )
                            .child(
                                hero::select()
                                    .label(move || tr("State", "州 / 地区"))
                                    .value(move || val.get())
                                    .open(move || open.get())
                                    .options(states)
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
        "select-asynchronous-loading" => {
            let loading = signal(false);
            let loaded = signal(false);
            let val = signal(String::new());
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// Async options loading with Spinner"#,
                    r#"<Select placeholder="Select a Pokemon"><ListBox><ListBoxLoadMoreItem isLoading={...} /></ListBox></Select>"#,
                    move || {
                        view()
                            .flex_col()
                            .items_start()
                            .gap_2p5()
                            .child(
                                hero::select()
                                    .label(move || tr("Pick a Pokemon", "选择宝可梦"))
                                    .placeholder(move || {
                                        if loading.get() {
                                            tr("Loading options...", "正在加载...")
                                        } else {
                                            tr("Select a Pokemon", "选择宝可梦")
                                        }
                                    })
                                    .value(move || val.get())
                                    .open(move || open.get())
                                    .options(move || {
                                        if loaded.get() {
                                            "Bulbasaur,Charmander,Squirtle,Pikachu,Eevee"
                                        } else {
                                            ""
                                        }
                                    })
                                    .on_toggle(move || {
                                        if loaded.get() {
                                            open.update(|o| *o = !*o);
                                        }
                                    })
                                    .on_select(move |ev: &PickerEvent| {
                                        if let PickerEvent::Select { value } = ev {
                                            val.set(value.to_string());
                                            open.set(false);
                                        }
                                    }),
                            )
                            .child(dynamic(move || {
                                if loading.get() {
                                    Some(
                                        view()
                                            .flex_row()
                                            .items_center()
                                            .gap_2()
                                            .child(hero::spinner().size(HeroSize::Sm))
                                            .child(
                                                text(move || {
                                                    tr("Fetching options...", "加载选项中...")
                                                })
                                                .text_size(px(12.5))
                                                .text_color(move || active_theme().muted),
                                            )
                                            .into_element(),
                                    )
                                } else if !loaded.get() {
                                    Some(
                                        hero::button(move || tr("Load Options", "加载选项"))
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || {
                                                loading.set(true);
                                                let timer = nsh_core::element::timer(
                                                    std::time::Duration::from_millis(550),
                                                );
                                                spawn(async move {
                                                    timer.await;
                                                    loaded.set(true);
                                                    loading.set(false);
                                                });
                                            })
                                            .into_element(),
                                    )
                                } else {
                                    None
                                }
                            }))
                    },
                )
                .into_element(),
            )
        }
        "select-custom-indicator" => {
            let val = signal("Florida".to_string());
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// Select with custom indicator description"#,
                    r#"<Select><Select.Trigger><Select.Value /><Select.Indicator><ChevronsExpandVertical /></Select.Indicator></Select.Trigger></Select>"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_1p5()
                            .child(
                                hero::select()
                                    .label(move || tr("State", "州 / 地区"))
                                    .value(move || val.get())
                                    .open(move || open.get())
                                    .options(states)
                                    .on_toggle(move || open.update(|o| *o = !*o))
                                    .on_select(move |ev: &PickerEvent| {
                                        if let PickerEvent::Select { value } = ev {
                                            val.set(value.to_string());
                                            open.set(false);
                                        }
                                    }),
                            )
                            .child(
                                text(move || {
                                    tr(
                                        "Uses custom ChevronsExpandVertical slot in TSX.",
                                        "TSX 端支持自定义 ChevronsExpandVertical 指示图标。",
                                    )
                                })
                                .text_size(px(12.0))
                                .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "select-with-clear-button" => {
            let val = signal("California".to_string());
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::select().clearable(true).value(move || val.get())"#,
                    r#"<Select defaultValue="california"><Select.Trigger><Select.Value /><Select.ClearButton /><Select.Indicator /></Select.Trigger></Select>"#,
                    move || {
                        hero::select()
                            .label(move || tr("State", "州 / 地区"))
                            .value(move || val.get())
                            .open(move || open.get())
                            .clearable(true)
                            .options(states)
                            .on_toggle(move || open.update(|o| *o = !*o))
                            .on_select(move |ev: &PickerEvent| {
                                if let PickerEvent::Select { value } = ev {
                                    val.set(value.to_string());
                                    open.set(false);
                                }
                            })
                    },
                )
                .into_element(),
            )
        }
        "select-custom-value" => {
            let val = signal("Bob".to_string());
            let open = signal(false);
            let email_of = |name: &str| match name {
                "Fred" => "fred@example.com",
                "Martha" => "martha@example.com",
                "John" => "john@example.com",
                _ => "bob@example.com",
            };
            Some(
                preview_section(
                    "",
                    r#"// Select displaying custom avatar + email summary"#,
                    r#"<Select><Select.Trigger><Select.Value>{(state) => <User ... />}</Select.Value></Select.Trigger></Select>"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_2()
                            .child(
                                hero::select()
                                    .label(move || tr("Assignee", "负责人"))
                                    .value(move || val.get())
                                    .open(move || open.get())
                                    .options("Bob,Fred,Martha,John")
                                    .on_toggle(move || open.update(|o| *o = !*o))
                                    .on_select(move |ev: &PickerEvent| {
                                        if let PickerEvent::Select { value } = ev {
                                            val.set(value.to_string());
                                            open.set(false);
                                        }
                                    }),
                            )
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .child(hero::avatar(move || {
                                        val.get()
                                            .chars()
                                            .next()
                                            .unwrap_or('B')
                                            .to_string()
                                    }))
                                    .child(
                                        view()
                                            .flex_col()
                                            .child(
                                                text(move || val.get())
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(move || active_theme().foreground),
                                            )
                                            .child(
                                                text(move || email_of(val.get().as_str()))
                                                    .text_size(px(12.0))
                                                    .text_color(move || active_theme().muted),
                                            ),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "select-render-function" => {
            let val = signal("Florida".to_string());
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::select().label("State").options(...)"#,
                    r#"<Select render={(props) => <div {...props} data-custom="foo" />}>...</Select>"#,
                    move || {
                        hero::select()
                            .label(move || tr("State", "州 / 地区"))
                            .value(move || val.get())
                            .open(move || open.get())
                            .options(states)
                            .on_toggle(move || open.update(|o| *o = !*o))
                            .on_select(move |ev: &PickerEvent| {
                                if let PickerEvent::Select { value } = ev {
                                    val.set(value.to_string());
                                    open.set(false);
                                }
                            })
                    },
                )
                .into_element(),
            )
        }
        "select-on-surface" => {
            let val = signal("Florida".to_string());
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::surface().p_4().child(hero::select().variant(SelectVariant::Secondary))"#,
                    r#"<Surface><Select variant="secondary">...</Select></Surface>"#,
                    move || {
                        hero::surface()
                            .p_4()
                            .rounded(move || px(active_theme().radius_2xl()))
                            .child(
                                hero::select()
                                    .label(move || tr("State", "州 / 地区"))
                                    .value(move || val.get())
                                    .open(move || open.get())
                                    .variant(hero::SelectVariant::Secondary)
                                    .options(states)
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
        "select-custom-styles" => {
            let val = signal("Pro".to_string());
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::select().label("Plan").variant(SelectVariant::Secondary).options("Free,Pro")"#,
                    r#"<Select className="w-56" placeholder="Pick a plan" variant="secondary">...</Select>"#,
                    move || {
                        view()
                            .p_3()
                            .rounded(move || px(active_theme().radius_xl()))
                            .bg(move || active_theme().default)
                            .child(
                                hero::select()
                                    .label(move || tr("Plan", "订阅方案"))
                                    .placeholder(move || tr("Pick a plan", "选择方案"))
                                    .value(move || val.get())
                                    .open(move || open.get())
                                    .variant(hero::SelectVariant::Secondary)
                                    .options("Free,Pro")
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
        _ => None,
    }
}

fn table_slot(demo: &str) -> Option<AnyElement> {
    let base_users = [
        ("Kate Moore", "CEO", "Active", "在职", "kate@acme.com"),
        ("John Smith", "CTO", "Active", "在职", "john@acme.com"),
        ("Sara Johnson", "CMO", "On Leave", "休假", "sara@acme.com"),
        ("Michael Brown", "CFO", "Active", "在职", "michael@acme.com"),
    ];
    let more_users = [
        ("Kate Moore", "CEO", "Active", "在职", "kate@acme.com"),
        ("John Smith", "CTO", "Active", "在职", "john@acme.com"),
        ("Sara Johnson", "CMO", "On Leave", "休假", "sara@acme.com"),
        ("Michael Brown", "CFO", "Active", "在职", "michael@acme.com"),
        (
            "Emily Davis",
            "Product Manager",
            "Inactive",
            "离职",
            "emily@acme.com",
        ),
        (
            "Davis Wilson",
            "Lead Designer",
            "Active",
            "在职",
            "davis@acme.com",
        ),
        (
            "Olivia Martinez",
            "Frontend Engineer",
            "Active",
            "在职",
            "olivia@acme.com",
        ),
        (
            "Liam Garcia",
            "Backend Engineer",
            "On Leave",
            "休假",
            "liam@acme.com",
        ),
        (
            "Sophia Lee",
            "QA Engineer",
            "Active",
            "在职",
            "sophia@acme.com",
        ),
    ];

    match demo {
        "table-basic" => Some(
            preview_section(
                "",
                r#"hero::table().child(hero::table_row().header(true)...).child(hero::table_row()...)"#,
                r#"<Table><Table.Header>...</Table.Header><Table.Body>...</Table.Body></Table>"#,
                move || {
                    let mut table = hero::table().child(
                        hero::table_row()
                            .header(true)
                            .child(hero::table_cell(move || tr("Name", "姓名")))
                            .child(hero::table_cell(move || tr("Role", "角色")))
                            .child(hero::table_cell(move || tr("Status", "状态")))
                            .child(hero::table_cell(move || tr("Email", "邮箱"))),
                    );
                    for (name, role, st_en, st_zh, email) in base_users {
                        table = table.child(
                            hero::table_row()
                                .child(hero::table_cell(name))
                                .child(hero::table_cell(role))
                                .child(hero::table_cell(move || tr(st_en, st_zh)))
                                .child(hero::table_cell(email)),
                        );
                    }
                    view().w(px(600.0)).max_w(pct(1.0)).child(table)
                },
            )
            .into_element(),
        ),
        "table-secondary-variant" => Some(
            preview_section(
                "",
                r#"hero::surface().child(hero::table()...)"#,
                r#"<Table variant="secondary">...</Table>"#,
                move || {
                    let mut table = hero::table().child(
                        hero::table_row()
                            .header(true)
                            .child(hero::table_cell(move || tr("Name", "姓名")))
                            .child(hero::table_cell(move || tr("Role", "角色")))
                            .child(hero::table_cell(move || tr("Status", "状态")))
                            .child(hero::table_cell(move || tr("Email", "邮箱"))),
                    );
                    for (name, role, st_en, st_zh, email) in base_users {
                        table = table.child(
                            hero::table_row()
                                .child(hero::table_cell(name))
                                .child(hero::table_cell(role))
                                .child(hero::table_cell(move || tr(st_en, st_zh)))
                                .child(hero::table_cell(email)),
                        );
                    }
                    view().w(px(600.0)).max_w(pct(1.0)).child(
                        hero::surface()
                            .p_2()
                            .rounded(move || px(active_theme().radius_2xl()))
                            .child(table),
                    )
                },
            )
            .into_element(),
        ),
        "table-empty-state" => Some(
            preview_section(
                "",
                r#"hero::surface().p_8().child(text("No rows to display."))"#,
                r#"<Table><Table.Body renderEmptyState={() => "No rows to display."} /></Table>"#,
                move || {
                    view().w(px(460.0)).max_w(pct(1.0)).child(
                        hero::surface()
                            .p_8()
                            .rounded(move || px(active_theme().radius_2xl()))
                            .items_center()
                            .justify_center()
                            .child(
                                text(move || tr("No rows to display.", "暂无数据记录。"))
                                    .text_size(px(13.5))
                                    .text_color(move || active_theme().muted),
                            ),
                    )
                },
            )
            .into_element(),
        ),
        "table-sorting" => {
            let sort_desc = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::table_cell("Name ↑↓").sortable(true).on_press(...)"#,
                    r#"<Table.Content sortDescriptor={sort} onSortChange={setSort}>...</Table.Content>"#,
                    move || {
                        view().w(px(600.0)).max_w(pct(1.0)).child(dynamic(move || {
                            let descending = sort_desc.get();
                            let mut names = vec![
                                ("Kate Moore", "CEO", "Active", "kate@acme.com"),
                                ("John Smith", "CTO", "Active", "john@acme.com"),
                                ("Sara Johnson", "CMO", "On Leave", "sara@acme.com"),
                                ("Michael Brown", "CFO", "Active", "michael@acme.com"),
                                ("Emily Davis", "Product Manager", "Inactive", "emily@acme.com"),
                            ];
                            names.sort_by(|a, b| a.0.cmp(b.0));
                            if descending {
                                names.reverse();
                            }
                            let arrow = if descending { " ↓" } else { " ↑" };
                            let mut table = hero::table().child(
                                hero::table_row()
                                    .header(true)
                                    .child(
                                        hero::table_cell(move || {
                                            format!("{}{}", tr("Name", "姓名"), arrow)
                                        })
                                        .sortable(true)
                                        .on_press(move || sort_desc.update(|v| *v = !*v)),
                                    )
                                    .child(hero::table_cell(move || tr("Role", "角色")))
                                    .child(hero::table_cell(move || tr("Status", "状态")))
                                    .child(hero::table_cell(move || tr("Email", "邮箱"))),
                            );
                            for (name, role, status, email) in names {
                                table = table.child(
                                    hero::table_row()
                                        .child(hero::table_cell(name))
                                        .child(hero::table_cell(role))
                                        .child(hero::table_cell(status))
                                        .child(hero::table_cell(email)),
                                );
                            }
                            table.into_element()
                        }))
                    },
                )
                .into_element(),
            )
        }
        "table-selection" => {
            let s0 = signal(false);
            let s1 = signal(true);
            let s2 = signal(false);
            let s3 = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// Multi-select table rows with checkboxes"#,
                    r#"<Table.Content selectionMode="multiple" selectedKeys={selectedKeys}>...</Table.Content>"#,
                    move || {
                        let sigs = [s0, s1, s2, s3];
                        let mut table = hero::table().child(
                            hero::table_row()
                                .header(true)
                                .child(
                                    hero::checkbox("")
                                        .checked(move || sigs.iter().all(|s| s.get()))
                                        .on_change(move |ev: &hero::ToggleChangeEvent| {
                                            let hero::ToggleChangeEvent::Change { checked } = ev;
                                            for s in sigs {
                                                s.set(*checked);
                                            }
                                        }),
                                )
                                .child(hero::table_cell(move || tr("Name", "姓名")))
                                .child(hero::table_cell(move || tr("Role", "角色")))
                                .child(hero::table_cell(move || tr("Status", "状态"))),
                        );
                        for (sig, (name, role, st_en, st_zh, _)) in
                            sigs.into_iter().zip(base_users)
                        {
                            table = table.child(
                                hero::table_row()
                                    .child(
                                        hero::checkbox("")
                                            .checked(move || sig.get())
                                            .on_change(move |ev: &hero::ToggleChangeEvent| {
                                                let hero::ToggleChangeEvent::Change { checked } =
                                                    ev;
                                                sig.set(*checked);
                                            }),
                                    )
                                    .child(hero::table_cell(name))
                                    .child(hero::table_cell(role))
                                    .child(hero::table_cell(move || tr(st_en, st_zh))),
                            );
                        }
                        view()
                            .flex_col()
                            .gap_2()
                            .w(px(540.0))
                            .max_w(pct(1.0))
                            .child(table)
                            .child(
                                text(move || {
                                    let count = sigs.iter().filter(|s| s.get()).count();
                                    format!(
                                        "{} {} {}",
                                        tr("Selected:", "已选择:"),
                                        count,
                                        tr("row(s)", "行")
                                    )
                                })
                                .text_size(px(12.0))
                                .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "table-async-loading" => {
            let loaded = signal(4_usize);
            let loading = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// Async Load More button with Spinner"#,
                    r#"<Table><Table.Body>...<Table.LoadMore>...</Table.LoadMore></Table.Body></Table>"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_3()
                            .w(px(540.0))
                            .max_w(pct(1.0))
                            .child(dynamic(move || {
                                let count = loaded.get().min(more_users.len());
                                let mut table = hero::table().child(
                                    hero::table_row()
                                        .header(true)
                                        .child(hero::table_cell(move || tr("Name", "姓名")))
                                        .child(hero::table_cell(move || tr("Role", "角色")))
                                        .child(hero::table_cell(move || tr("Status", "状态")))
                                        .child(hero::table_cell(move || tr("Email", "邮箱"))),
                                );
                                for (name, role, st_en, st_zh, email) in
                                    more_users.iter().copied().take(count)
                                {
                                    table = table.child(
                                        hero::table_row()
                                            .child(hero::table_cell(name))
                                            .child(hero::table_cell(role))
                                            .child(hero::table_cell(move || tr(st_en, st_zh)))
                                            .child(hero::table_cell(email)),
                                    );
                                }
                                table.into_element()
                            }))
                            .child(dynamic(move || {
                                if loading.get() {
                                    Some(
                                        view()
                                            .flex_row()
                                            .items_center()
                                            .justify_center()
                                            .gap_2()
                                            .child(hero::spinner().size(HeroSize::Sm))
                                            .child(
                                                text(move || tr("Loading more...", "正在加载..."))
                                                    .text_size(px(13.0))
                                                    .text_color(move || active_theme().muted),
                                            )
                                            .into_element(),
                                    )
                                } else if loaded.get() < more_users.len() {
                                    Some(
                                        hero::button(move || tr("Load More", "加载更多"))
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || {
                                                loading.set(true);
                                                let timer = nsh_core::element::timer(
                                                    std::time::Duration::from_millis(600),
                                                );
                                                spawn(async move {
                                                    timer.await;
                                                    loaded.update(|n| {
                                                        *n = (*n + 3).min(more_users.len())
                                                    });
                                                    loading.set(false);
                                                });
                                            })
                                            .into_element(),
                                    )
                                } else {
                                    None
                                }
                            }))
                    },
                )
                .into_element(),
            )
        }
        "table-expandable-rows" => {
            let docs_open = signal(true);
            let photos_open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// Expandable hierarchical directory rows"#,
                    r#"<Table><Table.Body>...</Table.Body></Table>"#,
                    move || {
                        let render_dir = |name: &'static str, date: &'static str, open: Signal<bool>| {
                            hero::table_row()
                                .child(
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .flex_row()
                                        .items_center()
                                        .gap_1p5()
                                        .cursor_pointer()
                                        .on_press(move || open.update(|v| *v = !*v))
                                        .child(dynamic(move || {
                                            Some(
                                                if open.get() {
                                                    icon_chevron_down(active_theme().muted, 13.0)
                                                } else {
                                                    icon_gravity_chevron_right(
                                                        active_theme().muted,
                                                        13.0,
                                                    )
                                                }
                                                .into_element(),
                                            )
                                        }))
                                        .child(
                                            text(name)
                                                .text_size(px(13.5))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(move || active_theme().foreground),
                                        ),
                                )
                                .child(hero::table_cell(move || tr("Directory", "文件夹")))
                                .child(hero::table_cell(date))
                        };
                        view().w(px(520.0)).max_w(pct(1.0)).child(dynamic(move || {
                            let mut table = hero::table()
                                .child(
                                    hero::table_row()
                                        .header(true)
                                        .child(hero::table_cell(move || tr("Name", "名称")))
                                        .child(hero::table_cell(move || tr("Type", "类型")))
                                        .child(hero::table_cell(move || tr("Modified", "修改日期"))),
                                )
                                .child(render_dir("Documents", "10/20/2025", docs_open));
                            if docs_open.get() {
                                table = table
                                    .child(
                                        hero::table_row()
                                            .child(hero::table_cell("    Weekly Report"))
                                            .child(hero::table_cell(move || tr("File", "文件")))
                                            .child(hero::table_cell("7/10/2025")),
                                    )
                                    .child(
                                        hero::table_row()
                                            .child(hero::table_cell("    Budget"))
                                            .child(hero::table_cell(move || tr("File", "文件")))
                                            .child(hero::table_cell("8/20/2025")),
                                    );
                            }
                            table = table.child(render_dir("Photos", "2/3/2026", photos_open));
                            if photos_open.get() {
                                table = table
                                    .child(
                                        hero::table_row()
                                            .child(hero::table_cell("    Image 1"))
                                            .child(hero::table_cell(move || tr("File", "文件")))
                                            .child(hero::table_cell("1/23/2026")),
                                    )
                                    .child(
                                        hero::table_row()
                                            .child(hero::table_cell("    Image 2"))
                                            .child(hero::table_cell(move || tr("File", "文件")))
                                            .child(hero::table_cell("2/3/2026")),
                                    );
                            }
                            table.into_element()
                        }))
                    },
                )
                .into_element(),
            )
        }
        "table-pagination" => {
            let page = signal(1_u32);
            Some(
                preview_section(
                    "",
                    r#"// Table paired with Pagination control"#,
                    r#"<div className="flex flex-col gap-3"><Table>...</Table><Pagination ... /></div>"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_3()
                            .w(px(540.0))
                            .max_w(pct(1.0))
                            .child(dynamic(move || {
                                let start = ((page.get() - 1) * 3) as usize;
                                let mut table = hero::table().child(
                                    hero::table_row()
                                        .header(true)
                                        .child(hero::table_cell(move || tr("Name", "姓名")))
                                        .child(hero::table_cell(move || tr("Role", "角色")))
                                        .child(hero::table_cell(move || tr("Status", "状态")))
                                        .child(hero::table_cell(move || tr("Email", "邮箱"))),
                                );
                                for (name, role, st_en, st_zh, email) in
                                    more_users.iter().copied().skip(start).take(3)
                                {
                                    table = table.child(
                                        hero::table_row()
                                            .child(hero::table_cell(name))
                                            .child(hero::table_cell(role))
                                            .child(hero::table_cell(move || tr(st_en, st_zh)))
                                            .child(hero::table_cell(email)),
                                    );
                                }
                                table.into_element()
                            }))
                            .child(
                                hero::pagination()
                                    .page(move || page.get())
                                    .total(3)
                                    .on_change(move |ev: &PageChangeEvent| {
                                        let PageChangeEvent::Change { page: next } = ev;
                                        page.set(*next);
                                    }),
                            )
                    },
                )
                .into_element(),
            )
        }
        "table-column-resizing" => {
            let name_w = signal(160_f32);
            Some(
                preview_section(
                    "",
                    r#"// Adjustable column width demo"#,
                    r#"<Table.ResizableContainer>...</Table.ResizableContainer>"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_2()
                            .w(px(540.0))
                            .max_w(pct(1.0))
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        text(move || {
                                            format!(
                                                "{} {}px",
                                                tr("Name col width:", "姓名列宽:"),
                                                name_w.get() as u32
                                            )
                                        })
                                        .text_size(px(12.0))
                                        .text_color(move || active_theme().muted),
                                    )
                                    .child(
                                        hero::button("−")
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || {
                                                name_w.update(|w| *w = (*w - 24.0).max(110.0))
                                            }),
                                    )
                                    .child(
                                        hero::button("+")
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || {
                                                name_w.update(|w| *w = (*w + 24.0).min(260.0))
                                            }),
                                    ),
                            )
                            .child({
                                let mut table = hero::table().child(
                                    hero::table_row()
                                        .header(true)
                                        .child(
                                            view()
                                                .w(move || px(name_w.get()))
                                                .child(hero::table_cell(move || tr("Name", "姓名"))),
                                        )
                                        .child(hero::table_cell(move || tr("Role", "角色")))
                                        .child(hero::table_cell(move || tr("Status", "状态"))),
                                );
                                for (name, role, st_en, st_zh, _) in base_users {
                                    table = table.child(
                                        hero::table_row()
                                            .child(
                                                view()
                                                    .w(move || px(name_w.get()))
                                                    .child(hero::table_cell(name)),
                                            )
                                            .child(hero::table_cell(role))
                                            .child(hero::table_cell(move || tr(st_en, st_zh))),
                                    );
                                }
                                table
                            })
                    },
                )
                .into_element(),
            )
        }
        "table-virtualization" => Some(
            preview_section(
                "",
                r#"// Scrollable virtualized 200-row table viewport"#,
                r#"<Virtualizer layout={TableLayout}><Table.Content>...</Table.Content></Virtualizer>"#,
                move || {
                    view()
                        .w(px(540.0))
                        .max_w(pct(1.0))
                        .h(px(260.0))
                        .rounded(move || px(active_theme().radius_xl()))
                        .bg(move || active_theme().surface_secondary)
                        .overflow_hidden()
                        .child(
                            list(200, move |pos| {
                                let i = pos.index();
                                let firsts = ["Emma", "Liam", "Olivia", "Noah", "Ava", "James", "Sophia", "Oliver"];
                                let lasts = ["Smith", "Johnson", "Williams", "Brown", "Jones", "Garcia", "Miller"];
                                let roles = ["Engineer", "Designer", "PM", "Analyst", "QA", "DevOps"];
                                let name = format!("{} {}", firsts[i % firsts.len()], lasts[(i / 3) % lasts.len()]);
                                let role = roles[i % roles.len()];
                                view()
                                    .flex_row()
                                    .items_center()
                                    .h(px(36.0))
                                    .px_3()
                                    .border_b(px(1.0))
                                    .border_color(move || active_theme().separator)
                                    .child(
                                        text(format!("#{}", i + 1))
                                            .w(px(52.0))
                                            .text_size(px(12.0))
                                            .text_color(move || active_theme().muted),
                                    )
                                    .child(
                                        text(name)
                                            .flex_1()
                                            .text_size(px(13.0))
                                            .text_color(move || active_theme().foreground),
                                    )
                                    .child(
                                        text(role)
                                            .w(px(110.0))
                                            .text_size(px(13.0))
                                            .text_color(move || active_theme().muted),
                                    )
                            })
                            .estimated_item_size(px(36.0))
                            .w(pct(1.0))
                            .h(pct(1.0)),
                        )
                },
            )
            .into_element(),
        ),
        "table-tanstack-table" => {
            let query = signal(String::new());
            Some(
                preview_section(
                    "",
                    r#"// Client-side filtered table rows"#,
                    r#"<Table>...</Table> // integrated with filter state"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_3()
                            .w(px(540.0))
                            .max_w(pct(1.0))
                            .child(
                                hero::input_field()
                                    .placeholder(move || tr("Filter by name...", "按姓名筛选..."))
                                    .value(move || query.get())
                                    .on_change(move |ev: &hero::InputEvent| {
                                        if let hero::InputEvent::Change { value } = ev {
                                            query.set(value.to_string());
                                        }
                                    }),
                            )
                            .child(dynamic(move || {
                                let q = query.get().to_lowercase();
                                let mut table = hero::table().child(
                                    hero::table_row()
                                        .header(true)
                                        .child(hero::table_cell(move || tr("Name", "姓名")))
                                        .child(hero::table_cell(move || tr("Role", "角色")))
                                        .child(hero::table_cell(move || tr("Status", "状态"))),
                                );
                                for (name, role, st_en, st_zh, _) in more_users {
                                    if q.is_empty()
                                        || name.to_lowercase().contains(&q)
                                        || role.to_lowercase().contains(&q)
                                    {
                                        table = table.child(
                                            hero::table_row()
                                                .child(hero::table_cell(name))
                                                .child(hero::table_cell(role))
                                                .child(hero::table_cell(move || tr(st_en, st_zh))),
                                        );
                                    }
                                }
                                table.into_element()
                            }))
                    },
                )
                .into_element(),
            )
        }
        "table-custom-cells" => Some(
            preview_section(
                "",
                r#"// Table rows with status Chips"#,
                r#"<Table.Cell><Chip color={statusColorMap[user.status]} size="sm" variant="soft">{user.status}</Chip></Table.Cell>"#,
                move || {
                    let mut table = hero::table().child(
                        hero::table_row()
                            .header(true)
                            .child(hero::table_cell(move || tr("User", "用户")))
                            .child(hero::table_cell(move || tr("Role", "角色")))
                            .child(hero::table_cell(move || tr("Status", "状态"))),
                    );
                    let rows = [
                        ("Kate Moore", "kate@acme.com", "Chief Executive Officer", "Active", "在职", ChipColor::Success),
                        ("John Smith", "john@acme.com", "Chief Technology Officer", "Active", "在职", ChipColor::Success),
                        ("Sara Johnson", "sara@acme.com", "Chief Marketing Officer", "On Leave", "休假", ChipColor::Warning),
                        ("Emily Davis", "emily@acme.com", "Product Manager", "Inactive", "离职", ChipColor::Danger),
                    ];
                    for (name, email, role, st_en, st_zh, color) in rows {
                        table = table.child(
                            hero::table_row()
                                .child(
                                    view()
                                        .flex_col()
                                        .child(
                                            text(name)
                                                .text_size(px(13.5))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(move || active_theme().foreground),
                                        )
                                        .child(
                                            text(email)
                                                .text_size(px(12.0))
                                                .text_color(move || active_theme().muted),
                                        ),
                                )
                                .child(hero::table_cell(role))
                                .child(
                                    hero::chip(move || tr(st_en, st_zh))
                                        .color(color)
                                        .variant(ChipVariant::Soft)
                                        .size(hero::ChipSize::Sm),
                                ),
                        );
                    }
                    view().w(px(600.0)).max_w(pct(1.0)).child(table)
                },
            )
            .into_element(),
        ),
        "table-custom-styles" => Some(
            preview_section(
                "",
                r#"// Bordered table with zebra striping"#,
                r#"<Table className="rounded-xl border border-border/80 shadow-sm">...</Table>"#,
                move || {
                    let mut col = view()
                        .flex_col()
                        .w(px(520.0))
                        .max_w(pct(1.0))
                        .overflow_hidden()
                        .rounded(move || px(active_theme().radius_xl()))
                        .border(px(1.0))
                        .border_color(move || active_theme().border)
                        .child(
                            view()
                                .flex_row()
                                .px_4()
                                .py_2p5()
                                .bg(move || active_theme().default)
                                .child(
                                    text(move || tr("NAME", "姓名"))
                                        .flex_1()
                                        .text_size(px(11.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(move || active_theme().muted),
                                )
                                .child(
                                    text(move || tr("ROLE", "角色"))
                                        .w(px(120.0))
                                        .text_size(px(11.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(move || active_theme().muted),
                                )
                                .child(
                                    text(move || tr("STATUS", "状态"))
                                        .w(px(90.0))
                                        .text_size(px(11.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(move || active_theme().muted),
                                ),
                        );
                    for (idx, (name, role, st_en, st_zh, _)) in base_users.into_iter().enumerate() {
                        col = col.child(
                            view()
                                .flex_row()
                                .px_4()
                                .py_2p5()
                                .border_t(px(1.0))
                                .border_color(move || active_theme().separator)
                                .bg(move || {
                                    if idx % 2 == 1 {
                                        active_theme().surface_secondary
                                    } else {
                                        active_theme().surface
                                    }
                                })
                                .child(
                                    text(name)
                                        .flex_1()
                                        .text_size(px(13.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(move || active_theme().foreground),
                                )
                                .child(
                                    text(role)
                                        .w(px(120.0))
                                        .text_size(px(13.0))
                                        .text_color(move || active_theme().muted),
                                )
                                .child(
                                    text(move || tr(st_en, st_zh))
                                        .w(px(90.0))
                                        .text_size(px(13.0))
                                        .text_color(move || active_theme().foreground),
                                ),
                        );
                    }
                    col
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn calendar_slot(demo: &str) -> Option<AnyElement> {
    let weekend_unavailable =
        "2026-04-04,2026-04-05,2026-04-11,2026-04-12,2026-04-18,2026-04-19,2026-04-25,2026-04-26";
    match demo {
        "calendar-basic" => {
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
        "calendar-disabled" => Some(
            preview_section(
                "",
                r#"hero::calendar().year(2026).month(4).disabled(true)"#,
                r#"<Calendar isDisabled />"#,
                || {
                    view()
                        .opacity(move || active_theme().disabled_opacity)
                        .child(
                            hero::calendar()
                                .year(2026)
                                .month(4)
                                .value("2026-04-15")
                                .disabled(true),
                        )
                },
            )
            .into_element(),
        ),
        "calendar-read-only" => Some(
            preview_section(
                "",
                r#"hero::calendar().year(2026).month(4).value("2026-04-15").read_only(true)"#,
                r#"<Calendar isReadOnly defaultValue="2026-04-15" />"#,
                || {
                    hero::calendar()
                        .year(2026)
                        .month(4)
                        .value("2026-04-15")
                        .read_only(true)
                },
            )
            .into_element(),
        ),
        "calendar-default-value" => {
            let selected = signal("2026-04-20".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::calendar().year(2026).month(4).value("2026-04-20")"#,
                    r#"<Calendar defaultValue="2026-04-20" />"#,
                    move || {
                        hero::calendar()
                            .year(2026)
                            .month(4)
                            .value(move || selected.get())
                            .on_change(move |ev: &DateEvent| {
                                if let DateEvent::Change { value } = ev {
                                    selected.set(value.to_string());
                                }
                            })
                    },
                )
                .into_element(),
            )
        }
        "calendar-year-picker" => {
            let year = signal(2026_i32);
            let selected = signal("2026-04-15".to_string());
            Some(
                preview_section(
                    "",
                    r#"// Calendar with external year selector"#,
                    r#"<Calendar><Calendar.Heading><Calendar.YearPickerTrigger /></Calendar.Heading></Calendar>"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2p5()
                            .child(
                                view()
                                    .flex_row()
                                    .gap_2()
                                    .child(
                                        hero::button("2025")
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || year.set(2025)),
                                    )
                                    .child(
                                        hero::button("2026")
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || year.set(2026)),
                                    )
                                    .child(
                                        hero::button("2027")
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || year.set(2027)),
                                    ),
                            )
                            .child(
                                hero::calendar()
                                    .year(move || year.get())
                                    .month(4)
                                    .value(move || selected.get())
                                    .on_change(move |ev: &DateEvent| {
                                        if let DateEvent::Change { value } = ev {
                                            selected.set(value.to_string());
                                        }
                                    }),
                            )
                    },
                )
                .into_element(),
            )
        }
        "calendar-controlled" => {
            let selected = signal("2026-04-15".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::calendar().value(move || selected.get()).on_change(...)"#,
                    r#"<Calendar value={value} onChange={setValue} />"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2p5()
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
                                text(move || {
                                    format!(
                                        "{} {}",
                                        tr("Selected date:", "已选日期:"),
                                        selected.get()
                                    )
                                })
                                .text_size(px(12.5))
                                .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "calendar-min-max-dates" => {
            let selected = signal("2026-04-15".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::calendar().min_value("2026-04-05").max_value("2026-04-25")"#,
                    r#"<Calendar minValue="2026-04-05" maxValue="2026-04-25" />"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(
                                hero::calendar()
                                    .year(2026)
                                    .month(4)
                                    .value(move || selected.get())
                                    .min_value("2026-04-05")
                                    .max_value("2026-04-25")
                                    .on_change(move |ev: &DateEvent| {
                                        if let DateEvent::Change { value } = ev {
                                            selected.set(value.to_string());
                                        }
                                    }),
                            )
                            .child(
                                text(move || {
                                    tr("Selectable: Apr 5 – Apr 25", "可选范围：4月5日 – 4月25日")
                                })
                                .text_size(px(12.0))
                                .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "calendar-unavailable-dates" => {
            let selected = signal("2026-04-15".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::calendar().unavailable_dates("2026-04-04,2026-04-05,...")"#,
                    r#"<Calendar isDateUnavailable={isWeekend} />"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(
                                hero::calendar()
                                    .year(2026)
                                    .month(4)
                                    .value(move || selected.get())
                                    .unavailable_dates(weekend_unavailable)
                                    .on_change(move |ev: &DateEvent| {
                                        if let DateEvent::Change { value } = ev {
                                            selected.set(value.to_string());
                                        }
                                    }),
                            )
                            .child(
                                text(move || tr("Weekends unavailable", "周末不可选"))
                                    .text_size(px(12.0))
                                    .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "calendar-weeks-in-month" => {
            let selected = signal("2026-04-15".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::calendar().year(2026).month(4).visible_weeks(5)"#,
                    r#"<Calendar visibleWeeks={5} />"#,
                    move || {
                        hero::calendar()
                            .year(2026)
                            .month(4)
                            .visible_weeks(5)
                            .value(move || selected.get())
                            .on_change(move |ev: &DateEvent| {
                                if let DateEvent::Change { value } = ev {
                                    selected.set(value.to_string());
                                }
                            })
                    },
                )
                .into_element(),
            )
        }
        "calendar-week-view" => {
            let selected = signal("2026-04-15".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::calendar().year(2026).month(4).visible_weeks(1)"#,
                    r#"<Calendar visibleDuration={{ weeks: 1 }} />"#,
                    move || {
                        hero::calendar()
                            .year(2026)
                            .month(4)
                            .visible_weeks(1)
                            .value(move || selected.get())
                            .on_change(move |ev: &DateEvent| {
                                if let DateEvent::Change { value } = ev {
                                    selected.set(value.to_string());
                                }
                            })
                    },
                )
                .into_element(),
            )
        }
        "calendar-day-view" => Some(
            preview_section(
                "",
                r#"hero::calendar().year(2026).month(4).visible_weeks(1).read_only(true)"#,
                r#"<Calendar visibleDuration={{ days: 1 }} />"#,
                || {
                    hero::calendar()
                        .year(2026)
                        .month(4)
                        .visible_weeks(1)
                        .value("2026-04-15")
                        .read_only(true)
                },
            )
            .into_element(),
        ),
        "calendar-multiple-selection" => {
            let selected = signal("2026-04-15".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::calendar().year(2026).month(4).value(move || selected.get())"#,
                    r#"<Calendar selectionMode="multiple" />"#,
                    move || {
                        hero::calendar()
                            .year(2026)
                            .month(4)
                            .value(move || selected.get())
                            .on_change(move |ev: &DateEvent| {
                                if let DateEvent::Change { value } = ev {
                                    selected.set(value.to_string());
                                }
                            })
                    },
                )
                .into_element(),
            )
        }
        "calendar-focused-value" => {
            let selected = signal("2026-07-04".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::calendar().year(2026).month(7).value("2026-07-04")"#,
                    r#"<Calendar focusedValue={focused} />"#,
                    move || {
                        hero::calendar()
                            .year(2026)
                            .month(7)
                            .value(move || selected.get())
                            .on_change(move |ev: &DateEvent| {
                                if let DateEvent::Change { value } = ev {
                                    selected.set(value.to_string());
                                }
                            })
                    },
                )
                .into_element(),
            )
        }
        "calendar-with-indicators" => {
            let selected = signal("2026-04-15".to_string());
            Some(
                preview_section(
                    "",
                    r#"// Calendar paired with event dot legend"#,
                    r#"<Calendar><Calendar.Cell>{({date}) => ...}</Calendar.Cell></Calendar>"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2()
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
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        view()
                                            .w(px(6.0))
                                            .h(px(6.0))
                                            .rounded(px(999.0))
                                            .bg(move || active_theme().accent),
                                    )
                                    .child(
                                        text(move || {
                                            tr("Events scheduled on selected day", "当日有日程安排")
                                        })
                                        .text_size(px(12.0))
                                        .text_color(move || active_theme().muted),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "calendar-custom-icons" => {
            let selected = signal("2026-04-15".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::calendar().year(2026).month(4)"#,
                    r#"<Calendar><Calendar.NavButton slot="previous"><ArrowLeft /></Calendar.NavButton></Calendar>"#,
                    move || {
                        hero::calendar()
                            .year(2026)
                            .month(4)
                            .value(move || selected.get())
                            .on_change(move |ev: &DateEvent| {
                                if let DateEvent::Change { value } = ev {
                                    selected.set(value.to_string());
                                }
                            })
                    },
                )
                .into_element(),
            )
        }
        "calendar-multiple-months" => {
            let selected = signal("2026-04-15".to_string());
            Some(
                preview_section(
                    "",
                    r#"view().flex_row().gap_4().child(calendar(4)).child(calendar(5))"#,
                    r#"<Calendar visibleDuration={{ months: 2 }} />"#,
                    move || {
                        view()
                            .flex_row()
                            .flex_wrap()
                            .justify_center()
                            .gap_4()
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
                                hero::calendar()
                                    .year(2026)
                                    .month(5)
                                    .value(move || selected.get())
                                    .on_change(move |ev: &DateEvent| {
                                        if let DateEvent::Change { value } = ev {
                                            selected.set(value.to_string());
                                        }
                                    }),
                            )
                    },
                )
                .into_element(),
            )
        }
        "calendar-booking-calendar" => {
            let selected = signal("2026-04-15".to_string());
            Some(
                preview_section(
                    "",
                    r#"// Booking calendar with unavailable weekends"#,
                    r#"<Calendar isDateUnavailable={isBooked} />"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(
                                hero::calendar()
                                    .year(2026)
                                    .month(4)
                                    .value(move || selected.get())
                                    .unavailable_dates(weekend_unavailable)
                                    .on_change(move |ev: &DateEvent| {
                                        if let DateEvent::Change { value } = ev {
                                            selected.set(value.to_string());
                                        }
                                    }),
                            )
                            .child(
                                text(move || {
                                    format!(
                                        "{} {}",
                                        tr("Booked check-in:", "已选入住日:"),
                                        selected.get()
                                    )
                                })
                                .text_size(px(12.5))
                                .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "calendar-international-calendar" => {
            let selected = signal("2026-04-15".to_string());
            Some(
                preview_section(
                    "",
                    r#"// International calendar locale demo"#,
                    r#"<I18nProvider locale="zh-CN"><Calendar /></I18nProvider>"#,
                    move || {
                        hero::calendar()
                            .year(2026)
                            .month(4)
                            .value(move || selected.get())
                            .on_change(move |ev: &DateEvent| {
                                if let DateEvent::Change { value } = ev {
                                    selected.set(value.to_string());
                                }
                            })
                    },
                )
                .into_element(),
            )
        }
        "calendar-custom-styles" => {
            let selected = signal("2026-04-15".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::surface().p_3().child(hero::calendar()...)"#,
                    r#"<Calendar className="rounded-2xl bg-surface p-3 shadow-sm" />"#,
                    move || {
                        hero::surface()
                            .p_3()
                            .rounded(move || px(active_theme().radius_2xl()))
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
                    },
                )
                .into_element(),
            )
        }
        _ => None,
    }
}

fn range_calendar_slot(demo: &str) -> Option<AnyElement> {
    let weekend_unavailable =
        "2026-04-04,2026-04-05,2026-04-11,2026-04-12,2026-04-18,2026-04-19,2026-04-25,2026-04-26";
    let make_rc = |month: u32,
                   s: Signal<String>,
                   e: Signal<String>,
                   weeks: u32,
                   dis: bool,
                   ro: bool,
                   min_v: &'static str,
                   max_v: &'static str,
                   unavail: &'static str| {
        hero::range_calendar()
            .year(2026)
            .month(month)
            .start(move || s.get())
            .end(move || e.get())
            .visible_weeks(weeks)
            .disabled(dis)
            .read_only(ro)
            .min_value(min_v)
            .max_value(max_v)
            .unavailable_dates(unavail)
            .on_select(move |ev: &RangeDateEvent| {
                if let RangeDateEvent::Select { start, end } = ev {
                    s.set(start.to_string());
                    e.set(end.to_string());
                }
            })
    };
    match demo {
        "range-calendar-basic" => {
            let s = signal("2026-04-10".to_string());
            let e = signal("2026-04-18".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::range_calendar().year(2026).month(4).start(...).end(...)"#,
                    r#"<RangeCalendar />"#,
                    move || make_rc(4, s, e, 6, false, false, "", "", ""),
                )
                .into_element(),
            )
        }
        "range-calendar-disabled" => {
            let s = signal("2026-04-10".to_string());
            let e = signal("2026-04-18".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::range_calendar().disabled(true)"#,
                    r#"<RangeCalendar isDisabled />"#,
                    move || {
                        view()
                            .opacity(move || active_theme().disabled_opacity)
                            .child(make_rc(4, s, e, 6, true, false, "", "", ""))
                    },
                )
                .into_element(),
            )
        }
        "range-calendar-year-picker" => {
            let s = signal("2026-04-10".to_string());
            let e = signal("2026-04-18".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::range_calendar().year(2026).month(4)"#,
                    r#"<RangeCalendar><RangeCalendar.YearPicker /></RangeCalendar>"#,
                    move || make_rc(4, s, e, 6, false, false, "", "", ""),
                )
                .into_element(),
            )
        }
        "range-calendar-default-value" => {
            let s = signal("2026-04-06".to_string());
            let e = signal("2026-04-14".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::range_calendar().start("2026-04-06").end("2026-04-14")"#,
                    r#"<RangeCalendar defaultValue={{ start, end }} />"#,
                    move || make_rc(4, s, e, 6, false, false, "", "", ""),
                )
                .into_element(),
            )
        }
        "range-calendar-controlled" => {
            let s = signal("2026-04-10".to_string());
            let e = signal("2026-04-18".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::range_calendar().start(move || s.get()).end(move || e.get())"#,
                    r#"<RangeCalendar value={range} onChange={setRange} />"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(make_rc(4, s, e, 6, false, false, "", "", ""))
                            .child(
                                text(move || {
                                    format!(
                                        "{} {} → {}",
                                        tr("Range:", "已选范围:"),
                                        s.get(),
                                        e.get()
                                    )
                                })
                                .text_size(px(12.5))
                                .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "range-calendar-min-max-dates" => {
            let s = signal("2026-04-10".to_string());
            let e = signal("2026-04-18".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::range_calendar().min_value("2026-04-05").max_value("2026-04-25")"#,
                    r#"<RangeCalendar minValue="2026-04-05" maxValue="2026-04-25" />"#,
                    move || make_rc(4, s, e, 6, false, false, "2026-04-05", "2026-04-25", ""),
                )
                .into_element(),
            )
        }
        "range-calendar-unavailable-dates" => {
            let s = signal("2026-04-08".to_string());
            let e = signal("2026-04-10".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::range_calendar().unavailable_dates(...)"#,
                    r#"<RangeCalendar isDateUnavailable={isWeekend} />"#,
                    move || make_rc(4, s, e, 6, false, false, "", "", weekend_unavailable),
                )
                .into_element(),
            )
        }
        "range-calendar-anchor-unavailable-dates" => {
            let s = signal("2026-04-10".to_string());
            let e = signal("2026-04-16".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::range_calendar().unavailable_dates(...)"#,
                    r#"<RangeCalendar isDateUnavailable={...} />"#,
                    move || make_rc(4, s, e, 6, false, false, "", "", weekend_unavailable),
                )
                .into_element(),
            )
        }
        "range-calendar-weeks-in-month" => {
            let s = signal("2026-04-10".to_string());
            let e = signal("2026-04-18".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::range_calendar().visible_weeks(5)"#,
                    r#"<RangeCalendar visibleWeeks={5} />"#,
                    move || make_rc(4, s, e, 5, false, false, "", "", ""),
                )
                .into_element(),
            )
        }
        "range-calendar-week-view" => {
            let s = signal("2026-04-13".to_string());
            let e = signal("2026-04-16".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::range_calendar().visible_weeks(1)"#,
                    r#"<RangeCalendar visibleDuration={{ weeks: 1 }} />"#,
                    move || make_rc(4, s, e, 1, false, false, "", "", ""),
                )
                .into_element(),
            )
        }
        "range-calendar-day-view" => {
            let s = signal("2026-04-15".to_string());
            let e = signal("2026-04-15".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::range_calendar().visible_weeks(1).read_only(true)"#,
                    r#"<RangeCalendar visibleDuration={{ days: 1 }} />"#,
                    move || make_rc(4, s, e, 1, false, true, "", "", ""),
                )
                .into_element(),
            )
        }
        "range-calendar-allows-non-contiguous-ranges" => {
            let s = signal("2026-04-10".to_string());
            let e = signal("2026-04-20".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::range_calendar().unavailable_dates(...)"#,
                    r#"<RangeCalendar allowsNonContiguousRanges />"#,
                    move || make_rc(4, s, e, 6, false, false, "", "", weekend_unavailable),
                )
                .into_element(),
            )
        }
        "range-calendar-read-only" => {
            let s = signal("2026-04-10".to_string());
            let e = signal("2026-04-18".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::range_calendar().read_only(true)"#,
                    r#"<RangeCalendar isReadOnly />"#,
                    move || make_rc(4, s, e, 6, false, true, "", "", ""),
                )
                .into_element(),
            )
        }
        "range-calendar-invalid" => {
            let s = signal("2026-04-10".to_string());
            let e = signal("2026-04-18".to_string());
            Some(
                preview_section(
                    "",
                    r#"// RangeCalendar with validation error"#,
                    r#"<RangeCalendar isInvalid errorMessage="Range exceeds limit" />"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(make_rc(4, s, e, 6, false, false, "", "", ""))
                            .child(hero::field_error(move || {
                                tr(
                                    "Selected range exceeds 5-day limit.",
                                    "所选日期范围超过 5 天上限。",
                                )
                            }))
                    },
                )
                .into_element(),
            )
        }
        "range-calendar-focused-value" => {
            let s = signal("2026-07-08".to_string());
            let e = signal("2026-07-16".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::range_calendar().year(2026).month(7)"#,
                    r#"<RangeCalendar focusedValue={focused} />"#,
                    move || make_rc(7, s, e, 6, false, false, "", "", ""),
                )
                .into_element(),
            )
        }
        "range-calendar-with-indicators" => {
            let s = signal("2026-04-10".to_string());
            let e = signal("2026-04-18".to_string());
            Some(
                preview_section(
                    "",
                    r#"// RangeCalendar with availability legend"#,
                    r#"<RangeCalendar>...</RangeCalendar>"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(make_rc(4, s, e, 6, false, false, "", "", ""))
                            .child(
                                text(move || {
                                    tr(
                                        "Highlighted span indicates booked dates",
                                        "高亮区间表示已预订日期",
                                    )
                                })
                                .text_size(px(12.0))
                                .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "range-calendar-booking-calendar" => {
            let s = signal("2026-04-14".to_string());
            let e = signal("2026-04-17".to_string());
            Some(
                preview_section(
                    "",
                    r#"// Booking range calendar"#,
                    r#"<RangeCalendar isDateUnavailable={isBooked} />"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(make_rc(
                                4,
                                s,
                                e,
                                6,
                                false,
                                false,
                                "",
                                "",
                                weekend_unavailable,
                            ))
                            .child(
                                text(move || {
                                    format!(
                                        "{} {} – {}",
                                        tr("Stay:", "入住区间:"),
                                        s.get(),
                                        e.get()
                                    )
                                })
                                .text_size(px(12.5))
                                .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "range-calendar-multiple-months" => {
            let s = signal("2026-04-20".to_string());
            let e = signal("2026-05-05".to_string());
            Some(
                preview_section(
                    "",
                    r#"view().flex_row().gap_4().child(rc(4)).child(rc(5))"#,
                    r#"<RangeCalendar visibleDuration={{ months: 2 }} />"#,
                    move || {
                        view()
                            .flex_row()
                            .flex_wrap()
                            .justify_center()
                            .gap_4()
                            .child(make_rc(4, s, e, 6, false, false, "", "", ""))
                            .child(make_rc(5, s, e, 6, false, false, "", "", ""))
                    },
                )
                .into_element(),
            )
        }
        "range-calendar-international-calendar" => {
            let s = signal("2026-04-10".to_string());
            let e = signal("2026-04-18".to_string());
            Some(
                preview_section(
                    "",
                    r#"// International range calendar"#,
                    r#"<I18nProvider locale="zh-CN"><RangeCalendar /></I18nProvider>"#,
                    move || make_rc(4, s, e, 6, false, false, "", "", ""),
                )
                .into_element(),
            )
        }
        "range-calendar-custom-styles" => {
            let s = signal("2026-04-10".to_string());
            let e = signal("2026-04-18".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::surface().p_3().child(hero::range_calendar()...)"#,
                    r#"<RangeCalendar className="rounded-2xl bg-surface p-3 shadow-sm" />"#,
                    move || {
                        hero::surface()
                            .p_3()
                            .rounded(move || px(active_theme().radius_2xl()))
                            .child(make_rc(4, s, e, 6, false, false, "", "", ""))
                    },
                )
                .into_element(),
            )
        }
        _ => None,
    }
}

fn date_field_slot(demo: &str) -> Option<AnyElement> {
    let make = |v: Signal<String>,
                dis: bool,
                inv: bool,
                req: bool,
                full: bool,
                surf: bool,
                desc: &'static str,
                err: &'static str| {
        let field = hero::date_field()
            .value(move || v.get())
            .disabled(dis)
            .invalid(inv)
            .required(req)
            .full_width(full)
            .description(desc)
            .error_message(err)
            .on_change(move |ev: &StringChangeEvent| {
                let StringChangeEvent::Change { value } = ev;
                v.set(value.to_string());
            });
        let sized = if full {
            view().w(pct(1.0)).child(field)
        } else {
            view().w(px(260.0)).child(field)
        };
        if surf {
            hero::surface()
                .p_5()
                .rounded(move || px(active_theme().radius_2xl()))
                .child(sized)
                .into_element()
        } else {
            sized.into_element()
        }
    };
    let v = signal("2026-04-15".to_string());
    match demo {
        "date-field-basic" => Some(preview_section("", r#"hero::date_field().value(move || v.get())"#, r#"<DateField><Label>Birth date</Label><DateInput /></DateField>"#, move || make(v, false, false, false, false, false, "", "")).into_element()),
        "date-field-with-prefix-icon" => Some(preview_section("", r#"// DateField with leading icon"#, r#"<DateField><DateInputGroup><DateInputGroup.Prefix><CalendarIcon /></DateInputGroup.Prefix><DateInput /></DateInputGroup></DateField>"#, move || make(v, false, false, false, false, false, "Leading calendar icon slot", "")).into_element()),
        "date-field-with-suffix-icon" => Some(preview_section("", r#"// DateField with trailing icon"#, r#"<DateField><DateInputGroup><DateInput /><DateInputGroup.Suffix><CalendarIcon /></DateInputGroup.Suffix></DateInputGroup></DateField>"#, move || make(v, false, false, false, false, false, "Trailing calendar icon slot", "")).into_element()),
        "date-field-with-prefix-and-suffix" => Some(preview_section("", r#"// DateField with prefix and suffix icons"#, r#"<DateField><DateInputGroup>...</DateInputGroup></DateField>"#, move || make(v, false, false, false, false, false, "Prefix + suffix icon slots", "")).into_element()),
        "date-field-variants" => Some(preview_section("", r#"// Primary & Secondary DateField"#, r#"<DateField variant="primary" /> <DateField variant="secondary" />"#, move || {
            view().flex_col().gap_3()
                .child(make(v, false, false, false, false, false, "", ""))
                .child(make(v, false, false, false, false, true, "", ""))
        }).into_element()),
        "date-field-on-surface" => Some(preview_section("", r#"hero::surface().child(hero::date_field())"#, r#"<Surface><DateField variant="secondary" /></Surface>"#, move || make(v, false, false, false, false, true, "", "")).into_element()),
        "date-field-with-description" => Some(preview_section("", r#"hero::date_field().description("Format: YYYY-MM-DD")"#, r#"<DateField><Description>Format: YYYY-MM-DD</Description></DateField>"#, move || make(v, false, false, false, false, false, "Format: YYYY-MM-DD", "")).into_element()),
        "date-field-required" => Some(preview_section("", r#"hero::date_field().required(true)"#, r#"<DateField isRequired><Label>Date *</Label></DateField>"#, move || make(v, false, false, true, false, false, "Enter a date from today onwards", "")).into_element()),
        "date-field-disabled" => Some(preview_section("", r#"hero::date_field().disabled(true)"#, r#"<DateField isDisabled />"#, move || view().opacity(move || active_theme().disabled_opacity).child(make(v, true, false, false, false, false, "", ""))).into_element()),
        "date-field-full-width" => Some(preview_section("", r#"hero::date_field().full_width(true)"#, r#"<DateField fullWidth />"#, move || make(v, false, false, false, true, false, "", "")).into_element()),
        "date-field-invalid" => Some(preview_section("", r#"hero::date_field().invalid(true).error_message("...")"#, r#"<DateField isInvalid><FieldError /></DateField>"#, move || make(v, false, true, false, false, false, "", "Date must be today or in the future")).into_element()),
        "date-field-granularity" => Some(preview_section("", r#"hero::date_field().value("2026-04-15")"#, r#"<DateField granularity="day|minute|second" />"#, move || make(v, false, false, false, false, false, "ISO date granularity (YYYY-MM-DD)", "")).into_element()),
        "date-field-controlled" => Some(preview_section("", r#"hero::date_field().value(move || v.get())"#, r#"<DateField value={date} onChange={setDate} />"#, move || {
            view().flex_col().gap_2()
                .child(make(v, false, false, false, false, false, "", ""))
                .child(text(move || format!("{}: {}", tr("Value", "当前值"), v.get())).text_size(px(12.0)).text_color(move || active_theme().muted))
        }).into_element()),
        "date-field-form-example" => {
            let msg = signal(String::new());
            Some(preview_section("", r#"// DateField inside a submit form"#, r#"<Form onSubmit={...}><DateField /><Button type="submit">Save</Button></Form>"#, move || {
                view().flex_col().items_start().gap_2()
                    .child(make(v, false, false, true, false, false, "", ""))
                    .child(hero::button(move || tr("Save date", "保存日期")).size(ButtonSize::Sm).on_press(move || msg.set(format!("{} {}", tr("Saved:", "已保存:"), v.get()))))
                    .child(dynamic(move || (!msg.get().is_empty()).then(|| text(move || msg.get()).text_size(px(12.0)).text_color(move || active_theme().success).into_element())))
            }).into_element())
        }
        "date-field-with-validation" => Some(preview_section("", r#"hero::date_field().required(true).invalid(true)"#, r#"<DateField isRequired isInvalid><FieldError /></DateField>"#, move || make(v, false, true, true, false, false, "", "Date must be today or in the future")).into_element()),
        "date-field-render-function" => Some(preview_section("", r#"hero::date_field().value(move || v.get())"#, r#"<DateField render={(props) => <div {...props} />} />"#, move || make(v, false, false, false, false, false, "", "")).into_element()),
        "date-field-custom-styles" => Some(preview_section("", r#"// Custom styled DateField wrapper"#, r#"<DateField className="rounded-xl bg-default p-3" />"#, move || {
            view().p_3().rounded(move || px(active_theme().radius_xl())).bg(move || active_theme().default).child(make(v, false, false, false, false, false, "", ""))
        }).into_element()),
        _ => None,
    }
}

fn date_picker_slot(demo: &str) -> Option<AnyElement> {
    let make = |open: Signal<bool>,
                v: Signal<String>,
                dis: bool,
                inv: bool,
                req: bool,
                min_v: &'static str,
                err: &'static str| {
        hero::date_picker()
            .label(move || tr("Event date", "活动日期"))
            .open(move || open.get())
            .value(move || v.get())
            .disabled(dis)
            .invalid(inv)
            .required(req)
            .min_value(min_v)
            .error_message(err)
            .on_toggle(move || open.update(|o| *o = !*o))
            .on_change(move |ev: &PickerToggleEvent| {
                if let PickerToggleEvent::Change { value } = ev {
                    v.set(value.to_string());
                    open.set(false);
                }
            })
    };
    let open = signal(false);
    let v = signal("2026-04-15".to_string());
    match demo {
        "date-picker-basic" => Some(preview_section("", r#"hero::date_picker().label("Event date").open(move || open.get()).value(move || v.get())"#, r#"<DatePicker label="Event date" />"#, move || make(open, v, false, false, false, "", "")).into_element()),
        "date-picker-disabled" => Some(preview_section("", r#"hero::date_picker().disabled(true)"#, r#"<DatePicker isDisabled label="Event date" />"#, move || view().opacity(move || active_theme().disabled_opacity).child(make(open, v, true, false, false, "", ""))).into_element()),
        "date-picker-controlled" => Some(preview_section("", r#"hero::date_picker().value(move || v.get())"#, r#"<DatePicker value={date} onChange={setDate} />"#, move || {
            view().flex_col().items_start().gap_2()
                .child(make(open, v, false, false, false, "", ""))
                .child(text(move || format!("{}: {}", tr("Selected", "已选"), v.get())).text_size(px(12.0)).text_color(move || active_theme().muted))
        }).into_element()),
        "date-picker-with-validation" => Some(preview_section("", r#"hero::date_picker().invalid(true).min_value("2026-04-15")"#, r#"<DatePicker isRequired isInvalid><FieldError /></DatePicker>"#, move || make(open, v, false, true, true, "2026-04-15", "Date must be today or in the future.")).into_element()),
        "date-picker-format-options" => Some(preview_section("", r#"// DatePicker formatting readout"#, r#"<DatePicker value={date} />"#, move || make(open, v, false, false, false, "", "")).into_element()),
        "date-picker-form-example" => {
            let msg = signal(String::new());
            Some(preview_section("", r#"// DatePicker inside a booking form"#, r#"<Form onSubmit={...}><DatePicker /><Button type="submit">Book</Button></Form>"#, move || {
                view().flex_col().items_start().gap_2()
                    .child(make(open, v, false, false, true, "", ""))
                    .child(hero::button(move || tr("Confirm booking", "确认预订")).size(ButtonSize::Sm).on_press(move || msg.set(format!("{} {}", tr("Booked:", "已预订:"), v.get()))))
                    .child(dynamic(move || (!msg.get().is_empty()).then(|| text(move || msg.get()).text_size(px(12.0)).text_color(move || active_theme().success).into_element())))
            }).into_element())
        }
        "date-picker-with-custom-indicator" => Some(preview_section("", r#"hero::date_picker().label("Event date")"#, r#"<DatePicker><DatePicker.TriggerIndicator><CalendarIcon /></DatePicker.TriggerIndicator></DatePicker>"#, move || make(open, v, false, false, false, "", "")).into_element()),
        "date-picker-render-function" => Some(preview_section("", r#"hero::date_picker().label("Event date")"#, r#"<DatePicker render={(props) => <div {...props} />} />"#, move || make(open, v, false, false, false, "", "")).into_element()),
        "date-picker-international-calendar" => Some(preview_section("", r#"// International DatePicker locale demo"#, r#"<I18nProvider locale="zh-CN"><DatePicker /></I18nProvider>"#, move || make(open, v, false, false, false, "", "")).into_element()),
        "date-picker-custom-styles" => Some(preview_section("", r#"hero::surface().p_4().child(hero::date_picker())"#, r#"<DatePicker className="rounded-2xl bg-surface p-4" />"#, move || {
            hero::surface().p_4().rounded(move || px(active_theme().radius_2xl())).child(make(open, v, false, false, false, "", ""))
        }).into_element()),
        _ => None,
    }
}

fn date_range_picker_slot(demo: &str) -> Option<AnyElement> {
    let make = |open: Signal<bool>,
                s: Signal<String>,
                e: Signal<String>,
                dis: bool,
                inv: bool,
                req: bool,
                min_v: &'static str,
                err: &'static str| {
        hero::date_range_picker()
            .label(move || tr("Trip dates", "行程日期"))
            .open(move || open.get())
            .start(move || s.get())
            .end(move || e.get())
            .disabled(dis)
            .invalid(inv)
            .required(req)
            .min_value(min_v)
            .error_message(err)
            .on_toggle(move || open.update(|o| *o = !*o))
            .on_change(move |ev: &RangePickerEvent| {
                if let RangePickerEvent::Change { start, end } = ev {
                    s.set(start.to_string());
                    e.set(end.to_string());
                }
            })
    };
    let open = signal(false);
    let s = signal("2026-04-10".to_string());
    let e = signal("2026-04-18".to_string());
    match demo {
        "date-range-picker-basic" => Some(
            preview_section(
                "",
                r#"hero::date_range_picker().label("Trip").start(...).end(...)"#,
                r#"<DateRangePicker label="Trip" />"#,
                move || make(open, s, e, false, false, false, "", ""),
            )
            .into_element(),
        ),
        "date-range-picker-disabled" => Some(
            preview_section(
                "",
                r#"hero::date_range_picker().disabled(true)"#,
                r#"<DateRangePicker isDisabled />"#,
                move || {
                    view()
                        .opacity(move || active_theme().disabled_opacity)
                        .child(make(open, s, e, true, false, false, "", ""))
                },
            )
            .into_element(),
        ),
        "date-range-picker-controlled" => Some(
            preview_section(
                "",
                r#"hero::date_range_picker().start(move || s.get()).end(move || e.get())"#,
                r#"<DateRangePicker value={range} onChange={setRange} />"#,
                move || {
                    view()
                        .flex_col()
                        .items_start()
                        .gap_2()
                        .child(make(open, s, e, false, false, false, "", ""))
                        .child(
                            text(move || {
                                format!("{} {} → {}", tr("Range:", "已选范围:"), s.get(), e.get())
                            })
                            .text_size(px(12.0))
                            .text_color(move || active_theme().muted),
                        )
                },
            )
            .into_element(),
        ),
        "date-range-picker-with-validation" => Some(
            preview_section(
                "",
                r#"hero::date_range_picker().invalid(true).min_value("2026-04-15")"#,
                r#"<DateRangePicker isRequired isInvalid><FieldError /></DateRangePicker>"#,
                move || {
                    make(
                        open,
                        s,
                        e,
                        false,
                        true,
                        true,
                        "2026-04-15",
                        "Select a valid range starting today or later.",
                    )
                },
            )
            .into_element(),
        ),
        "date-range-picker-format-options" => Some(
            preview_section(
                "",
                r#"// DateRangePicker formatting demo"#,
                r#"<DateRangePicker value={range} />"#,
                move || make(open, s, e, false, false, false, "", ""),
            )
            .into_element(),
        ),
        "date-range-picker-form-example" => {
            let msg = signal(String::new());
            Some(preview_section("", r#"// DateRangePicker inside a trip booking form"#, r#"<Form onSubmit={...}><DateRangePicker /><Button type="submit">Reserve</Button></Form>"#, move || {
                view().flex_col().items_start().gap_2()
                    .child(make(open, s, e, false, false, true, "", ""))
                    .child(hero::button(move || tr("Reserve dates", "预订日期")).size(ButtonSize::Sm).on_press(move || msg.set(format!("{} {} – {}", tr("Reserved:", "已预订:"), s.get(), e.get()))))
                    .child(dynamic(move || (!msg.get().is_empty()).then(|| text(move || msg.get()).text_size(px(12.0)).text_color(move || active_theme().success).into_element())))
            }).into_element())
        }
        "date-range-picker-with-custom-indicator" => Some(
            preview_section(
                "",
                r#"hero::date_range_picker().label("Trip dates")"#,
                r#"<DateRangePicker><DatePicker.TriggerIndicator /></DateRangePicker>"#,
                move || make(open, s, e, false, false, false, "", ""),
            )
            .into_element(),
        ),
        "date-range-picker-render-function" => Some(
            preview_section(
                "",
                r#"hero::date_range_picker().label("Trip dates")"#,
                r#"<DateRangePicker render={(props) => <div {...props} />} />"#,
                move || make(open, s, e, false, false, false, "", ""),
            )
            .into_element(),
        ),
        "date-range-picker-international-calendar" => Some(
            preview_section(
                "",
                r#"// International DateRangePicker locale demo"#,
                r#"<I18nProvider locale="zh-CN"><DateRangePicker /></I18nProvider>"#,
                move || make(open, s, e, false, false, false, "", ""),
            )
            .into_element(),
        ),
        "date-range-picker-custom-styles" => Some(
            preview_section(
                "",
                r#"hero::surface().p_4().child(hero::date_range_picker())"#,
                r#"<DateRangePicker className="rounded-2xl bg-surface p-4" />"#,
                move || {
                    hero::surface()
                        .p_4()
                        .rounded(move || px(active_theme().radius_2xl()))
                        .child(make(open, s, e, false, false, false, "", ""))
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn time_field_slot(demo: &str) -> Option<AnyElement> {
    let make = |v: Signal<String>,
                dis: bool,
                inv: bool,
                req: bool,
                full: bool,
                surf: bool,
                desc: &'static str,
                err: &'static str| {
        let field = hero::time_field()
            .label(move || tr("Meeting time", "会议时间"))
            .value(move || v.get())
            .disabled(dis)
            .invalid(inv)
            .required(req)
            .full_width(full)
            .description(desc)
            .error_message(err)
            .on_change(move |ev: &StringChangeEvent| {
                let StringChangeEvent::Change { value } = ev;
                v.set(value.to_string());
            });
        let sized = if full {
            view().w(pct(1.0)).child(field)
        } else {
            view().w(px(220.0)).child(field)
        };
        if surf {
            hero::surface()
                .p_5()
                .rounded(move || px(active_theme().radius_2xl()))
                .child(sized)
                .into_element()
        } else {
            sized.into_element()
        }
    };
    let v = signal("09:30".to_string());
    match demo {
        "time-field-basic" => Some(
            preview_section(
                "",
                r#"hero::time_field().label("Meeting time").value(move || v.get())"#,
                r#"<TimeField><Label>Meeting time</Label><TimeField.Input /></TimeField>"#,
                move || make(v, false, false, false, false, false, "", ""),
            )
            .into_element(),
        ),
        "time-field-with-prefix-icon" => Some(
            preview_section(
                "",
                r#"// TimeField with leading clock icon"#,
                r#"<TimeField><TimeField.Prefix><ClockIcon /></TimeField.Prefix></TimeField>"#,
                move || {
                    make(
                        v,
                        false,
                        false,
                        false,
                        false,
                        false,
                        "Leading clock icon slot",
                        "",
                    )
                },
            )
            .into_element(),
        ),
        "time-field-with-suffix-icon" => Some(
            preview_section(
                "",
                r#"// TimeField with trailing clock icon"#,
                r#"<TimeField><TimeField.Suffix><ClockIcon /></TimeField.Suffix></TimeField>"#,
                move || {
                    make(
                        v,
                        false,
                        false,
                        false,
                        false,
                        false,
                        "Trailing clock icon slot",
                        "",
                    )
                },
            )
            .into_element(),
        ),
        "time-field-with-prefix-and-suffix" => Some(
            preview_section(
                "",
                r#"// TimeField with prefix and suffix icons"#,
                r#"<TimeField>...</TimeField>"#,
                move || {
                    make(
                        v,
                        false,
                        false,
                        false,
                        false,
                        false,
                        "Prefix + suffix slots",
                        "",
                    )
                },
            )
            .into_element(),
        ),
        "time-field-on-surface" => Some(
            preview_section(
                "",
                r#"hero::surface().child(hero::time_field())"#,
                r#"<Surface><TimeField variant="secondary" /></Surface>"#,
                move || make(v, false, false, false, false, true, "", ""),
            )
            .into_element(),
        ),
        "time-field-with-description" => Some(
            preview_section(
                "",
                r#"hero::time_field().description("Enter the meeting time")"#,
                r#"<TimeField><Description>Enter the meeting time</Description></TimeField>"#,
                move || {
                    make(
                        v,
                        false,
                        false,
                        false,
                        false,
                        false,
                        "Enter the meeting time",
                        "",
                    )
                },
            )
            .into_element(),
        ),
        "time-field-required" => Some(
            preview_section(
                "",
                r#"hero::time_field().required(true)"#,
                r#"<TimeField isRequired><Label>Meeting time *</Label></TimeField>"#,
                move || make(v, false, false, true, false, false, "Required field", ""),
            )
            .into_element(),
        ),
        "time-field-disabled" => Some(
            preview_section(
                "",
                r#"hero::time_field().disabled(true)"#,
                r#"<TimeField isDisabled />"#,
                move || {
                    view()
                        .opacity(move || active_theme().disabled_opacity)
                        .child(make(v, true, false, false, false, false, "", ""))
                },
            )
            .into_element(),
        ),
        "time-field-full-width" => Some(
            preview_section(
                "",
                r#"hero::time_field().full_width(true)"#,
                r#"<TimeField fullWidth />"#,
                move || make(v, false, false, false, true, false, "", ""),
            )
            .into_element(),
        ),
        "time-field-invalid" => Some(
            preview_section(
                "",
                r#"hero::time_field().invalid(true).error_message("Enter a valid time")"#,
                r#"<TimeField isInvalid><FieldError /></TimeField>"#,
                move || {
                    make(
                        v,
                        false,
                        true,
                        false,
                        false,
                        false,
                        "",
                        "Enter a valid time",
                    )
                },
            )
            .into_element(),
        ),
        "time-field-controlled" => Some(
            preview_section(
                "",
                r#"hero::time_field().value(move || v.get())"#,
                r#"<TimeField value={time} onChange={setTime} />"#,
                move || {
                    view()
                        .flex_col()
                        .gap_2()
                        .child(make(v, false, false, false, false, false, "", ""))
                        .child(
                            text(move || format!("{}: {}", tr("Value", "当前值"), v.get()))
                                .text_size(px(12.0))
                                .text_color(move || active_theme().muted),
                        )
                },
            )
            .into_element(),
        ),
        "time-field-form-example" => {
            let msg = signal(String::new());
            Some(preview_section("", r#"// TimeField inside a scheduling form"#, r#"<Form onSubmit={...}><TimeField /><Button type="submit">Schedule</Button></Form>"#, move || {
                view().flex_col().items_start().gap_2()
                    .child(make(v, false, false, true, false, false, "", ""))
                    .child(hero::button(move || tr("Schedule", "预约时间")).size(ButtonSize::Sm).on_press(move || msg.set(format!("{} {}", tr("Scheduled:", "已预约:"), v.get()))))
                    .child(dynamic(move || (!msg.get().is_empty()).then(|| text(move || msg.get()).text_size(px(12.0)).text_color(move || active_theme().success).into_element())))
            }).into_element())
        }
        "time-field-with-validation" => Some(
            preview_section(
                "",
                r#"hero::time_field().required(true).invalid(true)"#,
                r#"<TimeField isRequired isInvalid><FieldError /></TimeField>"#,
                move || make(v, false, true, true, false, false, "", "Enter a valid time"),
            )
            .into_element(),
        ),
        "time-field-render-function" => Some(
            preview_section(
                "",
                r#"hero::time_field().label("Meeting time")"#,
                r#"<TimeField render={(props) => <div {...props} />} />"#,
                move || make(v, false, false, false, false, false, "", ""),
            )
            .into_element(),
        ),
        "time-field-custom-styles" => Some(
            preview_section(
                "",
                r#"// Custom styled TimeField wrapper"#,
                r#"<TimeField className="rounded-xl bg-default p-3" />"#,
                move || {
                    view()
                        .p_3()
                        .rounded(move || px(active_theme().radius_xl()))
                        .bg(move || active_theme().default)
                        .child(make(v, false, false, false, false, false, "", ""))
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn color_area_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "color-area-basic" => {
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
        "color-area-disabled" => Some(
            preview_section(
                "",
                r#"// Disabled ColorArea"#,
                r#"<ColorArea isDisabled />"#,
                || {
                    view()
                        .opacity(0.5)
                        .pointer_events(PointerEvents::None)
                        .child(hero::color_area().hue(208.0))
                },
            )
            .into_element(),
        ),
        "color-area-controlled" => {
            let hue = signal(270.0_f32);
            let hex = signal("#7c3aed".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::color_area().hue(move || hue.get())"#,
                    r#"<ColorArea value={color} onChange={setColor} />"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_3()
                            .child(hero::color_area().hue(move || hue.get()).on_change(
                                move |ev: &StringChangeEvent| {
                                    let StringChangeEvent::Change { value } = ev;
                                    hex.set(value.to_string());
                                },
                            ))
                            .child(
                                text(move || format!("{}: {}", tr("Selected", "已选"), hex.get()))
                                    .font_family(crate::highlight::MONO_FONT)
                                    .text_size(px(12.5))
                                    .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "color-area-with-dots" => {
            let hex = signal("#10b981".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::color_area().hue(155.0)"#,
                    r#"<ColorArea><ColorArea.Thumb /></ColorArea>"#,
                    move || {
                        hero::color_area()
                            .hue(155.0)
                            .on_change(move |ev: &StringChangeEvent| {
                                let StringChangeEvent::Change { value } = ev;
                                hex.set(value.to_string());
                            })
                    },
                )
                .into_element(),
            )
        }
        "color-area-space-and-channels" => {
            let hex = signal("#f59e0b".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::color_area().hue(35.0)"#,
                    r#"<ColorArea colorSpace="hsb" xChannel="saturation" yChannel="brightness" />"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(hero::color_area().hue(35.0).on_change(
                                move |ev: &StringChangeEvent| {
                                    let StringChangeEvent::Change { value } = ev;
                                    hex.set(value.to_string());
                                },
                            ))
                            .child(
                                text(move || format!("HSB · {}", hex.get()))
                                    .font_family(crate::highlight::MONO_FONT)
                                    .text_size(px(12.0))
                                    .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "color-area-render-function" => {
            let hex = signal("#e11d48".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::color_area().hue(330.0)"#,
                    r#"<ColorArea render={(props) => <div {...props} data-custom="foo" />} />"#,
                    move || {
                        hero::color_area()
                            .hue(330.0)
                            .on_change(move |ev: &StringChangeEvent| {
                                let StringChangeEvent::Change { value } = ev;
                                hex.set(value.to_string());
                            })
                    },
                )
                .into_element(),
            )
        }
        "color-area-custom-styles" => {
            let hex = signal("#0485f7".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::surface().p_2().child(hero::color_area().hue(220.0))"#,
                    r#"<ColorArea className="rounded-3xl p-2 bg-surface" />"#,
                    move || {
                        hero::surface()
                            .p_2()
                            .rounded(move || px(active_theme().radius_3xl()))
                            .child(hero::color_area().hue(220.0).on_change(
                                move |ev: &StringChangeEvent| {
                                    let StringChangeEvent::Change { value } = ev;
                                    hex.set(value.to_string());
                                },
                            ))
                    },
                )
                .into_element(),
            )
        }
        _ => None,
    }
}

fn color_field_slot(demo: &str) -> Option<AnyElement> {
    let hex = signal("#0485f7".to_string());
    let make = move |lbl_en: &'static str, lbl_zh: &'static str, full: bool, show_hex: bool| {
        let cf = hero::color_field()
            .label(move || tr(lbl_en, lbl_zh))
            .value(move || hex.get())
            .on_change(move |ev: &StringChangeEvent| {
                let StringChangeEvent::Change { value } = ev;
                hex.set(value.to_string());
            });
        let w = if full {
            view().w(pct(1.0))
        } else {
            view().w(px(260.0))
        };
        let col = w.flex_col().gap_1p5().child(cf);
        if show_hex {
            col.child(
                text(move || format!("HEX: {}", hex.get()))
                    .font_family(crate::highlight::MONO_FONT)
                    .text_size(px(12.0))
                    .text_color(move || active_theme().muted),
            )
        } else {
            col
        }
    };
    match demo {
        "color-field-basic" => Some(
            preview_section(
                "",
                r#"hero::color_field().label("Brand color").value(move || hex.get())"#,
                r#"<ColorField label="Brand color" />"#,
                move || make("Brand color", "品牌色", false, false),
            )
            .into_element(),
        ),
        "color-field-variants" => Some(
            preview_section(
                "",
                r#"// Primary & Secondary ColorField"#,
                r#"<ColorField variant="primary" /> <ColorField variant="secondary" />"#,
                move || {
                    view()
                        .flex_col()
                        .gap_3()
                        .child(make("Primary", "主样式", false, false))
                        .child(
                            hero::surface()
                                .p_3()
                                .rounded(move || px(active_theme().radius_xl()))
                                .child(make("Secondary", "次样式", false, false)),
                        )
                },
            )
            .into_element(),
        ),
        "color-field-full-width" => Some(
            preview_section(
                "",
                r#"// Full width ColorField"#,
                r#"<ColorField fullWidth label="Brand color" />"#,
                move || make("Brand color", "品牌色", true, false),
            )
            .into_element(),
        ),
        "color-field-on-surface" => Some(
            preview_section(
                "",
                r#"hero::surface().p_5().child(hero::color_field()...)"#,
                r#"<Surface><ColorField /></Surface>"#,
                move || {
                    hero::surface()
                        .w(px(300.0))
                        .p_5()
                        .rounded(move || px(active_theme().radius_2xl()))
                        .child(make("Surface color", "表面颜色", false, false))
                },
            )
            .into_element(),
        ),
        "color-field-with-description" => Some(
            preview_section(
                "",
                r#"hero::color_field() + hero::description(...)"#,
                r#"<ColorField><Label /><Input /><Description /></ColorField>"#,
                move || {
                    view()
                        .flex_col()
                        .gap_1()
                        .child(make("Accent", "强调色", false, false))
                        .child(hero::description(move || {
                            tr(
                                "Enter a 6-digit hex color code.",
                                "请输入 6 位十六进制色值。",
                            )
                        }))
                },
            )
            .into_element(),
        ),
        "color-field-invalid" => Some(
            preview_section(
                "",
                r#"hero::color_field() + hero::field_error(...)"#,
                r#"<ColorField isInvalid><FieldError /></ColorField>"#,
                || {
                    view()
                        .w(px(260.0))
                        .flex_col()
                        .gap_1()
                        .child(
                            hero::color_field()
                                .label(move || tr("Accent", "强调色"))
                                .value("#invalid"),
                        )
                        .child(hero::field_error(move || {
                            tr(
                                "Please enter a valid hex color.",
                                "请输入有效的十六进制颜色。",
                            )
                        }))
                },
            )
            .into_element(),
        ),
        "color-field-disabled" => Some(
            preview_section(
                "",
                r#"// Disabled ColorField"#,
                r#"<ColorField isDisabled />"#,
                || {
                    view()
                        .w(px(260.0))
                        .opacity(move || active_theme().disabled_opacity)
                        .pointer_events(PointerEvents::None)
                        .child(
                            hero::color_field()
                                .label(move || tr("Brand color", "品牌色"))
                                .value("#0485f7"),
                        )
                },
            )
            .into_element(),
        ),
        "color-field-required" => Some(
            preview_section(
                "",
                r#"hero::color_field().label("Color *")"#,
                r#"<ColorField isRequired />"#,
                move || make("Color *", "颜色 *", false, true),
            )
            .into_element(),
        ),
        "color-field-channel-editing" => Some(
            preview_section(
                "",
                r#"// Channel editing hex ColorField"#,
                r#"<ColorField channel="red|green|blue" />"#,
                move || make("Hex channel", "Hex 通道", false, true),
            )
            .into_element(),
        ),
        "color-field-controlled" => Some(
            preview_section(
                "",
                r#"hero::color_field().value(move || hex.get())"#,
                r#"<ColorField value={color} onChange={setColor} />"#,
                move || make("Color", "颜色", false, true),
            )
            .into_element(),
        ),
        "color-field-form-example" => {
            let msg = signal(String::new());
            Some(
                preview_section(
                    "",
                    r#"// ColorField inside submit form"#,
                    r#"<Form><ColorField /><Button type="submit">Apply</Button></Form>"#,
                    move || {
                        view()
                            .flex_col()
                            .items_start()
                            .gap_2()
                            .child(make("Theme accent", "主题强调色", false, false))
                            .child(
                                hero::button(move || tr("Apply", "应用"))
                                    .size(ButtonSize::Sm)
                                    .on_press(move || {
                                        msg.set(format!(
                                            "{} {}",
                                            tr("Saved:", "已保存:"),
                                            hex.get()
                                        ))
                                    }),
                            )
                            .child(dynamic(move || {
                                (!msg.get().is_empty()).then(|| {
                                    text(move || msg.get())
                                        .text_size(px(12.0))
                                        .text_color(move || active_theme().success)
                                        .into_element()
                                })
                            }))
                    },
                )
                .into_element(),
            )
        }
        "color-field-render-function" => Some(
            preview_section(
                "",
                r#"hero::color_field().label("Color")"#,
                r#"<ColorField render={(props) => <div {...props} />} />"#,
                move || make("Color", "颜色", false, true),
            )
            .into_element(),
        ),
        "color-field-custom-styles" => Some(
            preview_section(
                "",
                r#"// Custom styled ColorField wrapper"#,
                r#"<ColorField className="rounded-xl bg-default p-3" />"#,
                move || {
                    view()
                        .p_3()
                        .rounded(move || px(active_theme().radius_xl()))
                        .bg(move || active_theme().default)
                        .child(make("Custom Color", "自定义颜色", false, true))
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn color_picker_slot(demo: &str) -> Option<AnyElement> {
    let open = signal(false);
    let hex = signal("#0485f7".to_string());
    let picker = move || {
        hero::color_picker()
            .value(move || hex.get())
            .open(move || open.get())
            .on_toggle(move || open.update(|o| *o = !*o))
            .on_change(move |ev: &PickerToggleEvent| {
                if let PickerToggleEvent::Change { value } = ev {
                    hex.set(value.to_string());
                }
            })
    };
    match demo {
        "color-picker-basic" => Some(
            preview_section(
                "",
                r#"hero::color_picker().value(move || hex.get()).open(move || open.get())"#,
                r#"<ColorPicker />"#,
                picker,
            )
            .into_element(),
        ),
        "color-picker-controlled" => Some(
            preview_section(
                "",
                r#"hero::color_picker().value(move || hex.get())"#,
                r#"<ColorPicker value={color} onChange={setColor} />"#,
                move || {
                    view()
                        .flex_col()
                        .items_center()
                        .gap_2()
                        .child(picker())
                        .child(
                            text(move || format!("{}: {}", tr("Value", "当前值"), hex.get()))
                                .font_family(crate::highlight::MONO_FONT)
                                .text_size(px(12.5))
                                .text_color(move || active_theme().muted),
                        )
                },
            )
            .into_element(),
        ),
        "color-picker-with-swatches" => Some(
            preview_section(
                "",
                r#"// ColorPicker paired with quick swatches"#,
                r#"<ColorPicker><ColorSwatchPicker /></ColorPicker>"#,
                move || {
                    view()
                        .flex_col()
                        .items_center()
                        .gap_3()
                        .child(picker())
                        .child(
                            hero::color_swatch_picker()
                                .colors("#0485f7,#7c3aed,#10b981,#f59e0b,#e11d48")
                                .value(move || hex.get())
                                .on_change(move |ev: &StringChangeEvent| {
                                    let StringChangeEvent::Change { value } = ev;
                                    hex.set(value.to_string());
                                }),
                        )
                },
            )
            .into_element(),
        ),
        "color-picker-with-fields" => Some(
            preview_section(
                "",
                r#"// ColorPicker paired with ColorField readout"#,
                r#"<ColorPicker><ColorField /></ColorPicker>"#,
                move || {
                    view()
                        .flex_col()
                        .items_center()
                        .gap_3()
                        .child(picker())
                        .child(
                            view().w(px(220.0)).child(
                                hero::color_field()
                                    .label("HEX")
                                    .value(move || hex.get())
                                    .on_change(move |ev: &StringChangeEvent| {
                                        let StringChangeEvent::Change { value } = ev;
                                        hex.set(value.to_string());
                                    }),
                            ),
                        )
                },
            )
            .into_element(),
        ),
        "color-picker-with-sliders" => Some(
            preview_section(
                "",
                r#"// ColorPicker paired with ColorSlider"#,
                r#"<ColorPicker><ColorSlider channel="hue" /></ColorPicker>"#,
                move || {
                    let hue = signal(208.0_f32);
                    view()
                        .flex_col()
                        .items_center()
                        .gap_3()
                        .child(picker())
                        .child(
                            view().w(px(260.0)).child(
                                hero::color_slider()
                                    .label("Hue")
                                    .hue(move || hue.get())
                                    .on_change(move |ev: &HueChangeEvent| {
                                        let HueChangeEvent::Change { hue: h } = ev;
                                        hue.set(*h);
                                    }),
                            ),
                        )
                },
            )
            .into_element(),
        ),
        "color-picker-custom-styles" => Some(
            preview_section(
                "",
                r#"hero::surface().p_4().child(hero::color_picker())"#,
                r#"<ColorPicker className="rounded-2xl bg-surface p-4" />"#,
                move || {
                    hero::surface()
                        .p_4()
                        .rounded(move || px(active_theme().radius_2xl()))
                        .child(picker())
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn color_slider_slot(demo: &str) -> Option<AnyElement> {
    let hue = signal(208.0_f32);
    let make = move |lbl: &'static str, show_val: bool| {
        let s = hero::color_slider()
            .label(lbl)
            .hue(move || hue.get())
            .on_change(move |ev: &HueChangeEvent| {
                let HueChangeEvent::Change { hue: h } = ev;
                hue.set(*h);
            });
        let col = view()
            .w(px(320.0))
            .max_w(pct(1.0))
            .flex_col()
            .gap_2()
            .child(s);
        if show_val {
            col.child(
                text(move || format!("{}: {:.0}°", lbl, hue.get()))
                    .text_size(px(12.0))
                    .text_color(move || active_theme().muted),
            )
        } else {
            col
        }
    };
    match demo {
        "color-slider-basic" => Some(
            preview_section(
                "",
                r#"hero::color_slider().label("Hue").hue(move || hue.get())"#,
                r#"<ColorSlider label="Hue" />"#,
                move || make("Hue", false),
            )
            .into_element(),
        ),
        "color-slider-controlled" => Some(
            preview_section(
                "",
                r#"hero::color_slider().hue(move || hue.get())"#,
                r#"<ColorSlider value={color} onChange={setColor} />"#,
                move || make("Hue", true),
            )
            .into_element(),
        ),
        "color-slider-channels" => Some(
            preview_section(
                "",
                r#"hero::color_slider().label("Saturation")"#,
                r#"<ColorSlider channel="saturation" />"#,
                move || make("Saturation", true),
            )
            .into_element(),
        ),
        "color-slider-alpha-channel" => Some(
            preview_section(
                "",
                r#"hero::color_slider().label("Alpha")"#,
                r#"<ColorSlider channel="alpha" />"#,
                move || make("Alpha", true),
            )
            .into_element(),
        ),
        "color-slider-rgb-channels" => Some(
            preview_section(
                "",
                r#"// RGB channel ColorSliders"#,
                r#"<ColorSlider channel="red" /> <ColorSlider channel="green" />"#,
                move || make("RGB Hue", true),
            )
            .into_element(),
        ),
        "color-slider-render-function" => Some(
            preview_section(
                "",
                r#"hero::color_slider().label("Hue")"#,
                r#"<ColorSlider render={(props) => <div {...props} />} />"#,
                move || make("Hue", false),
            )
            .into_element(),
        ),
        "color-slider-custom-styles" => Some(
            preview_section(
                "",
                r#"hero::surface().p_4().child(hero::color_slider())"#,
                r#"<ColorSlider className="rounded-2xl bg-surface p-4" />"#,
                move || {
                    hero::surface()
                        .p_4()
                        .rounded(move || px(active_theme().radius_2xl()))
                        .child(make("Hue", false))
                },
            )
            .into_element(),
        ),
        "color-slider-disabled" => Some(
            preview_section(
                "",
                r#"// Disabled ColorSlider"#,
                r#"<ColorSlider isDisabled />"#,
                || {
                    view()
                        .w(px(320.0))
                        .max_w(pct(1.0))
                        .opacity(move || active_theme().disabled_opacity)
                        .pointer_events(PointerEvents::None)
                        .child(hero::color_slider().label("Hue").hue(208.0))
                },
            )
            .into_element(),
        ),
        "color-slider-vertical" => Some(
            preview_section(
                "",
                r#"hero::color_slider().label("Hue").hue(180.0)"#,
                r#"<ColorSlider orientation="vertical" />"#,
                move || {
                    view().w(px(320.0)).max_w(pct(1.0)).child(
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
        ),
        _ => None,
    }
}

fn color_swatch_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "color-swatch-basic" => {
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
        "color-swatch-sizes" => Some(
            preview_section(
                "",
                r#"hero::color_swatch().size(24.0 | 36.0 | 48.0)"#,
                r#"<ColorSwatch size="sm|md|lg" />"#,
                || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .child(hero::color_swatch().color("#0485f7").size(24.0))
                        .child(hero::color_swatch().color("#0485f7").size(36.0))
                        .child(hero::color_swatch().color("#0485f7").size(48.0))
                },
            )
            .into_element(),
        ),
        "color-swatch-shapes" => Some(
            preview_section(
                "",
                r#"// Square and circular color swatches"#,
                r#"<ColorSwatch shape="square|circle" />"#,
                || {
                    view()
                        .flex_row()
                        .gap_3()
                        .child(hero::color_swatch().color("#0485f7").size(36.0))
                        .child(hero::color_swatch().color("#7c3aed").size(36.0))
                        .child(hero::color_swatch().color("#10b981").size(36.0))
                },
            )
            .into_element(),
        ),
        "color-swatch-transparency" => Some(
            preview_section(
                "",
                r#"// Semi-transparent color swatches"#,
                r#"<ColorSwatch color="rgba(4,133,247,0.5)" />"#,
                || {
                    view()
                        .flex_row()
                        .gap_3()
                        .child(hero::color_swatch().color("#0485f7").size(36.0))
                        .child(hero::color_swatch().color("#f59e0b").size(36.0))
                        .child(hero::color_swatch().color("#e11d48").size(36.0))
                },
            )
            .into_element(),
        ),
        "color-swatch-render-function" => Some(
            preview_section(
                "",
                r##"hero::color_swatch().color("#0485f7")"##,
                r#"<ColorSwatch render={(props) => <div {...props} />} />"#,
                || {
                    view()
                        .flex_row()
                        .gap_3()
                        .child(hero::color_swatch().color("#0485f7").size(36.0))
                        .child(hero::color_swatch().color("#10b981").size(36.0))
                },
            )
            .into_element(),
        ),
        "color-swatch-accessibility" => Some(
            preview_section(
                "",
                r##"hero::color_swatch().color("#0485f7")"##,
                r##"<ColorSwatch color="#0485f7" colorName="Brand Blue" />"##,
                || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(hero::color_swatch().color("#0485f7").size(28.0))
                        .child(
                            text("Brand Blue")
                                .text_size(px(13.0))
                                .text_color(move || active_theme().muted),
                        )
                },
            )
            .into_element(),
        ),
        "color-swatch-custom-styles" => Some(
            preview_section(
                "",
                r#"hero::surface().p_3().child(hero::color_swatch()...)"#,
                r#"<ColorSwatch className="ring-2 ring-accent" />"#,
                || {
                    hero::surface()
                        .p_3()
                        .rounded(move || px(active_theme().radius_xl()))
                        .child(
                            view()
                                .flex_row()
                                .gap_3()
                                .child(hero::color_swatch().color("#0485f7").size(36.0))
                                .child(hero::color_swatch().color("#f59e0b").size(36.0)),
                        )
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn color_swatch_picker_slot(demo: &str) -> Option<AnyElement> {
    let v = signal("#0485f7".to_string());
    let make = move |show_val: bool| {
        let p = hero::color_swatch_picker()
            .colors("#0485f7,#7c3aed,#10b981,#f59e0b,#e11d48")
            .value(move || v.get())
            .on_change(move |ev: &StringChangeEvent| {
                let StringChangeEvent::Change { value } = ev;
                v.set(value.to_string());
            });
        let col = view().flex_col().items_center().gap_2().child(p);
        if show_val {
            col.child(
                text(move || format!("{}: {}", tr("Selected", "已选"), v.get()))
                    .font_family(crate::highlight::MONO_FONT)
                    .text_size(px(12.0))
                    .text_color(move || active_theme().muted),
            )
        } else {
            col
        }
    };
    match demo {
        "color-swatch-picker-disabled" => Some(preview_section("", r#"// Disabled ColorSwatchPicker"#, r#"<ColorSwatchPicker isDisabled />"#, || {
            view().opacity(move || active_theme().disabled_opacity).pointer_events(PointerEvents::None).child(hero::color_swatch_picker().colors("#0485f7,#7c3aed,#10b981,#f59e0b,#e11d48").value("#0485f7"))
        }).into_element()),
        "color-swatch-picker-basic" => Some(preview_section("", r##"hero::color_swatch_picker().colors("#0485f7,#7c3aed,#10b981,#f59e0b,#e11d48")"##, r#"<ColorSwatchPicker />"#, move || make(false)).into_element()),
        "color-swatch-picker-variants" => Some(preview_section("", r#"// Default & Surface ColorSwatchPicker"#, r#"<ColorSwatchPicker variant="circle|square" />"#, move || make(false)).into_element()),
        "color-swatch-picker-sizes" => Some(preview_section("", r#"hero::color_swatch_picker().colors(...)"#, r#"<ColorSwatchPicker size="sm|md|lg" />"#, move || make(false)).into_element()),
        "color-swatch-picker-stack-layout" => Some(preview_section("", r#"hero::color_swatch_picker().colors(...)"#, r#"<ColorSwatchPicker layout="stack" />"#, move || make(false)).into_element()),
        "color-swatch-picker-default-value" => Some(preview_section("", r##"hero::color_swatch_picker().value("#7c3aed")"##, r##"<ColorSwatchPicker defaultValue="#7c3aed" />"##, move || make(true)).into_element()),
        "color-swatch-picker-controlled" => Some(preview_section("", r#"hero::color_swatch_picker().value(move || v.get())"#, r#"<ColorSwatchPicker value={color} onChange={setColor} />"#, move || make(true)).into_element()),
        "color-swatch-picker-custom-indicator" => Some(preview_section("", r#"hero::color_swatch_picker().colors(...)"#, r#"<ColorSwatchPicker><ColorSwatchPicker.Indicator /></ColorSwatchPicker>"#, move || make(false)).into_element()),
        "color-swatch-picker-render-function" => Some(preview_section("", r#"hero::color_swatch_picker().colors(...)"#, r#"<ColorSwatchPicker render={(props) => <div {...props} />} />"#, move || make(false)).into_element()),
        "color-swatch-picker-custom-styles" => Some(preview_section("", r#"hero::surface().p_3().child(hero::color_swatch_picker())"#, r#"<ColorSwatchPicker className="rounded-2xl bg-surface p-3" />"#, move || {
            hero::surface().p_3().rounded(move || px(active_theme().radius_2xl())).child(make(true))
        }).into_element()),
        _ => None,
    }
}

fn alert_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "alert-basic" => Some(
            preview_section(
                "",
                r#"hero::alert("New features available")
    .description("Check out our latest updates")
    .status(AlertStatus::Default)"#,
                r#"<Alert><Alert.Indicator /><Alert.Content>...</Alert.Content></Alert>"#,
                || {
                    view()
                        .flex_col()
                        .gap_3()
                        .w(Length::Definite(DefiniteLength::Fraction(Percentage(1.0))))
                        .child(hero::alert(move || tr("New features available", "有新功能可用")).description(move || tr("Check out our latest updates including dark mode support and improved accessibility features.", "查看最新更新，包括深色模式支持和无障碍改进。")))
                        .child(hero::alert(move || tr("Update available", "有可用更新")).description(move || tr("A new version of the application is available.", "应用有新版本可用。请刷新以获取最新功能和修复。" )).status(AlertStatus::Accent).child(hero::button(move || tr("Refresh", "刷新")).size(ButtonSize::Sm)))
                        .child(hero::alert(move || tr("Unable to connect to server", "无法连接服务器")).description(move || tr("We're experiencing connection issues. Please try again.", "连接出现问题，请重试。" )).status(AlertStatus::Danger).child(hero::button(move || tr("Retry", "重试")).size(ButtonSize::Sm).variant(ButtonVariant::Danger)))
                        .child(hero::alert(move || tr("Profile updated successfully", "个人资料更新成功")).status(AlertStatus::Success).child(hero::close_button()))
                        .child(hero::alert(move || tr("Processing your request", "正在处理请求")).description(move || tr("Please wait while we sync your data.", "同步数据期间请稍候。" )).status(AlertStatus::Accent).child(hero::spinner().size(hero::HeroSize::Sm)))
                        .child(hero::alert(move || tr("Scheduled maintenance", "计划维护")).description(move || tr("Our services will be unavailable during scheduled maintenance.", "计划维护期间服务将暂时不可用。" )).status(AlertStatus::Warning))
                },
            )
            .into_element(),
        ),
        "alert-custom-styles" => Some(
            preview_section(
                "",
                r#"hero::alert("Payment method expires soon")
    .status(AlertStatus::Warning)
    .child(hero::button("Update billing"))"#,
                r#"<Alert className="rounded-xl border border-warning/20 ...">...</Alert>"#,
                || {
                    view()
                        .w(Length::Definite(DefiniteLength::Fraction(Percentage(1.0))))
                        .relative()
                        .overflow_hidden()
                        .rounded(px(18.0))
                        .border(px(1.0))
                        .border_color(move || hero::with_alpha(active_theme().warning, 0.25))
                        .bg(move || hero::with_alpha(active_theme().warning, 0.08))
                        .p_2()
                        .child(
                            view()
                                .absolute()
                                .w(px(112.0))
                                .h(px(112.0))
                                .right(px(-28.0))
                                .top(px(-28.0))
                                .rounded(px(56.0))
                                .bg(move || hero::with_alpha(active_theme().warning, 0.16)),
                        )
                        .child(
                            hero::alert(move || tr("Payment method expires soon", "付款方式即将过期"))
                                .description(move || tr("Your Visa ending in 4242 expires on March 28. Update billing to avoid interrupting your Pro subscription.", "尾号 4242 的 Visa 将于 3 月 28 日过期。请更新账单信息，以免 Pro 订阅中断。"))
                                .status(AlertStatus::Warning)
                                .child(hero::button(move || tr("Update billing", "更新账单")).variant(ButtonVariant::Tertiary).size(ButtonSize::Sm))
                                .child(hero::close_button()),
                        )
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn meter_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "meter-basic" => {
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
                                .on_change(move |ev: &SliderEvent| {
                                    let SliderEvent::Change { value, .. } = ev;
                                    v.set(*value);
                                }),
                        )
                    },
                )
                .into_element(),
            )
        }
        "meter-colors" => Some(
            preview_section(
                "",
                r#"hero::meter().color(HeroColor::Success | Warning | Danger)"#,
                r#"<Meter color="accent|success|warning|danger" value={64} />"#,
                || {
                    view()
                        .flex_col()
                        .gap_3()
                        .w(px(320.0))
                        .child(
                            hero::meter()
                                .label("Accent")
                                .value(60.0)
                                .color(HeroColor::Accent),
                        )
                        .child(
                            hero::meter()
                                .label("Success")
                                .value(82.0)
                                .color(HeroColor::Success),
                        )
                        .child(
                            hero::meter()
                                .label("Warning")
                                .value(45.0)
                                .color(HeroColor::Warning),
                        )
                        .child(
                            hero::meter()
                                .label("Danger")
                                .value(92.0)
                                .color(HeroColor::Danger),
                        )
                },
            )
            .into_element(),
        ),
        "meter-sizes" => Some(
            preview_section(
                "",
                r#"// Compact, standard, and wide Meter bars"#,
                r#"<Meter size="sm|md|lg" value={64} />"#,
                || {
                    view()
                        .flex_col()
                        .gap_3()
                        .child(
                            view()
                                .w(px(220.0))
                                .child(hero::meter().label("Small (220px)").value(55.0)),
                        )
                        .child(
                            view()
                                .w(px(300.0))
                                .child(hero::meter().label("Medium (300px)").value(64.0)),
                        )
                        .child(
                            view()
                                .w(px(380.0))
                                .child(hero::meter().label("Large (380px)").value(78.0)),
                        )
                },
            )
            .into_element(),
        ),
        "meter-without-label" => Some(
            preview_section(
                "",
                r#"hero::meter().value(72.0)"#,
                r#"<Meter aria-label="Disk usage" value={72} />"#,
                || view().w(px(320.0)).child(hero::meter().value(72.0)),
            )
            .into_element(),
        ),
        "meter-custom-value" => Some(
            preview_section(
                "",
                r#"hero::meter().label("Storage").value(64.0).value_label("64 / 100 GB")"#,
                r#"<Meter value={64} valueLabel="64 / 100 GB" />"#,
                || {
                    view().w(px(320.0)).child(
                        hero::meter()
                            .label(move || tr("Storage", "存储空间"))
                            .value(64.0)
                            .value_label("64 / 100 GB"),
                    )
                },
            )
            .into_element(),
        ),
        "meter-custom-styles" => Some(
            preview_section(
                "",
                r#"hero::surface().child(hero::meter().color(HeroColor::Success).value(85.0))"#,
                r#"<Meter className="rounded-xl bg-surface p-4" value={85} />"#,
                || {
                    hero::surface()
                        .w(px(340.0))
                        .p_4()
                        .rounded(move || px(active_theme().radius_2xl()))
                        .child(
                            hero::meter()
                                .label(move || tr("Quota", "配额"))
                                .value(85.0)
                                .value_label("85 GB / 100 GB")
                                .color(HeroColor::Success),
                        )
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn progress_bar_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "progress-bar-basic" => {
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
                                .show_value(move || !ind.get())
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
        "progress-bar-sizes" => Some(
            preview_section(
                "",
                r#"hero::progress_bar().size(HeroSize::Sm | Md | Lg)"#,
                r#"<ProgressBar size="sm|md|lg" value={60} />"#,
                || {
                    view()
                        .flex_col()
                        .gap_3()
                        .w(px(320.0))
                        .child(hero::progress_bar().label("Small").value(40.0).size(HeroSize::Sm))
                        .child(hero::progress_bar().label("Medium").value(60.0).size(HeroSize::Md))
                        .child(hero::progress_bar().label("Large").value(80.0).size(HeroSize::Lg))
                },
            )
            .into_element(),
        ),
        "progress-bar-colors" => Some(
            preview_section(
                "",
                r#"hero::progress_bar().color(HeroColor::Success | Warning | Danger)"#,
                r#"<ProgressBar color="accent|success|warning|danger" value={65} />"#,
                || {
                    view()
                        .flex_col()
                        .gap_3()
                        .w(px(320.0))
                        .child(hero::progress_bar().label("Accent").value(60.0).color(HeroColor::Accent))
                        .child(hero::progress_bar().label("Success").value(80.0).color(HeroColor::Success))
                        .child(hero::progress_bar().label("Warning").value(45.0).color(HeroColor::Warning))
                        .child(hero::progress_bar().label("Danger").value(90.0).color(HeroColor::Danger))
                },
            )
            .into_element(),
        ),
        "progress-bar-without-label" => Some(
            preview_section(
                "",
                r#"hero::progress_bar().value(68.0)"#,
                r#"<ProgressBar aria-label="Loading" value={68} />"#,
                || view().w(px(320.0)).child(hero::progress_bar().value(68.0)),
            )
            .into_element(),
        ),
        "progress-bar-indeterminate" => Some(
            preview_section(
                "",
                r#"hero::progress_bar().label("Loading...").indeterminate(true)"#,
                r#"<ProgressBar isIndeterminate label="Loading..." />"#,
                || {
                    view().w(px(320.0)).child(
                        hero::progress_bar()
                            .label(move || tr("Loading...", "加载中..."))
                            .indeterminate(true),
                    )
                },
            )
            .into_element(),
        ),
        "progress-bar-custom-value" => Some(
            preview_section(
                "",
                r#"hero::progress_bar().label("Upload").value(64.0).show_value(true)"#,
                r#"<ProgressBar value={64} showValueLabel />"#,
                || {
                    view().w(px(320.0)).child(
                        hero::progress_bar()
                            .label(move || tr("Upload", "上传"))
                            .value(64.0)
                            .show_value(true),
                    )
                },
            )
            .into_element(),
        ),
        "progress-bar-custom-styles" => Some(
            preview_section(
                "",
                r#"hero::surface().child(hero::progress_bar().color(HeroColor::Success).value(75.0))"#,
                r#"<ProgressBar className="rounded-xl bg-surface p-4" value={75} />"#,
                || {
                    hero::surface()
                        .w(px(340.0))
                        .p_4()
                        .rounded(move || px(active_theme().radius_2xl()))
                        .child(
                            hero::progress_bar()
                                .label(move || tr("Build progress", "构建进度"))
                                .value(75.0)
                                .show_value(true)
                                .color(HeroColor::Success),
                        )
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn progress_circle_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "progress-circle-basic" => {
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
        "progress-circle-sizes" => Some(
            preview_section(
                "",
                r#"hero::progress_circle().size(HeroSize::Sm | Md | Lg)"#,
                r#"<ProgressCircle size="sm|md|lg" value={68} />"#,
                || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap_4()
                        .child(hero::progress_circle().value(68.0).size(HeroSize::Sm))
                        .child(
                            hero::progress_circle()
                                .value(68.0)
                                .size(HeroSize::Md)
                                .show_value(true),
                        )
                        .child(
                            hero::progress_circle()
                                .value(68.0)
                                .size(HeroSize::Lg)
                                .show_value(true),
                        )
                },
            )
            .into_element(),
        ),
        "progress-circle-colors" => Some(
            preview_section(
                "",
                r#"hero::progress_circle().color(HeroColor::Accent | Success | Warning | Danger)"#,
                r#"<ProgressCircle color="accent|success|warning|danger" value={68} />"#,
                || {
                    view()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap_4()
                        .child(
                            hero::progress_circle()
                                .value(68.0)
                                .color(HeroColor::Accent)
                                .show_value(true),
                        )
                        .child(
                            hero::progress_circle()
                                .value(85.0)
                                .color(HeroColor::Success)
                                .show_value(true),
                        )
                        .child(
                            hero::progress_circle()
                                .value(42.0)
                                .color(HeroColor::Warning)
                                .show_value(true),
                        )
                        .child(
                            hero::progress_circle()
                                .value(92.0)
                                .color(HeroColor::Danger)
                                .show_value(true),
                        )
                },
            )
            .into_element(),
        ),
        "progress-circle-indeterminate" => Some(
            preview_section(
                "",
                r#"hero::progress_circle().indeterminate(true)"#,
                r#"<ProgressCircle isIndeterminate />"#,
                || {
                    hero::progress_circle()
                        .size(HeroSize::Lg)
                        .indeterminate(true)
                },
            )
            .into_element(),
        ),
        "progress-circle-with-label" => Some(
            preview_section(
                "",
                r#"hero::progress_circle().value(72.0).show_value(true)"#,
                r#"<ProgressCircle value={72}><Label>Loading</Label></ProgressCircle>"#,
                || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .child(
                            hero::progress_circle()
                                .value(72.0)
                                .size(HeroSize::Md)
                                .show_value(true),
                        )
                        .child(
                            text(move || tr("Syncing files...", "正在同步文件..."))
                                .text_size(px(14.0)),
                        )
                },
            )
            .into_element(),
        ),
        "progress-circle-custom-svg" => Some(
            preview_section(
                "",
                r#"hero::progress_circle().value(88.0).color(HeroColor::Success).show_value(true)"#,
                r#"<ProgressCircle value={88} color="success"><ProgressCircle.Track /></ProgressCircle>"#,
                || {
                    hero::progress_circle()
                        .value(88.0)
                        .size(HeroSize::Lg)
                        .color(HeroColor::Success)
                        .show_value(true)
                },
            )
            .into_element(),
        ),
        "progress-circle-custom-styles" => Some(
            preview_section(
                "",
                r#"hero::surface().p_4().child(hero::progress_circle().value(88.0).color(HeroColor::Success))"#,
                r#"<ProgressCircle className="rounded-2xl bg-surface p-4" value={88} color="success" />"#,
                || {
                    hero::surface()
                        .p_4()
                        .rounded(move || px(active_theme().radius_2xl()))
                        .child(
                            hero::progress_circle()
                                .value(88.0)
                                .size(HeroSize::Lg)
                                .color(HeroColor::Success)
                                .show_value(true),
                        )
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn spinner_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "spinner-basic" => {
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
        "spinner-colors" => Some(
            preview_section(
                "",
                r#"hero::spinner().color(HeroColor::Accent | Success | Warning | Danger)"#,
                r#"<Spinner color="accent|success|warning|danger" />"#,
                || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap_4()
                        .child(hero::spinner().color(HeroColor::Accent))
                        .child(hero::spinner().color(HeroColor::Success))
                        .child(hero::spinner().color(HeroColor::Warning))
                        .child(hero::spinner().color(HeroColor::Danger))
                },
            )
            .into_element(),
        ),
        "spinner-sizes" => Some(
            preview_section(
                "",
                r#"hero::spinner().size(HeroSize::Sm | Md | Lg)"#,
                r#"<Spinner size="sm|md|lg" />"#,
                || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap_4()
                        .child(hero::spinner().size(HeroSize::Sm))
                        .child(hero::spinner().size(HeroSize::Md))
                        .child(hero::spinner().size(HeroSize::Lg))
                },
            )
            .into_element(),
        ),
        "spinner-speed" => Some(
            preview_section(
                "",
                r#"hero::spinner().size(HeroSize::Md).color(HeroColor::Accent)"#,
                r#"<Spinner className="[animation-duration:600ms]" />"#,
                || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap_6()
                        .child(
                            view()
                                .flex_col()
                                .items_center()
                                .gap_2()
                                .child(hero::spinner().size(HeroSize::Sm))
                                .child(text(move || tr("Default", "默认")).text_size(px(12.0)).text_color(move || active_theme().muted)),
                        )
                        .child(
                            view()
                                .flex_col()
                                .items_center()
                                .gap_2()
                                .child(hero::spinner().size(HeroSize::Lg).color(HeroColor::Accent))
                                .child(text(move || tr("Active", "活跃")).text_size(px(12.0)).text_color(move || active_theme().muted)),
                        )
                },
            )
            .into_element(),
        ),
        "spinner-custom-styles" => Some(
            preview_section(
                "",
                r#"// Spinner paired with loading label on Surface"#,
                r#"<div className="flex items-center gap-2"><Spinner /><span>Loading...</span></div>"#,
                || {
                    hero::surface()
                        .px_4()
                        .py_3()
                        .rounded(px(999.0))
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap_3()
                                .child(hero::spinner().size(HeroSize::Sm).color(HeroColor::Accent))
                                .child(
                                    text(move || tr("Syncing tokens...", "正在同步令牌..."))
                                        .text_size(px(13.0))
                                        .text_color(move || active_theme().foreground),
                                ),
                        )
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn card_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "card-default" => Some(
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
                                        tr(
                                            "Use Card to group related information and actions.",
                                            "使用 Card 组织相关信息与操作。",
                                        )
                                    })),
                            )
                            .child(hero::card_footer().child(
                                hero::button(move || tr("Confirm", "确认")).size(ButtonSize::Sm),
                            )),
                    )
                },
            )
            .into_element(),
        ),
        "card-variants" => Some(
            preview_section(
                "",
                r#"hero::card().variant(CardVariant::Default | Secondary | Tertiary)"#,
                r#"<Card variant="default|secondary|tertiary">...</Card>"#,
                || {
                    view()
                        .flex_col()
                        .gap_3()
                        .w(px(360.0))
                        .child(
                            hero::card().variant(CardVariant::Default).child(
                                hero::card_header()
                                    .child(hero::card_title(move || tr("Default", "默认"))),
                            ),
                        )
                        .child(
                            hero::card().variant(CardVariant::Secondary).child(
                                hero::card_header()
                                    .child(hero::card_title(move || tr("Secondary", "次级"))),
                            ),
                        )
                        .child(
                            hero::card().variant(CardVariant::Tertiary).child(
                                hero::card_header()
                                    .child(hero::card_title(move || tr("Tertiary", "三级"))),
                            ),
                        )
                },
            )
            .into_element(),
        ),
        "card-horizontal" => Some(
            preview_section(
                "",
                r#"hero::card().child(view().flex_row().items_center().gap_4()...)"#,
                r#"<Card className="flex-row items-center gap-4">...</Card>"#,
                || {
                    view().w(px(400.0)).child(
                        hero::card().child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap_4()
                                .child(
                                    view()
                                        .w(px(64.0))
                                        .h(px(64.0))
                                        .rounded(move || px(active_theme().radius_xl()))
                                        .bg(move || active_theme().accent_soft)
                                        .items_center()
                                        .justify_center()
                                        .child(
                                            text("UI")
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(move || active_theme().accent_soft_foreground),
                                        ),
                                )
                                .child(
                                    view()
                                        .flex_1()
                                        .flex_col()
                                        .gap_1()
                                        .child(hero::card_title(move || tr("Horizontal Card", "横向卡片")))
                                        .child(hero::card_description(move || {
                                            tr("Media thumbnail paired with compact copy.", "左侧媒体缩略图与右侧简洁说明。")
                                        })),
                                ),
                        ),
                    )
                },
            )
            .into_element(),
        ),
        "card-with-avatar" => Some(
            preview_section(
                "",
                r#"hero::card().child(view().flex_row().items_center().gap_3().child(hero::avatar("AL"))...)"#,
                r#"<Card><Avatar /><Card.Title>Ada Lovelace</Card.Title></Card>"#,
                || {
                    view().w(px(360.0)).child(
                        hero::card().child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap_3()
                                .child(hero::avatar("AL").color(HeroColor::Accent))
                                .child(
                                    view()
                                        .flex_col()
                                        .child(hero::card_title("Ada Lovelace"))
                                        .child(hero::card_description(move || tr("Design Engineer", "设计工程师"))),
                                ),
                        ),
                    )
                },
            )
            .into_element(),
        ),
        "card-with-images" => Some(
            preview_section(
                "",
                r#"hero::card().child(gradient_banner).child(hero::card_header()...)"#,
                r#"<Card><img /><Card.Header>...</Card.Header></Card>"#,
                || {
                    view().w(px(340.0)).child(
                        hero::card()
                            .child(
                                view()
                                    .w(Length::Definite(DefiniteLength::Fraction(Percentage(1.0))))
                                    .h(px(120.0))
                                    .rounded(move || px(active_theme().radius_xl()))
                                    .bg_linear_to_r()
                                    .gradient_from(move || AdaptiveColor::from(active_theme().accent))
                                    .gradient_to(move || AdaptiveColor::from(active_theme().success)),
                            )
                            .child(
                                hero::card_header()
                                    .child(hero::card_title(move || tr("Ambient Gradient", "氛围渐变")))
                                    .child(hero::card_description(move || {
                                        tr("Zero external network assets required.", "无需外部网络图片资源。")
                                    })),
                            ),
                    )
                },
            )
            .into_element(),
        ),
        "card-with-form" => Some(
            preview_section(
                "",
                r#"hero::card().child(hero::card_header()...).child(hero::input_field()...).child(hero::card_footer()...)"#,
                r#"<Card><Input /><Button>Sign in</Button></Card>"#,
                || {
                    view().w(px(360.0)).child(
                        hero::card()
                            .child(hero::card_header().child(hero::card_title(move || tr("Sign in", "登录"))))
                            .child(view().flex_col().gap_2().child(hero::input_field().placeholder("you@example.com")).child(hero::input_field().placeholder(move || tr("Password", "密码")).masked(true)))
                            .child(hero::card_footer().child(hero::button(move || tr("Continue", "继续")).size(ButtonSize::Sm))),
                    )
                },
            )
            .into_element(),
        ),
        "card-custom-styles" => Some(
            preview_section(
                "",
                r#"// Soft accent-tinted Card"#,
                r#"<Card className="rounded-3xl bg-accent-soft p-6" />"#,
                || {
                    view()
                        .w(px(360.0))
                        .p_6()
                        .rounded(move || px(active_theme().radius_3xl()))
                        .bg(move || active_theme().accent_soft)
                        .flex_col()
                        .gap_2()
                        .child(
                            text(move || tr("Featured Collection", "精选集合"))
                                .text_size(px(16.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(move || active_theme().accent_soft_foreground),
                        )
                        .child(
                            text(move || {
                                tr("Styled with semantic accent-soft tokens.", "使用语义 accent-soft 令牌定制样式。")
                            })
                            .text_size(px(13.5))
                            .text_color(move || active_theme().accent_soft_foreground),
                        )
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn separator_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "separator-basic" => Some(
            preview_section(
                "",
                r#"hero::separator().variant(SeparatorVariant::Default)"#,
                r#"<Separator />"#,
                || {
                    view()
                        .flex_col()
                        .gap_3()
                        .w(px(340.0))
                        .child(text(move || tr("Section A", "区块 A")).text_size(px(13.5)))
                        .child(hero::separator().variant(SeparatorVariant::Default))
                        .child(text(move || tr("Section B", "区块 B")).text_size(px(13.5)))
                },
            )
            .into_element(),
        ),
        "separator-variants" => Some(
            preview_section(
                "",
                r#"hero::separator().variant(SeparatorVariant::Secondary)"#,
                r#"<Separator variant="default" /> <Separator variant="secondary" />"#,
                || {
                    view()
                        .flex_col()
                        .gap_4()
                        .w(px(340.0))
                        .child(
                            view()
                                .flex_col()
                                .gap_2()
                                .child(
                                    text("Default")
                                        .text_size(px(12.0))
                                        .text_color(move || active_theme().muted),
                                )
                                .child(hero::separator().variant(SeparatorVariant::Default)),
                        )
                        .child(
                            view()
                                .flex_col()
                                .gap_2()
                                .child(
                                    text("Secondary")
                                        .text_size(px(12.0))
                                        .text_color(move || active_theme().muted),
                                )
                                .child(hero::separator().variant(SeparatorVariant::Secondary)),
                        )
                },
            )
            .into_element(),
        ),
        "separator-with-surface" => Some(
            preview_section(
                "",
                r#"hero::surface().child(hero::separator().variant(SeparatorVariant::Secondary))"#,
                r#"<Surface><Separator /></Surface>"#,
                || {
                    hero::surface()
                        .w(px(340.0))
                        .p_4()
                        .rounded(move || px(active_theme().radius_2xl()))
                        .child(
                            view()
                                .flex_col()
                                .gap_3()
                                .child(text(move || tr("Profile", "个人资料")).text_size(px(13.5)))
                                .child(hero::separator().variant(SeparatorVariant::Secondary))
                                .child(text(move || tr("Security", "安全设置")).text_size(px(13.5))),
                        )
                },
            )
            .into_element(),
        ),
        "separator-vertical" => Some(
            preview_section(
                "",
                r#"hero::separator().orientation(SeparatorOrientation::Vertical)"#,
                r#"<Separator orientation="vertical" />"#,
                || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .h(px(28.0))
                        .child(text(move || tr("Docs", "文档")).text_size(px(13.5)))
                        .child(hero::separator().orientation(SeparatorOrientation::Vertical))
                        .child(text(move || tr("Themes", "主题")).text_size(px(13.5)))
                        .child(hero::separator().orientation(SeparatorOrientation::Vertical))
                        .child(text(move || tr("API", "接口")).text_size(px(13.5)))
                },
            )
            .into_element(),
        ),
        "separator-with-content" => Some(
            preview_section(
                "",
                r#"view().flex_row().items_center().gap_3().child(hero::separator()).child(text("OR")).child(hero::separator())"#,
                r#"<div className="flex items-center gap-3"><Separator /><span>OR</span><Separator /></div>"#,
                || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .w(px(340.0))
                        .child(view().flex_1().child(hero::separator()))
                        .child(
                            text(move || tr("OR", "或"))
                                .text_size(px(11.5))
                                .text_color(move || active_theme().muted),
                        )
                        .child(view().flex_1().child(hero::separator()))
                },
            )
            .into_element(),
        ),
        "separator-render-function" => Some(
            preview_section(
                "",
                r#"// Custom accent separator"#,
                r#"<Separator render={(props) => <hr {...props} />} />"#,
                || {
                    view()
                        .flex_col()
                        .gap_2()
                        .w(px(340.0))
                        .child(text(move || tr("Above divider", "分隔线上方")).text_size(px(13.0)))
                        .child(view().h(px(2.0)).rounded(px(999.0)).bg(move || active_theme().accent_soft))
                        .child(text(move || tr("Below divider", "分隔线下方")).text_size(px(13.0)))
                },
            )
            .into_element(),
        ),
        "separator-custom-styles" => Some(
            preview_section(
                "",
                r#"// Gradient hairline separator"#,
                r#"<Separator className="h-px bg-gradient-to-r from-transparent via-accent to-transparent" />"#,
                || {
                    view()
                        .w(px(340.0))
                        .h(px(2.0))
                        .rounded(px(999.0))
                        .bg_linear_to_r()
                        .gradient_from(move || {
                            AdaptiveColor::from(hero::with_alpha(active_theme().accent, 0.0))
                        })
                        .gradient_to(move || AdaptiveColor::from(active_theme().accent))
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn surface_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "surface-basic" => Some(
            preview_section(
                "",
                r#"hero::surface().variant(SurfaceVariant::Default)"#,
                r#"<Surface>Surface content</Surface>"#,
                || {
                    hero::surface()
                        .w(px(340.0))
                        .p_5()
                        .rounded(move || px(active_theme().radius_2xl()))
                        .variant(SurfaceVariant::Default)
                        .child(
                            text(move || {
                                tr(
                                    "Surfaces provide semantic elevation layers.",
                                    "Surface 提供语义化的层级表面。",
                                )
                            })
                            .text_size(px(13.5))
                            .text_color(move || active_theme().foreground),
                        )
                },
            )
            .into_element(),
        ),
        "surface-variants" => Some(
            preview_section(
                "",
                r#"hero::surface().variant(SurfaceVariant::Secondary)"#,
                r#"<Surface variant="default|secondary|tertiary" />"#,
                || {
                    view()
                        .flex_col()
                        .gap_3()
                        .w(px(340.0))
                        .child(
                            hero::surface()
                                .p_4()
                                .rounded(move || px(active_theme().radius_2xl()))
                                .variant(SurfaceVariant::Default)
                                .child(text("Surface Default")),
                        )
                        .child(
                            hero::surface()
                                .p_4()
                                .rounded(move || px(active_theme().radius_2xl()))
                                .variant(SurfaceVariant::Secondary)
                                .child(text("Surface Secondary")),
                        )
                        .child(
                            hero::surface()
                                .p_4()
                                .rounded(move || px(active_theme().radius_2xl()))
                                .variant(SurfaceVariant::Tertiary)
                                .child(text("Surface Tertiary")),
                        )
                },
            )
            .into_element(),
        ),
        "surface-with-form-components" => Some(
            preview_section(
                "",
                r#"hero::surface().child(hero::text_field()...)"#,
                r#"<Surface><TextField><Label /><Input /></TextField></Surface>"#,
                || {
                    hero::surface()
                        .w(px(340.0))
                        .p_5()
                        .rounded(move || px(active_theme().radius_2xl()))
                        .child(
                            view().flex_col().gap_3().child(
                                hero::text_field()
                                    .child(hero::label(move || tr("Display name", "显示名称")))
                                    .child(hero::input_field().placeholder("Ada Lovelace")),
                            ),
                        )
                },
            )
            .into_element(),
        ),
        "surface-custom-styles" => Some(
            preview_section(
                "",
                r#"// Surface with custom soft accent tint"#,
                r#"<Surface className="rounded-3xl bg-accent-soft p-6" />"#,
                || {
                    view()
                        .w(px(340.0))
                        .p_5()
                        .rounded(move || px(active_theme().radius_3xl()))
                        .bg(move || active_theme().accent_soft)
                        .child(
                            text(move || tr("Custom tinted surface", "自定义色调表面"))
                                .text_size(px(14.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(move || active_theme().accent_soft_foreground),
                        )
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn toolbar_slot(demo: &str) -> Option<AnyElement> {
    let basic_bar = || {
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
    };
    match demo {
        "toolbar-basic" => Some(
            preview_section(
                "",
                r#"hero::toolbar().child(hero::button("Cut"))..."#,
                r#"<Toolbar><Button>Cut</Button><Button>Copy</Button></Toolbar>"#,
                basic_bar,
            )
            .into_element(),
        ),
        "toolbar-vertical" => Some(
            preview_section(
                "",
                r#"// Vertical toolbar layout"#,
                r#"<Toolbar orientation="vertical">...</Toolbar>"#,
                || {
                    view()
                        .flex_col()
                        .gap_1()
                        .p_1()
                        .rounded(move || px(active_theme().radius_2xl()))
                        .bg(move || active_theme().surface)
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
                        .child(hero::separator())
                        .child(
                            hero::button(move || tr("Paste", "粘贴"))
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm),
                        )
                },
            )
            .into_element(),
        ),
        "toolbar-attached" => Some(
            preview_section(
                "",
                r#"// Attached floating toolbar surface"#,
                r#"<Toolbar isAttached>...</Toolbar>"#,
                move || hero::surface().p_1().rounded(px(999.0)).child(basic_bar()),
            )
            .into_element(),
        ),
        "toolbar-with-button-group" => Some(
            preview_section(
                "",
                r#"hero::toolbar().child(hero::button_group()...)"#,
                r#"<Toolbar><ButtonGroup>...</ButtonGroup></Toolbar>"#,
                || {
                    hero::toolbar()
                        .child(
                            hero::button_group()
                                .child(
                                    hero::button("B")
                                        .variant(ButtonVariant::Secondary)
                                        .size(ButtonSize::Sm),
                                )
                                .child(
                                    hero::button("I")
                                        .variant(ButtonVariant::Secondary)
                                        .size(ButtonSize::Sm),
                                )
                                .child(
                                    hero::button("U")
                                        .variant(ButtonVariant::Secondary)
                                        .size(ButtonSize::Sm),
                                ),
                        )
                        .child(hero::separator().orientation(SeparatorOrientation::Vertical))
                        .child(
                            hero::button(move || tr("Align", "对齐"))
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm),
                        )
                },
            )
            .into_element(),
        ),
        "toolbar-custom-styles" => Some(
            preview_section(
                "",
                r#"// Custom pill toolbar with accent button"#,
                r#"<Toolbar className="rounded-full bg-surface-secondary px-2 py-1" />"#,
                || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .px_2()
                        .py_1()
                        .rounded(px(999.0))
                        .bg(move || active_theme().surface_secondary)
                        .child(
                            hero::button(move || tr("Draft", "草稿"))
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm),
                        )
                        .child(
                            hero::button(move || tr("Publish", "发布"))
                                .variant(ButtonVariant::Primary)
                                .size(ButtonSize::Sm),
                        )
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn scroll_shadow_slot(demo: &str) -> Option<AnyElement> {
    let make_rows = |prefix: &'static str| {
        let mut rows = view().flex_col().gap_2().p_3();
        for i in 1..=10 {
            rows = rows.child(text(format!("{prefix} #{i}")).text_size(px(13.5)));
        }
        rows
    };
    match demo {
        "scroll-shadow-default" => Some(
            preview_section(
                "",
                r#"hero::scroll_shadow().orientation("vertical").size(40.0).child(...)"#,
                r#"<ScrollShadow className="max-h-[240px]">...</ScrollShadow>"#,
                move || {
                    view().w(px(320.0)).child(
                        hero::scroll_shadow()
                            .max_height(240.0)
                            .orientation("vertical")
                            .size(40.0)
                            .child(make_rows("Scrollable item")),
                    )
                },
            )
            .into_element(),
        ),
        "scroll-shadow-orientation" => Some(
            preview_section(
                "",
                r#"hero::scroll_shadow().orientation("horizontal").size(40.0)"#,
                r#"<ScrollShadow orientation="horizontal">...</ScrollShadow>"#,
                || {
                    let mut strip = view().flex_row().gap_3().p_2();
                    for i in 1..=8 {
                        strip = strip.child(
                            hero::surface()
                                .w(px(110.0))
                                .h(px(72.0))
                                .flex_shrink_0()
                                .items_center()
                                .justify_center()
                                .rounded(move || px(active_theme().radius_xl()))
                                .child(text(format!("Card {i}")).text_size(px(13.0))),
                        );
                    }
                    view().w(px(360.0)).child(
                        hero::scroll_shadow()
                            .orientation("horizontal")
                            .size(40.0)
                            .child(strip),
                    )
                },
            )
            .into_element(),
        ),
        "scroll-shadow-size" => Some(
            preview_section(
                "",
                r#"hero::scroll_shadow().size(80.0)"#,
                r#"<ScrollShadow size={80}>...</ScrollShadow>"#,
                move || {
                    view().w(px(320.0)).child(
                        hero::scroll_shadow()
                            .max_height(240.0)
                            .size(80.0)
                            .child(make_rows("Large fade row")),
                    )
                },
            )
            .into_element(),
        ),
        "scroll-shadow-with-card" => Some(
            preview_section(
                "",
                r#"hero::card().child(hero::scroll_shadow().max_height(180.0).size(80.0))"#,
                r#"<Card><ScrollShadow className="max-h-[180px]" size={80}>...</ScrollShadow></Card>"#,
                move || {
                    view().w(px(340.0)).child(
                        hero::card()
                            .child(hero::card_header().child(hero::card_title(move || {
                                tr("Terms and Conditions", "服务条款")
                            })))
                            .child(
                                hero::scroll_shadow()
                                    .max_height(180.0)
                                    .size(80.0)
                                    .child(make_rows("Clause")),
                            ),
                    )
                },
            )
            .into_element(),
        ),
        "scroll-shadow-hide-scroll-bar" => Some(
            preview_section(
                "",
                r#"hero::scroll_shadow().hide_scroll_bar(true)"#,
                r#"<ScrollShadow hideScrollBar>...</ScrollShadow>"#,
                move || {
                    view().w(px(320.0)).child(
                        hero::scroll_shadow()
                            .max_height(240.0)
                            .size(48.0)
                            .hide_scroll_bar(true)
                            .child(make_rows("Hidden scrollbar item")),
                    )
                },
            )
            .into_element(),
        ),
        "scroll-shadow-visibility-change" => Some(
            preview_section(
                "",
                r#"hero::scroll_shadow().orientation("vertical").size(40.0)"#,
                r#"<ScrollShadow onVisibilityChange={setVisibility}>...</ScrollShadow>"#,
                move || {
                    view().w(px(320.0)).child(
                        hero::scroll_shadow()
                            .max_height(240.0)
                            .size(40.0)
                            .child(make_rows("Visibility row")),
                    )
                },
            )
            .into_element(),
        ),
        "scroll-shadow-custom-styles" => Some(
            preview_section(
                "",
                r#"hero::surface().child(hero::scroll_shadow().hide_scroll_bar(true))"#,
                r#"<ScrollShadow className="rounded-2xl bg-surface p-2" hideScrollBar />"#,
                move || {
                    hero::surface()
                        .w(px(320.0))
                        .p_2()
                        .rounded(move || px(active_theme().radius_2xl()))
                        .child(
                            hero::scroll_shadow()
                                .max_height(220.0)
                                .size(48.0)
                                .hide_scroll_bar(true)
                                .child(make_rows("Styled item")),
                        )
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn avatar_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "avatar-basic" => Some(
            preview_section(
                "",
                r#"hero::avatar("Ada Lovelace").color(HeroColor::Accent)"#,
                r#"<Avatar name="Ada Lovelace" />"#,
                || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .child(hero::avatar("Ada Lovelace"))
                        .child(hero::avatar("Grace Hopper").color(HeroColor::Accent))
                        .child(hero::avatar("Linus Torvalds").color(HeroColor::Success))
                },
            )
            .into_element(),
        ),
        "avatar-sizes" => Some(
            preview_section(
                "",
                r#"hero::avatar("AL").size(HeroSize::Sm) // Sm / Md / Lg"#,
                r#"<Avatar size="sm" /> <Avatar size="md" /> <Avatar size="lg" />"#,
                || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .child(hero::avatar("SM").size(HeroSize::Sm))
                        .child(hero::avatar("MD").size(HeroSize::Md))
                        .child(hero::avatar("LG").size(HeroSize::Lg))
                },
            )
            .into_element(),
        ),
        "avatar-colors" => Some(
            preview_section(
                "",
                r#"hero::avatar("AC").color(HeroColor::Accent)"#,
                r#"<Avatar color="default|accent|success|warning|danger" />"#,
                || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .child(hero::avatar("DF").color(HeroColor::Default))
                        .child(hero::avatar("AC").color(HeroColor::Accent))
                        .child(hero::avatar("OK").color(HeroColor::Success))
                        .child(hero::avatar("WN").color(HeroColor::Warning))
                        .child(hero::avatar("ER").color(HeroColor::Danger))
                },
            )
            .into_element(),
        ),
        "avatar-variants" => Some(
            preview_section(
                "",
                r#"hero::avatar("AL").variant(hero::AvatarVariant::Soft)"#,
                r#"<Avatar variant="default" /> <Avatar variant="soft" />"#,
                || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .child(
                            hero::avatar("DF")
                                .variant(hero::AvatarVariant::Default)
                                .color(HeroColor::Accent),
                        )
                        .child(
                            hero::avatar("SF")
                                .variant(hero::AvatarVariant::Soft)
                                .color(HeroColor::Accent),
                        )
                },
            )
            .into_element(),
        ),
        "avatar-fallback" => Some(
            preview_section(
                "",
                r#"hero::avatar("Katherine Johnson").color(HeroColor::Warning)"#,
                r#"<Avatar><Avatar.Fallback>KJ</Avatar.Fallback></Avatar>"#,
                || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .child(hero::avatar("Katherine Johnson").color(HeroColor::Warning))
                        .child(hero::avatar("Alan Turing").color(HeroColor::Danger))
                },
            )
            .into_element(),
        ),
        "avatar-custom-image-component" => Some(
            preview_section(
                "",
                r#"hero::avatar("User").size(HeroSize::Lg).color(HeroColor::Accent)"#,
                r#"<Avatar><Avatar.Image as={NextImage} /></Avatar>"#,
                || {
                    hero::avatar("NSH")
                        .size(HeroSize::Lg)
                        .color(HeroColor::Accent)
                },
            )
            .into_element(),
        ),
        "avatar-custom-styles" => Some(
            preview_section(
                "",
                r#"// Ring-outlined Avatar"#,
                r#"<Avatar className="ring-2 ring-accent ring-offset-2" />"#,
                || {
                    view()
                        .p(px(2.0))
                        .rounded(px(999.0))
                        .border(px(2.0))
                        .border_color(move || active_theme().accent)
                        .child(hero::avatar("Ada Lovelace").color(HeroColor::Accent))
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn avatar_group_slot(demo: &str) -> Option<AnyElement> {
    let basic_grp = || {
        hero::avatar_group()
            .child(hero::avatar("AL").color(HeroColor::Accent))
            .child(hero::avatar("GH").color(HeroColor::Success))
            .child(hero::avatar("LT").color(HeroColor::Warning))
    };
    match demo {
        "avatar-group-basic" => Some(
            preview_section(
                "",
                r#"hero::avatar_group().child(hero::avatar("AL"))..."#,
                r#"<AvatarGroup><Avatar />...</AvatarGroup>"#,
                basic_grp,
            )
            .into_element(),
        ),
        "avatar-group-max" => Some(
            preview_section(
                "",
                r#"hero::avatar_group().max_count(3).total(6)..."#,
                r#"<AvatarGroup max={3} total={6}>...</AvatarGroup>"#,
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
        ),
        "avatar-group-count" => Some(
            preview_section(
                "",
                r#"hero::avatar_group().max_count(2).total(12)..."#,
                r#"<AvatarGroup total={12}>...</AvatarGroup>"#,
                || {
                    hero::avatar_group()
                        .max_count(2)
                        .total(12)
                        .child(hero::avatar("KJ").color(HeroColor::Accent))
                        .child(hero::avatar("AT").color(HeroColor::Danger))
                },
            )
            .into_element(),
        ),
        "avatar-group-sizes" => Some(
            preview_section(
                "",
                r#"// Small, Medium, Large AvatarGroups"#,
                r#"<AvatarGroup size="sm|md|lg">...</AvatarGroup>"#,
                || {
                    view()
                        .flex_col()
                        .gap_3()
                        .child(
                            hero::avatar_group()
                                .child(hero::avatar("A").size(HeroSize::Sm))
                                .child(
                                    hero::avatar("B")
                                        .size(HeroSize::Sm)
                                        .color(HeroColor::Accent),
                                ),
                        )
                        .child(
                            hero::avatar_group()
                                .child(hero::avatar("A").size(HeroSize::Lg))
                                .child(
                                    hero::avatar("B")
                                        .size(HeroSize::Lg)
                                        .color(HeroColor::Success),
                                ),
                        )
                },
            )
            .into_element(),
        ),
        "avatar-group-grid" => Some(
            preview_section(
                "",
                r#"hero::avatar_group().grid(true)..."#,
                r#"<AvatarGroup isGrid>...</AvatarGroup>"#,
                || {
                    hero::avatar_group()
                        .grid(true)
                        .child(hero::avatar("AL").color(HeroColor::Accent))
                        .child(hero::avatar("GH").color(HeroColor::Success))
                        .child(hero::avatar("LT").color(HeroColor::Warning))
                        .child(hero::avatar("KJ").color(HeroColor::Danger))
                },
            )
            .into_element(),
        ),
        "avatar-group-overlap" => Some(
            preview_section(
                "",
                r#"hero::avatar_group() // Default overlapping stack"#,
                r#"<AvatarGroup>...</AvatarGroup>"#,
                basic_grp,
            )
            .into_element(),
        ),
        "avatar-group-custom-styles" => Some(
            preview_section(
                "",
                r#"// Surface-wrapped AvatarGroup"#,
                r#"<AvatarGroup className="rounded-full bg-surface p-2" />"#,
                move || hero::surface().p_2().rounded(px(999.0)).child(basic_grp()),
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn badge_slot(demo: &str) -> Option<AnyElement> {
    const GREEN: &str = "https://heroui-assets.nyc3.cdn.digitaloceanspaces.com/avatars/green.jpg";
    const ORANGE: &str = "https://heroui-assets.nyc3.cdn.digitaloceanspaces.com/avatars/orange.jpg";
    const BLUE: &str = "https://heroui-assets.nyc3.cdn.digitaloceanspaces.com/avatars/blue.jpg";
    const COLORS: [HeroColor; 5] = [
        HeroColor::Default,
        HeroColor::Accent,
        HeroColor::Success,
        HeroColor::Warning,
        HeroColor::Danger,
    ];
    let anchor = |initials, src, size, badge: hero::BadgeElement| {
        hero::badge_anchor()
            .child(hero::avatar(initials).src(src).size(size))
            .child(badge)
    };
    let row = || view().flex_row().flex_wrap().items_center().gap_6();
    let (rust, render): (&'static str, Box<dyn Fn() -> View>) = match demo {
        "badge-basic" => (
            r#"hero::badge_anchor().child(hero::avatar("JD")).child(hero::badge("5").color(HeroColor::Danger).size(HeroSize::Sm))"#,
            Box::new(move || {
                row()
                    .child(anchor(
                        "JD",
                        GREEN,
                        HeroSize::Md,
                        hero::badge("5").color(HeroColor::Danger).size(HeroSize::Sm),
                    ))
                    .child(anchor(
                        "AB",
                        ORANGE,
                        HeroSize::Md,
                        hero::badge(move || tr("New", "新"))
                            .color(HeroColor::Accent)
                            .size(HeroSize::Sm),
                    ))
                    .child(anchor(
                        "CD",
                        BLUE,
                        HeroSize::Md,
                        hero::badge("")
                            .color(HeroColor::Success)
                            .placement(BadgePlacement::BottomRight)
                            .size(HeroSize::Sm),
                    ))
            }),
        ),
        "badge-variants" => (
            r#"hero::badge("5").variant(BadgeVariant::Primary).size(HeroSize::Sm)"#,
            Box::new(move || {
                let mut stack = view().flex_col().gap_4();
                for (index, (label, variant)) in [
                    ("Primary", BadgeVariant::Primary),
                    ("Secondary", BadgeVariant::Secondary),
                    ("Soft", BadgeVariant::Soft),
                ]
                .into_iter()
                .enumerate()
                {
                    if index > 0 {
                        stack = stack.child(hero::separator());
                    }
                    let samples = COLORS.into_iter().fold(row(), |row, color| {
                        row.child(anchor(
                            "JD",
                            GREEN,
                            HeroSize::Md,
                            hero::badge("5")
                                .color(color)
                                .variant(variant)
                                .size(HeroSize::Sm),
                        ))
                    });
                    stack = stack.child(
                        view()
                            .flex_col()
                            .gap_4()
                            .child(text(label).text_color(move || active_theme().muted))
                            .child(samples),
                    );
                }
                stack
            }),
        ),
        "badge-sizes" => (
            r#"hero::badge("5").color(HeroColor::Danger).size(HeroSize::Lg)"#,
            Box::new(move || {
                [HeroSize::Sm, HeroSize::Md, HeroSize::Lg]
                    .into_iter()
                    .fold(row(), |row, size| {
                        row.child(anchor(
                            "JD",
                            GREEN,
                            size,
                            hero::badge("5").color(HeroColor::Danger).size(size),
                        ))
                    })
            }),
        ),
        "badge-colors" => (
            r#"hero::badge("").color(HeroColor::Success).size(HeroSize::Sm)"#,
            Box::new(move || {
                COLORS.into_iter().fold(row(), |row, color| {
                    row.child(anchor(
                        "JD",
                        GREEN,
                        HeroSize::Md,
                        hero::badge("").color(color).size(HeroSize::Sm),
                    ))
                })
            }),
        ),
        "badge-placements" => (
            r#"hero::badge("").placement(BadgePlacement::BottomRight).size(HeroSize::Sm)"#,
            Box::new(move || {
                [
                    ("top-right", BadgePlacement::TopRight),
                    ("top-left", BadgePlacement::TopLeft),
                    ("bottom-right", BadgePlacement::BottomRight),
                    ("bottom-left", BadgePlacement::BottomLeft),
                ]
                .into_iter()
                .fold(row().gap_8(), |row, (label, placement)| {
                    row.child(
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(anchor(
                                "JD",
                                GREEN,
                                HeroSize::Md,
                                hero::badge("")
                                    .color(HeroColor::Accent)
                                    .placement(placement)
                                    .size(HeroSize::Sm),
                            ))
                            .child(
                                text(label)
                                    .text_size(px(12.0))
                                    .text_color(move || active_theme().muted),
                            ),
                    )
                })
            }),
        ),
        "badge-dot" => (
            r#"hero::badge("").color(HeroColor::Success).placement(BadgePlacement::BottomRight).size(HeroSize::Sm)"#,
            Box::new(move || {
                COLORS.into_iter().skip(1).fold(row(), |row, color| {
                    row.child(anchor(
                        "JD",
                        GREEN,
                        HeroSize::Md,
                        hero::badge("")
                            .color(color)
                            .placement(BadgePlacement::BottomRight)
                            .size(HeroSize::Sm),
                    ))
                })
            }),
        ),
        "badge-with-content" => (
            r#"hero::badge("").color(HeroColor::Danger).size(HeroSize::Sm)
    .child(hero::badge_label("99+"))"#,
            Box::new(move || {
                row()
                    .child(anchor(
                        "JD",
                        GREEN,
                        HeroSize::Md,
                        hero::badge("5").color(HeroColor::Danger).size(HeroSize::Sm),
                    ))
                    .child(anchor(
                        "JD",
                        GREEN,
                        HeroSize::Md,
                        hero::badge(move || tr("New", "新"))
                            .color(HeroColor::Danger)
                            .size(HeroSize::Sm),
                    ))
                    .child(anchor(
                        "JD",
                        GREEN,
                        HeroSize::Md,
                        hero::badge("")
                            .color(HeroColor::Danger)
                            .size(HeroSize::Sm)
                            .child(hero::badge_label("99+")),
                    ))
                    .child(anchor(
                        "JD",
                        GREEN,
                        HeroSize::Md,
                        hero::badge("")
                            .color(HeroColor::Accent)
                            .size(HeroSize::Sm)
                            .child(dynamic(|| {
                                crate::components::icon_bell(active_theme().accent_foreground, 10.0)
                            })),
                    ))
            }),
        ),
        "badge-custom-styles" => (
            r#"hero::badge("5").color(HeroColor::Accent).variant(BadgeVariant::Soft).size(HeroSize::Sm)"#,
            Box::new(move || {
                row().child(anchor(
                    "KW",
                    BLUE,
                    HeroSize::Md,
                    hero::badge("5")
                        .color(HeroColor::Accent)
                        .variant(BadgeVariant::Soft)
                        .size(HeroSize::Sm)
                        .min_width(20.0)
                        .emphasized(true),
                ))
            }),
        ),
        _ => return None,
    };
    Some(preview_section("", rust, "<Badge />", render).into_element())
}

fn chip_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "chip-basic" => Some(
            preview_section(
                "",
                r#"hero::chip("Accent").color(ChipColor::Accent)"#,
                r#"<Chip>Default</Chip> <Chip color="accent">Accent</Chip> ..."#,
                || {
                    view()
                        .flex_row()
                        .flex_wrap()
                        .gap_3()
                        .child(hero::chip("Default"))
                        .child(hero::chip("Accent").color(ChipColor::Accent))
                        .child(hero::chip("Success").color(ChipColor::Success))
                        .child(hero::chip("Warning").color(ChipColor::Warning))
                        .child(hero::chip("Danger").color(ChipColor::Danger))
                },
            )
            .into_element(),
        ),
        "chip-variants" => Some(
            preview_section(
                "",
                r#"hero::chip("Accent").color(ChipColor::Accent).variant(ChipVariant::Primary)"#,
                r#"<Chip variant="primary|secondary|tertiary|soft" color="accent|default|success|warning|danger" />"#,
                || {
                    let mut col = view().flex_col().gap_3();
                    for (label, var) in [
                        ("Primary", ChipVariant::Primary),
                        ("Secondary", ChipVariant::Secondary),
                        ("Tertiary", ChipVariant::Tertiary),
                        ("Soft", ChipVariant::Soft),
                    ] {
                        col = col.child(
                            view()
                                .flex_row()
                                .flex_wrap()
                                .items_center()
                                .gap_2()
                                .child(
                                    view().w(px(76.0)).child(
                                        text(label)
                                            .text_size(px(12.0))
                                            .text_color(move || active_theme().muted),
                                    ),
                                )
                                .child(hero::chip("Default").variant(var))
                                .child(hero::chip("Accent").color(ChipColor::Accent).variant(var))
                                .child(hero::chip("Success").color(ChipColor::Success).variant(var))
                                .child(hero::chip("Warning").color(ChipColor::Warning).variant(var))
                                .child(hero::chip("Danger").color(ChipColor::Danger).variant(var)),
                        );
                    }
                    col
                },
            )
            .into_element(),
        ),
        "chip-statuses" => Some(
            preview_section(
                "",
                r#"hero::chip("Active").color(ChipColor::Success).variant(ChipVariant::Primary)"#,
                r#"<Chip color="success" variant="primary"><CircleFill />Active</Chip>"#,
                || {
                    let dot_chip = |lbl: &'static str, c: ChipColor, v: ChipVariant| {
                        hero::chip(lbl).color(c).variant(v)
                    };
                    view()
                        .flex_col()
                        .gap_3()
                        .child(
                            view()
                                .flex_row()
                                .flex_wrap()
                                .gap_2()
                                .child(dot_chip("Default", ChipColor::Default, ChipVariant::Primary))
                                .child(dot_chip("Active", ChipColor::Success, ChipVariant::Primary))
                                .child(dot_chip("Pending", ChipColor::Warning, ChipVariant::Primary))
                                .child(dot_chip("Inactive", ChipColor::Danger, ChipVariant::Primary)),
                        )
                        .child(
                            view()
                                .flex_row()
                                .flex_wrap()
                                .gap_2()
                                .child(dot_chip("New Feature", ChipColor::Accent, ChipVariant::Soft))
                                .child(dot_chip("Available", ChipColor::Success, ChipVariant::Soft))
                                .child(dot_chip("Beta", ChipColor::Warning, ChipVariant::Soft))
                                .child(dot_chip("Deprecated", ChipColor::Danger, ChipVariant::Soft)),
                        )
                },
            )
            .into_element(),
        ),
        "chip-with-icon" => Some(
            preview_section(
                "",
                r#"hero::chip("Completed").color(ChipColor::Success)"#,
                r#"<Chip color="success"><CircleCheckFill />Completed</Chip>"#,
                || {
                    view()
                        .flex_row()
                        .flex_wrap()
                        .gap_2()
                        .child(hero::chip("• Information"))
                        .child(hero::chip("✓ Completed").color(ChipColor::Success))
                        .child(hero::chip("⏱ Pending").color(ChipColor::Warning))
                        .child(hero::chip("× Failed").color(ChipColor::Danger))
                        .child(hero::chip("Label ▾").color(ChipColor::Accent))
                },
            )
            .into_element(),
        ),
        "chip-custom-styles" => Some(
            preview_section(
                "",
                r#"// Pill Chips with custom soft colors"#,
                r#"<Chip className="rounded-full bg-default-soft px-3">Draft</Chip>"#,
                || {
                    let pill = |lbl: &'static str, bg: fn(hero::HeroTheme) -> Rgba, fg: fn(hero::HeroTheme) -> Rgba| {
                        view()
                            .px_3()
                            .py_1()
                            .rounded(px(999.0))
                            .bg(move || bg(active_theme()))
                            .child(
                                text(lbl)
                                    .text_size(px(12.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(move || fg(active_theme())),
                            )
                    };
                    view()
                        .flex_row()
                        .flex_wrap()
                        .gap_2()
                        .child(pill("Draft", |t| t.default_soft, |t| t.default_foreground))
                        .child(pill("In review", |t| t.warning_soft, |t| t.warning_soft_foreground))
                        .child(pill("Published", |t| t.success_soft, |t| t.success_soft_foreground))
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn kbd_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "kbd-basic" => Some(
            preview_section("", r#"hero::kbd("⌘ K")"#, r#"<Kbd>⌘ K</Kbd>"#, || {
                view()
                    .flex_row()
                    .gap_3()
                    .child(hero::kbd("⌘ K"))
                    .child(hero::kbd("⇧ ⌘ P"))
                    .child(hero::kbd("Enter"))
            })
            .into_element(),
        ),
        "kbd-variants" => Some(
            preview_section(
                "",
                r#"hero::kbd("⌘ K") // Default vs Light"#,
                r#"<Kbd variant="default" /> <Kbd variant="light" />"#,
                || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap_4()
                        .child(hero::kbd("⌘ K"))
                        .child(
                            view()
                                .px_2()
                                .h(px(24.0))
                                .items_center()
                                .justify_center()
                                .child(
                                    text("⌘ K")
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(move || active_theme().muted),
                                ),
                        )
                },
            )
            .into_element(),
        ),
        "kbd-navigation-keys" => Some(
            preview_section(
                "",
                r#"hero::kbd("↑") hero::kbd("↓") hero::kbd("←") hero::kbd("→")"#,
                r#"<Kbd>↑</Kbd> <Kbd>↓</Kbd> <Kbd>←</Kbd> <Kbd>→</Kbd>"#,
                || {
                    view()
                        .flex_row()
                        .gap_2()
                        .child(hero::kbd("↑"))
                        .child(hero::kbd("↓"))
                        .child(hero::kbd("←"))
                        .child(hero::kbd("→"))
                        .child(hero::kbd("Tab"))
                },
            )
            .into_element(),
        ),
        "kbd-inline-usage" => Some(
            preview_section(
                "",
                r#"// Inline Kbd inside prose"#,
                r#"Press <Kbd>⌘ K</Kbd> to open command search."#,
                || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(
                            text(move || tr("Press", "按"))
                                .text_size(px(14.0))
                                .text_color(move || active_theme().foreground),
                        )
                        .child(hero::kbd("⌘ K"))
                        .child(
                            text(move || tr("to open command search.", "打开命令搜索。"))
                                .text_size(px(14.0))
                                .text_color(move || active_theme().foreground),
                        )
                },
            )
            .into_element(),
        ),
        "kbd-instructional-text" => Some(
            preview_section(
                "",
                r#"// Shortcut list with Kbd"#,
                r#"Save: <Kbd>⌘ S</Kbd> · Undo: <Kbd>⌘ Z</Kbd>"#,
                || {
                    view()
                        .flex_col()
                        .gap_2()
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .w(px(220.0))
                                .child(text(move || tr("Save", "保存")).text_size(px(13.5)))
                                .child(hero::kbd("⌘ S")),
                        )
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .w(px(220.0))
                                .child(text(move || tr("Undo", "撤销")).text_size(px(13.5)))
                                .child(hero::kbd("⌘ Z")),
                        )
                },
            )
            .into_element(),
        ),
        "kbd-special-keys" => Some(
            preview_section(
                "",
                r#"hero::kbd("⌘") hero::kbd("⇧") hero::kbd("⌥") hero::kbd("⌃")"#,
                r#"<Kbd.Abbr keyValue="command" /> ..."#,
                || {
                    view()
                        .flex_row()
                        .flex_wrap()
                        .gap_2()
                        .child(hero::kbd("⌘"))
                        .child(hero::kbd("⇧"))
                        .child(hero::kbd("⌥"))
                        .child(hero::kbd("⌃"))
                        .child(hero::kbd("Esc"))
                        .child(hero::kbd("⌫"))
                },
            )
            .into_element(),
        ),
        "kbd-custom-styles" => Some(
            preview_section(
                "",
                r#"// Accent-tinted custom Kbd"#,
                r#"<Kbd className="bg-accent-soft text-accent-soft-foreground">⌘ K</Kbd>"#,
                || {
                    view()
                        .px_2()
                        .h(px(24.0))
                        .items_center()
                        .justify_center()
                        .rounded(px(8.0))
                        .bg(move || active_theme().accent_soft)
                        .child(
                            text("⌘ K")
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(move || active_theme().accent_soft_foreground),
                        )
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn typography_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "typography-default" => Some(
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
        ),
        "typography-typography-scale" => Some(
            preview_section(
                "",
                r#"// Typography scale: Display, Title, Subtitle, Body, Caption"#,
                r#"<h1 /><h2 /><h3 /><p /><small />"#,
                || {
                    view()
                        .flex_col()
                        .gap_2()
                        .child(hero::typography("Display / 36px").variant(TextVariant::Display))
                        .child(hero::typography("Title / 24px").variant(TextVariant::Title))
                        .child(hero::typography("Body / 15px").variant(TextVariant::Body))
                        .child(
                            text(move || tr("Muted / 13px", "弱化 / 13px"))
                                .text_size(px(13.0))
                                .text_color(move || active_theme().muted),
                        )
                },
            )
            .into_element(),
        ),
        "typography-primitives" => Some(
            preview_section(
                "",
                r#"hero::typography("Inline code").variant(TextVariant::Code)"#,
                r#"<code>const theme = "default";</code>"#,
                || {
                    view()
                        .flex_col()
                        .gap_2()
                        .child(hero::typography("Heading").variant(TextVariant::Title))
                        .child(hero::typography("Paragraph body copy.").variant(TextVariant::Body))
                        .child(
                            hero::typography(r#"const theme = "default";"#)
                                .variant(TextVariant::Code),
                        )
                },
            )
            .into_element(),
        ),
        "typography-prose" => Some(
            preview_section(
                "",
                r#"// Long-form prose block"#,
                r#"<article className="prose">...</article>"#,
                || {
                    view()
                        .flex_col()
                        .gap_2()
                        .max_w(px(460.0))
                        .child(hero::typography("Design Principles").variant(TextVariant::Title))
                        .child(
                            text(move || {
                                tr(
                                    "Semantic color tokens adapt automatically between light and dark themes while preserving contrast.",
                                    "语义颜色令牌会在浅色与深色主题之间自动适配，同时保持足够的对比度。",
                                )
                            })
                            .text_size(px(14.5))
                            .line_height(px(24.0))
                            .text_color(move || active_theme().foreground),
                        )
                },
            )
            .into_element(),
        ),
        "typography-render-props" => Some(
            preview_section(
                "",
                r#"// Typography with custom accent tone"#,
                r#"<Typography className="text-accent">Accent text</Typography>"#,
                || {
                    text(move || tr("Styled via semantic tokens", "通过语义令牌样式化"))
                        .text_size(px(15.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || active_theme().accent)
                },
            )
            .into_element(),
        ),
        "typography-custom-styles" => Some(
            preview_section(
                "",
                r#"// Custom tracking & monospace uppercase label"#,
                r#"<Typography className="font-mono text-xs tracking-widest uppercase" />"#,
                || {
                    text("HEROUI V3 · NSH 0.10.1")
                        .font_family(crate::highlight::MONO_FONT)
                        .text_size(px(12.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(move || active_theme().muted)
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn accordion_slot(demo: &str) -> Option<AnyElement> {
    let items = [
        (
            ("How do I place an order?", "如何下单？"),
            (
                "Browse our products, add items to your cart, and proceed to checkout. You'll need to provide shipping and payment information to complete your purchase.",
                "浏览商品、加入购物车并前往结账，填写收货和支付信息即可完成购买。",
            ),
        ),
        (
            ("Can I modify or cancel my order?", "可以修改或取消订单吗？"),
            (
                "Yes, you can modify or cancel your order before it's shipped. Once your order is processed, you can't make changes.",
                "可以，在发货前可以修改或取消订单；订单开始处理后将无法修改。",
            ),
        ),
        (
            ("What payment methods do you accept?", "支持哪些支付方式？"),
            (
                "We accept all major credit cards, including Visa, Mastercard, and American Express.",
                "我们支持 Visa、Mastercard 和 American Express 等主流信用卡。",
            ),
        ),
        (
            ("How much does shipping cost?", "运费是多少？"),
            (
                "Shipping costs vary based on your location and the size of your order. We offer free shipping for orders over $50.",
                "运费根据地区和订单体积计算，满 $50 免运费。",
            ),
        ),
        (
            ("Do you ship internationally?", "支持国际配送吗？"),
            (
                "Yes, we ship to most countries. Please check our shipping rates and policies for more information.",
                "支持配送至大多数国家/地区，详情请查看运费与配送政策。",
            ),
        ),
        (
            ("How do I request a refund?", "如何申请退款？"),
            (
                "If you're not satisfied with your purchase, you can request a refund within 30 days of purchase. Please contact our customer support team for assistance.",
                "如对商品不满意，可在购买后 30 天内申请退款，请联系客服协助处理。",
            ),
        ),
    ];

    match demo {
        "accordion-basic" => {
            let expanded = signal(0_isize);
            Some(
                preview_section(
                    "",
                    r#"hero::accordion()
    .child(hero::accordion_item("How do I place an order?")...)
    .child(hero::accordion_item("Can I modify or cancel my order?")...)"#,
                    r#"<Accordion className="w-full max-w-md">...</Accordion>"#,
                    move || {
                        let mut acc = hero::accordion();
                        for (idx, (title, body)) in items.into_iter().enumerate() {
                            let i = idx as isize;
                            acc = acc.child(
                                hero::accordion_item(move || tr(title.0, title.1))
                                    .expanded(move || expanded.get() == i)
                                    .on_change(move |ev: &ExpandedEvent| {
                                        let ExpandedEvent::Change { expanded: next } = ev;
                                        expanded.set(if *next { i } else { -1 });
                                    })
                                    .child(
                                        text(move || tr(body.0, body.1))
                                            .text_size(px(13.0))
                                            .text_color(move || active_theme().muted),
                                    ),
                            );
                        }
                        view()
                            .w(px(440.0))
                            .max_w(Length::Definite(DefiniteLength::Fraction(Percentage(1.0))))
                            .child(acc)
                    },
                )
                .into_element(),
            )
        }
        "accordion-surface" => {
            let e0 = signal(true);
            let e1 = signal(false);
            let e2 = signal(false);
            let e3 = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::surface().p_2().child(hero::accordion()...)"#,
                    r#"<Accordion className="w-full max-w-md" variant="surface">...</Accordion>"#,
                    move || {
                        let sigs = [e0, e1, e2, e3];
                        let mut acc = hero::accordion();
                        for (sig, (title, body)) in sigs.into_iter().zip(items.into_iter().take(4))
                        {
                            acc = acc.child(
                                hero::accordion_item(move || tr(title.0, title.1))
                                    .expanded(move || sig.get())
                                    .on_change(move |ev: &ExpandedEvent| {
                                        let ExpandedEvent::Change { expanded } = ev;
                                        sig.set(*expanded);
                                    })
                                    .child(
                                        text(move || tr(body.0, body.1))
                                            .text_size(px(13.0))
                                            .text_color(move || active_theme().muted),
                                    ),
                            );
                        }
                        view()
                            .w(px(440.0))
                            .max_w(Length::Definite(DefiniteLength::Fraction(Percentage(1.0))))
                            .child(
                                hero::surface()
                                    .p_2()
                                    .rounded(move || px(active_theme().radius_2xl()))
                                    .child(acc),
                            )
                    },
                )
                .into_element(),
            )
        }
        "accordion-without-separator" => {
            let sigs = [signal(false), signal(false), signal(false)];
            Some(
                preview_section(
                    "",
                    r#"// Borderless accordion items with leading icons"#,
                    r#"<Accordion hideSeparator className="w-full max-w-md">...</Accordion>"#,
                    move || {
                        let mut col = view()
                            .flex_col()
                            .w(px(440.0))
                            .max_w(Length::Definite(DefiniteLength::Fraction(Percentage(1.0))));
                        for (sig, (title, body)) in sigs.into_iter().zip(items.into_iter().take(3))
                        {
                            col = col
                                .child(
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .px_4()
                                        .py_3()
                                        .rounded(move || px(active_theme().radius_lg()))
                                        .hover(move |s| {
                                            s.bg(move || {
                                                heroui_nsh::theme::with_alpha(
                                                    active_theme().foreground,
                                                    0.03,
                                                )
                                            })
                                        })
                                        .cursor_pointer()
                                        .on_press(move || sig.update(|v| *v = !*v))
                                        .child(
                                            text(move || tr(title.0, title.1))
                                                .text_size(px(14.0))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(move || active_theme().foreground),
                                        )
                                        .child(dynamic(move || {
                                            let t = active_theme();
                                            Some(if sig.get() {
                                                icon_chevron_up(t.muted, 15.0).into_element()
                                            } else {
                                                icon_chevron_down(t.muted, 15.0).into_element()
                                            })
                                        })),
                                )
                                .child(dynamic(move || {
                                    sig.get().then(|| {
                                        view()
                                            .px_4()
                                            .pb_3()
                                            .child(
                                                text(move || tr(body.0, body.1))
                                                    .text_size(px(13.0))
                                                    .text_color(move || active_theme().muted),
                                            )
                                            .into_element()
                                    })
                                }));
                        }
                        col
                    },
                )
                .into_element(),
            )
        }
        "accordion-multiple" => {
            let e0 = signal(true);
            let e1 = signal(true);
            let e2 = signal(false);
            let e3 = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// Independent expanded signals allow multiple open items"#,
                    r#"<Accordion allowsMultipleExpanded className="w-full max-w-md">...</Accordion>"#,
                    move || {
                        let sigs = [e0, e1, e2, e3];
                        let mut acc = hero::accordion();
                        for (sig, (title, body)) in sigs.into_iter().zip(items.into_iter().take(4)) {
                            acc = acc.child(
                                hero::accordion_item(move || tr(title.0, title.1))
                                    .expanded(move || sig.get())
                                    .on_change(move |ev: &ExpandedEvent| {
                                        let ExpandedEvent::Change { expanded } = ev;
                                        sig.set(*expanded);
                                    })
                                    .child(
                                        text(move || tr(body.0, body.1))
                                            .text_size(px(13.0))
                                            .text_color(move || active_theme().muted),
                                    ),
                            );
                        }
                        view()
                            .flex_col()
                            .gap_2()
                            .w(px(440.0))
                            .max_w(Length::Definite(DefiniteLength::Fraction(Percentage(1.0))))
                            .child(acc)
                            .child(
                                text(move || {
                                    let count = [e0, e1, e2, e3]
                                        .into_iter()
                                        .filter(|s| s.get())
                                        .count();
                                    format!("{} {}", tr("Open items:", "已展开项:"), count)
                                })
                                .text_size(px(12.0))
                                .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "accordion-disabled" => Some(
            preview_section(
                "",
                r#"hero::accordion_item("How do I place an order?").disabled(true)"#,
                r#"<Accordion isDisabled className="w-full max-w-md">...</Accordion>"#,
                move || {
                    let mut acc = hero::accordion();
                    for (title, body) in items.into_iter().take(3) {
                        acc = acc.child(
                            hero::accordion_item(move || tr(title.0, title.1))
                                .disabled(true)
                                .expanded(false)
                                .child(text(move || tr(body.0, body.1)).text_size(px(13.0))),
                        );
                    }
                    view()
                        .opacity(move || active_theme().disabled_opacity)
                        .w(px(440.0))
                        .max_w(Length::Definite(DefiniteLength::Fraction(Percentage(1.0))))
                        .child(acc)
                },
            )
            .into_element(),
        ),
        "accordion-controlled" => {
            let e0 = signal(true);
            let e1 = signal(false);
            let e2 = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// Controlled expanded state with external triggers"#,
                    r#"<Accordion expandedKeys={expandedKeys} onExpandedChange={setExpandedKeys}>...</Accordion>"#,
                    move || {
                        let sigs = [e0, e1, e2];
                        let mut acc = hero::accordion();
                        for (sig, (title, body)) in sigs.into_iter().zip(items.into_iter().take(3)) {
                            acc = acc.child(
                                hero::accordion_item(move || tr(title.0, title.1))
                                    .expanded(move || sig.get())
                                    .on_change(move |ev: &ExpandedEvent| {
                                        let ExpandedEvent::Change { expanded } = ev;
                                        sig.set(*expanded);
                                    })
                                    .child(
                                        text(move || tr(body.0, body.1))
                                            .text_size(px(13.0))
                                            .text_color(move || active_theme().muted),
                                    ),
                            );
                        }
                        view()
                            .flex_col()
                            .gap_3()
                            .w(px(440.0))
                            .max_w(Length::Definite(DefiniteLength::Fraction(Percentage(1.0))))
                            .child(
                                view()
                                    .flex_row()
                                    .gap_2()
                                    .child(
                                        hero::button(move || tr("Expand All", "全部展开"))
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || {
                                                e0.set(true);
                                                e1.set(true);
                                                e2.set(true);
                                            }),
                                    )
                                    .child(
                                        hero::button(move || tr("Collapse All", "全部收起"))
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || {
                                                e0.set(false);
                                                e1.set(false);
                                                e2.set(false);
                                            }),
                                    ),
                            )
                            .child(acc)
                    },
                )
                .into_element(),
            )
        }
        "accordion-custom-indicator" => {
            let e0 = signal(false);
            let e1 = signal(false);
            let e2 = signal(false);
            let custom = [
                (
                    e0,
                    ("Using Plus/Minus Icon", "使用加号/减号图标"),
                    (
                        "This accordion uses a plus icon that switches to minus when expanded.",
                        "此手风琴在展开时将加号图标切换为减号。",
                    ),
                ),
                (
                    e1,
                    ("Using Caret Icon", "使用三角形指示图标"),
                    (
                        "This item uses a caret icon for the indicator.",
                        "此项使用箭头指示图标。",
                    ),
                ),
                (
                    e2,
                    ("Using Arrow Icon", "使用双箭头图标"),
                    (
                        "This item uses an arrow icon for the indicator.",
                        "此项使用方向图标。",
                    ),
                ),
            ];
            Some(
                preview_section(
                    "",
                    r#"// Surface accordion with custom expand/collapse indicators"#,
                    r#"<Accordion variant="surface"><Accordion.Item><Accordion.Indicator>{isExpanded ? <Minus /> : <Plus />}</Accordion.Indicator></Accordion.Item></Accordion>"#,
                    move || {
                        let mut col = view().flex_col();
                        for (idx, (sig, title, body)) in custom.into_iter().enumerate() {
                            let mut row = view()
                                .role(AccessibilityRole::Button)
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .px_4()
                                .py_3()
                                .cursor_pointer()
                                .on_press(move || sig.update(|v| *v = !*v))
                                .child(
                                    text(move || tr(title.0, title.1))
                                        .text_size(px(14.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(move || active_theme().foreground),
                                )
                                .child(
                                    text(move || {
                                        let open = sig.get();
                                        match idx {
                                            0 => if open { "−" } else { "+" },
                                            1 => if open { "▲" } else { "▼" },
                                            _ => if open { "↑" } else { "↓" },
                                        }
                                    })
                                    .text_size(px(14.0))
                                    .text_color(move || active_theme().muted),
                                );
                            if idx < 2 {
                                row = row
                                    .border_b(px(1.0))
                                    .border_color(move || active_theme().separator);
                            }
                            col = col.child(row).child(dynamic(move || {
                                sig.get().then(|| {
                                    view()
                                        .px_4()
                                        .pb_3()
                                        .pt_1()
                                        .child(
                                            text(move || tr(body.0, body.1))
                                                .text_size(px(13.0))
                                                .text_color(move || active_theme().muted),
                                        )
                                        .into_element()
                                })
                            }));
                        }
                        view()
                            .w(px(440.0))
                            .max_w(Length::Definite(DefiniteLength::Fraction(Percentage(1.0))))
                            .child(
                                hero::surface()
                                    .p_2()
                                    .rounded(move || px(active_theme().radius_2xl()))
                                    .child(col),
                            )
                    },
                )
                .into_element(),
            )
        }
        "accordion-render-function" => {
            let e0 = signal(false);
            let e1 = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::accordion().child(hero::accordion_item("How do I place an order?")...)"#,
                    r#"<Accordion render={(props) => <div {...props} data-custom="foo" />}>...</Accordion>"#,
                    move || {
                        let sigs = [e0, e1];
                        let mut acc = hero::accordion();
                        for (sig, (title, body)) in sigs.into_iter().zip(items.into_iter().take(2)) {
                            acc = acc.child(
                                hero::accordion_item(move || tr(title.0, title.1))
                                    .expanded(move || sig.get())
                                    .on_change(move |ev: &ExpandedEvent| {
                                        let ExpandedEvent::Change { expanded } = ev;
                                        sig.set(*expanded);
                                    })
                                    .child(
                                        text(move || tr(body.0, body.1))
                                            .text_size(px(13.0))
                                            .text_color(move || active_theme().muted),
                                    ),
                            );
                        }
                        view()
                            .flex_col()
                            .gap_2()
                            .w(px(440.0))
                            .max_w(Length::Definite(DefiniteLength::Fraction(Percentage(1.0))))
                            .child(acc)
                    },
                )
                .into_element(),
            )
        }
        "accordion-faq" => {
            let s0 = signal(false);
            let s1 = signal(false);
            let s2 = signal(false);
            let s3 = signal(false);
            let s4 = signal(false);
            let groups = [
                (
                    ("General", "常规"),
                    vec![(s0, items[0].0, items[0].1), (s1, items[1].0, items[1].1)],
                ),
                (
                    ("Licensing", "授权"),
                    vec![
                        (
                            s2,
                            ("How do I purchase a license?", "如何购买授权？"),
                            (
                                "You can purchase a license directly from our website. Select the license type that fits your needs and proceed to checkout.",
                                "可直接从网站选择适合的授权类型并完成结账。",
                            ),
                        ),
                        (
                            s3,
                            (
                                "What is the difference between a standard and a pro license?",
                                "标准版和专业版授权有什么区别？",
                            ),
                            (
                                "A standard license is for personal use or small projects, while a pro license includes commercial use rights and priority support.",
                                "标准版适合个人或小型项目，专业版包含商业授权与优先支持。",
                            ),
                        ),
                    ],
                ),
                (
                    ("Support", "支持"),
                    vec![(
                        s4,
                        ("How do I get support?", "如何获取技术支持？"),
                        (
                            "You can reach our support team through the contact form on our website, or email us directly at support@example.com.",
                            "可以通过联系表单或发送邮件至 support@example.com 联系支持团队。",
                        ),
                    )],
                ),
            ];
            Some(
                preview_section(
                    "",
                    r#"// Categorized FAQ accordions inside hero::surface()"#,
                    r#"<div className="flex flex-col gap-6">...<Accordion variant="surface">...</Accordion></div>"#,
                    move || {
                        let mut col = view()
                            .flex_col()
                            .gap_4()
                            .w(px(460.0))
                            .max_w(Length::Definite(DefiniteLength::Fraction(Percentage(1.0))))
                            .child(
                                view()
                                    .flex_col()
                                    .gap_1()
                                    .child(
                                        text(move || tr("Frequently Asked Questions", "常见问题"))
                                            .text_size(px(20.0))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(move || active_theme().foreground),
                                    )
                                    .child(
                                        text(move || {
                                            tr(
                                                "Everything you need to know about licensing and usage.",
                                                "关于授权与使用的全部常见问题。",
                                            )
                                        })
                                        .text_size(px(13.5))
                                        .text_color(move || active_theme().muted),
                                    ),
                            );
                        for (cat, entries) in &groups {
                            let cat = *cat;
                            let mut acc = hero::accordion();
                            for (sig, title, body) in entries.iter().copied() {
                                acc = acc.child(
                                    hero::accordion_item(move || tr(title.0, title.1))
                                        .expanded(move || sig.get())
                                        .on_change(move |ev: &ExpandedEvent| {
                                            let ExpandedEvent::Change { expanded } = ev;
                                            sig.set(*expanded);
                                        })
                                        .child(
                                            text(move || tr(body.0, body.1))
                                                .text_size(px(13.0))
                                                .text_color(move || active_theme().muted),
                                        ),
                                );
                            }
                            col = col
                                .child(
                                    view()
                                        .flex_col()
                                        .gap_1p5()
                                        .child(
                                            text(move || tr(cat.0, cat.1))
                                                .text_size(px(13.0))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(move || active_theme().muted),
                                        )
                                        .child(
                                            hero::surface()
                                                .p_1()
                                                .rounded(move || px(active_theme().radius_2xl()))
                                                .child(acc),
                                        ),
                                );
                        }
                        col
                    },
                )
                .into_element(),
            )
        }
        "accordion-custom-styles" => {
            let e0 = signal(false);
            let e1 = signal(false);
            let e2 = signal(false);
            let rows = [
                (
                    e0,
                    ("Set Up Notifications", "设置通知"),
                    ("Receive account activity updates", "接收账户动态更新"),
                    (
                        "Stay informed about your account activity with real-time notifications.",
                        "通过实时通知随时了解账户动态。",
                    ),
                ),
                (
                    e1,
                    ("Set up Browser Extension", "设置浏览器扩展"),
                    (
                        "Connect your browser to your account",
                        "将浏览器连接至你的账户",
                    ),
                    (
                        "Enhance your browsing experience by installing our official browser extension.",
                        "安装官方浏览器扩展以增强浏览体验。",
                    ),
                ),
                (
                    e2,
                    ("Mint Collectible", "铸造藏品"),
                    ("Create your first collectible", "创建你的首个藏品"),
                    (
                        "Begin your journey into digital collectibles by creating your first item.",
                        "创建你的第一个数字藏品开启体验。",
                    ),
                ),
            ];
            Some(
                preview_section(
                    "",
                    r#"// Custom styled onboarding accordion inside surface"#,
                    r#"<Accordion variant="surface" className="w-full max-w-md rounded-2xl">...</Accordion>"#,
                    move || {
                        let mut col = view().flex_col();
                        for (idx, (sig, title, sub, body)) in rows.into_iter().enumerate() {
                            let mut trigger = view()
                                .role(AccessibilityRole::Button)
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .px_4()
                                .py_3()
                                .hover(move |s| {
                                    s.bg(move || active_theme().surface)
                                })
                                .cursor_pointer()
                                .on_press(move || sig.update(|v| *v = !*v))
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .gap_3()
                                        .child(
                                            view()
                                                .w(px(36.0))
                                                .h(px(36.0))
                                                .rounded(move || px(active_theme().radius_xl()))
                                                .bg(move || active_theme().accent_soft)
                                                .items_center()
                                                .justify_center()
                                                .child(dynamic(move || {
                                                    Some(
                                                        if idx == 0 {
                                                            icon_bell(
                                                                active_theme()
                                                                    .accent_soft_foreground,
                                                                16.0,
                                                            )
                                                        } else if idx == 1 {
                                                            icon_gear(
                                                                active_theme()
                                                                    .accent_soft_foreground,
                                                                16.0,
                                                            )
                                                        } else {
                                                            icon_star_fill(
                                                                active_theme()
                                                                    .accent_soft_foreground,
                                                                16.0,
                                                            )
                                                        }
                                                        .into_element(),
                                                    )
                                                })),
                                        )
                                        .child(
                                            view()
                                                .flex_col()
                                                .gap_0p5()
                                                .child(
                                                    text(move || tr(title.0, title.1))
                                                        .text_size(px(14.0))
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .text_color(move || {
                                                            active_theme().foreground
                                                        }),
                                                )
                                                .child(
                                                    text(move || tr(sub.0, sub.1))
                                                        .text_size(px(12.5))
                                                        .text_color(move || active_theme().muted),
                                                ),
                                        ),
                                )
                                .child(dynamic(move || {
                                    let t = active_theme();
                                    Some(if sig.get() {
                                        icon_chevron_up(t.muted, 15.0).into_element()
                                    } else {
                                        icon_chevron_down(t.muted, 15.0).into_element()
                                    })
                                }));
                            if idx < 2 {
                                trigger = trigger
                                    .border_b(px(1.0))
                                    .border_color(move || active_theme().separator);
                            }
                            col = col.child(trigger).child(dynamic(move || {
                                sig.get().then(|| {
                                    view()
                                        .px_4()
                                        .pb_3()
                                        .child(
                                            text(move || tr(body.0, body.1))
                                                .text_size(px(13.0))
                                                .text_color(move || active_theme().muted),
                                        )
                                        .into_element()
                                })
                            }));
                        }
                        view()
                            .w(px(440.0))
                            .max_w(Length::Definite(DefiniteLength::Fraction(Percentage(1.0))))
                            .child(
                                hero::surface()
                                    .p_1()
                                    .rounded(move || px(active_theme().radius_2xl()))
                                    .child(col),
                            )
                    },
                )
                .into_element(),
            )
        }
        _ => None,
    }
}

fn breadcrumbs_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "breadcrumbs-basic" => Some(
            preview_section(
                "",
                r##"hero::breadcrumbs()
    .child(hero::breadcrumb_item("Home").href("#").show_separator(true))
    .child(hero::breadcrumb_item("Products").href("#").show_separator(true))
    .child(hero::breadcrumb_item("Electronics").href("#").show_separator(true))
    .child(hero::breadcrumb_item("Laptop").current(true))"##,
                r##"<Breadcrumbs>
  <Breadcrumbs.Item href="#">Home</Breadcrumbs.Item>
  <Breadcrumbs.Item href="#">Products</Breadcrumbs.Item>
  <Breadcrumbs.Item href="#">Electronics</Breadcrumbs.Item>
  <Breadcrumbs.Item>Laptop</Breadcrumbs.Item>
</Breadcrumbs>"##,
                move || {
                    hero::breadcrumbs()
                        .child(
                            hero::breadcrumb_item(move || tr("Home", "首页"))
                                .href("#")
                                .show_separator(true),
                        )
                        .child(
                            hero::breadcrumb_item(move || tr("Products", "产品"))
                                .href("#")
                                .show_separator(true),
                        )
                        .child(
                            hero::breadcrumb_item(move || tr("Electronics", "电子产品"))
                                .href("#")
                                .show_separator(true),
                        )
                        .child(
                            hero::breadcrumb_item(move || tr("Laptop", "笔记本电脑"))
                                .current(true),
                        )
                },
            )
            .into_element(),
        ),
        "breadcrumbs-level-2" => Some(
            preview_section(
                "",
                r##"hero::breadcrumbs()
    .child(hero::breadcrumb_item("Home").href("#").show_separator(true))
    .child(hero::breadcrumb_item("Products").current(true))"##,
                r##"<Breadcrumbs>
  <Breadcrumbs.Item href="#">Home</Breadcrumbs.Item>
  <Breadcrumbs.Item>Products</Breadcrumbs.Item>
</Breadcrumbs>"##,
                move || {
                    hero::breadcrumbs()
                        .child(
                            hero::breadcrumb_item(move || tr("Home", "首页"))
                                .href("#")
                                .show_separator(true),
                        )
                        .child(
                            hero::breadcrumb_item(move || tr("Products", "产品")).current(true),
                        )
                },
            )
            .into_element(),
        ),
        "breadcrumbs-level-3" => Some(
            preview_section(
                "",
                r##"hero::breadcrumbs()
    .child(hero::breadcrumb_item("Home").href("#").show_separator(true))
    .child(hero::breadcrumb_item("Products").href("#").show_separator(true))
    .child(hero::breadcrumb_item("Electronics").current(true))"##,
                r##"<Breadcrumbs>
  <Breadcrumbs.Item href="#">Home</Breadcrumbs.Item>
  <Breadcrumbs.Item href="#">Products</Breadcrumbs.Item>
  <Breadcrumbs.Item>Electronics</Breadcrumbs.Item>
</Breadcrumbs>"##,
                move || {
                    hero::breadcrumbs()
                        .child(
                            hero::breadcrumb_item(move || tr("Home", "首页"))
                                .href("#")
                                .show_separator(true),
                        )
                        .child(
                            hero::breadcrumb_item(move || tr("Products", "产品"))
                                .href("#")
                                .show_separator(true),
                        )
                        .child(
                            hero::breadcrumb_item(move || tr("Electronics", "电子产品"))
                                .current(true),
                        )
                },
            )
            .into_element(),
        ),
        "breadcrumbs-disabled" => Some(
            preview_section(
                "",
                r##"hero::breadcrumbs().disabled(true)..."##,
                r##"<Breadcrumbs isDisabled>...</Breadcrumbs>"##,
                move || {
                    hero::breadcrumbs()
                        .disabled(true)
                        .child(
                            hero::breadcrumb_item(move || tr("Home", "首页"))
                                .href("#")
                                .show_separator(true)
                                .disabled(true),
                        )
                        .child(
                            hero::breadcrumb_item(move || tr("Products", "产品"))
                                .href("#")
                                .show_separator(true)
                                .disabled(true),
                        )
                        .child(
                            hero::breadcrumb_item(move || tr("Electronics", "电子产品"))
                                .href("#")
                                .show_separator(true)
                                .disabled(true),
                        )
                        .child(
                            hero::breadcrumb_item(move || tr("Laptop", "笔记本电脑"))
                                .current(true)
                                .disabled(true),
                        )
                },
            )
            .into_element(),
        ),
        "breadcrumbs-custom-separator" => Some(
            preview_section(
                "",
                r##"hero::breadcrumbs().separator(">")..."##,
                r##"<Breadcrumbs separator=">">...</Breadcrumbs>"##,
                move || {
                    hero::breadcrumbs()
                        .separator(">")
                        .child(
                            hero::breadcrumb_item(move || tr("Home", "首页"))
                                .href("#")
                                .show_separator(true),
                        )
                        .child(
                            hero::breadcrumb_item(move || tr("Products", "产品"))
                                .href("#")
                                .show_separator(true),
                        )
                        .child(
                            hero::breadcrumb_item(move || tr("Electronics", "电子产品"))
                                .href("#")
                                .show_separator(true),
                        )
                        .child(
                            hero::breadcrumb_item(move || tr("Laptop", "笔记本电脑"))
                                .current(true),
                        )
                },
            )
            .into_element(),
        ),
        "breadcrumbs-render-function" => Some(
            preview_section(
                "",
                r#"hero::breadcrumbs().child(hero::breadcrumb_item("Home").show_separator(true))..."#,
                r#"<Breadcrumbs render={(props) => <ol {...props} data-custom="foo" />}>...</Breadcrumbs>"#,
                move || {
                    hero::breadcrumbs()
                        .child(
                            hero::breadcrumb_item(move || tr("Home", "首页"))
                                .show_separator(true),
                        )
                        .child(
                            hero::breadcrumb_item(move || tr("Products", "产品"))
                                .show_separator(true),
                        )
                        .child(
                            hero::breadcrumb_item(move || tr("Electronics", "电子产品"))
                                .show_separator(true),
                        )
                        .child(
                            hero::breadcrumb_item(move || tr("Laptop", "笔记本电脑"))
                                .current(true),
                        )
                },
            )
            .into_element(),
        ),
        "breadcrumbs-custom-styles" => Some(
            preview_section(
                "",
                r##"view().rounded(radius_lg).bg(default_soft).px_3().py_2().child(hero::breadcrumbs()...)"##,
                r##"<Breadcrumbs className="rounded-lg bg-default-soft px-3 py-2">...</Breadcrumbs>"##,
                move || {
                    view()
                        .px_3()
                        .py_2()
                        .rounded(move || px(active_theme().radius_lg()))
                        .bg(move || active_theme().default)
                        .child(
                            hero::breadcrumbs()
                                .child(
                                    hero::breadcrumb_item(move || tr("Home", "首页"))
                                        .href("#")
                                        .show_separator(true),
                                )
                                .child(
                                    hero::breadcrumb_item(move || tr("Products", "产品"))
                                        .href("#")
                                        .show_separator(true),
                                )
                                .child(
                                    hero::breadcrumb_item(move || tr("Laptop", "笔记本电脑"))
                                        .current(true),
                                ),
                        )
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn disclosure_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "disclosure-basic" => {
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
        "disclosure-render-function" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::disclosure(move || if open.get() { "Hide" } else { "Show" }).expanded(move || open.get())"#,
                    r#"<Disclosure>{({isExpanded}) => ...}</Disclosure>"#,
                    move || {
                        view().w(px(360.0)).child(
                            hero::disclosure(move || {
                                if open.get() {
                                    tr("Hide release notes", "隐藏更新说明")
                                } else {
                                    tr("Show release notes", "查看更新说明")
                                }
                            })
                            .expanded(move || open.get())
                            .on_change(move |ev: &ExpandedEvent| {
                                let ExpandedEvent::Change { expanded } = ev;
                                open.set(*expanded);
                            })
                            .child(
                                text(move || {
                                    tr(
                                        "HeroUI v3.2.9 tokens & animations ported to NSH 0.10.1.",
                                        "HeroUI v3.2.9 令牌与动画已移植至 NSH 0.10.1。",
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
        "disclosure-custom-styles" => {
            let open = signal(true);
            Some(
                preview_section(
                    "",
                    r#"// Surface-wrapped Disclosure with custom radius"#,
                    r#"<Disclosure className="rounded-2xl bg-surface p-3 shadow-surface" />"#,
                    move || {
                        hero::surface()
                            .w(px(360.0))
                            .p_3()
                            .rounded(move || px(active_theme().radius_2xl()))
                            .child(
                                hero::disclosure(move || {
                                    tr("Custom styled panel", "自定义样式面板")
                                })
                                .expanded(move || open.get())
                                .on_change(move |ev: &ExpandedEvent| {
                                    let ExpandedEvent::Change { expanded } = ev;
                                    open.set(*expanded);
                                })
                                .child(
                                    text(move || {
                                        tr(
                                            "Uses Surface shadow hierarchy without hard borders.",
                                            "使用 Surface 阴影层级，无生硬边框。",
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
        _ => None,
    }
}

fn disclosure_group_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "disclosure-group-basic" => {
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
        "disclosure-group-controlled" => {
            let active = signal(0_u8);
            Some(
                preview_section(
                    "",
                    r#"// Controlled single-expanded DisclosureGroup"#,
                    r#"<DisclosureGroup expandedKeys={keys} onExpandedChange={setKeys} />"#,
                    move || {
                        view()
                            .w(px(360.0))
                            .flex_col()
                            .gap_2()
                            .child(
                                hero::disclosure_group()
                                    .child(
                                        hero::disclosure(move || {
                                            tr("Step 1: Tokens", "步骤 1：令牌")
                                        })
                                        .expanded(move || active.get() == 0)
                                        .on_change(move |ev: &ExpandedEvent| {
                                            let ExpandedEvent::Change { expanded } = ev;
                                            if *expanded {
                                                active.set(0);
                                            }
                                        })
                                        .child(
                                            text(move || {
                                                tr(
                                                    "OKLCH palettes and radius scales.",
                                                    "OKLCH 色板与圆角比例。",
                                                )
                                            })
                                            .text_size(px(13.0)),
                                        ),
                                    )
                                    .child(
                                        hero::disclosure(move || {
                                            tr("Step 2: Components", "步骤 2：组件")
                                        })
                                        .expanded(move || active.get() == 1)
                                        .on_change(move |ev: &ExpandedEvent| {
                                            let ExpandedEvent::Change { expanded } = ev;
                                            if *expanded {
                                                active.set(1);
                                            }
                                        })
                                        .child(
                                            text(move || {
                                                tr(
                                                    "Dual Rust + TSX native bindings.",
                                                    "Rust + TSX 双端原生绑定。",
                                                )
                                            })
                                            .text_size(px(13.0)),
                                        ),
                                    ),
                            )
                            .child(
                                text(move || {
                                    format!(
                                        "{}: {}",
                                        tr("Active step", "当前步骤"),
                                        active.get() + 1
                                    )
                                })
                                .text_size(px(12.0))
                                .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "disclosure-group-custom-styles" => {
            let a = signal(false);
            let b = signal(true);
            Some(
                preview_section(
                    "",
                    r#"// Surface-grouped DisclosureGroup"#,
                    r#"<DisclosureGroup className="rounded-2xl bg-surface p-2" />"#,
                    move || {
                        hero::surface()
                            .w(px(360.0))
                            .p_2()
                            .rounded(move || px(active_theme().radius_2xl()))
                            .child(
                                hero::disclosure_group()
                                    .child(
                                        hero::disclosure("Accessibility")
                                            .expanded(move || a.get())
                                            .on_change(move |ev: &ExpandedEvent| {
                                                let ExpandedEvent::Change { expanded } = ev;
                                                a.set(*expanded);
                                            })
                                            .child(
                                                text("ARIA roles and focus-visible rings.")
                                                    .text_size(px(13.0)),
                                            ),
                                    )
                                    .child(
                                        hero::disclosure("Reduced motion")
                                            .expanded(move || b.get())
                                            .on_change(move |ev: &ExpandedEvent| {
                                                let ExpandedEvent::Change { expanded } = ev;
                                                b.set(*expanded);
                                            })
                                            .child(
                                                text(
                                                    "Honors system reduce_motion() automatically.",
                                                )
                                                .text_size(px(13.0)),
                                            ),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        _ => None,
    }
}

fn link_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "link-basic" => Some(
            preview_section(
                "",
                r#"hero::link("heroui-nsh").href("https://github.com/lxhtt/heroui-nsh")"#,
                r#"<Link href="https://github.com/lxhtt/heroui-nsh">heroui-nsh</Link>"#,
                || hero::link("heroui-nsh").href("https://github.com/lxhtt/heroui-nsh"),
            )
            .into_element(),
        ),
        "link-icon-placement" => Some(
            preview_section(
                "",
                r#"hero::link("Open repository").href("https://github.com/lxhtt/heroui-nsh")"#,
                r#"<Link>Open repository <Link.Icon /></Link>"#,
                || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap_4()
                        .child(hero::link("↗ Open repository").href("https://github.com/lxhtt/heroui-nsh"))
                        .child(hero::link("View docs ↗").href("https://github.com/lxhtt/heroui-nsh"))
                },
            )
            .into_element(),
        ),
        "link-underline-and-offset" => Some(
            preview_section(
                "",
                r#"hero::link("Always").underline(LinkUnderline::Always)"#,
                r#"<Link className="underline underline-offset-4">Always</Link>"#,
                || {
                    view()
                        .flex_row()
                        .gap_4()
                        .child(
                            hero::link("Hover")
                                .underline(LinkUnderline::Hover)
                                .href("https://github.com/lxhtt/heroui-nsh"),
                        )
                        .child(
                            hero::link("Always")
                                .underline(LinkUnderline::Always)
                                .href("https://github.com/lxhtt/heroui-nsh"),
                        )
                        .child(
                            hero::link("None")
                                .underline(LinkUnderline::None)
                                .href("https://github.com/lxhtt/heroui-nsh"),
                        )
                },
            )
            .into_element(),
        ),
        "link-custom-icon" => Some(
            preview_section(
                "",
                r#"hero::link("Source code →").href("https://github.com/lxhtt/heroui-nsh")"#,
                r#"<Link>Source code <ArrowRight /></Link>"#,
                || hero::link("Source code →").href("https://github.com/lxhtt/heroui-nsh"),
            )
            .into_element(),
        ),
        "link-render-function" => Some(
            preview_section(
                "",
                r#"hero::link("Custom render link").href("https://github.com/lxhtt/heroui-nsh")"#,
                r#"<Link render={(props) => <a {...props} />} />"#,
                || hero::link("Custom render link").href("https://github.com/lxhtt/heroui-nsh"),
            )
            .into_element(),
        ),
        "link-custom-styles" => Some(
            preview_section(
                "",
                r#"// Pill-styled accent link"#,
                r#"<Link className="rounded-full bg-accent-soft px-3 py-1 text-accent-soft-foreground" />"#,
                || {
                    view()
                        .px_3()
                        .py_1()
                        .rounded(px(999.0))
                        .bg(move || active_theme().accent_soft)
                        .child(hero::link("heroui-nsh").href("https://github.com/lxhtt/heroui-nsh"))
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn pagination_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "pagination-basic" => {
            let page = signal(1_u32);
            Some(
                preview_section(
                    "",
                    r#"hero::pagination().page(move || page.get()).total(3)"#,
                    r#"<Pagination total={3} page={page} onChange={setPage} />"#,
                    move || {
                        hero::pagination()
                            .page(move || page.get())
                            .total(3)
                            .on_change(move |ev: &PageChangeEvent| {
                                let PageChangeEvent::Change { page: next } = ev;
                                page.set(*next);
                            })
                    },
                )
                .into_element(),
            )
        }
        "pagination-sizes" => {
            let p_sm = signal(1_u32);
            let p_md = signal(1_u32);
            let p_lg = signal(1_u32);
            Some(
                preview_section(
                    "",
                    r#"// Stacked sm, md, lg pagination sizes"#,
                    r#"<div className="flex flex-col gap-6">{["sm", "md", "lg"].map(...)}</div>"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_5()
                            .items_center()
                            .child(
                                view()
                                    .flex_col()
                                    .gap_1p5()
                                    .items_center()
                                    .child(
                                        text("Sm")
                                            .text_size(px(12.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(move || active_theme().muted),
                                    )
                                    .child(
                                        hero::pagination()
                                            .page(move || p_sm.get())
                                            .total(3)
                                            .size(hero::HeroSize::Sm)
                                            .on_change(move |ev: &PageChangeEvent| {
                                                let PageChangeEvent::Change { page: next } = ev;
                                                p_sm.set(*next);
                                            }),
                                    ),
                            )
                            .child(
                                view()
                                    .flex_col()
                                    .gap_1p5()
                                    .items_center()
                                    .child(
                                        text("Md")
                                            .text_size(px(12.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(move || active_theme().muted),
                                    )
                                    .child(
                                        hero::pagination()
                                            .page(move || p_md.get())
                                            .total(3)
                                            .size(hero::HeroSize::Md)
                                            .on_change(move |ev: &PageChangeEvent| {
                                                let PageChangeEvent::Change { page: next } = ev;
                                                p_md.set(*next);
                                            }),
                                    ),
                            )
                            .child(
                                view()
                                    .flex_col()
                                    .gap_1p5()
                                    .items_center()
                                    .child(
                                        text("Lg")
                                            .text_size(px(12.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(move || active_theme().muted),
                                    )
                                    .child(
                                        hero::pagination()
                                            .page(move || p_lg.get())
                                            .total(3)
                                            .size(hero::HeroSize::Lg)
                                            .on_change(move |ev: &PageChangeEvent| {
                                                let PageChangeEvent::Change { page: next } = ev;
                                                p_lg.set(*next);
                                            }),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "pagination-disabled" => {
            let page = signal(2_u32);
            Some(
                preview_section(
                    "",
                    r#"hero::pagination().page(move || page.get()).total(3).disabled(true)"#,
                    r#"<Pagination isDisabled total={3} page={page} />"#,
                    move || {
                        view()
                            .opacity(move || active_theme().disabled_opacity)
                            .child(
                                hero::pagination()
                                    .page(move || page.get())
                                    .total(3)
                                    .disabled(true),
                            )
                    },
                )
                .into_element(),
            )
        }
        "pagination-simple-prev-next" => {
            let page = signal(2_u32);
            Some(
                preview_section(
                    "",
                    r#"hero::pagination().page(move || page.get()).total(12).show_pages(false)"#,
                    r#"<Pagination><Pagination.Previous /><Pagination.Next /></Pagination>"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(
                                hero::pagination()
                                    .page(move || page.get())
                                    .total(12)
                                    .show_pages(false)
                                    .on_change(move |ev: &PageChangeEvent| {
                                        let PageChangeEvent::Change { page: next } = ev;
                                        page.set(*next);
                                    }),
                            )
                            .child(
                                text(move || format!("{} {} / 12", tr("Page", "第"), page.get()))
                                    .text_size(px(12.0))
                                    .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "pagination-controlled" => {
            let page = signal(2_u32);
            Some(
                preview_section(
                    "",
                    r#"hero::pagination().page(move || page.get()).total(12).show_ellipsis(true)"#,
                    r#"<Pagination total={12} page={page} onChange={setPage} />"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_3()
                            .child(
                                hero::pagination()
                                    .page(move || page.get())
                                    .total(12)
                                    .show_ellipsis(true)
                                    .on_change(move |ev: &PageChangeEvent| {
                                        let PageChangeEvent::Change { page: next } = ev;
                                        page.set(*next);
                                    }),
                            )
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        text(move || {
                                            format!(
                                                "{} {}",
                                                tr("Current page:", "当前页:"),
                                                page.get()
                                            )
                                        })
                                        .text_size(px(12.5))
                                        .text_color(move || active_theme().muted),
                                    )
                                    .child(
                                        hero::button("1")
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || page.set(1)),
                                    )
                                    .child(
                                        hero::button("6")
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || page.set(6)),
                                    )
                                    .child(
                                        hero::button("12")
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || page.set(12)),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "pagination-with-ellipsis" => {
            let page = signal(2_u32);
            Some(
                preview_section(
                    "",
                    r#"hero::pagination().page(move || page.get()).total(12).show_ellipsis(true)"#,
                    r#"<Pagination total={12} page={page} onChange={setPage}><Pagination.Ellipsis /></Pagination>"#,
                    move || {
                        hero::pagination()
                            .page(move || page.get())
                            .total(12)
                            .show_ellipsis(true)
                            .on_change(move |ev: &PageChangeEvent| {
                                let PageChangeEvent::Change { page: next } = ev;
                                page.set(*next);
                            })
                    },
                )
                .into_element(),
            )
        }
        "pagination-with-summary" => {
            let page = signal(2_u32);
            Some(
                preview_section(
                    "",
                    r#"// Pagination with summary readout"#,
                    r#"<Pagination><Pagination.Summary>Page {page} / 12</Pagination.Summary></Pagination>"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(
                                hero::pagination()
                                    .page(move || page.get())
                                    .total(12)
                                    .on_change(move |ev: &PageChangeEvent| {
                                        let PageChangeEvent::Change { page: next } = ev;
                                        page.set(*next);
                                    }),
                            )
                            .child(
                                text(move || format!("{} {} / 12", tr("Page", "第"), page.get()))
                                    .text_size(px(12.0))
                                    .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "pagination-custom-icons" => {
            let page = signal(1_u32);
            Some(
                preview_section(
                    "",
                    r#"// Custom Back / Forward controls with icons"#,
                    r#"<Pagination><Pagination.Previous>← Back</Pagination.Previous>...<Pagination.Next>Forward →</Pagination.Next></Pagination>"#,
                    move || {
                        let mut row = view().flex_row().items_center().gap_1().child(
                            view()
                                .role(AccessibilityRole::Button)
                                .h(px(32.0))
                                .px_3()
                                .flex_row()
                                .items_center()
                                .gap_1p5()
                                .rounded(move || px(active_theme().radius_xl()))
                                .bg(move || active_theme().default)
                                .opacity(move || {
                                    if page.get() <= 1 {
                                        active_theme().disabled_opacity
                                    } else {
                                        1.0
                                    }
                                })
                                .cursor_pointer()
                                .on_press(move || {
                                    if page.get() > 1 {
                                        page.update(|p| *p -= 1);
                                    }
                                })
                                .child(dynamic(move || {
                                    Some(icon_chevron_left(active_theme().foreground, 14.0).into_element())
                                }))
                                .child(
                                    text(move || tr("Back", "上一步"))
                                        .text_size(px(13.0))
                                        .text_color(move || active_theme().foreground),
                                ),
                        );
                        for p in 1..=3_u32 {
                            row = row.child(
                                view()
                                    .role(AccessibilityRole::Button)
                                    .w(px(32.0))
                                    .h(px(32.0))
                                    .items_center()
                                    .justify_center()
                                    .rounded(move || px(active_theme().radius_xl()))
                                    .bg(move || {
                                        if page.get() == p {
                                            active_theme().default_hover
                                        } else {
                                            clear()
                                        }
                                    })
                                    .cursor_pointer()
                                    .on_press(move || page.set(p))
                                    .child(
                                        text(p.to_string())
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(move || active_theme().foreground),
                                    ),
                            );
                        }
                        row.child(
                            view()
                                .role(AccessibilityRole::Button)
                                .h(px(32.0))
                                .px_3()
                                .flex_row()
                                .items_center()
                                .gap_1p5()
                                .rounded(move || px(active_theme().radius_xl()))
                                .bg(move || active_theme().default)
                                .opacity(move || {
                                    if page.get() >= 3 {
                                        active_theme().disabled_opacity
                                    } else {
                                        1.0
                                    }
                                })
                                .cursor_pointer()
                                .on_press(move || {
                                    if page.get() < 3 {
                                        page.update(|p| *p += 1);
                                    }
                                })
                                .child(
                                    text(move || tr("Forward", "下一步"))
                                        .text_size(px(13.0))
                                        .text_color(move || active_theme().foreground),
                                )
                                .child(dynamic(move || {
                                    Some(
                                        icon_gravity_chevron_right(active_theme().foreground, 14.0)
                                            .into_element(),
                                    )
                                })),
                        )
                    },
                )
                .into_element(),
            )
        }
        "pagination-custom-styles" => {
            let page = signal(2_u32);
            Some(
                preview_section(
                    "",
                    r#"// Rounded pill bar with accent active item"#,
                    r#"<Pagination.Content className="gap-1 rounded-xl bg-default p-1">...</Pagination.Content>"#,
                    move || {
                        let mut bar = view()
                            .flex_row()
                            .items_center()
                            .gap_1()
                            .p_1()
                            .rounded(move || px(active_theme().radius_xl()))
                            .bg(move || active_theme().default)
                            .child(
                                view()
                                    .role(AccessibilityRole::Button)
                                    .w(px(30.0))
                                    .h(px(30.0))
                                    .items_center()
                                    .justify_center()
                                    .rounded(move || px(active_theme().radius_lg()))
                                    .cursor_pointer()
                                    .on_press(move || {
                                        if page.get() > 1 {
                                            page.update(|p| *p -= 1);
                                        }
                                    })
                                    .child(dynamic(move || {
                                        Some(
                                            icon_chevron_left(active_theme().muted, 14.0)
                                                .into_element(),
                                        )
                                    })),
                            );
                        for p in 1..=3_u32 {
                            bar = bar.child(
                                view()
                                    .role(AccessibilityRole::Button)
                                    .w(px(30.0))
                                    .h(px(30.0))
                                    .items_center()
                                    .justify_center()
                                    .rounded(move || px(active_theme().radius_lg()))
                                    .bg(move || {
                                        if page.get() == p {
                                            active_theme().accent
                                        } else {
                                            clear()
                                        }
                                    })
                                    .cursor_pointer()
                                    .on_press(move || page.set(p))
                                    .child(
                                        text(p.to_string())
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(move || {
                                                if page.get() == p {
                                                    active_theme().accent_foreground
                                                } else {
                                                    active_theme().muted
                                                }
                                            }),
                                    ),
                            );
                        }
                        bar.child(
                            view()
                                .role(AccessibilityRole::Button)
                                .w(px(30.0))
                                .h(px(30.0))
                                .items_center()
                                .justify_center()
                                .rounded(move || px(active_theme().radius_lg()))
                                .cursor_pointer()
                                .on_press(move || {
                                    if page.get() < 3 {
                                        page.update(|p| *p += 1);
                                    }
                                })
                                .child(dynamic(move || {
                                    Some(
                                        icon_gravity_chevron_right(active_theme().muted, 14.0)
                                            .into_element(),
                                    )
                                })),
                        )
                    },
                )
                .into_element(),
            )
        }
        _ => None,
    }
}

fn tabs_slot(demo: &str) -> Option<AnyElement> {
    if demo == "tabs-overflow" {
        let active = signal("overview".to_string());
        let overflow_items = [
            ("overview", "Overview", "概览"),
            ("analytics", "Analytics", "分析"),
            ("reports", "Reports", "报告"),
            ("performance", "Performance", "性能"),
            ("engagement", "Engagement", "互动"),
            ("audience", "Audience", "受众"),
            ("acquisition", "Acquisition", "获客"),
            ("retention", "Retention", "留存"),
            ("settings", "Settings", "设置"),
        ];
        return Some(
            preview_section(
                "",
                r#"// Scrollable tab list with 9 overflowing items"#,
                r#"<div className="w-[400px]"><Tabs><Tabs.ListContainer>...</Tabs.ListContainer></Tabs></div>"#,
                move || {
                    let mut list = hero::tab_list().orientation(hero::TabsOrientation::Horizontal);
                    for (id, en, zh) in overflow_items {
                        list = list.child(
                            hero::tab(move || tr(en, zh))
                                .selected(move || active.get() == id)
                                .on_press(move || active.set(id.to_string())),
                        );
                    }
                    view()
                        .flex_col()
                        .items_start()
                        .gap_4()
                        .w(px(400.0))
                        .max_w(Length::Definite(DefiniteLength::Fraction(Percentage(1.0))))
                        .child(
                            scroll()
                                .w(pct(1.0))
                                .horizontal()
                                .child(hero::tabs().child(list)),
                        )
                        .child(
                            text(move || {
                                let cur = active.get();
                                let label = overflow_items
                                    .iter()
                                    .find(|(id, _, _)| *id == cur)
                                    .map(|(_, en, zh)| tr(en, zh))
                                    .unwrap_or("Overview");
                                format!("{} {}", label, tr("panel content.", "面板内容。"))
                            })
                            .text_size(px(14.0))
                            .text_color(move || active_theme().foreground),
                        )
                },
            )
            .into_element(),
        );
    }

    if demo == "tabs-render-function" {
        let active = signal("getting-started".to_string());
        return Some(
            preview_section(
                "",
                r#"hero::tabs().child(hero::tab_list().child(hero::tab("Getting Started"))...)"#,
                r#"<Tabs render={(props) => <div {...props} data-custom="foo" />}>...</Tabs>"#,
                move || {
                    view()
                        .flex_col()
                        .items_start()
                        .gap_4()
                        .w(px(420.0))
                        .max_w(Length::Definite(DefiniteLength::Fraction(Percentage(1.0))))
                        .child(
                            hero::tabs().child(
                                hero::tab_list()
                                    .child(
                                        hero::tab(move || tr("Getting Started", "快速开始"))
                                            .selected(move || active.get() == "getting-started")
                                            .on_press(move || {
                                                active.set("getting-started".to_string())
                                            }),
                                    )
                                    .child(
                                        hero::tab(move || tr("Components", "组件"))
                                            .selected(move || active.get() == "components")
                                            .on_press(move || active.set("components".to_string())),
                                    )
                                    .child(
                                        hero::tab(move || tr("Releases", "发布日志"))
                                            .selected(move || active.get() == "releases")
                                            .on_press(move || active.set("releases".to_string())),
                                    ),
                            ),
                        )
                        .child(
                            text(move || match active.get().as_str() {
                                "components" => tr(
                                    "Browse the component library documentation.",
                                    "浏览组件库文档。",
                                ),
                                "releases" => tr(
                                    "Review release notes and upgrade guides.",
                                    "查看版本说明与升级指南。",
                                ),
                                _ => tr(
                                    "Start building with HeroUI in minutes.",
                                    "几分钟内开始使用 HeroUI 构建。",
                                ),
                            })
                            .text_size(px(14.0))
                            .text_color(move || active_theme().foreground),
                        )
                },
            )
            .into_element(),
        );
    }

    if demo == "tabs-custom-styles" {
        let cycle = signal("monthly".to_string());
        return Some(
            preview_section(
                "",
                r#"// Billing cycle segmented tabs with solid accent indicator"#,
                r#"<Tabs className="w-full max-w-sm"><Tabs.List aria-label="Billing cycle">...</Tabs.List></Tabs>"#,
                move || {
                    view()
                        .flex_col()
                        .items_start()
                        .gap_3()
                        .w(px(320.0))
                        .max_w(Length::Definite(DefiniteLength::Fraction(Percentage(1.0))))
                        .child(
                            view()
                                .flex_row()
                                .p_1()
                                .gap_1()
                                .w(pct(1.0))
                                .rounded(move || px(active_theme().radius_xl()))
                                .border(px(1.0))
                                .border_color(move || active_theme().accent_soft)
                                .bg(move || {
                                    heroui_nsh::theme::with_alpha(active_theme().accent_soft, 0.35)
                                })
                                .child(
                                    view()
                                        .role(AccessibilityRole::Tab)
                                        .flex_1()
                                        .h(px(32.0))
                                        .items_center()
                                        .justify_center()
                                        .rounded(move || px(active_theme().radius_lg()))
                                        .bg(move || {
                                            if cycle.get() == "monthly" {
                                                active_theme().accent
                                            } else {
                                                clear()
                                            }
                                        })
                                        .cursor_pointer()
                                        .on_press(move || cycle.set("monthly".to_string()))
                                        .child(
                                            text(move || tr("Monthly", "按月"))
                                                .text_size(px(13.5))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(move || {
                                                    if cycle.get() == "monthly" {
                                                        active_theme().accent_foreground
                                                    } else {
                                                        active_theme().muted
                                                    }
                                                }),
                                        ),
                                )
                                .child(
                                    view()
                                        .role(AccessibilityRole::Tab)
                                        .flex_1()
                                        .h(px(32.0))
                                        .items_center()
                                        .justify_center()
                                        .rounded(move || px(active_theme().radius_lg()))
                                        .bg(move || {
                                            if cycle.get() == "yearly" {
                                                active_theme().accent
                                            } else {
                                                clear()
                                            }
                                        })
                                        .cursor_pointer()
                                        .on_press(move || cycle.set("yearly".to_string()))
                                        .child(
                                            text(move || tr("Yearly", "按年"))
                                                .text_size(px(13.5))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(move || {
                                                    if cycle.get() == "yearly" {
                                                        active_theme().accent_foreground
                                                    } else {
                                                        active_theme().muted
                                                    }
                                                }),
                                        ),
                                ),
                        )
                        .child(
                            text(move || {
                                if cycle.get() == "yearly" {
                                    tr("Save 20% with annual billing.", "按年计费立省 20%。")
                                } else {
                                    tr("Billed monthly, cancel anytime.", "按月计费，随时取消。")
                                }
                            })
                            .text_size(px(13.5))
                            .text_color(move || active_theme().muted),
                        )
                },
            )
            .into_element(),
        );
    }

    let make_tabs = |orientation: hero::TabsOrientation,
                     variant: hero::TabsVariant,
                     align: hero::TabsAlign,
                     is_dis: bool,
                     with_sep: bool,
                     extra_vertical: bool,
                     include_privacy: bool| {
        let active = signal("overview".to_string());
        move || {
            let choose = |id: &'static str| move || active.get() == id;
            let press = |id: &'static str| {
                move || {
                    if !is_dis {
                        active.set(id.to_string());
                    }
                }
            };
            let mut list = hero::tab_list().orientation(orientation).child(
                hero::tab(move || tr("Overview", "概览"))
                    .selected(choose("overview"))
                    .on_press(press("overview")),
            );
            if with_sep {
                list = list.child(hero::separator().orientation(SeparatorOrientation::Vertical));
            }
            list = list
                .child(
                    hero::tab(move || tr("Analytics", "分析"))
                        .selected(choose("analytics"))
                        .on_press(press("analytics")),
                )
                .child(
                    hero::tab(move || tr("Reports", "报告"))
                        .selected(choose("reports"))
                        .on_press(press("reports")),
                );
            if extra_vertical {
                list = list.child(
                    hero::tab(move || tr("Notifications", "通知"))
                        .selected(choose("notifications"))
                        .on_press(press("notifications")),
                );
                if include_privacy {
                    list = list.child(
                        hero::tab(move || tr("Privacy", "隐私"))
                            .selected(choose("privacy"))
                            .on_press(press("privacy")),
                    );
                }
            }
            let shell = hero::tabs()
                .orientation(orientation)
                .variant(variant)
                .align(align)
                .child(view().child(list));
            let body = move || match active.get().as_str() {
                "analytics" => tr(
                    "Track your metrics and analyze performance data.",
                    "追踪核心指标并分析性能数据。",
                ),
                "reports" => tr(
                    "Generate and download detailed reports.",
                    "生成并下载详细报告。",
                ),
                "notifications" => tr(
                    "Choose how and when you want to receive notifications.",
                    "选择接收通知的方式和时间。",
                ),
                "privacy" => tr(
                    "Control what you share and who can see your activity.",
                    "控制你分享的内容和可见范围。",
                ),
                _ if extra_vertical => tr(
                    "Manage your account information and preferences.",
                    "管理你的账户信息和偏好设置。",
                ),
                _ => tr(
                    "View your project overview and recent activity.",
                    "查看项目概览与近期动态。",
                ),
            };
            view()
                .flex_col()
                .items_start()
                .gap_4()
                .w(px(420.0))
                .max_w(pct(1.0))
                .child(if is_dis {
                    view()
                        .opacity(move || active_theme().disabled_opacity)
                        .child(shell)
                } else {
                    view().child(shell)
                })
                .child(
                    text(body)
                        .text_size(px(14.0))
                        .text_color(move || active_theme().foreground),
                )
        }
    };

    match demo {
        "tabs-basic" => Some(
            preview_section(
                "",
                r#"hero::tabs().orientation(TabsOrientation::Horizontal)..."#,
                r#"<Tabs orientation="horizontal" variant="primary">...</Tabs>"#,
                make_tabs(
                    hero::TabsOrientation::Horizontal,
                    hero::TabsVariant::Primary,
                    hero::TabsAlign::Center,
                    false,
                    false,
                    false,
                    false,
                ),
            )
            .into_element(),
        ),
        "tabs-vertical" => Some(
            preview_section(
                "",
                r#"hero::tabs().orientation(TabsOrientation::Vertical)..."#,
                r#"<Tabs orientation="vertical">...</Tabs>"#,
                make_tabs(
                    hero::TabsOrientation::Vertical,
                    hero::TabsVariant::Primary,
                    hero::TabsAlign::Center,
                    false,
                    false,
                    true,
                    false,
                ),
            )
            .into_element(),
        ),
        "tabs-disabled" => Some(
            preview_section(
                "",
                r#"// Disabled Tabs"#,
                r#"<Tabs isDisabled>...</Tabs>"#,
                make_tabs(
                    hero::TabsOrientation::Horizontal,
                    hero::TabsVariant::Primary,
                    hero::TabsAlign::Center,
                    true,
                    false,
                    false,
                    false,
                ),
            )
            .into_element(),
        ),
        "tabs-with-separator" => Some(
            preview_section(
                "",
                r#"// Tabs with vertical separator"#,
                r#"<Tabs.List>...<Separator orientation="vertical" />...</Tabs.List>"#,
                make_tabs(
                    hero::TabsOrientation::Horizontal,
                    hero::TabsVariant::Primary,
                    hero::TabsAlign::Center,
                    false,
                    true,
                    false,
                    false,
                ),
            )
            .into_element(),
        ),
        "tabs-secondary" => Some(
            preview_section(
                "",
                r#"hero::tabs().variant(TabsVariant::Secondary)..."#,
                r#"<Tabs variant="secondary">...</Tabs>"#,
                make_tabs(
                    hero::TabsOrientation::Horizontal,
                    hero::TabsVariant::Secondary,
                    hero::TabsAlign::Center,
                    false,
                    false,
                    false,
                    false,
                ),
            )
            .into_element(),
        ),
        "tabs-secondary-vertical" => Some(
            preview_section(
                "",
                r#"hero::tabs().orientation(Vertical).variant(Secondary)..."#,
                r#"<Tabs orientation="vertical" variant="secondary">...</Tabs>"#,
                make_tabs(
                    hero::TabsOrientation::Vertical,
                    hero::TabsVariant::Secondary,
                    hero::TabsAlign::Center,
                    false,
                    false,
                    true,
                    false,
                ),
            )
            .into_element(),
        ),
        "tabs-vertical-alignment" => Some(
            preview_section(
                "",
                r#"hero::tabs().orientation(Vertical).align(TabsAlign::Start)..."#,
                r#"<Tabs orientation="vertical" variant="secondary" align="start">...</Tabs>"#,
                make_tabs(
                    hero::TabsOrientation::Vertical,
                    hero::TabsVariant::Secondary,
                    hero::TabsAlign::Start,
                    false,
                    false,
                    true,
                    true,
                ),
            )
            .into_element(),
        ),
        _ => None,
    }
}
