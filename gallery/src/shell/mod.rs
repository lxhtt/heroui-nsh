//! 1:1 3-column HeroUI v3 official documentation shell (`docs-shell/`).

use hero::{
    ChipColor, ChipSize, ChipVariant, HeroThemeMode, SearchFieldEvent, active_theme,
    toggle_theme_mode,
};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::catalog::{ALL_ENTRIES, CompId, GROUPS, entry};
use crate::components::{doc_header, heroui_logo, icon_moon, icon_search, icon_sun};
use crate::pages::render_page;

pub fn docs_shell() -> impl IntoElement {
    let active_page = signal(CompId::Overview);
    let sidebar_filter = signal(String::new());
    let search_open = signal(false);
    let search_query = signal(String::new());
    let active_toc = signal(0_usize);
    let pct_full = Length::Definite(DefiniteLength::Fraction(Percentage(1.0)));

    view()
        .relative()
        .flex_1()
        .flex_col()
        .w(pct_full)
        .h(pct_full)
        .bg(move || active_theme().background)
        .text_color(move || active_theme().foreground)
        // Top navigation bar
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .h(px(56.0))
                .px_5()
                .w(pct_full)
                .bg(move || active_theme().background)
                .border_b(px(1.0))
                .border_color(move || active_theme().border)
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .cursor_pointer()
                        .on_press(move || {
                            active_page.set(CompId::Overview);
                            active_toc.set(0);
                        })
                        .child(heroui_logo(22.0))
                        .child(
                            hero::chip("v3.2.9")
                                .color(ChipColor::Default)
                                .variant(ChipVariant::Soft)
                                .size(ChipSize::Sm),
                        ),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        // Global search trigger (`search-dialog.tsx`)
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .h(px(32.0))
                                .px_3()
                                .rounded(px(999.0))
                                .bg(move || active_theme().default_soft)
                                .border(px(1.0))
                                .border_color(move || active_theme().border)
                                .cursor_pointer()
                                .on_press(move || search_open.set(true))
                                .child(icon_search(active_theme().muted, 14.0))
                                .child(
                                    text("Search components...")
                                        .text_size(px(12.5))
                                        .text_color(move || active_theme().muted),
                                )
                                .child(hero::kbd("⌘ K")),
                        )
                        // Appearance Pill (`docs-shell/appearance-pill.tsx`)
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap_1()
                                .h(px(32.0))
                                .px_2()
                                .rounded(px(999.0))
                                .bg(move || active_theme().default_soft)
                                .border(px(1.0))
                                .border_color(move || active_theme().border)
                                .cursor_pointer()
                                .on_press(toggle_theme_mode)
                                .child(dynamic(move || match active_theme().mode {
                                    HeroThemeMode::Light => {
                                        icon_sun(active_theme().foreground, 14.0).into_element()
                                    }
                                    HeroThemeMode::Dark => {
                                        icon_moon(active_theme().foreground, 14.0).into_element()
                                    }
                                }))
                                .child(
                                    text(move || match active_theme().mode {
                                        HeroThemeMode::Light => "Light",
                                        HeroThemeMode::Dark => "Dark",
                                    })
                                    .text_size(px(12.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(move || active_theme().foreground),
                                ),
                        ),
                ),
        )
        // 3-column body: Sidebar | Main doc column | Right TOC
        .child(
            view()
                .flex_1()
                .flex_row()
                .w(pct_full)
                // Left categorized sidebar
                .child(
                    view()
                        .w(px(248.0))
                        .flex_col()
                        .gap_3()
                        .p_4()
                        .bg(move || active_theme().background)
                        .border_r(px(1.0))
                        .border_color(move || active_theme().border)
                        .child(
                            hero::search_field()
                                .placeholder("Filter sidebar...")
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
                                    .gap_3()
                                    .child(
                                        view()
                                            .flex_col()
                                            .gap_1()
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
                                    .child(hero::separator())
                                    .child(dynamic(move || {
                                        let q = sidebar_filter.get().trim().to_lowercase();
                                        let mut list = view().flex_col().gap_4();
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
                                            let mut section = view().flex_col().gap_1().child(
                                                text(group.name)
                                                    .text_size(px(11.5))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(move || active_theme().muted)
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
                // Main documentation column
                .child(
                    scroll()
                        .flex_1()
                        .child(view().p_8().gap_6().flex_col().child(dynamic(move || {
                            let id = active_page.get();
                            let meta = entry(id);
                            view()
                                .flex_col()
                                .gap_6()
                                .max_w(px(860.0))
                                .w(pct_full)
                                .child(doc_header(
                                    meta.category,
                                    meta.title,
                                    meta.description,
                                    meta.css_only,
                                ))
                                .child(render_page(id, active_page))
                                .into_element()
                        }))),
                )
                // Right "On this page" TOC
                .child(
                    view()
                        .w(px(210.0))
                        .flex_col()
                        .gap_2()
                        .p_5()
                        .border_l(px(1.0))
                        .border_color(move || active_theme().border)
                        .child(
                            text("On this page")
                                .text_size(px(12.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(move || active_theme().foreground),
                        )
                        .child(dynamic(move || {
                            let meta = entry(active_page.get());
                            let mut col = view().flex_col().gap_1();
                            for (idx, heading) in meta.toc.iter().enumerate() {
                                col = col.child(
                                    view()
                                        .px_2()
                                        .py_1()
                                        .rounded(px(8.0))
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
                                        .child(text(*heading).text_size(px(12.5)).text_color(
                                            move || {
                                                if active_toc.get() == idx {
                                                    active_theme().foreground
                                                } else {
                                                    active_theme().muted
                                                }
                                            },
                                        )),
                                );
                            }
                            col.into_element()
                        })),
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
                        .child(scroll().max_h(px(280.0)).child(dynamic(move || {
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
                                        .rounded(px(10.0))
                                        .bg(move || active_theme().surface_secondary)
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
                                                .text_color(move || active_theme().muted),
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

fn nav_item(
    label: &'static str,
    id: CompId,
    active_page: Signal<CompId>,
    active_toc: Signal<usize>,
) -> impl IntoElement {
    view()
        .px_3()
        .py_1()
        .rounded(px(10.0))
        .bg(move || {
            if active_page.get() == id {
                active_theme().default_soft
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
        .on_press(move || {
            active_page.set(id);
            active_toc.set(0);
        })
        .child(text(label).text_size(px(13.0)).text_color(move || {
            if active_page.get() == id {
                active_theme().foreground
            } else {
                active_theme().muted
            }
        }))
}
