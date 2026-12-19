//! Buttons category demos: Button, ButtonGroup, CloseButton, ToggleButton, ToggleButtonGroup.

use hero::{ButtonSize, ButtonVariant, HeroSize, ToggleButtonEvent, active_theme};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::preview_section;

pub fn button() -> impl IntoElement {
    let clicks = signal(0_u32);
    let loading = signal(false);
    let icon_liked = signal(false);
    let social_clicks = signal("None".to_string());
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Variants",
            r#"hero::button("Primary").variant(ButtonVariant::Primary)
hero::button("Secondary").variant(ButtonVariant::Secondary)
hero::button("Tertiary").variant(ButtonVariant::Tertiary)
hero::button("Outline").variant(ButtonVariant::Outline)
hero::button("Ghost").variant(ButtonVariant::Ghost)
hero::button("Danger").variant(ButtonVariant::Danger)
hero::button("Danger Soft").variant(ButtonVariant::DangerSoft)"#,
            r#"<Button label="Primary" variant="primary" />
<Button label="Secondary" variant="secondary" />
<Button label="Tertiary" variant="tertiary" />
<Button label="Outline" variant="outline" />
<Button label="Ghost" variant="ghost" />
<Button label="Danger" variant="danger" />
<Button label="Danger Soft" variant="danger-soft" />"#,
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .child(
                        view()
                            .flex_row()
                            .flex_wrap()
                            .gap_2()
                            .child(
                                hero::button("Primary")
                                    .variant(ButtonVariant::Primary)
                                    .on_press(move || clicks.update(|c| *c += 1)),
                            )
                            .child(hero::button("Secondary").variant(ButtonVariant::Secondary))
                            .child(hero::button("Tertiary").variant(ButtonVariant::Tertiary))
                            .child(hero::button("Outline").variant(ButtonVariant::Outline))
                            .child(hero::button("Ghost").variant(ButtonVariant::Ghost))
                            .child(hero::button("Danger").variant(ButtonVariant::Danger))
                            .child(hero::button("Danger Soft").variant(ButtonVariant::DangerSoft)),
                    )
                    .child(
                        text(move || format!("Primary clicks: {}", clicks.get()))
                            .text_size(px(12.0))
                            .text_color(move || active_theme().muted),
                    )
            },
        ))
        .child(preview_section(
            "Sizes",
            r#"hero::button("Small").size(ButtonSize::Sm)
hero::button("Medium").size(ButtonSize::Md)
hero::button("Large").size(ButtonSize::Lg)"#,
            r#"<Button label="Small" size="sm" />
<Button label="Medium" size="md" />
<Button label="Large" size="lg" />"#,
            || {
                view()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    .child(hero::button("Small").size(ButtonSize::Sm))
                    .child(hero::button("Medium").size(ButtonSize::Md))
                    .child(hero::button("Large").size(ButtonSize::Lg))
            },
        ))
        .child(preview_section(
            "With Icons",
            r#"hero::button("⌕ Search").variant(ButtonVariant::Primary)
hero::button("+ Add Member").variant(ButtonVariant::Secondary)
hero::button("↗ Open Docs").variant(ButtonVariant::Tertiary)
hero::button("× Delete").variant(ButtonVariant::Danger)"#,
            r#"<Button><Globe /> Search</Button>
<Button variant="secondary"><Plus /> Add Member</Button>
<Button variant="tertiary"><Envelope /> Open Docs</Button>
<Button variant="danger"><TrashBin /> Delete</Button>"#,
            || {
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap_3()
                    .child(hero::button("⌕ Search").variant(ButtonVariant::Primary))
                    .child(hero::button("+ Add Member").variant(ButtonVariant::Secondary))
                    .child(hero::button("↗ Open Docs").variant(ButtonVariant::Tertiary))
                    .child(hero::button("× Delete").variant(ButtonVariant::Danger))
            },
        ))
        .child(preview_section(
            "Icon Only",
            r#"hero::button(move || if liked.get() { "♥" } else { "♡" })
    .icon_only(true)
    .variant(ButtonVariant::Secondary)
    .on_press(move || liked.update(|v| *v = !*v))"#,
            r#"<Button isIconOnly variant="secondary" aria-label="Like">
  <Heart />
</Button>"#,
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(
                        hero::button("+")
                            .icon_only(true)
                            .variant(ButtonVariant::Primary),
                    )
                    .child(
                        hero::button(move || if icon_liked.get() { "♥" } else { "♡" })
                            .icon_only(true)
                            .variant(ButtonVariant::Secondary)
                            .on_press(move || icon_liked.update(|v| *v = !*v)),
                    )
                    .child(
                        hero::button("✎")
                            .icon_only(true)
                            .variant(ButtonVariant::Tertiary),
                    )
                    .child(
                        hero::button("×")
                            .icon_only(true)
                            .variant(ButtonVariant::DangerSoft),
                    )
            },
        ))
        .child(preview_section(
            "Loading State",
            r#"let loading = signal(false);
hero::button(move || if loading.get() { "Uploading..." } else { "Upload File" })
    .pending(move || loading.get())
    .on_press(move || loading.set(true))"#,
            r#"<Button isPending={isLoading} onPress={handlePress}>
  {isLoading ? "Uploading..." : "Upload File"}
</Button>"#,
            move || {
                view()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    .child(
                        hero::button(move || {
                            if loading.get() {
                                "Uploading..."
                            } else {
                                "Upload File"
                            }
                        })
                        .variant(ButtonVariant::Primary)
                        .pending(move || loading.get())
                        .on_press(move || loading.set(true)),
                    )
                    .child(
                        hero::button(move || {
                            if loading.get() {
                                "Reset"
                            } else {
                                "Toggle Loading"
                            }
                        })
                        .variant(ButtonVariant::Secondary)
                        .on_press(move || loading.update(|v| *v = !*v)),
                    )
            },
        ))
        .child(preview_section(
            "Full Width",
            r#"hero::button("Continue").full_width(true)"#,
            r#"<Button label="Continue" fullWidth />"#,
            || {
                view()
                    .flex_col()
                    .gap_2()
                    .w(px(360.0))
                    .child(hero::button("Continue").full_width(true))
                    .child(
                        hero::button("Cancel")
                            .variant(ButtonVariant::Secondary)
                            .full_width(true),
                    )
            },
        ))
        .child(preview_section(
            "Disabled State",
            r#"hero::button("Primary").variant(ButtonVariant::Primary).disabled(true)
hero::button("Secondary").variant(ButtonVariant::Secondary).disabled(true)
hero::button("Outline").variant(ButtonVariant::Outline).disabled(true)
hero::button("Danger").variant(ButtonVariant::Danger).disabled(true)"#,
            r#"<Button isDisabled>Primary</Button>
<Button variant="secondary" isDisabled>Secondary</Button>
<Button variant="outline" isDisabled>Outline</Button>
<Button variant="danger" isDisabled>Danger</Button>"#,
            || {
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap_2()
                    .child(hero::button("Primary").disabled(true))
                    .child(
                        hero::button("Secondary")
                            .variant(ButtonVariant::Secondary)
                            .disabled(true),
                    )
                    .child(
                        hero::button("Outline")
                            .variant(ButtonVariant::Outline)
                            .disabled(true),
                    )
                    .child(
                        hero::button("Danger")
                            .variant(ButtonVariant::Danger)
                            .disabled(true),
                    )
            },
        ))
        .child(preview_section(
            "Social Buttons",
            r#"hero::button("Continue with Google").variant(ButtonVariant::Outline)
hero::button("Continue with GitHub").variant(ButtonVariant::Secondary)
hero::button("Continue with Apple").variant(ButtonVariant::Tertiary)"#,
            r#"<Button variant="outline"><Google /> Continue with Google</Button>
<Button variant="secondary"><GitHub /> Continue with GitHub</Button>
<Button variant="tertiary"><Apple /> Continue with Apple</Button>"#,
            move || {
                view()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .w(px(280.0))
                    .child(
                        hero::button("G  Continue with Google")
                            .variant(ButtonVariant::Outline)
                            .full_width(true)
                            .on_press(move || social_clicks.set("Google".to_string())),
                    )
                    .child(
                        hero::button("⌘  Continue with GitHub")
                            .variant(ButtonVariant::Secondary)
                            .full_width(true)
                            .on_press(move || social_clicks.set("GitHub".to_string())),
                    )
                    .child(
                        hero::button("  Continue with Apple")
                            .variant(ButtonVariant::Tertiary)
                            .full_width(true)
                            .on_press(move || social_clicks.set("Apple".to_string())),
                    )
                    .child(
                        text(move || format!("Last provider: {}", social_clicks.get()))
                            .text_size(px(12.0))
                            .text_color(move || active_theme().muted),
                    )
            },
        ))
}

