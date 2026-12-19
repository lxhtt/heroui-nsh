//! 1:1 3-column HeroUI v3 `apps/docs` notebook shell:
//! - Sidebar: HeroUI logo, VersionSelector popover, Rust/TSX FrameworksTabs, Filter, collapsible groups
//! - Topbar: Search pill (modal), GitHub link pill, Language dropdown popover (EN / 中文), AppearancePill (mode + theme popover)
//! - Main column: localized doc header + interactive preview pages
//! - Right TOC: "On this page" / "本页目录" with active indicator

use std::collections::HashSet;

use hero::{
    HeroThemeMode, SearchFieldEvent, active_theme, parse_hex_color, set_accent, toggle_theme_mode,
};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::catalog::{ALL_ENTRIES, CompId, GROUPS, entry};
use crate::components::{
    CodeLang, clear_section_refs, doc_header, docs_tokens, get_section_ref, global_lang_signal,
    heroui_logo, icon_chevron_down, icon_chevron_right, icon_github, icon_moon, icon_search,
    icon_sun,
};
use crate::i18n::{
    Locale, active_locale, category_label, category_label_zh, comp_desc_for, comp_title,
    comp_title_zh, heading_label, set_locale, tr,
};
use crate::pages::render_page;

const QUICK_ACCENTS: &[(&str, &str)] = &[
    ("Default", "#0485f7"),
    ("Violet", "#7c3aed"),
    ("Emerald", "#10b981"),
    ("Amber", "#f59e0b"),
    ("Rose", "#e11d48"),
    ("Zinc", "#52525b"),
];

