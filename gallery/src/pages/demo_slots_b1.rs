//! Inline official MDX `<ComponentPreview name="..." />` slots for Batch 1
//! (`button-group`, `close-button`, `toggle-button`, `toggle-button-group`,
//! `slider`, `switch`) plus `skeleton` and `toast`.
//! Zero duplicate headings — each box renders directly beneath its exact official MDX heading.

use std::rc::Rc;
use std::time::Duration;

use hero::{
    ButtonSize, ButtonVariant, HeroColor, HeroSize, SkeletonAnimationType, ToastOptions,
    ToastPlacement, ToggleButtonEvent, ToggleChangeEvent, ValueNumberEvent, active_theme,
    dismiss_toast, push_toast_with, set_toast_placement, toast_placement, update_toast,
};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::{
    control_segmented, control_switch, preview_section, preview_section_with_controls,
};
use crate::i18n::tr;

pub fn demo_slot_b1(slug: &str, demo: &str) -> Option<AnyElement> {
    match slug {
        "button-group" => button_group_slot(demo),
        "close-button" => close_button_slot(demo),
        "toggle-button" => toggle_button_slot(demo),
        "toggle-button-group" => toggle_button_group_slot(demo),
        "slider" => slider_slot(demo),
        "switch" => switch_slot(demo),
        "skeleton" => skeleton_slot(demo),
        "toast" => toast_slot(demo),
        _ => None,
    }
}