pub fn button_group() -> impl IntoElement {
    let last = signal("Center".to_string());
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Horizontal Group",
            r#"hero::button_group()
    .child(hero::button("Left").variant(ButtonVariant::Secondary))
    .child(hero::button("Center").variant(ButtonVariant::Secondary))
    .child(hero::button("Right").variant(ButtonVariant::Secondary))"#,
            r#"<ButtonGroup>
  <Button variant="secondary">Left</Button>
  <Button variant="secondary">Center</Button>
  <Button variant="secondary">Right</Button>
</ButtonGroup>"#,
            move || {
                view()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .child(
                        hero::button_group()
                            .child(
                                hero::button("Left")
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || last.set("Left".to_string())),
                            )
                            .child(
                                hero::button("Center")
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || last.set("Center".to_string())),
                            )
                            .child(
                                hero::button("Right")
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || last.set("Right".to_string())),
                            ),
                    )
                    .child(
                        text(move || format!("Selected: {}", last.get()))
                            .text_size(px(12.0))
                            .text_color(move || active_theme().muted),
                    )
            },
        ))
        .child(preview_section(
            "Variants",
            r#"hero::button_group().child(hero::button("One").variant(ButtonVariant::Primary))..."#,
            r#"<ButtonGroup variant="primary">...</ButtonGroup>
<ButtonGroup variant="tertiary">...</ButtonGroup>"#,
            || {
                view()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .child(
                        hero::button_group()
                            .child(hero::button("One").variant(ButtonVariant::Primary))
                            .child(hero::button("Two").variant(ButtonVariant::Primary))
                            .child(hero::button("Three").variant(ButtonVariant::Primary)),
                    )
                    .child(
                        hero::button_group()
                            .child(hero::button("One").variant(ButtonVariant::Tertiary))
                            .child(hero::button("Two").variant(ButtonVariant::Tertiary))
                            .child(hero::button("Three").variant(ButtonVariant::Tertiary)),
                    )
            },
        ))
        .child(preview_section(
            "Sizes",
            r#"hero::button_group().child(hero::button("Sm").size(ButtonSize::Sm))..."#,
            r#"<ButtonGroup size="sm">...</ButtonGroup>
<ButtonGroup size="md">...</ButtonGroup>
<ButtonGroup size="lg">...</ButtonGroup>"#,
            || {
                view()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .child(
                        hero::button_group()
                            .child(
                                hero::button("Small")
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary),
                            )
                            .child(
                                hero::button("Group")
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary),
                            ),
                    )
                    .child(
                        hero::button_group()
                            .child(
                                hero::button("Large")
                                    .size(ButtonSize::Lg)
                                    .variant(ButtonVariant::Secondary),
                            )
                            .child(
                                hero::button("Group")
                                    .size(ButtonSize::Lg)
                                    .variant(ButtonVariant::Secondary),
                            ),
                    )
            },
        ))
        .child(preview_section(
            "Orientation",
            r#"hero::button_group().vertical(true)
    .child(hero::button("Top").variant(ButtonVariant::Secondary))
    .child(hero::button("Middle").variant(ButtonVariant::Secondary))
    .child(hero::button("Bottom").variant(ButtonVariant::Secondary))"#,
            r#"<ButtonGroup orientation="vertical">
  <Button variant="secondary">Top</Button>
  <Button variant="secondary">Middle</Button>
  <Button variant="secondary">Bottom</Button>
</ButtonGroup>"#,
            || {
                hero::button_group()
                    .vertical(true)
                    .child(hero::button("Top").variant(ButtonVariant::Secondary))
                    .child(hero::button("Middle").variant(ButtonVariant::Secondary))
                    .child(hero::button("Bottom").variant(ButtonVariant::Secondary))
            },
        ))
        .child(preview_section(
            "With Icons",
            r#"hero::button_group()
    .child(hero::button("◀").icon_only(true).variant(ButtonVariant::Secondary))
    .child(hero::button("▶").icon_only(true).variant(ButtonVariant::Secondary))
    .child(hero::button("↻").icon_only(true).variant(ButtonVariant::Secondary))"#,
            r#"<ButtonGroup>
  <Button isIconOnly variant="secondary"><Bold /></Button>
  <Button isIconOnly variant="secondary"><Italic /></Button>
  <Button isIconOnly variant="secondary"><Underline /></Button>
</ButtonGroup>"#,
            || {
                hero::button_group()
                    .child(
                        hero::button("◀")
                            .icon_only(true)
                            .variant(ButtonVariant::Secondary),
                    )
                    .child(
                        hero::button("▶")
                            .icon_only(true)
                            .variant(ButtonVariant::Secondary),
                    )
                    .child(
                        hero::button("↻")
                            .icon_only(true)
                            .variant(ButtonVariant::Secondary),
                    )
            },
        ))
        .child(preview_section(
            "Disabled State",
            r#"hero::button_group()
    .child(hero::button("Save").variant(ButtonVariant::Secondary).disabled(true))
    .child(hero::button("Revert").variant(ButtonVariant::Secondary).disabled(true))"#,
            r#"<ButtonGroup isDisabled>
  <Button variant="secondary">Save</Button>
  <Button variant="secondary">Revert</Button>
</ButtonGroup>"#,
            || {
                hero::button_group()
                    .child(
                        hero::button("Save")
                            .variant(ButtonVariant::Secondary)
                            .disabled(true),
                    )
                    .child(
                        hero::button("Revert")
                            .variant(ButtonVariant::Secondary)
                            .disabled(true),
                    )
            },
        ))
}