pub fn docs_shell() -> impl IntoElement {
    let active_page = signal(CompId::Overview);
    let sidebar_filter = signal(String::new());
    let collapsed = signal(HashSet::<&'static str>::new());
    let search_open = signal(false);
    let search_query = signal(String::new());
    let version_open = signal(false);
    let lang_open = signal(false);
    let theme_menu_open = signal(false);
    let active_toc = signal(0_usize);
    let lang = global_lang_signal();

    let version_ref = element_ref();
    let lang_ref = element_ref();
    let theme_ref = element_ref();
    let main_scroll_ref = element_ref();
    let scroll_y = signal(0.0_f32);

    // Always scroll the main column back to the top when switching pages.
    effect(move || {
        let _ = active_page.get();
        scroll_y.set(0.0);
        main_scroll_ref.scroll_to_offset(px(0.0), false);
    });

    let pct_full = Length::Definite(DefiniteLength::Fraction(Percentage(1.0)));

    view()
        .relative()
        .flex_1()
        .flex_row()
        .w(pct_full)
        .h(pct_full)
        .bg(move || active_theme().background)
        .text_color(move || active_theme().foreground)
        // Left sidebar (`--docs-sidebar-width: 264px`)
        .child(
            view()
                .w(px(264.0))
                .flex_col()
                .gap_3()
                .pt_4()
                .px_4()
                .pb_4()
                .bg(move || active_theme().background)
                // Sidebar Header (`HeroUILogo` + `VersionSelector` + `FrameworksTabs`)
                .child(
                    view()
                        .flex_col()
                        .gap_3()
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap_3()
                                .h(px(32.0))
                                .pl_1()
                                .child(
                                    view()
                                        .cursor_pointer()
                                        .on_press(move || {
                                            active_page.set(CompId::Overview);
                                            active_toc.set(0);
                                        })
                                        .child(dynamic(move || heroui_logo(22.0).into_element())),
                                )
                                // VersionSelector anchored trigger
                                .child(
                                    view()
                                        .element_ref(&version_ref)
                                        .role(AccessibilityRole::Button)
                                        .flex_row()
                                        .items_center()
                                        .gap_1()
                                        .px(px(6.0))
                                        .py(px(4.0))
                                        .rounded(px(8.0))
                                        .hover(|s| s.bg(move || docs_tokens().item_hover))
                                        .transition_colors()
                                        .duration(120.0)
                                        .cursor_pointer()
                                        .on_press(move || version_open.update(|o| *o = !*o))
                                        .child(
                                            text("v3.2.9")
                                                .text_size(px(13.0))
                                                .text_color(move || docs_tokens().fg_subtle),
                                        )
                                        .child(dynamic(move || {
                                            icon_chevron_down(docs_tokens().fg_subtle, 11.0)
                                                .into_element()
                                        })),
                                ),
                        )
                        // VersionSelector portal popover
                        .child(dynamic(move || {
                            version_open.get().then(|| {
                                overlay()
                                    .anchor(&version_ref)
                                    .placement(Placement::Bottom)
                                    .align(Align::Start)
                                    .offset(px(6.0))
                                    .on_press_outside(move |_: &Point<Points>| {
                                        version_open.set(false)
                                    })
                                    .on_cancel(move || version_open.set(false))
                                    .child(
                                        view()
                                            .flex_col()
                                            .min_w(px(180.0))
                                            .p_1()
                                            .gap_1()
                                            .rounded(px(16.0))
                                            .bg(move || active_theme().overlay)
                                            .border(px(1.0))
                                            .border_color(move || docs_tokens().divider)
                                            .shadow_xl()
                                            .child(
                                                view()
                                                    .flex_row()
                                                    .items_center()
                                                    .justify_between()
                                                    .h(px(36.0))
                                                    .px_3()
                                                    .rounded(px(12.0))
                                                    .bg(move || docs_tokens().item_active)
                                                    .cursor_pointer()
                                                    .on_press(move || version_open.set(false))
                                                    .child(
                                                        text("v3")
                                                            .text_size(px(13.0))
                                                            .font_weight(FontWeight::MEDIUM)
                                                            .text_color(move || {
                                                                active_theme().foreground
                                                            }),
                                                    )
                                                    .child(
                                                        text("3.2.9")
                                                            .text_size(px(12.0))
                                                            .text_color(move || {
                                                                docs_tokens().fg_muted
                                                            }),
                                                    ),
                                            )
                                            .child(
                                                view()
                                                    .flex_row()
                                                    .items_center()
                                                    .justify_between()
                                                    .h(px(36.0))
                                                    .px_3()
                                                    .rounded(px(12.0))
                                                    .hover(|s| {
                                                        s.bg(move || docs_tokens().item_hover)
                                                    })
                                                    .cursor_pointer()
                                                    .on_press(move || {
                                                        version_open.set(false);
                                                        spawn(async move {
                                                            let _ =
                                                                open_url("https://v2.heroui.com")
                                                                    .await;
                                                        });
                                                    })
                                                    .child(
                                                        text("v2").text_size(px(13.0)).text_color(
                                                            move || docs_tokens().fg_muted,
                                                        ),
                                                    )
                                                    .child(
                                                        text("2.8.x ↗")
                                                            .text_size(px(12.0))
                                                            .text_color(move || {
                                                                docs_tokens().fg_subtle
                                                            }),
                                                    ),
                                            ),
                                    )
                                    .into_element()
                            })
                        }))
                        // Segmented `Rust` / `TSX` switcher matching `frameworks-tabs.tsx`
                        .child(
                            view()
                                .self_start()
                                .flex_row()
                                .items_center()
                                .gap_1()
                                .p(px(3.0))
                                .rounded(px(999.0))
                                .bg(move || docs_tokens().control)
                                .child(framework_tab(
                                    "Rust",
                                    move || lang.get() == CodeLang::Rust,
                                    move || lang.set(CodeLang::Rust),
                                ))
                                .child(framework_tab(
                                    "TSX",
                                    move || lang.get() == CodeLang::Tsx,
                                    move || lang.set(CodeLang::Tsx),
                                )),
                        ),
                )
                .child(
                    hero::search_field()
                        .placeholder(move || tr("Filter...", "筛选..."))
                        .value(move || sidebar_filter.get())
                        .on_change(move |ev: &SearchFieldEvent| match ev {
                            SearchFieldEvent::Change { value } => {
                                sidebar_filter.set(value.to_string())
                            }
                            SearchFieldEvent::Clear => sidebar_filter.set(String::new()),
                            SearchFieldEvent::Submit { value } => {
                                sidebar_filter.set(value.to_string())
                            }
                        }),
                )
                .child(
                    scroll()
                        .flex_1()
                        .scrollbar(nsh_core::ScrollbarSetting::Hidden)
                        .child(
                            view()
                                .flex_col()
                                .gap_4()
                                .pb_6()
                                .child(
                                    view()
                                        .flex_col()
                                        .gap(px(2.0))
                                        .child(nav_item(
                                            move || tr("Overview", "概览"),
                                            CompId::Overview,
                                            active_page,
                                            active_toc,
                                        ))
                                        .child(nav_item(
                                            move || tr("Themes", "主题"),
                                            CompId::Themes,
                                            active_page,
                                            active_toc,
                                        )),
                                )
                                .child(dynamic(move || {
                                    let q = sidebar_filter.get().trim().to_lowercase();
                                    let col_set = collapsed.get();
                                    let mut list = view().flex_col().gap_3();
                                    for group in GROUPS {
                                        let gname = group.name;
                                        let gtitle = category_label(gname);
                                        let matching: Vec<CompId> = group
                                            .items
                                            .iter()
                                            .copied()
                                            .filter(|&id| {
                                                if q.is_empty() {
                                                    return true;
                                                }
                                                let meta = entry(id);
                                                meta.title.to_lowercase().contains(&q)
                                                    || comp_title_zh(meta.slug, meta.title)
                                                        .to_lowercase()
                                                        .contains(&q)
                                                    || meta.slug.contains(&q)
                                                    || gname.to_lowercase().contains(&q)
                                                    || category_label_zh(gname)
                                                        .to_lowercase()
                                                        .contains(&q)
                                            })
                                            .collect();
                                        if matching.is_empty() {
                                            continue;
                                        }
                                        let is_closed = q.is_empty() && col_set.contains(gname);
                                        let mut section = view().flex_col().gap(px(2.0)).child(
                                            view()
                                                .role(AccessibilityRole::Button)
                                                .flex_row()
                                                .items_center()
                                                .justify_between()
                                                .px_2()
                                                .py(px(5.0))
                                                .rounded(px(8.0))
                                                .hover(|s| s.bg(move || docs_tokens().item_hover))
                                                .cursor_pointer()
                                                .on_press(move || {
                                                    collapsed.update(|set| {
                                                        if !set.remove(gname) {
                                                            set.insert(gname);
                                                        }
                                                    });
                                                })
                                                .child(
                                                    text(gtitle)
                                                        .text_size(px(12.0))
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .text_color(move || {
                                                            docs_tokens().fg_subtle
                                                        }),
                                                )
                                                .child(if is_closed {
                                                    icon_chevron_right(
                                                        docs_tokens().fg_subtle,
                                                        11.0,
                                                    )
                                                    .into_element()
                                                } else {
                                                    icon_chevron_down(docs_tokens().fg_subtle, 11.0)
                                                        .into_element()
                                                }),
                                        );
                                        if !is_closed {
                                            for id in matching {
                                                let meta = entry(id);
                                                section = section.child(nav_item(
                                                    move || comp_title(meta.slug, meta.title),
                                                    id,
                                                    active_page,
                                                    active_toc,
                                                ));
                                            }
                                        }
                                        list = list.child(section);
                                    }
                                    list.into_element()
                                })),
                        ),
                ),
        )
        // Right side: floating top-right pills + main doc column + right TOC
        .child(
            view()
                .flex_1()
                .flex_col()
                .h(pct_full)
                // Top-right action pills (`docs-actions.tsx`)
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_end()
                        .gap_2()
                        .h(px(64.0))
                        .px_6()
                        // Search pill
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .h(px(32.0))
                                .px_3()
                                .rounded(px(999.0))
                                .bg(move || docs_tokens().control)
                                .hover(|s| s.bg(move || docs_tokens().control_hover))
                                .transition_colors()
                                .duration(150.0)
                                .cursor_pointer()
                                .on_press(move || search_open.set(true))
                                .child(dynamic(move || {
                                    icon_search(docs_tokens().fg_muted, 14.0).into_element()
                                }))
                                .child(
                                    text(move || tr("Search...", "搜索..."))
                                        .text_size(px(12.5))
                                        .text_color(move || docs_tokens().fg_muted),
                                )
                                .child(hero::kbd("⌘K")),
                        )
                        // GitHub link pill
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .flex_row()
                                .items_center()
                                .gap(px(6.0))
                                .h(px(32.0))
                                .px_3()
                                .rounded(px(999.0))
                                .bg(move || docs_tokens().control)
                                .hover(|s| s.bg(move || docs_tokens().control_hover))
                                .transition_colors()
                                .duration(150.0)
                                .cursor_pointer()
                                .on_press(|| {
                                    spawn(async move {
                                        let _ =
                                            open_url("https://github.com/heroui-inc/heroui").await;
                                    });
                                })
                                .child(dynamic(move || {
                                    icon_github(active_theme().foreground, 14.0).into_element()
                                }))
                                .child(
                                    text("GitHub")
                                        .text_size(px(12.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(move || active_theme().foreground),
                                ),
                        )
                        // Language Pill (`EN ▾` / `中文 ▾`)
                        .child(
                            view()
                                .element_ref(&lang_ref)
                                .role(AccessibilityRole::Button)
                                .flex_row()
                                .items_center()
                                .gap_1()
                                .h(px(32.0))
                                .px_3()
                                .rounded(px(999.0))
                                .bg(move || docs_tokens().control)
                                .hover(|s| s.bg(move || docs_tokens().control_hover))
                                .transition_colors()
                                .duration(150.0)
                                .cursor_pointer()
                                .on_press(move || lang_open.update(|o| *o = !*o))
                                .child(
                                    text(move || match active_locale() {
                                        Locale::En => "EN",
                                        Locale::ZhCn => "中文",
                                    })
                                    .text_size(px(12.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(move || active_theme().foreground),
                                )
                                .child(dynamic(move || {
                                    icon_chevron_down(docs_tokens().fg_muted, 11.0).into_element()
                                })),
                        )
                        // Language anchored portal popover
                        .child(dynamic(move || {
                            lang_open.get().then(|| {
                                overlay()
                                    .anchor(&lang_ref)
                                    .placement(Placement::Bottom)
                                    .align(Align::End)
                                    .offset(px(8.0))
                                    .on_press_outside(move |_: &Point<Points>| lang_open.set(false))
                                    .on_cancel(move || lang_open.set(false))
                                    .child(
                                        view()
                                            .flex_col()
                                            .min_w(px(140.0))
                                            .p_1()
                                            .gap_1()
                                            .rounded(px(16.0))
                                            .bg(move || active_theme().overlay)
                                            .border(px(1.0))
                                            .border_color(move || docs_tokens().divider)
                                            .shadow_xl()
                                            .child(lang_option("English", Locale::En, lang_open))
                                            .child(lang_option(
                                                "简体中文",
                                                Locale::ZhCn,
                                                lang_open,
                                            )),
                                    )
                                    .into_element()
                            })
                        }))
                        // Appearance Pill (`appearance-pill.tsx`): Mode toggle | divider | Theme swatch picker
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap(px(2.0))
                                .h(px(32.0))
                                .p(px(2.0))
                                .rounded(px(999.0))
                                .bg(move || docs_tokens().control)
                                .child(
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .w(px(30.0))
                                        .h(px(28.0))
                                        .items_center()
                                        .justify_center()
                                        .rounded(px(999.0))
                                        .hover(|s| s.bg(move || docs_tokens().control_hover))
                                        .transition_colors()
                                        .duration(150.0)
                                        .cursor_pointer()
                                        .on_press(toggle_theme_mode)
                                        .child(dynamic(move || match active_theme().mode {
                                            HeroThemeMode::Light => {
                                                icon_sun(active_theme().foreground, 14.0)
                                                    .into_element()
                                            }
                                            HeroThemeMode::Dark => {
                                                icon_moon(active_theme().foreground, 14.0)
                                                    .into_element()
                                            }
                                        })),
                                )
                                .child(
                                    view()
                                        .w(px(1.0))
                                        .h(px(12.0))
                                        .bg(move || docs_tokens().divider),
                                )
                                .child(
                                    view()
                                        .element_ref(&theme_ref)
                                        .role(AccessibilityRole::Button)
                                        .flex_row()
                                        .items_center()
                                        .gap_1()
                                        .h(px(28.0))
                                        .px_2()
                                        .rounded(px(999.0))
                                        .hover(|s| s.bg(move || docs_tokens().control_hover))
                                        .transition_colors()
                                        .duration(150.0)
                                        .cursor_pointer()
                                        .on_press(move || theme_menu_open.update(|o| *o = !*o))
                                        .child(
                                            view()
                                                .w(px(14.0))
                                                .h(px(14.0))
                                                .rounded(px(999.0))
                                                .bg(move || active_theme().accent),
                                        )
                                        .child(dynamic(move || {
                                            icon_chevron_down(docs_tokens().fg_muted, 11.0)
                                                .into_element()
                                        })),
                                ),
                        )
                        // Theme Picker anchored portal popover
                        .child(dynamic(move || {
                            theme_menu_open.get().then(|| {
                                let mut swatches = view().flex_row().flex_wrap().gap_2();
                                for &(label, hex) in QUICK_ACCENTS {
                                    let parsed =
                                        parse_hex_color(hex).unwrap_or(hero::HERO_DEFAULT_ACCENT);
                                    swatches = swatches.child(
                                        view()
                                            .role(AccessibilityRole::Button)
                                            .flex_row()
                                            .items_center()
                                            .gap_2()
                                            .px_3()
                                            .py(px(6.0))
                                            .rounded(px(999.0))
                                            .bg(move || docs_tokens().card)
                                            .hover(|s| s.bg(move || docs_tokens().control_hover))
                                            .cursor_pointer()
                                            .on_press(move || {
                                                set_accent(parsed, hero::HERO_DEFAULT_ACCENT_FG);
                                                theme_menu_open.set(false);
                                            })
                                            .child(
                                                view()
                                                    .w(px(14.0))
                                                    .h(px(14.0))
                                                    .rounded(px(999.0))
                                                    .bg(parsed),
                                            )
                                            .child(
                                                text(label)
                                                    .text_size(px(12.0))
                                                    .text_color(move || active_theme().foreground),
                                            ),
                                    );
                                }
                                overlay()
                                    .anchor(&theme_ref)
                                    .placement(Placement::Bottom)
                                    .align(Align::End)
                                    .offset(px(8.0))
                                    .on_press_outside(move |_: &Point<Points>| {
                                        theme_menu_open.set(false)
                                    })
                                    .on_cancel(move || theme_menu_open.set(false))
                                    .child(
                                        view()
                                            .w(px(264.0))
                                            .p_4()
                                            .flex_col()
                                            .gap_3()
                                            .rounded(px(20.0))
                                            .bg(move || active_theme().overlay)
                                            .border(px(1.0))
                                            .border_color(move || docs_tokens().divider)
                                            .shadow_xl()
                                            .child(
                                                text(move || tr("Theme Accent", "主题强调色"))
                                                    .text_size(px(12.5))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(move || active_theme().foreground),
                                            )
                                            .child(swatches),
                                    )
                                    .into_element()
                            })
                        })),
                )
                // Main column + Right TOC
                .child(
                    view()
                        .flex_1()
                        .flex_row()
                        .w(pct_full)
                        .child(
                            scroll()
                                .element_ref(&main_scroll_ref)
                                .flex_1()
                                .scrollbar(nsh_core::ScrollbarSetting::Hidden)
                                .on_scroll(move |ev: &ScrollEvent| {
                                    scroll_y.set(ev.offset.y.0);
                                })
                                .child(
                                    view()
                                        .flex_col()
                                        .items_center()
                                        .px_8()
                                        .pt_2()
                                        .pb_16()
                                        .child(dynamic(move || {
                                            clear_section_refs();
                                            let id = active_page.get();
                                            let meta = entry(id);
                                            let cur_idx =
                                                ALL_ENTRIES.iter().position(|e| e.id == id);
                                            let prev_entry = cur_idx
                                                .and_then(|i| i.checked_sub(1))
                                                .map(|i| &ALL_ENTRIES[i]);
                                            let next_entry =
                                                cur_idx.and_then(|i| ALL_ENTRIES.get(i + 1));
                                            view()
                                                .flex_col()
                                                .gap_8()
                                                .max_w(px(892.0))
                                                .w(pct_full)
                                                .child(doc_header(
                                                    meta.slug,
                                                    meta.title,
                                                    meta.description,
                                                    meta.css_only,
                                                ))
                                                .child(render_page(id, active_page))
                                                .child(
                                                    view()
                                                        .flex_row()
                                                        .justify_between()
                                                        .gap_4()
                                                        .pt_8()
                                                        .border_t(px(1.0))
                                                        .border_color(move || docs_tokens().divider)
                                                        .child(match prev_entry {
                                                            Some(prev) => {
                                                                let pid = prev.id;
                                                                let pslug = prev.slug;
                                                                let ptitle = prev.title;
                                                                view()
                                                                    .role(AccessibilityRole::Button)
                                                                    .flex_1()
                                                                    .flex_col()
                                                                    .gap_1()
                                                                    .p_4()
                                                                    .rounded(px(16.0))
                                                                    .bg(move || docs_tokens().card)
                                                                    .hover(|s| {
                                                                        s.bg(move || {
                                                                            docs_tokens()
                                                                                .item_active
                                                                        })
                                                                    })
                                                                    .transition_colors()
                                                                    .duration(150.0)
                                                                    .cursor_pointer()
                                                                    .on_press(move || {
                                                                        active_page.set(pid);
                                                                        active_toc.set(0);
                                                                    })
                                                                    .child(
                                                                        text(move || {
                                                                            tr(
                                                                                "← Previous",
                                                                                "← 上一页",
                                                                            )
                                                                        })
                                                                        .text_size(px(12.0))
                                                                        .text_color(move || {
                                                                            docs_tokens().fg_subtle
                                                                        }),
                                                                    )
                                                                    .child(
                                                                        text(move || {
                                                                            comp_title(
                                                                                pslug, ptitle,
                                                                            )
                                                                        })
                                                                        .text_size(px(14.0))
                                                                        .font_weight(
                                                                            FontWeight::SEMIBOLD,
                                                                        )
                                                                        .text_color(move || {
                                                                            active_theme()
                                                                                .foreground
                                                                        }),
                                                                    )
                                                                    .into_element()
                                                            }
                                                            None => view().flex_1().into_element(),
                                                        })
                                                        .child(match next_entry {
                                                            Some(next) => {
                                                                let nid = next.id;
                                                                let nslug = next.slug;
                                                                let ntitle = next.title;
                                                                view()
                                                                    .role(AccessibilityRole::Button)
                                                                    .flex_1()
                                                                    .flex_col()
                                                                    .items_end()
                                                                    .gap_1()
                                                                    .p_4()
                                                                    .rounded(px(16.0))
                                                                    .bg(move || docs_tokens().card)
                                                                    .hover(|s| {
                                                                        s.bg(move || {
                                                                            docs_tokens()
                                                                                .item_active
                                                                        })
                                                                    })
                                                                    .transition_colors()
                                                                    .duration(150.0)
                                                                    .cursor_pointer()
                                                                    .on_press(move || {
                                                                        active_page.set(nid);
                                                                        active_toc.set(0);
                                                                    })
                                                                    .child(
                                                                        text(move || {
                                                                            tr("Next →", "下一页 →")
                                                                        })
                                                                        .text_size(px(12.0))
                                                                        .text_color(move || {
                                                                            docs_tokens().fg_subtle
                                                                        }),
                                                                    )
                                                                    .child(
                                                                        text(move || {
                                                                            comp_title(
                                                                                nslug, ntitle,
                                                                            )
                                                                        })
                                                                        .text_size(px(14.0))
                                                                        .font_weight(
                                                                            FontWeight::SEMIBOLD,
                                                                        )
                                                                        .text_color(move || {
                                                                            active_theme()
                                                                                .foreground
                                                                        }),
                                                                    )
                                                                    .into_element()
                                                            }
                                                            None => view().flex_1().into_element(),
                                                        }),
                                                )
                                                .into_element()
                                        })),
                                ),
                        )
                        // Right "On this page" TOC (`228px`)
                        .child(
                            view()
                                .w(px(228.0))
                                .flex_col()
                                .gap_2()
                                .px_5()
                                .pt_2()
                                .child(
                                    text(move || tr("On this page", "本页目录"))
                                        .text_size(px(12.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(move || docs_tokens().fg_subtle),
                                )
                                .child(dynamic(move || {
                                    let meta = entry(active_page.get());
                                    let mut col = view().flex_col().gap(px(2.0));
                                    for (idx, heading) in meta.toc.iter().enumerate() {
                                        col = col.child(
                                            view()
                                                .role(AccessibilityRole::Button)
                                                .pl_3()
                                                .py_1()
                                                .border_l(px(2.0))
                                                .border_color(move || {
                                                    if active_toc.get() == idx {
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
                                                .hover(|s| s.bg(move || docs_tokens().item_hover))
                                                .transition_colors()
                                                .duration(120.0)
                                                .cursor_pointer()
                                                .on_press(move || {
                                                    active_toc.set(idx);
                                                    let key = *heading;
                                                    spawn(async move {
                                                        if let (Some(sec_ref), Some(sb)) = (
                                                            get_section_ref(key),
                                                            main_scroll_ref.measure().await,
                                                        ) && let Some(sec) =
                                                            sec_ref.measure().await
                                                        {
                                                            let cur = scroll_y.get_untracked();
                                                            let target =
                                                                (sec.page.y.0 - sb.page.y.0 + cur
                                                                    - 16.0)
                                                                    .max(0.0);
                                                            main_scroll_ref
                                                                .scroll_to_offset(px(target), true);
                                                        }
                                                    });
                                                })
                                                .child(
                                                    text(move || heading_label(heading))
                                                        .text_size(px(13.0))
                                                        .text_color(move || {
                                                            if active_toc.get() == idx {
                                                                active_theme().foreground
                                                            } else {
                                                                docs_tokens().fg_muted
                                                            }
                                                        }),
                                                ),
                                        );
                                    }
                                    col.into_element()
                                })),
                        ),
                ),
        )
        // Global Search Dialog (`search-dialog.tsx`) with EN + ZH-CN fuzzy search
        .child(
            hero::modal()
                .open(move || search_open.get())
                .title(move || tr("Search HeroUI v3", "搜索 HeroUI v3"))
                .description(move || {
                    tr(
                        "Jump to any of the 73 official component groups + header.",
                        "快速跳转至全部 73 个官方组件组及 Header。",
                    )
                })
                .on_close(move || search_open.set(false))
                .child(
                    view()
                        .flex_col()
                        .gap_3()
                        .w(pct_full)
                        .child(
                            hero::search_field()
                                .placeholder(move || {
                                    tr("What are you searching for?", "你想搜索什么？")
                                })
                                .value(move || search_query.get())
                                .on_change(move |ev: &SearchFieldEvent| match ev {
                                    SearchFieldEvent::Change { value } => {
                                        search_query.set(value.to_string())
                                    }
                                    SearchFieldEvent::Clear => search_query.set(String::new()),
                                    SearchFieldEvent::Submit { value } => {
                                        search_query.set(value.to_string())
                                    }
                                }),
                        )
                        .child(scroll().h(px(300.0)).w(pct_full).child(dynamic(move || {
                            let q = search_query.get().trim().to_lowercase();
                            let mut results = view().flex_col().gap_1();
                            let mut count = 0usize;
                            for item in ALL_ENTRIES {
                                let title_loc = comp_title(item.slug, item.title);
                                let title_zh = comp_title_zh(item.slug, item.title);
                                let desc_en =
                                    comp_desc_for(Locale::En, item.slug, item.description);
                                let desc_zh =
                                    comp_desc_for(Locale::ZhCn, item.slug, item.description);
                                let cat_loc = category_label(item.category);
                                let cat_zh = category_label_zh(item.category);
                                if !q.is_empty()
                                    && !item.title.to_lowercase().contains(&q)
                                    && !title_zh.to_lowercase().contains(&q)
                                    && !desc_en.to_lowercase().contains(&q)
                                    && !desc_zh.to_lowercase().contains(&q)
                                    && !item.slug.contains(&q)
                                    && !item.category.to_lowercase().contains(&q)
                                    && !cat_zh.to_lowercase().contains(&q)
                                {
                                    continue;
                                }
                                count += 1;
                                let id = item.id;
                                results = results.child(
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .px_3()
                                        .py_2()
                                        .rounded(px(12.0))
                                        .bg(move || docs_tokens().card)
                                        .hover(|s| s.bg(move || docs_tokens().item_active))
                                        .transition_colors()
                                        .duration(120.0)
                                        .cursor_pointer()
                                        .on_press(move || {
                                            active_page.set(id);
                                            active_toc.set(0);
                                            search_open.set(false);
                                            search_query.set(String::new());
                                        })
                                        .child(
                                            text(title_loc)
                                                .text_size(px(13.0))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(move || active_theme().foreground),
                                        )
                                        .child(
                                            text(cat_loc)
                                                .text_size(px(11.5))
                                                .text_color(move || docs_tokens().fg_muted),
                                        ),
                                );
                            }
                            if count == 0 {
                                results = results.child(
                                    view().py_8().items_center().justify_center().child(
                                        text(tr("No results found", "未找到匹配结果"))
                                            .text_size(px(13.0))
                                            .text_color(move || docs_tokens().fg_muted),
                                    ),
                                );
                            }
                            results.into_element()
                        }))),
                ),
        )
        // Global Toaster portal overlay
        .child(hero::toaster())
}

fn lang_option(label: &'static str, target: Locale, open: Signal<bool>) -> impl IntoElement {
    view()
        .role(AccessibilityRole::Button)
        .h(px(34.0))
        .px_3()
        .flex_row()
        .items_center()
        .rounded(px(10.0))
        .bg(move || {
            if active_locale() == target {
                docs_tokens().item_active
            } else {
                Rgba {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 0.0,
                }
            }
        })
        .hover(|s| s.bg(move || docs_tokens().item_hover))
        .transition_colors()
        .duration(120.0)
        .cursor_pointer()
        .on_press(move || {
            set_locale(target);
            open.set(false);
        })
        .child(
            text(label)
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || active_theme().foreground),
        )
}

fn framework_tab(
    label: &'static str,
    active: impl Fn() -> bool + 'static,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    let active = std::rc::Rc::new(active);
    let bg_a = active.clone();
    let fg_a = active.clone();
    let hover_a = active;
    view()
        .h(px(24.0))
        .px_3()
        .items_center()
        .justify_center()
        .rounded(px(999.0))
        .bg(move || {
            if bg_a() {
                active_theme().surface
            } else {
                Rgba {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 0.0,
                }
            }
        })
        .hover(move |s| {
            s.bg(move || {
                if hover_a() {
                    active_theme().surface
                } else {
                    docs_tokens().item_hover
                }
            })
        })
        .transition_colors()
        .duration(150.0)
        .cursor_pointer()
        .on_press(on_press)
        .child(
            text(label)
                .text_size(px(12.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || {
                    if fg_a() {
                        active_theme().foreground
                    } else {
                        docs_tokens().fg_muted
                    }
                }),
        )
}

fn nav_item(
    label: impl Fn() -> &'static str + 'static,
    id: CompId,
    active_page: Signal<CompId>,
    active_toc: Signal<usize>,
) -> impl IntoElement {
    view()
        .px_2()
        .py(px(6.0))
        .rounded(px(10.0))
        .bg(move || {
            if active_page.get() == id {
                docs_tokens().item_active
            } else {
                Rgba {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 0.0,
                }
            }
        })
        .hover(move |s| {
            s.bg(move || {
                if active_page.get() == id {
                    docs_tokens().item_active
                } else {
                    docs_tokens().item_hover
                }
            })
        })
        .transition_colors()
        .duration(120.0)
        .cursor_pointer()
        .on_press(move || {
            active_page.set(id);
            active_toc.set(0);
        })
        .child(
            text(label)
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || {
                    if active_page.get() == id {
                        active_theme().foreground
                    } else {
                        docs_tokens().fg_muted
                    }
                }),
        )
}
