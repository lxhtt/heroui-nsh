//! Feedback & Controls category demos (8 groups: Alert, Meter, ProgressBar, ProgressCircle, Skeleton, Spinner, Slider, Switch).

use hero::{AlertStatus, HeroColor, HeroSize, ToggleChangeEvent, ValueNumberEvent, active_theme};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::preview_section;

pub fn alert() -> impl IntoElement {
    preview_section(
        "Statuses",
        r#"hero::alert("Information").description("Updates are available.").status(AlertStatus::Info)
hero::alert("Success").description("Build completed cleanly.").status(AlertStatus::Success)
hero::alert("Warning").description("Check disk quota soon.").status(AlertStatus::Warning)
hero::alert("Danger").description("Connection lost.").status(AlertStatus::Danger)"#,
        r#"<Alert title="Information" status="info" description="Updates are available." />
<Alert title="Success" status="success" description="Build completed cleanly." />
<Alert title="Warning" status="warning" description="Check disk quota soon." />
<Alert title="Danger" status="danger" description="Connection lost." />"#,
        || {
            view()
                .flex_col()
                .gap_3()
                .w(Length::Definite(DefiniteLength::Fraction(Percentage(1.0))))
                .child(
                    hero::alert("Default")
                        .description("Neutral status callout.")
                        .status(AlertStatus::Default),
                )
                .child(
                    hero::alert("Information")
                        .description("New release v3.2.9 tokens are active.")
                        .status(AlertStatus::Accent),
                )
                .child(
                    hero::alert("Success")
                        .description("All unit tests passed.")
                        .status(AlertStatus::Success),
                )
                .child(
                    hero::alert("Warning")
                        .description("Approach rate limit threshold.")
                        .status(AlertStatus::Warning),
                )
                .child(
                    hero::alert("Danger")
                        .description("Unable to save changes.")
                        .status(AlertStatus::Danger),
                )
        },
    )
}

pub fn meter() -> impl IntoElement {
    let usage = signal(64.0_f32);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Storage Meter",
            r#"hero::meter().label("Storage used").value(64.0).color(HeroColor::Accent)"#,
            r#"<Meter label="Storage used" value={64} color="accent" />"#,
            || {
                view()
                    .flex_col()
                    .gap_3()
                    .w(px(360.0))
                    .child(
                        hero::meter()
                            .label("Storage used")
                            .value(64.0)
                            .color(HeroColor::Accent),
                    )
                    .child(
                        hero::meter()
                            .label("Memory")
                            .value(82.0)
                            .color(HeroColor::Warning),
                    )
            },
        ))
        .child(preview_section(
            "Controlled",
            r#"hero::meter().label("Quota").value(move || usage.get())"#,
            r#"<Meter label="Quota" value={usage} />"#,
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .w(px(360.0))
                    .child(
                        hero::meter()
                            .label("Quota")
                            .value(move || usage.get())
                            .color(move || {
                                if usage.get() >= 85.0 {
                                    HeroColor::Danger
                                } else if usage.get() >= 65.0 {
                                    HeroColor::Warning
                                } else {
                                    HeroColor::Success
                                }
                            }),
                    )
                    .child(
                        view()
                            .flex_row()
                            .gap_2()
                            .child(
                                hero::button("35%")
                                    .variant(hero::ButtonVariant::Secondary)
                                    .size(hero::ButtonSize::Sm)
                                    .on_press(move || usage.set(35.0)),
                            )
                            .child(
                                hero::button("72%")
                                    .variant(hero::ButtonVariant::Secondary)
                                    .size(hero::ButtonSize::Sm)
                                    .on_press(move || usage.set(72.0)),
                            )
                            .child(
                                hero::button("94%")
                                    .variant(hero::ButtonVariant::Secondary)
                                    .size(hero::ButtonSize::Sm)
                                    .on_press(move || usage.set(94.0)),
                            ),
                    )
            },
        ))
}