pub fn close_button() -> impl IntoElement {
    let dismissed = signal(0_u32);
    let banner_open = signal(true);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Default",
            r#"hero::close_button().on_press(move || dismissed.update(|n| *n += 1))"#,
            r#"<CloseButton onPress={() => setDismissed(n => n + 1)} />"#,
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(hero::close_button().on_press(move || dismissed.update(|n| *n += 1)))
                    .child(
                        text(move || format!("Pressed: {}", dismissed.get()))
                            .text_size(px(13.0))
                            .text_color(move || active_theme().muted),
                    )
            },
        ))
        .child(preview_section(
            "Interactive",
            r#"if banner_open.get() {
    view().child(text("Dismissible notice"))
        .child(hero::close_button().on_press(move || banner_open.set(false)))
}"#,
            r#"<CloseButton aria-label="Dismiss alert" onPress={() => setOpen(false)} />"#,
            move || {
                view().child(dynamic(move || {
                    if banner_open.get() {
                        view()
                            .flex_row()
                            .items_center()
                            .gap_4()
                            .px_4()
                            .py_3()
                            .rounded(px(14.0))
                            .bg(move || active_theme().surface_secondary)
                            .border(px(1.0))
                            .border_color(move || active_theme().border)
                            .child(
                                text("New HeroUI v3.2.9 tokens are ready.")
                                    .text_size(px(13.0))
                                    .text_color(move || active_theme().foreground),
                            )
                            .child(
                                hero::close_button()
                                    .label("Dismiss notice")
                                    .on_press(move || banner_open.set(false)),
                            )
                            .into_element()
                    } else {
                        hero::button("Restore Notice")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_press(move || banner_open.set(true))
                            .into_element()
                    }
                }))
            },
        ))
        .child(preview_section(
            "Disabled",
            r#"hero::close_button().disabled(true)"#,
            r#"<CloseButton isDisabled />"#,
            || hero::close_button().disabled(true),
        ))
}

