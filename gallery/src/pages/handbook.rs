//! 1:1 bilingual interactive Handbook pages mirroring official HeroUI v3
//! `.ref/heroui/apps/docs/content/docs/{en,cn}/react/getting-started/(handbook)/`:
//! `colors`, `theming`, `dark-mode`, `styling`, `animation`, `composition`.
//!
//! Every interactive preview drives the real `heroui_nsh` systems directly
//! (`theme`, `styles`, `motion`, `composition`).

use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::preview_section;
use crate::i18n::tr;

use crate::docs_ref::{
    HandbookColorSection, HandbookColorSideBySide, HandbookColorSwatch, HandbookColorValue,
};

fn color_token(theme: hero::HeroTheme, token: &str) -> Option<Rgba> {
    Some(match token {
        "--accent" => theme.accent,
        "--accent-foreground" => theme.accent_foreground,
        "--backdrop" => theme.backdrop,
        "--background" => theme.background,
        "--black" => theme.black,
        "--border" => theme.border,
        "--danger" => theme.danger,
        "--danger-foreground" => theme.danger_foreground,
        "--default" => theme.default,
        "--default-foreground" => theme.default_foreground,
        "--eclipse" => theme.eclipse,
        "--field-background" => theme.field_background,
        "--field-foreground" => theme.field_foreground,
        "--field-placeholder" => theme.field_placeholder,
        "--foreground" => theme.foreground,
        "--link" => theme.link,
        "--muted" => theme.muted,
        "--overlay" => theme.overlay,
        "--segment" => theme.segment,
        "--separator" => theme.separator,
        "--snow" => theme.snow,
        "--success" => theme.success,
        "--success-foreground" => theme.success_foreground,
        "--surface" => theme.surface,
        "--surface-foreground" => theme.surface_foreground,
        "--surface-secondary" => theme.surface_secondary,
        "--surface-tertiary" => theme.surface_tertiary,
        "--warning" => theme.warning,
        "--warning-foreground" => theme.warning_foreground,
        "--white" => theme.white,
        "transparent" => hero::with_alpha(theme.black, 0.0),
        _ => return None,
    })
}

// The MDX swatch props use only var() and two-stop OKLab mixes with explicit weights.
fn color_value(theme: hero::HeroTheme, value: &str) -> Option<Rgba> {
    if let Some(token) = value.strip_prefix("var(").and_then(|s| s.strip_suffix(')')) {
        return color_token(theme, token);
    }
    if let Some(mix) = value
        .strip_prefix("color-mix(in oklab, ")
        .and_then(|s| s.strip_suffix(')'))
    {
        let (a, b) = mix.split_once(", ")?;
        let (color, weight) = a.rsplit_once(' ')?;
        let a = color_value(theme, color)?;
        let wa = weight.strip_suffix('%')?.parse::<f32>().ok()? / 100.0;
        let (b, wb) = if let Some((color, weight)) = b.rsplit_once(' ') {
            (
                color_value(theme, color)?,
                weight.strip_suffix('%')?.parse::<f32>().ok()? / 100.0,
            )
        } else {
            (color_value(theme, b)?, 1.0 - wa)
        };
        return Some(hero::mix_oklab_css(a, wa, b, wb));
    }
    color_token(theme, value)
}

fn resolved(theme: hero::HeroTheme, value: HandbookColorValue) -> Rgba {
    let source = value.css_value.unwrap_or(value.variable);
    color_value(theme, source).unwrap_or(theme.background)
}

fn oklch_text(color: Rgba) -> String {
    let lab = hero::rgba_to_oklab(color);
    let chroma = lab.a.hypot(lab.b);
    let hue = if chroma < 0.00005 {
        0.0
    } else {
        lab.b.atan2(lab.a).to_degrees().rem_euclid(360.0)
    };
    let number = |v: f32| ((v * 10_000.0).round() / 10_000.0).to_string();
    let alpha = if color.a < 1.0 {
        format!(" / {}", number(color.a))
    } else {
        String::new()
    };
    format!(
        "oklch({} {} {}{alpha})",
        number(lab.l),
        number(chroma),
        number(hue)
    )
}

fn color_label_color(theme: hero::HeroTheme, value: HandbookColorValue) -> Rgba {
    let color = resolved(theme, value);
    let black = hero::contrast_ratio_on(theme.black, color, theme.surface);
    let white = hero::contrast_ratio_on(theme.white, color, theme.surface);
    if black >= white {
        theme.black
    } else {
        theme.white
    }
}