pub fn progress_bar() -> impl IntoElement {
    let pct = signal(45.0_f32);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Colors & Values",
            r#"hero::progress_bar().label("Downloading").value(45.0).color(HeroColor::Accent)
hero::progress_bar().label("Verified").value(100.0).color(HeroColor::Success)"#,
            r#"<ProgressBar label="Downloading" value={45} color="accent" />
<ProgressBar label="Verified" value={100} color="success" />"#,
            || {
                view()
                    .flex_col()
                    .gap_3()
                    .w(px(360.0))
                    .child(
                        hero::progress_bar()
                            .label("Downloading")
                            .value(45.0)
                            .color(HeroColor::Accent),
                    )
                    .child(
                        hero::progress_bar()
                            .label("Verified")
                            .value(100.0)
                            .color(HeroColor::Success),
                    )
            },
        ))
        .child(preview_section(
            "Controlled",
            r#"hero::progress_bar().label("Upload").value(move || pct.get())"#,
            r#"<ProgressBar label="Upload" value={pct} />"#,
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .w(px(360.0))
                    .child(
                        hero::progress_bar()
                            .label("Upload progress")
                            .value(move || pct.get())
                            .color(HeroColor::Accent),
                    )
                    .child(
                        view()
                            .flex_row()
                            .gap_2()
                            .child(
                                hero::button("-15%")
                                    .variant(hero::ButtonVariant::Secondary)
                                    .size(hero::ButtonSize::Sm)
                                    .on_press(move || pct.update(|v| *v = (*v - 15.0).max(0.0))),
                            )
                            .child(
                                hero::button("+15%")
                                    .variant(hero::ButtonVariant::Primary)
                                    .size(hero::ButtonSize::Sm)
                                    .on_press(move || pct.update(|v| *v = (*v + 15.0).min(100.0))),
                            ),
                    )
            },
        ))
}

pub fn progress_circle() -> impl IntoElement {
    preview_section(
        "Sizes & Colors",
        r#"hero::progress_circle().value(68.0).color(HeroColor::Accent)
hero::progress_circle().value(90.0).color(HeroColor::Success).size(HeroSize::Lg)"#,
        r#"<ProgressCircle value={68} color="accent" />
<ProgressCircle value={90} color="success" size="lg" />"#,
        || {
            view()
                .flex_row()
                .items_center()
                .gap_5()
                .child(
                    hero::progress_circle()
                        .value(35.0)
                        .color(HeroColor::Default)
                        .size(HeroSize::Sm),
                )
                .child(
                    hero::progress_circle()
                        .value(68.0)
                        .color(HeroColor::Accent)
                        .size(HeroSize::Md),
                )
                .child(
                    hero::progress_circle()
                        .value(90.0)
                        .color(HeroColor::Success)
                        .size(HeroSize::Lg),
                )
        },
    )
}

pub fn skeleton() -> impl IntoElement {
    let anim = signal(hero::SkeletonAnimationType::Shimmer);
    let loaded = signal(false);
    let anim_name = |a: hero::SkeletonAnimationType| match a {
        hero::SkeletonAnimationType::Shimmer => ("SkeletonAnimationType::Shimmer", "shimmer"),
        hero::SkeletonAnimationType::Pulse => ("SkeletonAnimationType::Pulse", "pulse"),
        hero::SkeletonAnimationType::None => ("SkeletonAnimationType::None", "none"),
    };
    crate::components::preview_section_with_controls(
        "Card Skeleton",
        move || {
            let (ra, _) = anim_name(anim.get());
            format!(
                "hero::skeleton()\n    .animation_type({ra})\n    .loaded({})\n    .child(hero::skeleton().width(260.0).height(16.0))\n    .child(hero::skeleton().width(200.0).height(16.0))\n    .child(hero::skeleton().width(140.0).height(12.0))",
                loaded.get()
            )
        },
        move || {
            let (_, ta) = anim_name(anim.get());
            format!(
                "<Skeleton animationType=\"{ta}\" isLoaded={{{}}}>\n  <Skeleton className=\"h-4 w-64 rounded-sm\" />\n  <Skeleton className=\"h-4 w-48 rounded-sm\" />\n  <Skeleton className=\"h-3 w-32 rounded-sm\" />\n</Skeleton>",
                loaded.get()
            )
        },
        move || anim.get() != hero::SkeletonAnimationType::Shimmer || loaded.get(),
        move || {
            anim.set(hero::SkeletonAnimationType::Shimmer);
            loaded.set(false);
        },
        move || {
            // Parent synchronized shimmer container over multiple child skeletons
            view().flex_col().gap_4().w(px(300.0)).child(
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
                                    .child(
                                        hero::skeleton()
                                            .width(40.0)
                                            .height(40.0)
                                            .loaded(move || loaded.get())
                                            .animation_type(move || anim.get()),
                                    )
                                    .child(
                                        view()
                                            .flex_1()
                                            .flex_col()
                                            .gap_2()
                                            .child(
                                                hero::skeleton()
                                                    .width(160.0)
                                                    .height(14.0)
                                                    .loaded(move || loaded.get())
                                                    .animation_type(move || anim.get()),
                                            )
                                            .child(
                                                hero::skeleton()
                                                    .width(110.0)
                                                    .height(11.0)
                                                    .loaded(move || loaded.get())
                                                    .animation_type(move || anim.get()),
                                            ),
                                    ),
                            )
                            .child(
                                hero::skeleton()
                                    .width(260.0)
                                    .height(14.0)
                                    .loaded(move || loaded.get())
                                    .animation_type(move || anim.get()),
                            )
                            .child(
                                hero::skeleton()
                                    .width(200.0)
                                    .height(14.0)
                                    .loaded(move || loaded.get())
                                    .animation_type(move || anim.get()),
                            ),
                    ),
            )
        },
        move || {
            view()
                .flex_col()
                .gap_4()
                .child(crate::components::control_segmented(
                    "animationType",
                    anim,
                    &[
                        ("shimmer", hero::SkeletonAnimationType::Shimmer),
                        ("pulse", hero::SkeletonAnimationType::Pulse),
                        ("none", hero::SkeletonAnimationType::None),
                    ],
                ))
                .child(crate::components::control_switch("isLoaded", loaded))
        },
    )
}