pub fn toggle_button() -> impl IntoElement {
    let basic = signal(false);
    let bold = signal(true);
    let italic = signal(false);
    let star = signal(true);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Default",
            r#"hero::toggle_button("Pin")
    .selected(move || basic.get())
    .on_change(move |ToggleButtonEvent::Change { selected }| basic.set(*selected))"#,
            r#"<ToggleButton>Pin</ToggleButton>"#,
            move || {
                hero::toggle_button(move || if basic.get() { "Pinned" } else { "Pin" })
                    .selected(move || basic.get())
                    .on_change(move |ev: &ToggleButtonEvent| {
                        let ToggleButtonEvent::Change { selected } = ev;
                        basic.set(*selected);
                    })
            },
        ))
        .child(preview_section(
            "Sizes",
            r#"hero::toggle_button("Small").size(HeroSize::Sm)
hero::toggle_button("Medium").size(HeroSize::Md)
hero::toggle_button("Large").size(HeroSize::Lg)"#,
            r#"<ToggleButton size="sm">Small</ToggleButton>
<ToggleButton size="md">Medium</ToggleButton>
<ToggleButton size="lg">Large</ToggleButton>"#,
            || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(hero::toggle_button("Small").size(HeroSize::Sm))
                    .child(
                        hero::toggle_button("Medium")
                            .size(HeroSize::Md)
                            .selected(true),
                    )
                    .child(hero::toggle_button("Large").size(HeroSize::Lg))
            },
        ))
        .child(preview_section(
            "Icon Only",
            r#"hero::toggle_button(move || if star.get() { "★" } else { "☆" })
    .icon_only(true)
    .selected(move || star.get())"#,
            r#"<ToggleButton isIconOnly aria-label="Favorite"><Star /></ToggleButton>"#,
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(
                        hero::toggle_button(move || if star.get() { "★" } else { "☆" })
                            .icon_only(true)
                            .selected(move || star.get())
                            .on_change(move |ev: &ToggleButtonEvent| {
                                let ToggleButtonEvent::Change { selected } = ev;
                                star.set(*selected);
                            }),
                    )
                    .child(
                        hero::toggle_button("I")
                            .icon_only(true)
                            .selected(move || italic.get())
                            .on_change(move |ev: &ToggleButtonEvent| {
                                let ToggleButtonEvent::Change { selected } = ev;
                                italic.set(*selected);
                            }),
                    )
            },
        ))
        .child(preview_section(
            "Disabled",
            r#"hero::toggle_button("Disabled").disabled(true)
hero::toggle_button("Selected").selected(true).disabled(true)"#,
            r#"<ToggleButton isDisabled>Disabled</ToggleButton>
<ToggleButton isSelected isDisabled>Selected</ToggleButton>"#,
            || {
                view()
                    .flex_row()
                    .gap_3()
                    .child(hero::toggle_button("Disabled").disabled(true))
                    .child(
                        hero::toggle_button("Selected")
                            .selected(true)
                            .disabled(true),
                    )
            },
        ))
        .child(preview_section(
            "Controlled Toggle",
            r#"hero::toggle_button("Bold")
    .selected(move || bold.get())
    .on_change(move |ToggleButtonEvent::Change { selected }| bold.set(*selected))"#,
            r#"<ToggleButton isSelected={bold} onChange={setBold}>Bold</ToggleButton>"#,
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(
                        hero::toggle_button("Bold")
                            .selected(move || bold.get())
                            .on_change(move |ev: &ToggleButtonEvent| {
                                let ToggleButtonEvent::Change { selected } = ev;
                                bold.set(*selected);
                            }),
                    )
                    .child(
                        hero::button("Flip")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_press(move || bold.update(|b| *b = !*b)),
                    )
                    .child(
                        text(move || if bold.get() { "Selected" } else { "Unselected" })
                            .text_size(px(13.0))
                            .text_color(move || active_theme().muted),
                    )
            },
        ))
}

