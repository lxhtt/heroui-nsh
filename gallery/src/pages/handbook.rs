//! 1:1 bilingual interactive Handbook pages mirroring official HeroUI v3
//! `.ref/heroui/apps/docs/content/docs/{en,cn}/react/getting-started/(handbook)/`:
//! `colors`, `theming`, `dark-mode`, `styling`, `animation`, `composition`.
//!
//! Every interactive preview drives the real `heroui_nsh` systems directly
//! (`theme`, `styles`, `motion`, `composition`).

use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::{doc_header, preview_section};
use crate::i18n::tr;

fn swatch_card(
    name: &'static str,
    hex_fn: fn(hero::HeroTheme) -> Rgba,
    fg_fn: fn(hero::HeroTheme) -> Rgba,
    note: &'static str,
) -> impl IntoElement {
    view()
        .w(px(164.0))
        .flex_col()
        .rounded(move || px(hero::active_theme().radius_xl()))
        .border(px(1.0))
        .border_color(move || hero::active_theme().border)
        .overflow_hidden()
        .bg(move || hero::active_theme().surface)
        .child(
            view()
                .h(px(64.0))
                .px_3()
                .py_2()
                .justify_end()
                .bg(move || hex_fn(hero::active_theme()))
                .child(
                    text(move || {
                        let t = hero::active_theme();
                        format!("{:.1}:1", hero::contrast_ratio(fg_fn(t), hex_fn(t)))
                    })
                    .text_size(px(11.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(move || fg_fn(hero::active_theme())),
                ),
        )
        .child(
            view()
                .flex_col()
                .gap(px(2.0))
                .p(px(10.0))
                .child(
                    text(name)
                        .text_size(px(12.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(move || hero::active_theme().foreground),
                )
                .child(
                    text(note)
                        .text_size(px(11.0))
                        .text_color(move || hero::active_theme().muted),
                ),
        )
}

fn swatch_row(items: Vec<AnyElement>) -> impl IntoElement {
    let mut row = view().flex_row().flex_wrap().gap_3();
    for item in items {
        row = row.child(item);
    }
    row
}

pub fn colors() -> impl IntoElement {
    let vibrant = signal(hero::theme_overrides().vibrant_palette.unwrap_or(false));
    view()
        .flex_col()
        .gap_8()
        .child(doc_header(
            "handbook-colors",
            "Colors",
            "Color palette and theming system for HeroUI v3",
            false,
        ))
        .child(preview_section(
            "Accent & Status",
            r#"let theme = hero::active_theme();
let custom = hero::oklch_to_rgba(0.6204, 0.195, 253.83);
let soft_fg = hero::mix_oklab_css(theme.accent, 0.70, theme.foreground, 0.30);
let ratio = hero::contrast_ratio(theme.foreground, theme.surface);
hero::set_vibrant_palette(true);"#,
            r##"import { HeroUI } from "heroui-nsh";

HeroUI.setVibrantPalette(true);
HeroUI.setAccent("#0485F7", "#FCFCFC");"##,
            move || {
                view()
                    .flex_col()
                    .gap_4()
                    .child(
                        hero::switch(move || {
                            tr(
                                "Vibrant Palette ([data-vibrant-palette=\"true\"])",
                                "鲜艳色板 ([data-vibrant-palette=\"true\"])",
                            )
                        })
                        .checked(move || vibrant.get())
                        .on_change(move |ev: &hero::ToggleChangeEvent| {
                            let hero::ToggleChangeEvent::Change { checked } = *ev;
                            vibrant.set(checked);
                            hero::set_vibrant_palette(checked);
                        }),
                    )
                    .child(swatch_row(vec![
                        swatch_card(
                            "accent",
                            |t| t.accent,
                            |t| t.accent_foreground,
                            "oklch(0.6204 0.195 253.83)",
                        )
                        .into_element(),
                        swatch_card(
                            "accent-hover",
                            |t| t.accent_hover,
                            |t| t.accent_foreground,
                            "90% / 10% oklab",
                        )
                        .into_element(),
                        swatch_card(
                            "accent-soft",
                            |t| t.accent_soft,
                            |t| t.accent_soft_foreground,
                            "15% L / 12% D",
                        )
                        .into_element(),
                        swatch_card(
                            "success",
                            |t| t.success,
                            |t| t.success_foreground,
                            "oklch(0.7329 0.1935 150.81)",
                        )
                        .into_element(),
                        swatch_card(
                            "warning",
                            |t| t.warning,
                            |t| t.warning_foreground,
                            "oklch(0.7819 0.1585 72.33)",
                        )
                        .into_element(),
                        swatch_card(
                            "danger",
                            |t| t.danger,
                            |t| t.danger_foreground,
                            "oklch(0.6532 0.2328 25.74)",
                        )
                        .into_element(),
                        swatch_card(
                            "danger-soft",
                            |t| t.danger_soft,
                            |t| t.danger_soft_foreground,
                            "15% alpha L & D",
                        )
                        .into_element(),
                    ]))
            },
        ))
        .child(preview_section(
            "Background & Surface",
            r#"let t = hero::active_theme();
// Surface elevation tiers (dark mode grows progressively lighter):
// background -> surface -> surface_secondary -> surface_tertiary"#,
            r#"<Surface variant="default" />
<Surface variant="secondary" />
<Surface variant="tertiary" />"#,
            || {
                swatch_row(vec![
                    swatch_card(
                        "background",
                        |t| t.background,
                        |t| t.foreground,
                        "page canvas",
                    )
                    .into_element(),
                    swatch_card("surface", |t| t.surface, |t| t.surface_foreground, "tier 1")
                        .into_element(),
                    swatch_card(
                        "surface-secondary",
                        |t| t.surface_secondary,
                        |t| t.surface_secondary_foreground,
                        "tier 2",
                    )
                    .into_element(),
                    swatch_card(
                        "surface-tertiary",
                        |t| t.surface_tertiary,
                        |t| t.surface_tertiary_foreground,
                        "tier 3",
                    )
                    .into_element(),
                    swatch_card(
                        "overlay",
                        |t| t.overlay,
                        |t| t.overlay_foreground,
                        "floating",
                    )
                    .into_element(),
                    swatch_card(
                        "default",
                        |t| t.default,
                        |t| t.default_foreground,
                        "neutral",
                    )
                    .into_element(),
                    swatch_card("muted", |t| t.muted, |t| t.background, "secondary text")
                        .into_element(),
                    swatch_card(
                        "segment",
                        |t| t.segment,
                        |t| t.segment_foreground,
                        "active pill",
                    )
                    .into_element(),
                ])
            },
        ))
        .child(preview_section(
            "Form Field & Separator",
            r#"let t = hero::active_theme();
// field_hover: color-mix(in oklab, field 90%, foreground 2%)
// field_border_hover: 88% / 10%; field_border_focus: 74% / 22%"#,
            r#"// Automatic via active_theme() on every Input, TextField, Separator"#,
            || {
                swatch_row(vec![
                    swatch_card(
                        "field-background",
                        |t| t.field_background,
                        |t| t.field_foreground,
                        "input base",
                    )
                    .into_element(),
                    swatch_card("border", |t| t.border, |t| t.foreground, "1px border")
                        .into_element(),
                    swatch_card("separator", |t| t.separator, |t| t.foreground, "divider")
                        .into_element(),
                    swatch_card("focus", |t| t.focus, |t| t.accent_foreground, "focus-ring")
                        .into_element(),
                ])
            },
        ))
}

pub fn theming() -> impl IntoElement {
    let active_name = signal(hero::theme_name().to_string());
    let radius = signal(hero::active_theme().radius);

    hero::register_theme(
        "violet",
        hero::HeroThemeOverrides {
            accent: Some(hero::hex_rgba(0x7c3aedff)),
            accent_foreground: Some(hero::hex_rgba(0xfcfcfcff)),
            ..Default::default()
        },
    );
    hero::register_theme(
        "emerald",
        hero::HeroThemeOverrides {
            accent: Some(hero::hex_rgba(0x10b981ff)),
            accent_foreground: Some(hero::hex_rgba(0x18181bff)),
            ..Default::default()
        },
    );
    hero::register_theme(
        "rose",
        hero::HeroThemeOverrides {
            accent: Some(hero::hex_rgba(0xf43f5eff)),
            accent_foreground: Some(hero::hex_rgba(0xfcfcfcff)),
            ..Default::default()
        },
    );

    view()
        .flex_col()
        .gap_8()
        .child(doc_header(
            "handbook-theming",
            "Theming",
            "Customize HeroUI's design system with tokens and theme overrides",
            false,
        ))
        .child(preview_section(
            "Named Themes & Radius Scale",
            r#"use heroui_nsh as hero;

hero::register_theme(
    "violet",
    hero::HeroThemeOverrides {
        accent: Some(hero::hex_rgba(0x7c3aedff)),
        radius: Some(12.0),
        ..Default::default()
    },
);
hero::set_theme_name("violet");
hero::set_radius(12.0);"#,
            r#"import { HeroUI } from "heroui-nsh";

HeroUI.setTheme("violet");
HeroUI.setRadius(12);
HeroUI.resetTheme();"#,
            move || {
                let mut theme_row = view().flex_row().flex_wrap().gap_2();
                for (key, lbl_en, lbl_zh) in [
                    ("default", "Default", "默认"),
                    ("violet", "Violet", "紫罗兰"),
                    ("emerald", "Emerald", "翡翠绿"),
                    ("rose", "Rose", "玫瑰红"),
                ] {
                    theme_row = theme_row.child(
                        hero::button(move || tr(lbl_en, lbl_zh))
                            .size(hero::ButtonSize::Sm)
                            .variant(move || {
                                if active_name.get() == key {
                                    hero::ButtonVariant::Primary
                                } else {
                                    hero::ButtonVariant::Secondary
                                }
                            })
                            .on_press(move || {
                                hero::set_theme_name(key);
                                active_name.set(key.to_string());
                            }),
                    );
                }

                let mut rad_row = view().flex_row().flex_wrap().gap_2();
                for r in [0.0_f32, 4.0, 8.0, 12.0, 16.0] {
                    rad_row = rad_row.child(
                        hero::button(format!("{r:.0}px"))
                            .size(hero::ButtonSize::Sm)
                            .variant(move || {
                                if (radius.get() - r).abs() < 0.1 {
                                    hero::ButtonVariant::Primary
                                } else {
                                    hero::ButtonVariant::Tertiary
                                }
                            })
                            .on_press(move || {
                                hero::set_radius(r);
                                radius.set(r);
                            }),
                    );
                }

                view()
                    .flex_col()
                    .gap_4()
                    .child(theme_row)
                    .child(rad_row)
                    .child(
                        view()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap_3()
                            .child(hero::button(move || tr("Primary Action", "主要操作")))
                            .child(
                                hero::chip(move || tr("Status Chip", "状态标签"))
                                    .color(hero::ChipColor::Accent),
                            )
                            .child(
                                hero::input_field().full_width(false).placeholder(move || {
                                    tr("field-radius = 1.5×", "表单圆角 = 1.5×")
                                }),
                            )
                            .child(
                                hero::button(move || tr("Reset Default", "恢复默认"))
                                    .variant(hero::ButtonVariant::Outline)
                                    .on_press(move || {
                                        hero::reset_theme_overrides();
                                        active_name.set("default".to_string());
                                        radius.set(8.0);
                                    }),
                            ),
                    )
            },
        ))
}

pub fn dark_mode() -> impl IntoElement {
    view()
        .flex_col()
        .gap_8()
        .child(doc_header(
            "handbook-dark-mode",
            "Dark Mode",
            "Add light, dark, and system theme switching to HeroUI v3",
            false,
        ))
        .child(preview_section(
            "System / Light / Dark",
            r#"hero::set_theme_preference(HeroThemePreference::System);
hero::set_theme_preference(HeroThemePreference::Light);
hero::set_theme_preference(HeroThemePreference::Dark);"#,
            r#"import { HeroUI } from "heroui-nsh";

HeroUI.setPreference("system");
HeroUI.setPreference("light");
HeroUI.setPreference("dark");"#,
            || {
                let btn = |p: hero::HeroThemePreference, en: &'static str, zh: &'static str| {
                    hero::button(move || tr(en, zh))
                        .size(hero::ButtonSize::Sm)
                        .variant(move || {
                            if hero::theme_preference() == p {
                                hero::ButtonVariant::Primary
                            } else {
                                hero::ButtonVariant::Secondary
                            }
                        })
                        .on_press(move || {
                            hero::set_theme_preference(p);
                        })
                };
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap_2()
                    .child(btn(hero::HeroThemePreference::System, "System", "跟随系统"))
                    .child(btn(hero::HeroThemePreference::Light, "Light", "浅色"))
                    .child(btn(hero::HeroThemePreference::Dark, "Dark", "深色"))
            },
        ))
        .child(preview_section(
            "Scoped Light & Dark Subtrees",
            r#"hero::theme_provider()
    .mode("dark")
    .child(hero::card().child(hero::button("Isolated Dark")));"#,
            r#"import { ThemeProvider, Button } from "heroui-nsh";

<ThemeProvider mode="dark">
  <Button label="Isolated Dark" />
</ThemeProvider>"#,
            || {
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap_4()
                    .child(
                        hero::theme_provider().mode("light").child(
                            view()
                                .w(px(280.0))
                                .p_5()
                                .rounded(px(16.0))
                                .border(px(1.0))
                                .border_color(move || hero::active_theme().border)
                                .flex_col()
                                .gap_3()
                                .child(
                                    text(move || tr("Forced Light Subtree", "强制浅色子树"))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(move || hero::active_theme().foreground),
                                )
                                .child(
                                    text(move || tr("Backdrop opacity: 0.5", "遮罩透明度: 0.5"))
                                        .text_size(px(13.0))
                                        .text_color(move || hero::active_theme().muted),
                                )
                                .child(hero::button(move || tr("Light Button", "浅色按钮"))),
                        ),
                    )
                    .child(
                        hero::theme_provider().mode("dark").child(
                            view()
                                .w(px(280.0))
                                .p_5()
                                .rounded(px(16.0))
                                .border(px(1.0))
                                .border_color(move || hero::active_theme().border)
                                .flex_col()
                                .gap_3()
                                .child(
                                    text(move || tr("Forced Dark Subtree", "强制深色子树"))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(move || hero::active_theme().foreground),
                                )
                                .child(
                                    text(move || tr("Backdrop opacity: 0.6", "遮罩透明度: 0.6"))
                                        .text_size(px(13.0))
                                        .text_color(move || hero::active_theme().muted),
                                )
                                .child(hero::button(move || tr("Dark Button", "深色按钮"))),
                        ),
                    )
            },
        ))
}

pub fn styling() -> impl IntoElement {
    let invalid = signal(false);
    let disabled = signal(false);

    view()
        .flex_col()
        .gap_8()
        .child(doc_header(
            "handbook-styling",
            "Styling",
            "Style HeroUI components with utilities, states, and SlotStyle overrides",
            false,
        ))
        .child(preview_section(
            "Surface Hierarchy",
            r#"hero::surface().variant(SurfaceVariant::Default)
hero::surface().variant(SurfaceVariant::Secondary)
hero::surface().variant(SurfaceVariant::Tertiary)"#,
            r#"<Surface variant="default">...</Surface>
<Surface variant="secondary">...</Surface>
<Surface variant="tertiary">...</Surface>"#,
            || {
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap_3()
                    .child(
                        hero::surface()
                            .variant(hero::SurfaceVariant::Default)
                            .child(text("Default")),
                    )
                    .child(
                        hero::surface()
                            .variant(hero::SurfaceVariant::Secondary)
                            .child(text("Secondary")),
                    )
                    .child(
                        hero::surface()
                            .variant(hero::SurfaceVariant::Tertiary)
                            .child(text("Tertiary")),
                    )
            },
        ))
        .child(preview_section(
            "State-Based Styling",
            r#"hero::input_field()
    .invalid(move || invalid.get())
    .disabled(move || disabled.get());"#,
            r#"<Input invalid={invalid} disabled={disabled} />"#,
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .child(
                        view()
                            .flex_row()
                            .flex_wrap()
                            .gap_4()
                            .child(
                                hero::switch(move || tr("Invalid field ring", "校验错误环"))
                                    .checked(move || invalid.get())
                                    .on_change(move |ev: &hero::ToggleChangeEvent| {
                                        let hero::ToggleChangeEvent::Change { checked } = *ev;
                                        invalid.set(checked);
                                    }),
                            )
                            .child(
                                hero::switch(move || {
                                    tr("Disabled opacity (0.5)", "禁用透明度 (0.5)")
                                })
                                .checked(move || disabled.get())
                                .on_change(
                                    move |ev: &hero::ToggleChangeEvent| {
                                        let hero::ToggleChangeEvent::Change { checked } = *ev;
                                        disabled.set(checked);
                                    },
                                ),
                            ),
                    )
                    .child(
                        hero::input_field()
                            .full_width(false)
                            .invalid(move || invalid.get())
                            .disabled(move || disabled.get())
                            .placeholder(move || tr("Try hover / focus", "尝试悬停 / 聚焦")),
                    )
            },
        ))
        .child(preview_section(
            "SlotStyle Override",
            r#"let style = hero::SlotStyle::new()
    .bg(hero::hex_rgba(0x7c3aed22))
    .border(hero::hex_rgba(0x7c3aedff), 1.0)
    .radius(14.0);
style.apply(view().px_4().py_3());"#,
            r#"// Mapped 1:1 to src/styles.rs utilities:
// apply_focus_ring, apply_focus_field_ring, apply_invalid_field_ring,
// apply_disabled, apply_shadow(ShadowTier::{Surface, Field, Overlay})"#,
            || {
                hero::SlotStyle::new()
                    .bg(hero::hex_rgba(0x7c3aed22))
                    .border(hero::hex_rgba(0x7c3aedff), 1.0)
                    .radius(14.0)
                    .apply(view().px_4().py_3().self_start().child(text(move || {
                        tr(
                            "Styled via SlotStyle without altering internal logic",
                            "通过 SlotStyle 覆写视觉而不破坏内部逻辑",
                        )
                    })))
            },
        ))
}

pub fn animation() -> impl IntoElement {
    let pref = signal(hero::motion_preference());
    let skel_mode = signal(hero::active_theme().skeleton_animation);

    view()
        .flex_col()
        .gap_8()
        .child(doc_header(
            "handbook-animation",
            "Animation",
            "Add smooth animations and transitions to HeroUI v3 components",
            false,
        ))
        .child(preview_section(
            "Motion Preference",
            r#"hero::set_motion_preference(MotionPreference::Reduced);
hero::motion_provider()
    .preference(MotionPreference::Full)
    .child(hero::spinner());"#,
            r#"import { HeroUI, MotionProvider, Spinner } from "heroui-nsh";

HeroUI.setMotionPreference("reduced");
<MotionProvider preference="full"><Spinner /></MotionProvider>"#,
            move || {
                let mode_btn = |p: hero::MotionPreference, en: &'static str, zh: &'static str| {
                    hero::button(move || tr(en, zh))
                        .size(hero::ButtonSize::Sm)
                        .variant(move || {
                            if pref.get() == p {
                                hero::ButtonVariant::Primary
                            } else {
                                hero::ButtonVariant::Secondary
                            }
                        })
                        .on_press(move || {
                            hero::set_motion_preference(p);
                            pref.set(p);
                        })
                };
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap_2()
                    .child(mode_btn(
                        hero::MotionPreference::System,
                        "System",
                        "跟随系统",
                    ))
                    .child(mode_btn(
                        hero::MotionPreference::Full,
                        "Full Motion",
                        "完整动效",
                    ))
                    .child(mode_btn(
                        hero::MotionPreference::Reduced,
                        "Reduced",
                        "减弱动效",
                    ))
            },
        ))
        .child(preview_section(
            "Skeleton & Toast Motion",
            r#"hero::set_skeleton_animation(HeroSkeletonAnimation::Shimmer);
hero::push_toast("Smooth fluid enter", "350ms ease-out-fluid", HeroColor::Accent);"#,
            r#"HeroUI.setSkeletonAnimation("shimmer");"#,
            move || {
                let sk_btn =
                    |m: hero::HeroSkeletonAnimation, en: &'static str, zh: &'static str| {
                        hero::button(move || tr(en, zh))
                            .size(hero::ButtonSize::Sm)
                            .variant(move || {
                                if skel_mode.get() == m {
                                    hero::ButtonVariant::Primary
                                } else {
                                    hero::ButtonVariant::Tertiary
                                }
                            })
                            .on_press(move || {
                                hero::set_skeleton_animation(m);
                                skel_mode.set(m);
                            })
                    };
                view()
                    .flex_col()
                    .gap_4()
                    .child(
                        view()
                            .flex_row()
                            .flex_wrap()
                            .gap_2()
                            .child(sk_btn(
                                hero::HeroSkeletonAnimation::Shimmer,
                                "Shimmer",
                                "微光",
                            ))
                            .child(sk_btn(hero::HeroSkeletonAnimation::Pulse, "Pulse", "脉冲"))
                            .child(sk_btn(hero::HeroSkeletonAnimation::None, "None", "无")),
                    )
                    .child(
                        view()
                            .w(px(260.0))
                            .p_4()
                            .rounded(move || px(hero::active_theme().radius_2xl()))
                            .bg(move || hero::active_theme().surface)
                            .border(px(1.0))
                            .border_color(move || hero::active_theme().border)
                            .flex_col()
                            .gap_2()
                            .child(hero::skeleton().loaded(false).height(16.0).animation_type(
                                move || match skel_mode.get() {
                                    hero::HeroSkeletonAnimation::Shimmer => {
                                        hero::SkeletonAnimationType::Shimmer
                                    }
                                    hero::HeroSkeletonAnimation::Pulse => {
                                        hero::SkeletonAnimationType::Pulse
                                    }
                                    hero::HeroSkeletonAnimation::None => {
                                        hero::SkeletonAnimationType::None
                                    }
                                },
                            ))
                            .child(
                                hero::skeleton()
                                    .loaded(false)
                                    .width(170.0)
                                    .height(12.0)
                                    .animation_type(move || match skel_mode.get() {
                                        hero::HeroSkeletonAnimation::Shimmer => {
                                            hero::SkeletonAnimationType::Shimmer
                                        }
                                        hero::HeroSkeletonAnimation::Pulse => {
                                            hero::SkeletonAnimationType::Pulse
                                        }
                                        hero::HeroSkeletonAnimation::None => {
                                            hero::SkeletonAnimationType::None
                                        }
                                    }),
                            ),
                    )
                    .child(
                        hero::button(move || tr("Trigger Animated Toast", "触发动画 Toast"))
                            .on_press(|| {
                                hero::push_toast(
                                    tr("Smooth fluid enter", "流畅滑入动画"),
                                    "350ms cubic-bezier(0.32, 0.72, 0, 1)",
                                    hero::HeroColor::Accent,
                                );
                            }),
                    )
            },
        ))
}

pub fn composition() -> impl IntoElement {
    let required = signal(true);
    let disabled = signal(false);
    let email = signal(String::new());
    let err = signal(String::new());

    view()
        .flex_col()
        .gap_8()
        .child(doc_header(
            "handbook-composition",
            "Composition",
            "Build flexible UI with component composition patterns",
            false,
        ))
        .child(preview_section(
            "Compound Components",
            r#"hero::card().child(
    hero::text_field()
        .required(true)
        .disabled(false)
        .child(hero::label().text("Email address"))
        .child(hero::input_field().placeholder("name@example.com"))
        .child(hero::description().text("Inherited via FieldContext.")),
);"#,
            r#"<Card>
  <TextField required>
    <Label text="Email address" />
    <Input placeholder="name@example.com" />
    <Description text="Inherited via FieldContext." />
  </TextField>
</Card>"#,
            move || {
                hero::card().child(
                    view()
                        .flex_col()
                        .gap_4()
                        .w(px(360.0))
                        .max_w(px(420.0))
                        .child(
                            view()
                                .flex_row()
                                .flex_wrap()
                                .gap_4()
                                .child(
                                    hero::switch(move || tr("Required", "必填"))
                                        .checked(move || required.get())
                                        .on_change(move |ev: &hero::ToggleChangeEvent| {
                                            let hero::ToggleChangeEvent::Change { checked } = *ev;
                                            required.set(checked);
                                        }),
                                )
                                .child(
                                    hero::switch(move || tr("Disabled", "禁用"))
                                        .checked(move || disabled.get())
                                        .on_change(move |ev: &hero::ToggleChangeEvent| {
                                            let hero::ToggleChangeEvent::Change { checked } = *ev;
                                            disabled.set(checked);
                                        }),
                                ),
                        )
                        .child(
                            hero::text_field()
                                .required(move || required.get())
                                .disabled(move || disabled.get())
                                .error(move || err.get())
                                .child(hero::label(move || tr("Email address", "电子邮箱")))
                                .child(
                                    hero::input_field()
                                        .value(move || email.get())
                                        .placeholder("name@example.com")
                                        .on_change(move |ev: &hero::InputEvent| {
                                            if let hero::InputEvent::Change { value } = ev {
                                                email.set(value.to_string());
                                                if !value.is_empty() && !value.contains('@') {
                                                    err.set(
                                                        tr(
                                                            "Enter a valid email",
                                                            "请输入有效的邮箱",
                                                        )
                                                        .to_string(),
                                                    );
                                                } else {
                                                    err.set(String::new());
                                                }
                                            }
                                        }),
                                )
                                .child(hero::description(move || {
                                    tr(
                                        "Inherited via FieldContext & SurfaceContext.",
                                        "状态通过 FieldContext 与 SurfaceContext 自动继承。",
                                    )
                                })),
                        ),
                )
            },
        ))
}