fn wide() -> bool {
    nsh_core::element::window().width.0 >= 640.0
}

fn flow(horizontal: bool) -> View {
    if horizontal {
        view().flex_row()
    } else {
        view().flex_col()
    }
}

fn swatch(
    label: (&'static str, &'static str),
    mode_label: Option<&'static str>,
    value: HandbookColorValue,
    border: bool,
    height: f32,
) -> impl IntoElement {
    let t = hero::active_theme();
    let fill = resolved(t, value);
    let foreground = color_label_color(t, value);
    let content = move || {
        tr(
            value.tooltip_en.unwrap_or(value.variable),
            value.tooltip_cn.unwrap_or(value.variable),
        )
    };
    let mut labels = view().flex_col().min_w(px(0.0)).child(
        text(move || tr(label.0, label.1))
            .text_size(px(if mode_label.is_some() { 18.0 } else { 14.0 }))
            .font_weight(FontWeight::MEDIUM)
            .text_color(foreground),
    );
    if !wide() {
        labels = labels.child(
            text(move || content().split(':').next().unwrap_or(value.variable))
                .font_family(crate::highlight::MONO_FONT)
                .text_size(px(10.0))
                .text_color(hero::with_alpha(foreground, 0.6)),
        );
    }
    let mut tile = view()
        .flex_row()
        .min_h(px(height))
        .items_center()
        .justify_between()
        .gap_2()
        .px_4()
        .py_2()
        .rounded(px(t.radius_xl()))
        .bg(fill)
        .cursor_pointer()
        .role(AccessibilityRole::Button)
        .focusable(true)
        .focus_visible(move |s| s.outline(px(2.0)).outline_color(t.focus))
        .on_press(move || {
            spawn(async move {
                let value = oklch_text(fill);
                if set_clipboard_text(&value).await != ClipboardWrite::Failed {
                    hero::push_toast(
                        tr("Copied color value", "已复制颜色值"),
                        value,
                        hero::HeroColor::Success,
                    );
                }
            });
        })
        .child(labels);
    if border {
        tile = tile.border(px(1.0)).border_color(t.border);
    }
    if let Some(mode) = mode_label {
        tile = tile.child(
            text(mode)
                .text_size(px(12.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(foreground),
        );
    }
    view().flex_col().flex_1().min_w(px(0.0)).child(
        hero::tooltip(content)
            .delay(0.0)
            .full_width(true)
            .child(tile.w_full()),
    )
}

fn mode_label(mode: hero::HeroThemeMode) -> &'static str {
    match mode {
        hero::HeroThemeMode::Light => "Light",
        hero::HeroThemeMode::Dark => "Dark",
    }
}

fn theme_chip(mode: hero::HeroThemeMode) -> impl IntoElement {
    view()
        .self_start()
        .child(hero::chip(mode_label(mode)).size(hero::ChipSize::Sm).child(
            crate::components::icon_gear(hero::active_theme().foreground, 14.0),
        ))
}

fn swatch_row(swatches: &'static [HandbookColorSwatch]) -> View {
    swatches.iter().fold(flow(wide()).gap_2(), |row, item| {
        row.child(swatch(
            (item.label_en, item.label_cn),
            None,
            item.value,
            item.border,
            56.0,
        ))
    })
}

fn color_group(label: impl IntoElement, value: HandbookColorValue) -> View {
    let t = hero::active_theme();
    view()
        .flex_col()
        .flex_1()
        .min_w(px(0.0))
        .gap(px(6.0))
        .p_3()
        .rounded(px(t.radius_xl()))
        .bg(hero::composite_over(resolved(t, value), t.surface))
        .child(label)
}

fn side_by_side(section: HandbookColorSideBySide, mode: hero::HeroThemeMode) -> impl IntoElement {
    hero::theme_scope(mode, move || {
        let t = hero::active_theme();
        let name = (section.name_en, section.name_cn);
        let base = color_group(
            text(move || tr(name.0, name.1))
                .font_weight(FontWeight::MEDIUM)
                .text_color(color_label_color(t, section.base)),
            section.base,
        )
        .child(swatch(("Hover", "Hover"), None, section.hover, false, 40.0))
        .child(swatch(
            ("Foreground", "Foreground"),
            None,
            section.foreground,
            false,
            40.0,
        ));
        let mut parts = flow(wide() && section.soft.is_some()).gap_2().child(base);
        if let Some(soft) = section.soft {
            parts = parts.child(
                color_group(
                    text(move || format!("{} Soft", tr(name.0, name.1)))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.foreground),
                    soft.base,
                )
                .child(swatch(("Hover", "Hover"), None, soft.hover, true, 40.0))
                .child(swatch(
                    ("Foreground", "Foreground"),
                    None,
                    soft.foreground,
                    false,
                    40.0,
                )),
            );
        }
        view()
            .flex_col()
            .flex_1()
            .min_w(px(0.0))
            .gap_2()
            .child(swatch(
                name,
                Some(mode_label(mode)),
                section.base,
                false,
                52.0,
            ))
            .child(parts)
    })
}