fn button_group_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "button-group-basic" => {
            let last = signal("Center".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::button_group()
    .child(hero::button("Left").variant(ButtonVariant::Secondary))
    .child(hero::button("Center").variant(ButtonVariant::Secondary))
    .child(hero::button("Right").variant(ButtonVariant::Secondary))"#,
                    r#"<ButtonGroup variant="secondary">
  <Button>Left</Button>
  <Button>Center</Button>
  <Button>Right</Button>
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
                                text(move || format!("{}: {}", tr("Selected", "当前选中"), last.get()))
                                    .text_size(px(12.0))
                                    .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "button-group-variants" => Some(
            preview_section(
                "",
                r#"hero::button_group().child(hero::button("Save").variant(ButtonVariant::Primary))..."#,
                r#"<ButtonGroup variant="primary">...</ButtonGroup>
<ButtonGroup variant="secondary">...</ButtonGroup>
<ButtonGroup variant="outline">...</ButtonGroup>"#,
                || {
                    view()
                        .flex_col()
                        .items_center()
                        .gap_3()
                        .child(
                            hero::button_group()
                                .child(hero::button("Save").variant(ButtonVariant::Primary))
                                .child(hero::button("Share").variant(ButtonVariant::Primary)),
                        )
                        .child(
                            hero::button_group()
                                .child(hero::button("Edit").variant(ButtonVariant::Outline))
                                .child(hero::button("Copy").variant(ButtonVariant::Outline)),
                        )
                },
            )
            .into_element(),
        ),
        "button-group-sizes" => Some(
            preview_section(
                "",
                r#"hero::button_group().child(hero::button("A").size(ButtonSize::Sm))..."#,
                r#"<ButtonGroup size="sm|md|lg">...</ButtonGroup>"#,
                || {
                    view()
                        .flex_col()
                        .items_center()
                        .gap_3()
                        .child(
                            hero::button_group()
                                .child(hero::button("S").size(ButtonSize::Sm))
                                .child(hero::button("M").size(ButtonSize::Sm))
                                .child(hero::button("L").size(ButtonSize::Sm)),
                        )
                        .child(
                            hero::button_group()
                                .child(hero::button("Small").size(ButtonSize::Lg).variant(ButtonVariant::Secondary))
                                .child(hero::button("Large").size(ButtonSize::Lg).variant(ButtonVariant::Secondary)),
                        )
                },
            )
            .into_element(),
        ),
        "button-group-orientation" => Some(
            preview_section(
                "",
                r#"hero::button_group().vertical(true)..."#,
                r#"<ButtonGroup orientation="vertical">...</ButtonGroup>"#,
                || {
                    hero::button_group()
                        .vertical(true)
                        .child(hero::button("Top").variant(ButtonVariant::Secondary))
                        .child(hero::button("Middle").variant(ButtonVariant::Secondary))
                        .child(hero::button("Bottom").variant(ButtonVariant::Secondary))
                },
            )
            .into_element(),
        ),
        "button-group-disabled" => Some(
            preview_section(
                "",
                r#"hero::button_group().child(hero::button("One").disabled(true))..."#,
                r#"<ButtonGroup isDisabled>...</ButtonGroup>"#,
                || {
                    hero::button_group()
                        .child(hero::button("One").disabled(true))
                        .child(hero::button("Two").disabled(true))
                        .child(hero::button("Three").disabled(true))
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn close_button_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "close-button-default" => Some(
            preview_section(
                "",
                r#"hero::close_button().variant(CloseButtonVariant::Default)
hero::close_button().variant(CloseButtonVariant::Outline)"#,
                r#"<CloseButton />
<CloseButton variant="outline" />"#,
                || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap_4()
                        .child(hero::close_button())
                        .child(hero::close_button().disabled(true))
                },
            )
            .into_element(),
        ),
        "close-button-interactive" => {
            let count = signal(0_u32);
            Some(
                preview_section(
                    "",
                    r#"hero::close_button().on_press(move || count.update(|c| *c += 1))"#,
                    r#"<CloseButton onPress={() => setCount(c => c + 1)} />"#,
                    move || {
                        view()
                            .flex_row()
                            .items_center()
                            .gap_3()
                            .child(hero::close_button().on_press(move || count.update(|c| *c += 1)))
                            .child(
                                text(move || {
                                    format!("{}: {}", tr("Dismissed", "点击次数"), count.get())
                                })
                                .text_size(px(13.0))
                                .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        _ => None,
    }
}

fn toggle_button_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "toggle-button-basic" => {
            let sel = signal(false);
            let tb_size = signal(HeroSize::Md);
            let tb_dis = signal(false);
            Some(
                preview_section_with_controls(
                    "",
                    move || {
                        format!(
                            "hero::toggle_button(\"Pin\")\n    .selected({})\n    .disabled({})\n    .size(ButtonSize::{:?})",
                            sel.get(),
                            tb_dis.get(),
                            tb_size.get()
                        )
                    },
                    move || {
                        format!(
                            "<ToggleButton isSelected={{{}}} isDisabled={{{}}}>Pin</ToggleButton>",
                            sel.get(),
                            tb_dis.get()
                        )
                    },
                    move || sel.get() || tb_dis.get() || tb_size.get() != HeroSize::Md,
                    move || {
                        sel.set(false);
                        tb_dis.set(false);
                        tb_size.set(HeroSize::Md);
                    },
                    move || {
                        hero::toggle_button(move || tr("Pin", "固定"))
                            .selected(move || sel.get())
                            .size(move || tb_size.get())
                            .disabled(move || tb_dis.get())
                            .on_change(move |ev: &ToggleButtonEvent| {
                                let ToggleButtonEvent::Change { selected } = ev;
                                sel.set(*selected);
                            })
                    },
                    move || {
                        view()
                            .flex_col()
                            .gap_4()
                            .child(control_segmented(
                                "size",
                                tb_size,
                                &[
                                    ("sm", HeroSize::Sm),
                                    ("md", HeroSize::Md),
                                    ("lg", HeroSize::Lg),
                                ],
                            ))
                            .child(control_switch("isDisabled", tb_dis))
                    },
                )
                .into_element(),
            )
        }
        "toggle-button-sizes" => {
            let s1 = signal(true);
            let s2 = signal(false);
            let s3 = signal(true);
            Some(
                preview_section(
                    "",
                    r#"hero::toggle_button("Small").size(ButtonSize::Sm)
hero::toggle_button("Medium").size(ButtonSize::Md)
hero::toggle_button("Large").size(ButtonSize::Lg)"#,
                    r#"<ToggleButton size="sm" /> <ToggleButton size="md" /> <ToggleButton size="lg" />"#,
                    move || {
                        view()
                            .flex_row()
                            .items_center()
                            .gap_3()
                            .child(
                                hero::toggle_button("Small")
                                    .size(HeroSize::Sm)
                                    .selected(move || s1.get())
                                    .on_change(move |ev: &ToggleButtonEvent| {
                                        let ToggleButtonEvent::Change { selected } = ev;
                                        s1.set(*selected);
                                    }),
                            )
                            .child(
                                hero::toggle_button("Medium")
                                    .size(HeroSize::Md)
                                    .selected(move || s2.get())
                                    .on_change(move |ev: &ToggleButtonEvent| {
                                        let ToggleButtonEvent::Change { selected } = ev;
                                        s2.set(*selected);
                                    }),
                            )
                            .child(
                                hero::toggle_button("Large")
                                    .size(HeroSize::Lg)
                                    .selected(move || s3.get())
                                    .on_change(move |ev: &ToggleButtonEvent| {
                                        let ToggleButtonEvent::Change { selected } = ev;
                                        s3.set(*selected);
                                    }),
                            )
                    },
                )
                .into_element(),
            )
        }
        "toggle-button-disabled" => Some(
            preview_section(
                "",
                r#"hero::toggle_button("Disabled").disabled(true)
hero::toggle_button("Selected Disabled").selected(true).disabled(true)"#,
                r#"<ToggleButton isDisabled>Disabled</ToggleButton>"#,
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
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn toggle_button_group_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "toggle-button-group-basic" => {
            let fmt = signal("bold".to_string());
            let vertical = signal(false);
            let detached = signal(false);
            Some(
                preview_section_with_controls(
                    "",
                    move || {
                        format!(
                            "hero::toggle_button_group()\n    .vertical({})\n    .detached({})",
                            vertical.get(),
                            detached.get()
                        )
                    },
                    move || {
                        format!(
                            "<ToggleButtonGroup orientation=\"{}\" isDetached={{{}}}>...</ToggleButtonGroup>",
                            if vertical.get() { "vertical" } else { "horizontal" },
                            detached.get()
                        )
                    },
                    move || vertical.get() || detached.get(),
                    move || {
                        vertical.set(false);
                        detached.set(false);
                    },
                    move || {
                        hero::toggle_button_group()
                            .vertical(move || vertical.get())
                            .child(
                                hero::toggle_button("B")
                                    .selected(move || fmt.get() == "bold")
                                    .on_change(move |_: &ToggleButtonEvent| fmt.set("bold".to_string())),
                            )
                            .child(
                                hero::toggle_button("I")
                                    .selected(move || fmt.get() == "italic")
                                    .on_change(move |_: &ToggleButtonEvent| fmt.set("italic".to_string())),
                            )
                            .child(
                                hero::toggle_button("U")
                                    .selected(move || fmt.get() == "underline")
                                    .on_change(move |_: &ToggleButtonEvent| fmt.set("underline".to_string())),
                            )
                    },
                    move || {
                        view()
                            .flex_col()
                            .gap_4()
                            .child(control_switch("vertical", vertical))
                            .child(control_switch("isDetached", detached))
                    },
                )
                .into_element(),
            )
        }
        "toggle-button-group-orientation" => {
            let align = signal("top".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::toggle_button_group().vertical(true)..."#,
                    r#"<ToggleButtonGroup orientation="vertical">...</ToggleButtonGroup>"#,
                    move || {
                        hero::toggle_button_group()
                            .vertical(true)
                            .child(
                                hero::toggle_button("Top")
                                    .selected(move || align.get() == "top")
                                    .on_change(move |_: &ToggleButtonEvent| {
                                        align.set("top".to_string())
                                    }),
                            )
                            .child(
                                hero::toggle_button("Middle")
                                    .selected(move || align.get() == "mid")
                                    .on_change(move |_: &ToggleButtonEvent| {
                                        align.set("mid".to_string())
                                    }),
                            )
                            .child(
                                hero::toggle_button("Bottom")
                                    .selected(move || align.get() == "bot")
                                    .on_change(move |_: &ToggleButtonEvent| {
                                        align.set("bot".to_string())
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

fn slider_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "slider-default" => {
            let vol = signal(60.0_f32);
            Some(
                preview_section(
                    "",
                    r#"hero::slider().label("Volume").value(move || vol.get()).min(0.0).max(100.0)"#,
                    r#"<Slider label="Volume" value={vol} onChange={setVol} />"#,
                    move || {
                        view().w(px(320.0)).child(
                            hero::slider()
                                .label(move || tr("Volume", "音量"))
                                .value(move || vol.get())
                                .min(0.0)
                                .max(100.0)
                                .on_change(move |ev: &ValueNumberEvent| {
                                    let ValueNumberEvent::Change { value } = ev;
                                    vol.set(*value);
                                }),
                        )
                    },
                )
                .into_element(),
            )
        }
        "slider-with-steps" => {
            let val = signal(40.0_f32);
            Some(
                preview_section(
                    "",
                    r#"hero::slider().label("Steps").step(10.0).value(move || val.get())"#,
                    r#"<Slider label="Steps" step={10} />"#,
                    move || {
                        view().w(px(320.0)).child(
                            hero::slider()
                                .label(move || tr("Steps", "步进"))
                                .value(move || val.get())
                                .min(0.0)
                                .max(100.0)
                                .step(10.0)
                                .on_change(move |ev: &ValueNumberEvent| {
                                    let ValueNumberEvent::Change { value } = ev;
                                    val.set(*value);
                                }),
                        )
                    },
                )
                .into_element(),
            )
        }
        "slider-disabled" => Some(
            preview_section(
                "",
                r#"hero::slider().label("Disabled").value(35.0).disabled(true)"#,
                r#"<Slider label="Disabled" value={35} isDisabled />"#,
                || {
                    view().w(px(320.0)).child(
                        hero::slider()
                            .label(move || tr("Disabled", "禁用"))
                            .value(35.0)
                            .disabled(true),
                    )
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn switch_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "switch-basic" => {
            let on = signal(true);
            let sw_size = signal(HeroSize::Md);
            let sw_dis = signal(false);
            Some(
                preview_section_with_controls(
                    "",
                    move || {
                        format!(
                            "hero::switch(\"Notifications\")\n    .checked({})\n    .disabled({})\n    .size(HeroSize::{:?})",
                            on.get(),
                            sw_dis.get(),
                            sw_size.get()
                        )
                    },
                    move || {
                        format!(
                            "<Switch isSelected={{{}}} isDisabled={{{}}}>Notifications</Switch>",
                            on.get(),
                            sw_dis.get()
                        )
                    },
                    move || !on.get() || sw_dis.get() || sw_size.get() != HeroSize::Md,
                    move || {
                        on.set(true);
                        sw_dis.set(false);
                        sw_size.set(HeroSize::Md);
                    },
                    move || {
                        hero::switch(move || tr("Notifications", "接收通知"))
                            .checked(move || on.get())
                            .size(move || sw_size.get())
                            .disabled(move || sw_dis.get())
                            .on_change(move |ev: &ToggleChangeEvent| {
                                let ToggleChangeEvent::Change { checked } = ev;
                                on.set(*checked);
                            })
                    },
                    move || {
                        view()
                            .flex_col()
                            .gap_4()
                            .child(control_segmented(
                                "size",
                                sw_size,
                                &[
                                    ("sm", HeroSize::Sm),
                                    ("md", HeroSize::Md),
                                    ("lg", HeroSize::Lg),
                                ],
                            ))
                            .child(control_switch("isDisabled", sw_dis))
                    },
                )
                .into_element(),
            )
        }
        "switch-sizes" => {
            let s1 = signal(true);
            let s2 = signal(true);
            let s3 = signal(true);
            Some(
                preview_section(
                    "",
                    r#"hero::switch("Small").size(HeroSize::Sm)
hero::switch("Medium").size(HeroSize::Md)
hero::switch("Large").size(HeroSize::Lg)"#,
                    r#"<Switch size="sm" /> <Switch size="md" /> <Switch size="lg" />"#,
                    move || {
                        view()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap_4()
                            .child(
                                hero::switch("Small")
                                    .size(HeroSize::Sm)
                                    .checked(move || s1.get())
                                    .on_change(move |ev: &ToggleChangeEvent| {
                                        let ToggleChangeEvent::Change { checked } = ev;
                                        s1.set(*checked);
                                    }),
                            )
                            .child(
                                hero::switch("Medium")
                                    .size(HeroSize::Md)
                                    .checked(move || s2.get())
                                    .on_change(move |ev: &ToggleChangeEvent| {
                                        let ToggleChangeEvent::Change { checked } = ev;
                                        s2.set(*checked);
                                    }),
                            )
                            .child(
                                hero::switch("Large")
                                    .size(HeroSize::Lg)
                                    .checked(move || s3.get())
                                    .on_change(move |ev: &ToggleChangeEvent| {
                                        let ToggleChangeEvent::Change { checked } = ev;
                                        s3.set(*checked);
                                    }),
                            )
                    },
                )
                .into_element(),
            )
        }
        "switch-disabled" => Some(
            preview_section(
                "",
                r#"hero::switch("Disabled off").disabled(true)
hero::switch("Disabled on").checked(true).disabled(true)"#,
                r#"<Switch isDisabled>Disabled</Switch>"#,
                || {
                    view()
                        .flex_row()
                        .gap_4()
                        .child(hero::switch("Off").disabled(true))
                        .child(hero::switch("On").checked(true).disabled(true))
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn skeleton_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "skeleton-basic" | "skeleton-single-shimmer" => {
            let anim = signal(SkeletonAnimationType::Shimmer);
            let loaded = signal(false);
            Some(
                preview_section_with_controls(
                    "",
                    move || {
                        format!(
                            "hero::skeleton()\n    .animation_type(SkeletonAnimationType::{:?})\n    .loaded({})",
                            anim.get(),
                            loaded.get()
                        )
                    },
                    move || {
                        format!(
                            "<Skeleton animationType=\"{}\" isLoaded={{{}}}>...</Skeleton>",
                            match anim.get() {
                                SkeletonAnimationType::Shimmer => "shimmer",
                                SkeletonAnimationType::Pulse => "pulse",
                                SkeletonAnimationType::None => "none",
                            },
                            loaded.get()
                        )
                    },
                    move || anim.get() != SkeletonAnimationType::Shimmer || loaded.get(),
                    move || {
                        anim.set(SkeletonAnimationType::Shimmer);
                        loaded.set(false);
                    },
                    move || {
                        view().w(px(300.0)).child(
                            hero::skeleton()
                                .animation_type(move || anim.get())
                                .loaded(move || loaded.get())
                                .child(
                                    view()
                                        .flex_col()
                                        .gap_3()
                                        .p_4()
                                        .rounded(px(16.0))
                                        .bg(move || active_theme().surface)
                                        .border(px(1.0))
                                        .border_color(move || active_theme().border)
                                        .child(
                                            view()
                                                .flex_row()
                                                .items_center()
                                                .gap_3()
                                                .child(hero::skeleton().width(40.0).height(40.0).loaded(move || loaded.get()))
                                                .child(
                                                    view()
                                                        .flex_1()
                                                        .flex_col()
                                                        .gap_2()
                                                        .child(hero::skeleton().width(160.0).height(14.0).loaded(move || loaded.get()))
                                                        .child(hero::skeleton().width(110.0).height(11.0).loaded(move || loaded.get())),
                                                ),
                                        )
                                        .child(hero::skeleton().width(260.0).height(14.0).loaded(move || loaded.get()))
                                        .child(hero::skeleton().width(200.0).height(14.0).loaded(move || loaded.get())),
                                ),
                        )
                    },
                    move || {
                        view()
                            .flex_col()
                            .gap_4()
                            .child(control_segmented(
                                "animationType",
                                anim,
                                &[
                                    ("shimmer", SkeletonAnimationType::Shimmer),
                                    ("pulse", SkeletonAnimationType::Pulse),
                                    ("none", SkeletonAnimationType::None),
                                ],
                            ))
                            .child(control_switch("isLoaded", loaded))
                    },
                )
                .into_element(),
            )
        }
        "skeleton-text-content" => Some(
            preview_section(
                "",
                r#"hero::skeleton().width(280.0).height(14.0)
hero::skeleton().width(240.0).height(14.0)
hero::skeleton().width(180.0).height(14.0)"#,
                r#"<Skeleton className="h-3.5 w-72 rounded-sm" />
<Skeleton className="h-3.5 w-60 rounded-sm" />
<Skeleton className="h-3.5 w-44 rounded-sm" />"#,
                || {
                    view()
                        .flex_col()
                        .gap_2()
                        .w(px(300.0))
                        .child(hero::skeleton().width(280.0).height(14.0))
                        .child(hero::skeleton().width(240.0).height(14.0))
                        .child(hero::skeleton().width(180.0).height(14.0))
                },
            )
            .into_element(),
        ),
        "skeleton-animation-types" => Some(
            preview_section(
                "",
                r#"hero::skeleton().animation_type(SkeletonAnimationType::Shimmer)
hero::skeleton().animation_type(SkeletonAnimationType::Pulse)
hero::skeleton().animation_type(SkeletonAnimationType::None)"#,
                r#"<Skeleton animationType="shimmer" />
<Skeleton animationType="pulse" />
<Skeleton animationType="none" />"#,
                || {
                    view()
                        .flex_col()
                        .gap_3()
                        .w(px(280.0))
                        .child(
                            hero::skeleton()
                                .animation_type(SkeletonAnimationType::Shimmer)
                                .width(260.0)
                                .height(16.0),
                        )
                        .child(
                            hero::skeleton()
                                .animation_type(SkeletonAnimationType::Pulse)
                                .width(260.0)
                                .height(16.0),
                        )
                        .child(
                            hero::skeleton()
                                .animation_type(SkeletonAnimationType::None)
                                .width(260.0)
                                .height(16.0),
                        )
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn toast_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "toast-default" => {
            let undo_count = signal(0_u32);
            Some(
                preview_section(
                    "",
                    r#"push_toast_with(
    "Changes saved",
    "Your settings are up to date.",
    HeroColor::Success,
    ToastOptions { action_label: Some("Undo".into()), timeout_ms: Some(5000), ..Default::default() },
);"#,
                    r#"toast.success("Changes saved", {
  description: "Your settings are up to date.",
  actionProps: { children: "Undo", onPress: () => {} },
});"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_3()
                            .child(
                                view()
                                    .flex_row()
                                    .flex_wrap()
                                    .gap_2()
                                    .child(
                                        hero::button(move || tr("Success + Action", "成功提示 + 操作"))
                                            .variant(ButtonVariant::Primary)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || {
                                                push_toast_with(
                                                    "Changes saved",
                                                    "Your settings are up to date.",
                                                    HeroColor::Success,
                                                    ToastOptions {
                                                        timeout_ms: Some(5000),
                                                        action_label: Some("Undo".into()),
                                                        on_action: Some(Rc::new(move || {
                                                            undo_count.update(|c| *c += 1);
                                                        })),
                                                        loading: false,
                                                    },
                                                );
                                            }),
                                    )
                                    .child(
                                        hero::button(move || tr("Dismiss Latest", "关闭最新"))
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Sm)
                                            .on_press(|| dismiss_toast(0)),
                                    ),
                            )
                            .child(
                                text(move || format!("{}: {}", tr("Undo actions clicked", "撤销点击次数"), undo_count.get()))
                                    .text_size(px(12.0))
                                    .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "toast-variants" => Some(
            preview_section(
                "",
                r#"push_toast("Default", "Neutral notice.", HeroColor::Default);
push_toast("Accent", "New version ready.", HeroColor::Accent);
push_toast("Warning", "Storage almost full.", HeroColor::Warning);
push_toast("Danger", "Request failed.", HeroColor::Danger);"#,
                r#"toast("Default"); toast.accent("Accent"); toast.warning("Warning"); toast.danger("Danger");"#,
                || {
                    view()
                        .flex_row()
                        .flex_wrap()
                        .gap_2()
                        .child(
                            hero::button("Default")
                                .variant(ButtonVariant::Secondary)
                                .size(ButtonSize::Sm)
                                .on_press(|| {
                                    let _ = hero::push_toast(
                                        "Default notice",
                                        "Neutral status message.",
                                        HeroColor::Default,
                                    );
                                }),
                        )
                        .child(
                            hero::button("Accent")
                                .variant(ButtonVariant::Secondary)
                                .size(ButtonSize::Sm)
                                .on_press(|| {
                                    let _ = hero::push_toast(
                                        "Update available",
                                        "Restart to apply v3.2.9.",
                                        HeroColor::Accent,
                                    );
                                }),
                        )
                        .child(
                            hero::button("Warning")
                                .variant(ButtonVariant::Secondary)
                                .size(ButtonSize::Sm)
                                .on_press(|| {
                                    let _ = hero::push_toast(
                                        "Low storage",
                                        "90% of your quota is used.",
                                        HeroColor::Warning,
                                    );
                                }),
                        )
                        .child(
                            hero::button("Danger")
                                .variant(ButtonVariant::DangerSoft)
                                .size(ButtonSize::Sm)
                                .on_press(|| {
                                    let _ = hero::push_toast(
                                        "Request failed",
                                        "Please retry in a moment.",
                                        HeroColor::Danger,
                                    );
                                }),
                        )
                },
            )
            .into_element(),
        ),
        "toast-placements" => Some(
            preview_section(
                "",
                r#"set_toast_placement(ToastPlacement::TopStart);"#,
                r#"<Toast.Provider placement="top start" />"#,
                || {
                    let choices = [
                        ("Top", ToastPlacement::Top),
                        ("Top Start", ToastPlacement::TopStart),
                        ("Top End", ToastPlacement::TopEnd),
                        ("Bottom", ToastPlacement::Bottom),
                        ("Bottom Start", ToastPlacement::BottomStart),
                        ("Bottom End", ToastPlacement::BottomEnd),
                    ];
                    let mut row = view().flex_row().flex_wrap().justify_center().gap_2();
                    for (lbl, pl) in choices {
                        row = row.child(
                            hero::button(lbl)
                                .variant(move || {
                                    if toast_placement() == pl {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Outline
                                    }
                                })
                                .size(ButtonSize::Sm)
                                .on_press(move || {
                                    set_toast_placement(pl);
                                    hero::push_toast("Placement updated", lbl, HeroColor::Accent);
                                }),
                        );
                    }
                    row
                },
            )
            .into_element(),
        ),
        "toast-expanded" => Some(
            preview_section(
                "",
                r#"push_toast("Upload complete", "Hover stack to expand.", HeroColor::Success);"#,
                r#"// Trigger 3 stacked toasts and hover to expand"#,
                || {
                    hero::button(move || tr("Stack 3 Toasts", "堆叠 3 条提示"))
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm)
                        .on_press(|| {
                            hero::push_toast("Queued upload", "report-q4.pdf waiting.", HeroColor::Default);
                            hero::push_toast("Syncing files", "3 items remaining.", HeroColor::Accent);
                            hero::push_toast("Upload complete", "Hover stack to expand.", HeroColor::Success);
                        })
                },
            )
            .into_element(),
        ),
        "toast-promise" => Some(
            preview_section(
                "",
                r#"let id = push_toast_with("Saving...", "Syncing", HeroColor::Accent, ToastOptions { loading: true, .. });
update_toast(id, "Saved cleanly", "All changes synced.", HeroColor::Success, Some(4000));"#,
                r#"toast.promise(saveData(), { loading: "Saving...", success: "Saved cleanly" });"#,
                || {
                    hero::button(move || tr("Promise Toast", "异步 Promise 提示"))
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm)
                        .on_press(|| {
                            let id = push_toast_with(
                                "Saving changes...",
                                "Syncing with remote server.",
                                HeroColor::Accent,
                                ToastOptions {
                                    timeout_ms: Some(0),
                                    loading: true,
                                    action_label: None,
                                    on_action: None,
                                },
                            );
                            spawn(async move {
                                nsh_core::element::timer(Duration::from_millis(1500)).await;
                                update_toast(
                                    id,
                                    "Saved cleanly",
                                    "All changes synced.",
                                    HeroColor::Success,
                                    false,
                                    Some(4000),
                                );
                            });
                        })
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}