pub fn spinner() -> impl IntoElement {
    preview_section(
        "Sizes & Colors",
        r#"hero::spinner().size(HeroSize::Sm)
hero::spinner().size(HeroSize::Md).color(HeroColor::Accent)
hero::spinner().size(HeroSize::Lg).color(HeroColor::Success)"#,
        r#"<Spinner size="sm" />
<Spinner size="md" color="accent" />
<Spinner size="lg" color="success" />"#,
        || {
            view()
                .flex_row()
                .items_center()
                .gap_5()
                .child(hero::spinner().size(HeroSize::Sm))
                .child(hero::spinner().size(HeroSize::Md).color(HeroColor::Accent))
                .child(hero::spinner().size(HeroSize::Lg).color(HeroColor::Success))
        },
    )
}

pub fn slider() -> impl IntoElement {
    let vol = signal(60.0_f32);
    let stepped = signal(40.0_f32);
    let marked = signal(50.0_f32);
    let controlled = signal(25.0_f32);
    let price = signal(250.0_f32);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Value Slider",
            r#"hero::slider()
    .label("Volume")
    .value(move || vol.get())
    .min(0.0).max(100.0).step(1.0)
    .on_change(...)"#,
            r#"<Slider label="Volume" value={vol()} min={0} max={100} step={1} />"#,
            move || {
                view().w(px(360.0)).child(
                    hero::slider()
                        .label("Volume")
                        .value(move || vol.get())
                        .min(0.0)
                        .max(100.0)
                        .step(1.0)
                        .on_change(move |ev: &ValueNumberEvent| {
                            let ValueNumberEvent::Change { value } = ev;
                            vol.set(*value);
                        }),
                )
            },
        ))
        .child(preview_section(
            "With Steps",
            r#"hero::slider()
    .label("Quality")
    .value(move || stepped.get())
    .min(0.0).max(100.0).step(20.0)
    .on_change(...)"#,
            r#"<Slider label="Quality" value={stepped()} min={0} max={100} step={20} />"#,
            move || {
                view().w(px(360.0)).child(
                    hero::slider()
                        .label("Quality")
                        .value(move || stepped.get())
                        .min(0.0)
                        .max(100.0)
                        .step(20.0)
                        .on_change(move |ev: &ValueNumberEvent| {
                            let ValueNumberEvent::Change { value } = ev;
                            stepped.set(*value);
                        }),
                )
            },
        ))
        .child(preview_section(
            "Marks",
            r#"// Slider with labeled scale marks underneath
hero::slider().label("Speed").value(move || marked.get()).step(25.0)"#,
            r#"<Slider label="Speed" step={25} marks={[0, 25, 50, 75, 100]} />"#,
            move || {
                view()
                    .flex_col()
                    .gap_1()
                    .w(px(360.0))
                    .child(
                        hero::slider()
                            .label("Speed")
                            .value(move || marked.get())
                            .min(0.0)
                            .max(100.0)
                            .step(25.0)
                            .on_change(move |ev: &ValueNumberEvent| {
                                let ValueNumberEvent::Change { value } = ev;
                                marked.set(*value);
                            }),
                    )
                    .child(
                        view()
                            .flex_row()
                            .justify_between()
                            .px(px(6.0))
                            .child(text("0%").text_size(px(11.0)).text_color(move || active_theme().muted))
                            .child(text("25%").text_size(px(11.0)).text_color(move || active_theme().muted))
                            .child(text("50%").text_size(px(11.0)).text_color(move || active_theme().muted))
                            .child(text("75%").text_size(px(11.0)).text_color(move || active_theme().muted))
                            .child(text("100%").text_size(px(11.0)).text_color(move || active_theme().muted)),
                    )
            },
        ))
        .child(preview_section(
            "Controlled Presets",
            r#"hero::slider().label("Brightness").value(move || controlled.get())"#,
            r#"<Slider label="Brightness" value={controlled()} onChange={setControlled} />"#,
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .w(px(360.0))
                    .child(
                        hero::slider()
                            .label("Brightness")
                            .value(move || controlled.get())
                            .min(0.0)
                            .max(100.0)
                            .step(1.0)
                            .on_change(move |ev: &ValueNumberEvent| {
                                let ValueNumberEvent::Change { value } = ev;
                                controlled.set(*value);
                            }),
                    )
                    .child(
                        view()
                            .flex_row()
                            .gap_2()
                            .child(
                                hero::button("0%")
                                    .variant(hero::ButtonVariant::Secondary)
                                    .size(hero::ButtonSize::Sm)
                                    .on_press(move || controlled.set(0.0)),
                            )
                            .child(
                                hero::button("50%")
                                    .variant(hero::ButtonVariant::Secondary)
                                    .size(hero::ButtonSize::Sm)
                                    .on_press(move || controlled.set(50.0)),
                            )
                            .child(
                                hero::button("100%")
                                    .variant(hero::ButtonVariant::Secondary)
                                    .size(hero::ButtonSize::Sm)
                                    .on_press(move || controlled.set(100.0)),
                            ),
                    )
            },
        ))
        .child(preview_section(
            "Custom Format",
            r#"hero::slider().label("Budget").min(0.0).max(1000.0).step(10.0).value(move || price.get())"#,
            r#"<Slider label="Budget" minValue={0} maxValue={1000} formatOptions={{ style: "currency", currency: "USD" }} />"#,
            move || {
                view()
                    .flex_col()
                    .gap_2()
                    .w(px(360.0))
                    .child(
                        hero::slider()
                            .label("Budget")
                            .value(move || price.get())
                            .min(0.0)
                            .max(1000.0)
                            .step(10.0)
                            .on_change(move |ev: &ValueNumberEvent| {
                                let ValueNumberEvent::Change { value } = ev;
                                price.set(*value);
                            }),
                    )
                    .child(
                        text(move || format!("Selected budget: ${:.0} / mo", price.get()))
                            .text_size(px(12.5))
                            .text_color(move || active_theme().muted),
                    )
            },
        ))
        .child(preview_section(
            "Disabled",
            r#"hero::slider().label("Locked volume").value(45.0).disabled(true)"#,
            r#"<Slider label="Locked volume" defaultValue={45} isDisabled />"#,
            || {
                view().w(px(360.0)).child(
                    hero::slider()
                        .label("Locked volume")
                        .value(45.0)
                        .min(0.0)
                        .max(100.0)
                        .disabled(true),
                )
            },
        ))
}

