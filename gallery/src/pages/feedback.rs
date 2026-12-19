//! Feedback & Controls category demos (8 groups: Alert, Meter, ProgressBar, ProgressCircle, Skeleton, Spinner, Slider, Switch).

use hero::{AlertStatus, HeroColor, HeroSize, ToggleChangeEvent, ValueNumberEvent};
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
    preview_section(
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
    )
}

pub fn progress_bar() -> impl IntoElement {
    preview_section(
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
    )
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
    preview_section(
        "Card Skeleton",
        r#"hero::skeleton().width(240.0).height(16.0)"#,
        r#"<Skeleton width={240} height={16} />"#,
        || {
            view()
                .flex_col()
                .gap_2()
                .w(px(280.0))
                .child(hero::skeleton().width(260.0).height(16.0))
                .child(hero::skeleton().width(200.0).height(16.0))
                .child(hero::skeleton().width(140.0).height(12.0))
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
    let controlled = signal(25.0_f32);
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
}

pub fn switch() -> impl IntoElement {
    let dark_sync = signal(true);
    let compact = signal(false);
    preview_section(
        "Default & Sizes",
        r#"hero::switch("Sync appearance")
    .selected(move || dark_sync.get())
    .on_change(...)"#,
        r#"<Switch label="Sync appearance" selected={sync()} />"#,
        move || {
            view()
                .flex_col()
                .gap_3()
                .child(
                    hero::switch("Sync appearance")
                        .checked(move || dark_sync.get())
                        .on_change(move |ev: &ToggleChangeEvent| {
                            let ToggleChangeEvent::Change { checked } = ev;
                            dark_sync.set(*checked);
                        }),
                )
                .child(
                    hero::switch("Compact density")
                        .checked(move || compact.get())
                        .on_change(move |ev: &ToggleChangeEvent| {
                            let ToggleChangeEvent::Change { checked } = ev;
                            compact.set(*checked);
                        }),
                )
                .child(hero::switch("Disabled").disabled(true))
        },
    )
}
