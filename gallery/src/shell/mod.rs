//! 1:1 3-column HeroUI v3 `apps/docs` notebook shell (`docs/layout.tsx` + `docs-shell/`).

use hero::{
    HeroThemeMode, SearchFieldEvent, active_theme, parse_hex_color, set_accent, toggle_theme_mode,
};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::catalog::{ALL_ENTRIES, CompId, GROUPS, entry};
use crate::components::{
    CodeLang, doc_header, docs_tokens, global_lang_signal, heroui_logo, icon_chevron_down,
    icon_moon, icon_search, icon_sun,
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
    let search_open = signal(false);
    let search_query = signal(String::new());
    let theme_menu_open = signal(false);
    let active_toc = signal(0_usize);
    let lang = global_lang_signal();
    let pct_full = Length::Definite(DefiniteLength::Fraction(Percentage(1.0)));

    view()
        .relative()
        .flex_1()
        .flex_row()
        .w(pct_full)
        .h(pct_full)
        .bg(move || active_theme().background)
        .text_color(move || active_theme().foreground)
        // Left sidebar (`--docs-sidebar-width: 264px`), seamless on background (no heavy divider)
        .child(
            view()
                .w(px(264.0))
                .flex_col()
                .gap_3()
                .pt_4()
                .px_4()
                .pb_4()
                .bg(move || active_theme().background)
                // Sidebar Header (`HeroUILogo` + `v3.2.9 ▾` + `FrameworksTabs`)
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
                                .cursor_pointer()
                                .on_press(move || {
                                    active_page.set(CompId::Overview);
                                    active_toc.set(0);
                                })
                                .child(dynamic(move || heroui_logo(22.0).into_element()))
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .gap_1()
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
                                    move || {
                                        lang.set(CodeLang::Rust);
                                    },
                                ))
                                .child(framework_tab(
                                    "TSX",
                                    move || lang.get() == CodeLang::Tsx,
                                    move || {
                                        lang.set(CodeLang::Tsx);
                                    },
                                )),
                        ),
                )
                .child(
                    hero::search_field()
                        .placeholder("Filter...")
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
                    scroll().flex_1().child(
                        view()
                            .flex_col()
                            .gap_4()
                            .pb_6()
                            .child(
                                view()
                                    .flex_col()
                                    .gap(px(2.0))
                                    .child(nav_item(
                                        "Overview",
                                        CompId::Overview,
                                        active_page,
                                        active_toc,
                                    ))
                                    .child(nav_item(
                                        "Themes",
                                        CompId::Themes,
                                        active_page,
                                        active_toc,
                                    )),
                            )
                            .child(dynamic(move || {
                                let q = sidebar_filter.get().trim().to_lowercase();
                                let mut list = view().flex_col().gap_5();
                                for group in GROUPS {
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
                                                || meta.slug.contains(&q)
                                                || group.name.to_lowercase().contains(&q)
                                        })
                                        .collect();
                                    if matching.is_empty() {
                                        continue;
                                    }
                                    let mut section = view().flex_col().gap(px(2.0)).child(
                                        text(group.name)
                                            .text_size(px(12.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(move || docs_tokens().fg_subtle)
                                            .px_2()
                                            .pb_1(),
                                    );
                                    for id in matching {
                                        section = section.child(nav_item(
                                            entry(id).title,
                                            id,
                                            active_page,
                                            active_toc,
                                        ));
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
                // Top-right action pills (`docs-actions.tsx`), seamless floating row (no border_b)
                .child(
                    view()
                        .relative()
                        .flex_row()
                        .items_center()
                        .justify_end()
                        .gap_2()
                        .h(px(64.0))
                        .px_6()
                        // Search circular pill (`size-8`)
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .h(px(32.0))
                                .px_3()
                                .rounded(px(999.0))
                                .bg(move || docs_tokens().control)
                                .hover(move |s| s.bg(move || docs_tokens().control_hover))
                                .transition_colors()
                                .duration(150.0)
                                .cursor_pointer()
                                .on_press(move || search_open.set(true))
                                .child(dynamic(move || {
                                    icon_search(docs_tokens().fg_muted, 14.0).into_element()
                                }))
                                .child(
                                    text("Search...")
                                        .text_size(px(12.5))
                                        .text_color(move || docs_tokens().fg_muted),
                                )
                                .child(hero::kbd("⌘K")),
                        )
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
                                        .w(px(30.0))
                                        .h(px(28.0))
                                        .items_center()
                                        .justify_center()
                                        .rounded(px(999.0))
                                        .hover(move |s| s.bg(move || docs_tokens().control_hover))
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
                                        .flex_row()
                                        .items_center()
                                        .gap_1()
                                        .h(px(28.0))
                                        .px_2()
                                        .rounded(px(999.0))
                                        .hover(move |s| s.bg(move || docs_tokens().control_hover))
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
                        // Theme Picker Popover
                        .child(dynamic(move || {
                            theme_menu_open.get().then(|| {
                                let mut swatches = view().flex_row().flex_wrap().gap_2();
                                for &(label, hex) in QUICK_ACCENTS {
                                    let parsed =
                                        parse_hex_color(hex).unwrap_or(hero::HERO_DEFAULT_ACCENT);
                                    swatches = swatches.child(
                                        view()
                                            .flex_row()
                                            .items_center()
                                            .gap_2()
                                            .px_3()
                                            .py(px(6.0))
                                            .rounded(px(999.0))
                                            .bg(move || docs_tokens().card)
                                            .hover(move |s| {
                                                s.bg(move || docs_tokens().control_hover)
                                            })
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
                                view()
                                    .absolute()
                                    .top(px(56.0))
                                    .right(px(24.0))
                                    .w(px(250.0))
                                    .p_4()
                                    .flex_col()
                                    .gap_3()
                                    .rounded(px(20.0))
                                    .bg(move || active_theme().overlay)
                                    .border(px(1.0))
                                    .border_color(move || docs_tokens().divider)
                                    .shadow_lg()
                                    .z_index(40)
                                    .child(
                                        text("Theme Accent")
                                            .text_size(px(12.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(move || active_theme().foreground),
                                    )
                                    .child(swatches)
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
                            scroll().flex_1().child(
                                view()
                                    .flex_col()
                                    .items_center()
                                    .px_8()
                                    .pt_2()
                                    .pb_16()
                                    .child(dynamic(move || {
                                        let id = active_page.get();
                                        let meta = entry(id);
                                        view()
                                            .flex_col()
                                            .gap_8()
                                            .max_w(px(892.0))
                                            .w(pct_full)
                                            .child(doc_header(
                                                meta.category,
                                                meta.title,
                                                meta.description,
                                                meta.css_only,
                                            ))
                                            .child(render_page(id, active_page))
                                            .into_element()
                                    })),
                            ),
                        )
                        // Right "On this page" TOC (`228px`, seamless on background)
                        .child(
                            view()
                                .w(px(228.0))
                                .flex_col()
                                .gap_2()
                                .px_5()
                                .pt_2()
                                .child(
                                    text("On this page")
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
                                                .cursor_pointer()
                                                .on_press(move || active_toc.set(idx))
                                                .child(
                                                    text(*heading).text_size(px(13.0)).text_color(
                                                        move || {
                                                            if active_toc.get() == idx {
                                                                active_theme().foreground
                                                            } else {
                                                                docs_tokens().fg_muted
                                                            }
                                                        },
                                                    ),
                                                ),
                                        );
                                    }
                                    col.into_element()
                                })),
                        ),
                ),
        )
        // Global Search Dialog (`search-dialog.tsx`)
        .child(
            hero::modal()
                .open(move || search_open.get())
                .title("Search HeroUI v3")
                .description("Jump to any of the 73 official component groups + header.")
                .on_close(move || search_open.set(false))
                .child(
                    view()
                        .flex_col()
                        .gap_3()
                        .w(pct_full)
                        .child(
                            hero::search_field()
                                .placeholder("Type a component name...")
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
                        .child(scroll().max_h(px(300.0)).child(dynamic(move || {
                            let q = search_query.get().trim().to_lowercase();
                            let mut results = view().flex_col().gap_1();
                            for item in ALL_ENTRIES {
                                if !q.is_empty()
                                    && !item.title.to_lowercase().contains(&q)
                                    && !item.slug.contains(&q)
                                    && !item.category.to_lowercase().contains(&q)
                                {
                                    continue;
                                }
                                let id = item.id;
                                results = results.child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .px_3()
                                        .py_2()
                                        .rounded(px(12.0))
                                        .bg(move || docs_tokens().card)
                                        .hover(move |s| s.bg(move || docs_tokens().item_active))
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
                                            text(item.title)
                                                .text_size(px(13.0))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(move || active_theme().foreground),
                                        )
                                        .child(
                                            text(item.category)
                                                .text_size(px(11.5))
                                                .text_color(move || docs_tokens().fg_muted),
                                        ),
                                );
                            }
                            results.into_element()
                        }))),
                ),
        )
        // Global Toaster overlay
        .child(hero::toaster())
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
    label: &'static str,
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