pub fn toggle_button_group() -> impl IntoElement {
    let align = signal(0_usize);
    let multi = signal(0b01_u8);
    let vert = signal(0_usize);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Segmented Selection",
            r#"hero::toggle_button_group()
    .child(hero::toggle_button("Left").selected(move || align.get() == 0).on_change(...))
    .child(hero::toggle_button("Center").selected(move || align.get() == 1).on_change(...))
    .child(hero::toggle_button("Right").selected(move || align.get() == 2).on_change(...))"#,
            r#"<ToggleButtonGroup>
  <ToggleButton id="left">Left</ToggleButton>
  <ToggleButton id="center">Center</ToggleButton>
  <ToggleButton id="right">Right</ToggleButton>
</ToggleButtonGroup>"#,
            move || {
                hero::toggle_button_group()
                    .child(
                        hero::toggle_button("Left")
                            .selected(move || align.get() == 0)
                            .on_change(move |_: &ToggleButtonEvent| align.set(0)),
                    )
                    .child(
                        hero::toggle_button("Center")
                            .selected(move || align.get() == 1)
                            .on_change(move |_: &ToggleButtonEvent| align.set(1)),
                    )
                    .child(
                        hero::toggle_button("Right")
                            .selected(move || align.get() == 2)
                            .on_change(move |_: &ToggleButtonEvent| align.set(2)),
                    )
            },
        ))
        .child(preview_section(
            "Sizes",
            r#"hero::toggle_button_group().child(hero::toggle_button("Day").size(HeroSize::Sm))..."#,
            r#"<ToggleButtonGroup size="sm">...</ToggleButtonGroup>
<ToggleButtonGroup size="lg">...</ToggleButtonGroup>"#,
            || {
                view()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .child(
                        hero::toggle_button_group()
                            .child(hero::toggle_button("Day").size(HeroSize::Sm).selected(true))
                            .child(hero::toggle_button("Week").size(HeroSize::Sm))
                            .child(hero::toggle_button("Month").size(HeroSize::Sm)),
                    )
                    .child(
                        hero::toggle_button_group()
                            .child(hero::toggle_button("Day").size(HeroSize::Lg).selected(true))
                            .child(hero::toggle_button("Week").size(HeroSize::Lg))
                            .child(hero::toggle_button("Month").size(HeroSize::Lg)),
                    )
            },
        ))
        .child(preview_section(
            "Orientation",
            r#"hero::toggle_button_group().vertical(true).child(...)"#,
            r#"<ToggleButtonGroup orientation="vertical">
  <ToggleButton id="list">List</ToggleButton>
  <ToggleButton id="grid">Grid</ToggleButton>
  <ToggleButton id="board">Board</ToggleButton>
</ToggleButtonGroup>"#,
            move || {
                hero::toggle_button_group()
                    .vertical(true)
                    .child(
                        hero::toggle_button("List")
                            .selected(move || vert.get() == 0)
                            .on_change(move |_: &ToggleButtonEvent| vert.set(0)),
                    )
                    .child(
                        hero::toggle_button("Grid")
                            .selected(move || vert.get() == 1)
                            .on_change(move |_: &ToggleButtonEvent| vert.set(1)),
                    )
                    .child(
                        hero::toggle_button("Board")
                            .selected(move || vert.get() == 2)
                            .on_change(move |_: &ToggleButtonEvent| vert.set(2)),
                    )
            },
        ))
        .child(preview_section(
            "Selection Mode",
            r#"// Detached multiple-selection group (bitmask state)
hero::toggle_button_group().detached(true).child(...)"#,
            r#"<ToggleButtonGroup selectionMode="multiple" defaultSelectedKeys={["bold"]}>
  <ToggleButton id="bold">B</ToggleButton>
  <ToggleButton id="italic">I</ToggleButton>
  <ToggleButton id="underline">U</ToggleButton>
</ToggleButtonGroup>"#,
            move || {
                hero::toggle_button_group()
                    .detached(true)
                    .child(
                        hero::toggle_button("Bold")
                            .selected(move || multi.get() & 1 != 0)
                            .on_change(move |_: &ToggleButtonEvent| multi.update(|m| *m ^= 1)),
                    )
                    .child(
                        hero::toggle_button("Italic")
                            .selected(move || multi.get() & 2 != 0)
                            .on_change(move |_: &ToggleButtonEvent| multi.update(|m| *m ^= 2)),
                    )
                    .child(
                        hero::toggle_button("Underline")
                            .selected(move || multi.get() & 4 != 0)
                            .on_change(move |_: &ToggleButtonEvent| multi.update(|m| *m ^= 4)),
                    )
            },
        ))
        .child(preview_section(
            "Disabled",
            r#"hero::toggle_button_group()
    .child(hero::toggle_button("Read").selected(true).disabled(true))
    .child(hero::toggle_button("Write").disabled(true))"#,
            r#"<ToggleButtonGroup isDisabled>
  <ToggleButton id="read">Read</ToggleButton>
  <ToggleButton id="write">Write</ToggleButton>
</ToggleButtonGroup>"#,
            || {
                hero::toggle_button_group()
                    .child(hero::toggle_button("Read").selected(true).disabled(true))
                    .child(hero::toggle_button("Write").disabled(true))
            },
        ))
}
