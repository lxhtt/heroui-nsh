//! Overview landing page and Themes token explorer matching HeroUI v3 `apps/docs`.

use hero::{
    ButtonSize, ButtonVariant, ChipColor, ChipSize, ChipVariant, HeroThemeMode, active_theme,
    parse_hex_color, set_accent, set_theme_mode, toggle_theme_mode,
};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::catalog::{CompId, GROUPS, entry};
use crate::components::{docs_tokens, swatch_card};
use crate::i18n::{category_label, comp_desc, comp_title, tr};

const ACCENT_PRESETS: &[(&str, &str)] = &[
    ("Default Blue", "#0485f7"),
    ("Violet", "#7c3aed"),
    ("Emerald", "#10b981"),
    ("Amber", "#f59e0b"),
    ("Rose", "#e11d48"),
    ("Slate", "#334155"),
];

pub fn render_overview(on_select: Signal<CompId>) -> impl IntoElement {
    let pct_full = Length::Definite(DefiniteLength::Fraction(Percentage(1.0)));

    let mut grid = view().flex_col().gap_8().w(pct_full);
    for group in GROUPS {
        let mut cards = view().flex_row().flex_wrap().gap_3().w(pct_full);
        for &id in group.items {
            let meta = entry(id);
            cards = cards.child(
                view()
                    .w(move || {
                        if nsh_core::element::window().width.0 < 640.0 {
                            pct_full
                        } else {
                            Length::from(px(268.0))
                        }
                    })
                    .p_4()
                    .gap_2()
                    .rounded(px(20.0))
                    .bg(move || docs_tokens().card)
                    .hover(move |s| s.bg(move || docs_tokens().item_active))
                    .transition_colors()
                    .duration(150.0)
                    .cursor_pointer()
                    .on_press(move || on_select.set(id))
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                text(move || comp_title(meta.slug, meta.title))
                                    .text_size(px(14.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(move || active_theme().foreground),
                            )
                            .child(if meta.css_only {
                                hero::chip("CSS")
                                    .color(ChipColor::Accent)
                                    .variant(ChipVariant::Soft)
                                    .size(ChipSize::Sm)
                                    .into_element()
                            } else {
                                view().into_element()
                            }),
                    )
                    .child(
                        text(move || comp_desc(meta.slug, meta.description))
                            .text_size(px(12.5))
                            .text_color(move || docs_tokens().fg_muted),
                    ),
            );
        }
        grid = grid.child(
            view()
                .flex_col()
                .gap_3()
                .w(pct_full)
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(
                            text(move || category_label(group.name))
                                .text_size(px(18.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(move || active_theme().foreground),
                        )
                        .child(
                            hero::chip(format!("{}", group.items.len()))
                                .color(ChipColor::Default)
                                .variant(ChipVariant::Soft)
                                .size(ChipSize::Sm),
                        ),
                )
                .child(cards),
        );
    }

    view()
        .flex_col()
        .gap_8()
        .w(pct_full)
        .child(
            view()
                .flex_col()
                .gap_4()
                .w(pct_full)
                .min_w(px(0.0))
                .p(move || {
                    if nsh_core::element::window().width.0 < 640.0 {
                        px(16.0)
                    } else {
                        px(24.0)
                    }
                })
                .rounded(px(24.0))
                .bg(move || docs_tokens().demo)
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_4()
                        .child(
                            view()
                                .flex_col()
                                .gap_2()
                                .w(pct_full)
                                .min_w(px(0.0))
                                .child(
                                    hero::chip("@heroui/styles 3.2.9 · 73/73 + header")
                                        .color(ChipColor::Accent)
                                        .variant(ChipVariant::Soft)
                                        .size(ChipSize::Sm),
                                )
                                .child(
                                    text(move || {
                                        tr(
                                            "Beautiful, fast, native HeroUI v3",
                                            "美观、快速、原生的 HeroUI v3",
                                        )
                                    })
                                        .text_size(px(22.0))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(move || active_theme().foreground),
                                )
                                .child(
                                    text(move || {
                                        tr(
                                            "One Rust implementation exporting both heroui_nsh::* builders and TSX #[native_module(\"heroui-nsh\")] components.",
                                            "同一份 Rust 实现同时导出 heroui_nsh::* 构造器与 TSX #[native_module(\"heroui-nsh\")] 组件。",
                                        )
                                    })
                                    .text_size(px(13.5))
                                    .text_color(move || docs_tokens().fg_muted),
                                ),
                        )
                        .child(
                            view()
                                .flex_row()
                                .gap_2()
                                .child(
                                    hero::button(move || tr("Browse Themes", "浏览主题"))
                                        .variant(ButtonVariant::Primary)
                                        .size(ButtonSize::Sm)
                                        .on_press(move || on_select.set(CompId::Themes)),
                                )
                                .child(
                                    hero::button(move || match active_theme().mode {
                                        HeroThemeMode::Light => tr("Dark Mode", "深色模式"),
                                        HeroThemeMode::Dark => tr("Light Mode", "浅色模式"),
                                    })
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(toggle_theme_mode),
                                ),
                        ),
                ),
        )
        .child(
            view()
                .flex_col()
                .gap_3()
                .child(
                    text(move || tr("Default Theme Preview", "默认主题预览"))
                        .text_size(px(18.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(move || active_theme().foreground),
                )
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .gap_3()
                        .child(swatch_card("accent", move || active_theme().accent))
                        .child(swatch_card("background", move || active_theme().background))
                        .child(swatch_card("surface", move || active_theme().surface))
                        .child(swatch_card("success", move || active_theme().success))
                        .child(swatch_card("warning", move || active_theme().warning))
                        .child(swatch_card("danger", move || active_theme().danger)),
                ),
        )
        .child(hero::separator())
        .child(grid)
}

pub fn render_themes() -> impl IntoElement {
    let pct_full = Length::Definite(DefiniteLength::Fraction(Percentage(1.0)));

    let mut presets = view().flex_row().flex_wrap().gap_3();
    for &(name, hex) in ACCENT_PRESETS {
        let parsed = parse_hex_color(hex).unwrap_or(hero::HERO_DEFAULT_ACCENT);
        presets = presets.child(
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .px_3()
                .py_2()
                .rounded(px(999.0))
                .bg(move || docs_tokens().card)
                .border(px(1.5))
                .border_color(move || {
                    if (active_theme().accent.r - parsed.r).abs() < 0.01
                        && (active_theme().accent.g - parsed.g).abs() < 0.01
                        && (active_theme().accent.b - parsed.b).abs() < 0.01
                    {
                        active_theme().accent
                    } else {
                        Rgba {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: 0.0,
                        }
                    }
                })
                .hover(move |s| s.bg(move || docs_tokens().item_active))
                .transition_colors()
                .duration(150.0)
                .cursor_pointer()
                .on_press(move || set_accent(parsed, hero::HERO_DEFAULT_ACCENT_FG))
                .child(view().w(px(18.0)).h(px(18.0)).rounded(px(999.0)).bg(parsed))
                .child(
                    text(name)
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || active_theme().foreground),
                ),
        );
    }

    view()
        .flex_col()
        .gap_6()
        .w(pct_full)
        .child(
            hero::card()
                .variant(hero::CardVariant::Secondary)
                .child(hero::card_title(move || tr("Appearance Mode", "外观模式")))
                .child(hero::card_description(move || {
                    tr(
                        "Switch between official HeroUI v3 light and dark palettes.",
                        "在官方 HeroUI v3 浅色与深色色板之间切换。",
                    )
                }))
                .child(
                    view()
                        .flex_row()
                        .gap_2()
                        .child(
                            hero::button(move || tr("Light", "浅色"))
                                .variant(ButtonVariant::Secondary)
                                .on_press(move || set_theme_mode(HeroThemeMode::Light)),
                        )
                        .child(
                            hero::button(move || tr("Dark", "深色"))
                                .variant(ButtonVariant::Primary)
                                .on_press(move || set_theme_mode(HeroThemeMode::Dark)),
                        ),
                ),
        )
        .child(
            hero::card()
                .variant(hero::CardVariant::Secondary)
                .child(hero::card_title(move || {
                    tr("Accent Swatches", "强调色色板")
                }))
                .child(hero::card_description(move || {
                    tr(
                        "Updates every reactive component instantaneously.",
                        "即时更新所有响应式组件。",
                    )
                }))
                .child(presets),
        )
        .child(
            view()
                .flex_col()
                .gap_3()
                .child(
                    text(move || tr("Semantic Tokens", "语义令牌"))
                        .text_size(px(18.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(move || active_theme().foreground),
                )
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .gap_3()
                        .child(swatch_card("background", move || active_theme().background))
                        .child(swatch_card("foreground", move || active_theme().foreground))
                        .child(swatch_card("surface", move || active_theme().surface))
                        .child(swatch_card("surface_secondary", move || {
                            active_theme().surface_secondary
                        }))
                        .child(swatch_card("surface_tertiary", move || {
                            active_theme().surface_tertiary
                        }))
                        .child(swatch_card("overlay", move || active_theme().overlay))
                        .child(swatch_card("muted", move || active_theme().muted))
                        .child(swatch_card("default", move || active_theme().default))
                        .child(swatch_card("accent", move || active_theme().accent))
                        .child(swatch_card("accent_soft", move || {
                            active_theme().accent_soft
                        }))
                        .child(swatch_card("success", move || active_theme().success))
                        .child(swatch_card("warning", move || active_theme().warning))
                        .child(swatch_card("danger", move || active_theme().danger))
                        .child(swatch_card("border", move || active_theme().border))
                        .child(swatch_card("separator", move || active_theme().separator))
                        .child(swatch_card("field_background", move || {
                            active_theme().field_background
                        })),
                ),
        )
}
