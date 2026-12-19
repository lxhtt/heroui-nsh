//! Feedback & Controls category demos (8 groups: Alert, Meter, ProgressBar, ProgressCircle, Skeleton, Spinner, Slider, Switch).

use hero::{AlertStatus, HeroColor, HeroSize, ToggleChangeEvent, ValueNumberEvent, active_theme};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::preview_section;

pub fn alert() -> impl IntoElement {
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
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
        ))
        .child(preview_section(
            "Interactive",
            r#"hero::alert("Update ready").description("Restart to apply v3.2.9.").status(AlertStatus::Accent)"#,
            r#"<Alert status="accent"><Alert.Title>Update ready</Alert.Title></Alert>"#,
            || {
                let dismissed = signal(false);
                dynamic(move || {
                    if dismissed.get() {
                        hero::button(move || crate::i18n::tr("Restore Alert", "恢复提示"))
                            .variant(hero::ButtonVariant::Secondary)
                            .size(hero::ButtonSize::Sm)
                            .on_press(move || dismissed.set(false))
                            .into_element()
                    } else {
                        view()
                            .flex_col()
                            .gap_2()
                            .w(Length::Definite(DefiniteLength::Fraction(Percentage(1.0))))
                            .child(
                                hero::alert(move || crate::i18n::tr("Update ready", "更新已就绪"))
                                    .description(move || {
                                        crate::i18n::tr(
                                            "Restart the app to apply HeroUI v3.2.9 tokens.",
                                            "重启应用即可应用 HeroUI v3.2.9 设计令牌。",
                                        )
                                    })
                                    .status(AlertStatus::Accent),
                            )
                            .child(
                                hero::button(move || crate::i18n::tr("Dismiss", "关闭"))
                                    .variant(hero::ButtonVariant::Ghost)
                                    .size(hero::ButtonSize::Sm)
                                    .on_press(move || dismissed.set(true)),
                            )
                            .into_element()
                    }
                })
            },
        ))
}