pub(crate) fn color_section(section: HandbookColorSection) -> AnyElement {
    use hero::HeroThemeMode::{Dark, Light};
    match section {
        HandbookColorSection::SideBySide(section) => flow(wide())
            .gap_4()
            .child(
                view()
                    .flex_1()
                    .min_w(px(0.0))
                    .child(side_by_side(section, Light)),
            )
            .child(
                view()
                    .flex_1()
                    .min_w(px(0.0))
                    .child(side_by_side(section, Dark)),
            )
            .into_element(),
        HandbookColorSection::Stacked { light, dark } => view()
            .flex_col()
            .gap_2()
            .child(hero::theme_scope(Light, move || {
                view()
                    .flex_col()
                    .gap_2()
                    .child(theme_chip(Light))
                    .child(swatch_row(light))
            }))
            .child(hero::theme_scope(Dark, move || {
                view()
                    .flex_col()
                    .gap_2()
                    .child(theme_chip(Dark))
                    .child(swatch_row(dark))
            }))
            .into_element(),
        HandbookColorSection::Primitive(items) => swatch_row(items).into_element(),
        HandbookColorSection::FormField(colors) => [Light, Dark]
            .into_iter()
            .fold(view().flex_col().gap_2(), |root, mode| {
                root.child(hero::theme_scope(mode, move || {
                    let t = hero::active_theme();
                    let bg = color_group(
                        hero::tooltip(move || {
                            tr(
                                colors.bg.tooltip_en.unwrap_or(colors.bg.variable),
                                colors.bg.tooltip_cn.unwrap_or(colors.bg.variable),
                            )
                        })
                        .child(text("Bg").text_color(color_label_color(t, colors.bg))),
                        colors.bg,
                    )
                    .border(px(1.0))
                    .border_color(t.border)
                    .child(swatch(
                        ("Hover", "Hover"),
                        None,
                        colors.bg_hover,
                        true,
                        40.0,
                    ))
                    .child(swatch(
                        ("Focus", "Focus"),
                        None,
                        colors.bg_focus,
                        true,
                        40.0,
                    ));
                    let other = flow(!wide())
                        .gap_2()
                        .child(swatch(
                            ("Placeholder", "Placeholder"),
                            None,
                            colors.placeholder,
                            true,
                            52.0,
                        ))
                        .child(swatch(
                            ("Foreground", "Foreground"),
                            None,
                            colors.foreground,
                            false,
                            52.0,
                        ));
                    let other = if wide() { other.w(px(160.0)) } else { other };
                    view()
                        .flex_col()
                        .gap_2()
                        .child(theme_chip(mode))
                        .child(flow(wide()).gap_2().child(bg).child(other))
                }))
            })
            .into_element(),
    }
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

    view().flex_col().gap_8().child(preview_section(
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
                            hero::input_field()
                                .full_width(false)
                                .placeholder(move || tr("field-radius = 1.5×", "表单圆角 = 1.5×")),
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
                    .child(hero::theme_scope(hero::HeroThemeMode::Light, || {
                        view()
                            .w(px(280.0))
                            .p_5()
                            .rounded(px(16.0))
                            .bg(move || hero::active_theme().surface)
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
                            .child(hero::button(move || tr("Light Button", "浅色按钮")))
                    }))
                    .child(hero::theme_scope(hero::HeroThemeMode::Dark, || {
                        view()
                            .w(px(280.0))
                            .p_5()
                            .rounded(px(16.0))
                            .bg(move || hero::active_theme().surface)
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
                            .child(hero::button(move || tr("Dark Button", "深色按钮")))
                    }))
            },
        ))
}

pub fn styling() -> impl IntoElement {
    let invalid = signal(false);
    let disabled = signal(false);

    view()
        .flex_col()
        .gap_8()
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

    view().flex_col().gap_8().child(preview_section(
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
                                                    tr("Enter a valid email", "请输入有效的邮箱")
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
