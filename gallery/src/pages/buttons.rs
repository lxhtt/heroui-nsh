//! Buttons category demos: Button, ButtonGroup, CloseButton, ToggleButton, ToggleButtonGroup.

use hero::{ButtonSize, ButtonVariant, ToggleButtonEvent, active_theme};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::preview_section;

pub fn button() -> impl IntoElement {
    let clicks = signal(0_u32);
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
            "Sizes & States",
            r#"hero::button("Small").size(ButtonSize::Sm)
hero::button("Medium").size(ButtonSize::Md)
hero::button("Large").size(ButtonSize::Lg)
hero::button("Disabled").disabled(true)
hero::button("Pending").pending(true)"#,
            r#"<Button label="Small" size="sm" />
<Button label="Medium" size="md" />
<Button label="Large" size="lg" />
<Button label="Disabled" disabled />
<Button label="Pending" pending />"#,
            || {
                view()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(hero::button("Small").size(ButtonSize::Sm))
                    .child(hero::button("Medium").size(ButtonSize::Md))
                    .child(hero::button("Large").size(ButtonSize::Lg))
                    .child(hero::button("Disabled").disabled(true))
                    .child(hero::button("Pending").pending(true))
            },
        ))
        .child(preview_section(
            "Full Width",
            r#"hero::button("Continue").full_width(true)"#,
            r#"<Button label="Continue" fullWidth />"#,
            || hero::button("Continue").full_width(true),
        ))
}

pub fn button_group() -> impl IntoElement {
    view().flex_col().gap_6().child(preview_section(
        "Horizontal Group",
        r#"hero::button_group()
    .child(hero::button("Left").variant(ButtonVariant::Secondary))
    .child(hero::button("Center").variant(ButtonVariant::Secondary))
    .child(hero::button("Right").variant(ButtonVariant::Secondary))"#,
        r#"<ButtonGroup>
  <Button label="Left" variant="secondary" />
  <Button label="Center" variant="secondary" />
  <Button label="Right" variant="secondary" />
</ButtonGroup>"#,
        || {
            hero::button_group()
                .child(hero::button("Left").variant(ButtonVariant::Secondary))
                .child(hero::button("Center").variant(ButtonVariant::Secondary))
                .child(hero::button("Right").variant(ButtonVariant::Secondary))
        },
    ))
}

pub fn close_button() -> impl IntoElement {
    let dismissed = signal(0_u32);
    preview_section(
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
    )
}

pub fn toggle_button() -> impl IntoElement {
    let bold = signal(true);
    preview_section(
        "Controlled Toggle",
        r#"hero::toggle_button("Bold")
    .selected(move || bold.get())
    .on_change(move |ToggleButtonEvent::Change { selected }| bold.set(*selected))"#,
        r#"<ToggleButton label="Bold" selected={bold()} onChange={(e) => bold.set(e.selected)} />"#,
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
                .child(hero::toggle_button("Disabled").disabled(true))
                .child(
                    text(move || if bold.get() { "Selected" } else { "Unselected" })
                        .text_size(px(13.0))
                        .text_color(move || active_theme().muted),
                )
        },
    )
}

pub fn toggle_button_group() -> impl IntoElement {
    let align = signal(0_usize);
    preview_section(
        "Segmented Selection",
        r#"hero::toggle_button_group()
    .child(hero::toggle_button("Left").selected(move || align.get() == 0).on_change(...))
    .child(hero::toggle_button("Center").selected(move || align.get() == 1).on_change(...))
    .child(hero::toggle_button("Right").selected(move || align.get() == 2).on_change(...))"#,
        r#"<ToggleButtonGroup>
  <ToggleButton label="Left" selected={align() === "left"} />
  <ToggleButton label="Center" selected={align() === "center"} />
  <ToggleButton label="Right" selected={align() === "right"} />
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
    )
}