pub fn meter() -> impl IntoElement {
    let usage = signal(64.0_f32);
    let m_color = signal(HeroColor::Accent);
    let color_name = |c: HeroColor| match c {
        HeroColor::Default => ("HeroColor::Default", "default"),
        HeroColor::Accent => ("HeroColor::Accent", "accent"),
        HeroColor::Success => ("HeroColor::Success", "success"),
        HeroColor::Warning => ("HeroColor::Warning", "warning"),
        HeroColor::Danger => ("HeroColor::Danger", "danger"),
    };
    view()
        .flex_col()
        .gap_6()
        .child(crate::components::preview_section_with_controls(
            "Storage Meter",
            move || {
                let (rc, _) = color_name(m_color.get());
                format!(
                    "hero::meter()\n    .label(\"Storage used\")\n    .value({:.0})\n    .color({rc})",
                    usage.get()
                )
            },
            move || {
                let (_, tc) = color_name(m_color.get());
                format!(
                    "<Meter label=\"Storage used\" value={{{:.0}}} color=\"{tc}\" />",
                    usage.get()
                )
            },
            move || m_color.get() != HeroColor::Accent || (usage.get() - 64.0).abs() > 0.5,
            move || {
                m_color.set(HeroColor::Accent);
                usage.set(64.0);
            },
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .w(px(340.0))
                    .child(
                        hero::meter()
                            .label("Storage used")
                            .value(move || usage.get())
                            .color(move || m_color.get()),
                    )
                    .child(
                        hero::meter()
                            .label("Memory")
                            .value(82.0)
                            .color(HeroColor::Warning),
                    )
            },
            move || {
                view()
                    .flex_col()
                    .gap_4()
                    .child(crate::components::control_segmented(
                        "color",
                        m_color,
                        &[
                            ("default", HeroColor::Default),
                            ("accent", HeroColor::Accent),
                            ("success", HeroColor::Success),
                            ("warning", HeroColor::Warning),
                            ("danger", HeroColor::Danger),
                        ],
                    ))
                    .child(
                        hero::slider()
                            .label("value")
                            .value(move || usage.get())
                            .min(0.0)
                            .max(100.0)
                            .step(1.0)
                            .on_change(move |ev: &ValueNumberEvent| {
                                let ValueNumberEvent::Change { value } = ev;
                                usage.set(*value);
                            }),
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
    let bar_size = signal(HeroSize::Md);
    let bar_color = signal(HeroColor::Accent);
    let indeterminate = signal(false);
    let show_val = signal(true);
    let color_name = |c: HeroColor| match c {
        HeroColor::Default => ("HeroColor::Default", "default"),
        HeroColor::Accent => ("HeroColor::Accent", "accent"),
        HeroColor::Success => ("HeroColor::Success", "success"),
        HeroColor::Warning => ("HeroColor::Warning", "warning"),
        HeroColor::Danger => ("HeroColor::Danger", "danger"),
    };
    let size_name = |s: HeroSize| match s {
        HeroSize::Sm => ("HeroSize::Sm", "sm"),
        HeroSize::Md => ("HeroSize::Md", "md"),
        HeroSize::Lg => ("HeroSize::Lg", "lg"),
    };
    view()
        .flex_col()
        .gap_6()
        .child(crate::components::preview_section_with_controls(
            "Colors & Values",
            move || {
                let (rc, _) = color_name(bar_color.get());
                let (rs, _) = size_name(bar_size.get());
                format!(
                    "hero::progress_bar()\n    .label(\"Downloading\")\n    .value({:.0})\n    .color({rc})\n    .size({rs})\n    .show_value({})\n    .indeterminate({})",
                    pct.get(),
                    show_val.get(),
                    indeterminate.get()
                )
            },
            move || {
                let (_, tc) = color_name(bar_color.get());
                let (_, ts) = size_name(bar_size.get());
                format!(
                    "<ProgressBar label=\"Downloading\" value={{{:.0}}} color=\"{tc}\" size=\"{ts}\" isIndeterminate={{{}}} />",
                    pct.get(),
                    indeterminate.get()
                )
            },
            move || {
                bar_size.get() != HeroSize::Md
                    || bar_color.get() != HeroColor::Accent
                    || indeterminate.get()
                    || !show_val.get()
            },
            move || {
                bar_size.set(HeroSize::Md);
                bar_color.set(HeroColor::Accent);
                indeterminate.set(false);
                show_val.set(true);
            },
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .w(px(340.0))
                    .child(
                        hero::progress_bar()
                            .label("Downloading")
                            .value(move || pct.get())
                            .color(move || bar_color.get())
                            .size(move || bar_size.get())
                            .show_value(move || show_val.get())
                            .indeterminate(move || indeterminate.get()),
                    )
                    .child(
                        hero::progress_bar()
                            .label("Verified")
                            .value(100.0)
                            .color(HeroColor::Success),
                    )
            },
            move || {
                view()
                    .flex_col()
                    .gap_4()
                    .child(crate::components::control_segmented(
                        "color",
                        bar_color,
                        &[
                            ("default", HeroColor::Default),
                            ("accent", HeroColor::Accent),
                            ("success", HeroColor::Success),
                            ("warning", HeroColor::Warning),
                            ("danger", HeroColor::Danger),
                        ],
                    ))
                    .child(crate::components::control_segmented(
                        "size",
                        bar_size,
                        &[
                            ("sm", HeroSize::Sm),
                            ("md", HeroSize::Md),
                            ("lg", HeroSize::Lg),
                        ],
                    ))
                    .child(crate::components::control_switch("isIndeterminate", indeterminate))
                    .child(crate::components::control_switch("showValueLabel", show_val))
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
    let p_color = signal(HeroColor::Accent);
    let p_size = signal(HeroSize::Md);
    let p_ind = signal(false);
    let p_show = signal(true);
    let color_name = |c: HeroColor| match c {
        HeroColor::Default => ("HeroColor::Default", "default"),
        HeroColor::Accent => ("HeroColor::Accent", "accent"),
        HeroColor::Success => ("HeroColor::Success", "success"),
        HeroColor::Warning => ("HeroColor::Warning", "warning"),
        HeroColor::Danger => ("HeroColor::Danger", "danger"),
    };
    let size_name = |s: HeroSize| match s {
        HeroSize::Sm => ("HeroSize::Sm", "sm"),
        HeroSize::Md => ("HeroSize::Md", "md"),
        HeroSize::Lg => ("HeroSize::Lg", "lg"),
    };
    view()
        .flex_col()
        .gap_6()
        .child(crate::components::preview_section_with_controls(
            "Sizes & Colors",
            move || {
                let (rc, _) = color_name(p_color.get());
                let (rs, _) = size_name(p_size.get());
                format!(
                    "hero::progress_circle()\n    .value(68.0)\n    .color({rc})\n    .size({rs})\n    .show_value({})\n    .indeterminate({})",
                    p_show.get(),
                    p_ind.get()
                )
            },
            move || {
                let (_, tc) = color_name(p_color.get());
                let (_, ts) = size_name(p_size.get());
                format!(
                    "<ProgressCircle value={{68}} color=\"{tc}\" size=\"{ts}\" isIndeterminate={{{}}} />",
                    p_ind.get()
                )
            },
            move || {
                p_color.get() != HeroColor::Accent
                    || p_size.get() != HeroSize::Md
                    || p_ind.get()
                    || !p_show.get()
            },
            move || {
                p_color.set(HeroColor::Accent);
                p_size.set(HeroSize::Md);
                p_ind.set(false);
                p_show.set(true);
            },
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_5()
                    .child(
                        hero::progress_circle()
                            .value(68.0)
                            .color(move || p_color.get())
                            .size(move || p_size.get())
                            .show_value(move || p_show.get() && !p_ind.get())
                            .indeterminate(move || p_ind.get()),
                    )
                    .child(
                        hero::progress_circle()
                            .value(90.0)
                            .color(HeroColor::Success)
                            .size(HeroSize::Lg),
                    )
            },
            move || {
                view()
                    .flex_col()
                    .gap_4()
                    .child(crate::components::control_segmented(
                        "color",
                        p_color,
                        &[
                            ("default", HeroColor::Default),
                            ("accent", HeroColor::Accent),
                            ("success", HeroColor::Success),
                            ("warning", HeroColor::Warning),
                            ("danger", HeroColor::Danger),
                        ],
                    ))
                    .child(crate::components::control_segmented(
                        "size",
                        p_size,
                        &[
                            ("sm", HeroSize::Sm),
                            ("md", HeroSize::Md),
                            ("lg", HeroSize::Lg),
                        ],
                    ))
                    .child(crate::components::control_switch("isIndeterminate", p_ind))
                    .child(crate::components::control_switch("showValueLabel", p_show))
            },
        ))
        .child(preview_section(
            "Colors",
            r#"hero::progress_circle().value(65.0).color(HeroColor::Accent)
hero::progress_circle().value(85.0).color(HeroColor::Success)
hero::progress_circle().value(45.0).color(HeroColor::Warning)
hero::progress_circle().value(25.0).color(HeroColor::Danger)"#,
            r#"<ProgressCircle color="accent" value={65} />
<ProgressCircle color="success" value={85} />
<ProgressCircle color="warning" value={45} />
<ProgressCircle color="danger" value={25} />"#,
            || {
                view()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap_5()
                    .child(hero::progress_circle().value(55.0).color(HeroColor::Default))
                    .child(hero::progress_circle().value(65.0).color(HeroColor::Accent))
                    .child(hero::progress_circle().value(85.0).color(HeroColor::Success))
                    .child(hero::progress_circle().value(45.0).color(HeroColor::Warning))
                    .child(hero::progress_circle().value(25.0).color(HeroColor::Danger))
            },
        ))
        .child(preview_section(
            "Indeterminate",
            r#"hero::progress_circle().indeterminate(true).size(HeroSize::Md).color(HeroColor::Accent)"#,
            r#"<ProgressCircle isIndeterminate aria-label="Loading..." />"#,
            || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_5()
                    .child(
                        hero::progress_circle()
                            .indeterminate(true)
                            .size(HeroSize::Sm)
                            .color(HeroColor::Accent),
                    )
                    .child(
                        hero::progress_circle()
                            .indeterminate(true)
                            .size(HeroSize::Md)
                            .color(HeroColor::Accent),
                    )
                    .child(
                        hero::progress_circle()
                            .indeterminate(true)
                            .size(HeroSize::Lg)
                            .color(HeroColor::Success),
                    )
            },
        ))
}

pub fn skeleton() -> impl IntoElement {
    let anim = signal(hero::SkeletonAnimationType::Shimmer);
    let loaded = signal(false);
    let anim_name = |a: hero::SkeletonAnimationType| match a {
        hero::SkeletonAnimationType::Shimmer => ("SkeletonAnimationType::Shimmer", "shimmer"),
        hero::SkeletonAnimationType::Pulse => ("SkeletonAnimationType::Pulse", "pulse"),
        hero::SkeletonAnimationType::None => ("SkeletonAnimationType::None", "none"),
    };
    view()
        .flex_col()
        .gap_6()
        .child(crate::components::preview_section_with_controls(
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
        ))
        .child(preview_section(
            "Text Content",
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
        ))
        .child(preview_section(
            "Animation Types",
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
                    .w(px(300.0))
                    .child(
                        view()
                            .flex_col()
                            .gap_1()
                            .child(
                                text(move || crate::i18n::tr("Shimmer (default)", "扫光（默认）"))
                                    .text_size(px(12.0))
                                    .text_color(move || active_theme().muted),
                            )
                            .child(
                                hero::skeleton()
                                    .animation_type(hero::SkeletonAnimationType::Shimmer)
                                    .width(260.0)
                                    .height(16.0),
                            ),
                    )
                    .child(
                        view()
                            .flex_col()
                            .gap_1()
                            .child(
                                text(move || crate::i18n::tr("Pulse", "脉冲"))
                                    .text_size(px(12.0))
                                    .text_color(move || active_theme().muted),
                            )
                            .child(
                                hero::skeleton()
                                    .animation_type(hero::SkeletonAnimationType::Pulse)
                                    .width(260.0)
                                    .height(16.0),
                            ),
                    )
                    .child(
                        view()
                            .flex_col()
                            .gap_1()
                            .child(
                                text(move || crate::i18n::tr("None (reduced motion)", "无动画"))
                                    .text_size(px(12.0))
                                    .text_color(move || active_theme().muted),
                            )
                            .child(
                                hero::skeleton()
                                    .animation_type(hero::SkeletonAnimationType::None)
                                    .width(260.0)
                                    .height(16.0),
                            ),
                    )
            },
        ))
}

pub fn spinner() -> impl IntoElement {
    let sp_size = signal(HeroSize::Md);
    let sp_color = signal(HeroColor::Accent);
    let color_name = |c: HeroColor| match c {
        HeroColor::Default => ("HeroColor::Default", "default"),
        HeroColor::Accent => ("HeroColor::Accent", "accent"),
        HeroColor::Success => ("HeroColor::Success", "success"),
        HeroColor::Warning => ("HeroColor::Warning", "warning"),
        HeroColor::Danger => ("HeroColor::Danger", "danger"),
    };
    let size_name = |s: HeroSize| match s {
        HeroSize::Sm => ("HeroSize::Sm", "sm"),
        HeroSize::Md => ("HeroSize::Md", "md"),
        HeroSize::Lg => ("HeroSize::Lg", "lg"),
    };
    view()
        .flex_col()
        .gap_6()
        .child(crate::components::preview_section_with_controls(
            "Sizes & Colors",
            move || {
                let (rc, _) = color_name(sp_color.get());
                let (rs, _) = size_name(sp_size.get());
                format!("hero::spinner()\n    .size({rs})\n    .color({rc})")
            },
            move || {
                let (_, tc) = color_name(sp_color.get());
                let (_, ts) = size_name(sp_size.get());
                format!("<Spinner size=\"{ts}\" color=\"{tc}\" />")
            },
            move || sp_size.get() != HeroSize::Md || sp_color.get() != HeroColor::Accent,
            move || {
                sp_size.set(HeroSize::Md);
                sp_color.set(HeroColor::Accent);
            },
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_5()
                    .child(
                        hero::spinner()
                            .size(move || sp_size.get())
                            .color(move || sp_color.get()),
                    )
                    .child(hero::spinner().size(HeroSize::Sm))
                    .child(hero::spinner().size(HeroSize::Lg).color(HeroColor::Success))
            },
            move || {
                view()
                    .flex_col()
                    .gap_4()
                    .child(crate::components::control_segmented(
                        "size",
                        sp_size,
                        &[
                            ("sm", HeroSize::Sm),
                            ("md", HeroSize::Md),
                            ("lg", HeroSize::Lg),
                        ],
                    ))
                    .child(crate::components::control_segmented(
                        "color",
                        sp_color,
                        &[
                            ("default", HeroColor::Default),
                            ("accent", HeroColor::Accent),
                            ("success", HeroColor::Success),
                            ("warning", HeroColor::Warning),
                            ("danger", HeroColor::Danger),
                        ],
                    ))
            },
        ))
        .child(preview_section(
            "Colors",
            r#"hero::spinner().color(HeroColor::Default)
hero::spinner().color(HeroColor::Accent)
hero::spinner().color(HeroColor::Success)
hero::spinner().color(HeroColor::Warning)
hero::spinner().color(HeroColor::Danger)"#,
            r#"<Spinner color="current" />
<Spinner color="accent" />
<Spinner color="success" />
<Spinner color="warning" />
<Spinner color="danger" />"#,
            || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_5()
                    .child(hero::spinner().color(HeroColor::Default))
                    .child(hero::spinner().color(HeroColor::Accent))
                    .child(hero::spinner().color(HeroColor::Success))
                    .child(hero::spinner().color(HeroColor::Warning))
                    .child(hero::spinner().color(HeroColor::Danger))
            },
        ))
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
    let sw_size = signal(HeroSize::Md);
    let sw_disabled = signal(false);
    let size_name = |s: HeroSize| match s {
        HeroSize::Sm => ("HeroSize::Sm", "sm"),
        HeroSize::Md => ("HeroSize::Md", "md"),
        HeroSize::Lg => ("HeroSize::Lg", "lg"),
    };
    view()
        .flex_col()
        .gap_6()
        .child(crate::components::preview_section_with_controls(
            "Default & Sizes",
            move || {
                let (rs, _) = size_name(sw_size.get());
                format!(
                    "hero::switch(\"Enable notifications\")\n    .size({rs})\n    .checked({})\n    .disabled({})",
                    dark_sync.get(),
                    sw_disabled.get()
                )
            },
            move || {
                let (_, ts) = size_name(sw_size.get());
                format!(
                    "<Switch size=\"{ts}\" isSelected={{{}}} isDisabled={{{}}}>\n  Enable notifications\n</Switch>",
                    dark_sync.get(),
                    sw_disabled.get()
                )
            },
            move || sw_size.get() != HeroSize::Md || sw_disabled.get() || !dark_sync.get(),
            move || {
                sw_size.set(HeroSize::Md);
                sw_disabled.set(false);
                dark_sync.set(true);
            },
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .child(
                        hero::switch("Enable notifications")
                            .size(move || sw_size.get())
                            .checked(move || dark_sync.get())
                            .disabled(move || sw_disabled.get())
                            .on_change(move |ev: &ToggleChangeEvent| {
                                let ToggleChangeEvent::Change { checked } = ev;
                                dark_sync.set(*checked);
                            }),
                    )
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
                        hero::switch("Large")
                            .size(HeroSize::Lg)
                            .checked(move || silent.get())
                            .on_change(move |ev: &ToggleChangeEvent| {
                                let ToggleChangeEvent::Change { checked } = ev;
                                silent.set(*checked);
                            }),
                    )
            },
            move || {
                view()
                    .flex_col()
                    .gap_4()
                    .child(crate::components::control_segmented(
                        "size",
                        sw_size,
                        &[
                            ("sm", HeroSize::Sm),
                            ("md", HeroSize::Md),
                            ("lg", HeroSize::Lg),
                        ],
                    ))
                    .child(crate::components::control_switch("isSelected", dark_sync))
                    .child(crate::components::control_switch("isDisabled", sw_disabled))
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