pub fn switch() -> impl IntoElement {
    let dark_sync = signal(true);
    let compact = signal(false);
    let controlled = signal(false);
    let notif_email = signal(true);
    let notif_push = signal(false);
    let notif_digest = signal(true);
    let silent = signal(true);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Default & Sizes",
            r#"hero::switch("Small").size(HeroSize::Sm).checked(true)
hero::switch("Medium").size(HeroSize::Md).checked(true)
hero::switch("Large").size(HeroSize::Lg).checked(true)"#,
            r#"<Switch size="sm">Small</Switch>
<Switch size="md">Medium</Switch>
<Switch size="lg">Large</Switch>"#,
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .child(
                        hero::switch("Small")
                            .size(HeroSize::Sm)
                            .checked(move || compact.get())
                            .on_change(move |ev: &ToggleChangeEvent| {
                                let ToggleChangeEvent::Change { checked } = ev;
                                compact.set(*checked);
                            }),
                    )
                    .child(
                        hero::switch("Medium")
                            .size(HeroSize::Md)
                            .checked(move || dark_sync.get())
                            .on_change(move |ev: &ToggleChangeEvent| {
                                let ToggleChangeEvent::Change { checked } = ev;
                                dark_sync.set(*checked);
                            }),
                    )
                    .child(
                        hero::switch("Large")
                            .size(HeroSize::Lg)
                            .checked(move || silent.get())
                            .on_change(move |ev: &ToggleChangeEvent| {
                                let ToggleChangeEvent::Change { checked } = ev;
                                silent.set(*checked);
                            }),
                    )
            },
        ))
        .child(preview_section(
            "With Description",
            r#"view().flex_col().gap_1()
    .child(hero::switch("Email notifications").checked(move || notif_email.get()))
    .child(text("Receive weekly summaries and security alerts."))"#,
            r#"<Switch>
  <Switch.Control><Switch.Thumb /></Switch.Control>
  <Label>Email notifications</Label>
  <Description>Receive weekly summaries and security alerts.</Description>
</Switch>"#,
            move || {
                view()
                    .flex_col()
                    .gap_1()
                    .child(
                        hero::switch("Email notifications")
                            .checked(move || notif_email.get())
                            .on_change(move |ev: &ToggleChangeEvent| {
                                let ToggleChangeEvent::Change { checked } = ev;
                                notif_email.set(*checked);
                            }),
                    )
                    .child(
                        text("Receive weekly summaries and security alerts.")
                            .text_size(px(12.0))
                            .text_color(move || active_theme().muted),
                    )
            },
        ))
        .child(preview_section(
            "Controlled",
            r#"hero::switch("Airplane mode").checked(move || controlled.get()).on_change(...)"#,
            r#"<Switch isSelected={enabled} onChange={setEnabled}>Airplane mode</Switch>"#,
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_4()
                    .child(
                        hero::switch("Airplane mode")
                            .checked(move || controlled.get())
                            .on_change(move |ev: &ToggleChangeEvent| {
                                let ToggleChangeEvent::Change { checked } = ev;
                                controlled.set(*checked);
                            }),
                    )
                    .child(
                        hero::button(move || {
                            if controlled.get() {
                                "Turn Off"
                            } else {
                                "Turn On"
                            }
                        })
                        .variant(hero::ButtonVariant::Secondary)
                        .size(hero::ButtonSize::Sm)
                        .on_press(move || controlled.update(|v| *v = !*v)),
                    )
            },
        ))
        .child(preview_section(
            "Disabled",
            r#"hero::switch("Disabled off").disabled(true)
hero::switch("Disabled on").checked(true).disabled(true)"#,
            r#"<Switch isDisabled>Disabled off</Switch>
<Switch isSelected isDisabled>Disabled on</Switch>"#,
            || {
                view()
                    .flex_col()
                    .gap_3()
                    .child(hero::switch("Disabled off").disabled(true))
                    .child(hero::switch("Disabled on").checked(true).disabled(true))
            },
        ))
        .child(preview_section(
            "Switch Group",
            r#"view().flex_col().gap_3()
    .child(hero::switch("Push alerts").checked(move || notif_push.get()))
    .child(hero::switch("Weekly digest").checked(move || notif_digest.get()))"#,
            r#"<div className="flex flex-col gap-3">
  <Switch>Push alerts</Switch>
  <Switch defaultSelected>Weekly digest</Switch>
</div>"#,
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .child(
                        hero::switch("Push alerts")
                            .checked(move || notif_push.get())
                            .on_change(move |ev: &ToggleChangeEvent| {
                                let ToggleChangeEvent::Change { checked } = ev;
                                notif_push.set(*checked);
                            }),
                    )
                    .child(
                        hero::switch("Weekly digest")
                            .checked(move || notif_digest.get())
                            .on_change(move |ev: &ToggleChangeEvent| {
                                let ToggleChangeEvent::Change { checked } = ev;
                                notif_digest.set(*checked);
                            }),
                    )
            },
        ))
}
