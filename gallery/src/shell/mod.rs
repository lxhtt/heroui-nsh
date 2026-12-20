//! 1:1 3-column HeroUI v3 `apps/docs` notebook shell:
//! - Real URL routing (`router.rs`: `/en/docs/components/<slug>`, `/zh-CN/docs/components/<slug>`, `#anchor`)
//! - System-default theme preference (`Dark -> Light -> System` in AppearancePill)
//! - System-default language (`EN` / `简体中文`, synced with URL)
//! - Mobile responsive drawer sidebar (< 1024px) & collapsible TOC (< 1280px)
//! - NO top-left `Rust | TSX` switcher (each code block has its own language pill)
//! - GitHub links updated to `https://github.com/lxhtt/heroui-nsh`

use std::collections::HashSet;

use hero::{
    HeroThemePreference, SearchFieldEvent, active_theme, cycle_theme_preference, parse_hex_color,
    set_accent, set_theme_preference, theme_preference,
};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::catalog::{ALL_ENTRIES, CompId, GROUPS, entry};
use crate::components::{
    clear_section_refs, doc_header, docs_tokens, get_section_ref, heroui_logo, icon_chevron_down,
    icon_chevron_right, icon_chevron_up, icon_display, icon_github, icon_menu, icon_moon,
    icon_progress_ring, icon_search, icon_sun, render_official_doc,
};
use crate::i18n::{
    Locale, active_locale, category_label, category_label_zh, comp_desc_for, comp_title,
    comp_title_zh, heading_label, set_locale, tr,
};
use crate::pages::render_page;
use crate::router::{init_router, push_anchor, push_route, replace_route};

const REPO_URL: &str = "https://github.com/lxhtt/heroui-nsh";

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
    let mobile_nav_open = signal(false);
    let mobile_toc_open = signal(false);
    let active_toc = signal(0_usize);

    let version_ref = element_ref();
    let lang_ref = element_ref();
    let theme_ref = element_ref();
    let toc_bar_ref = element_ref();
    let main_scroll_ref = element_ref();
    let scroll_y = signal(0.0_f32);

    // Initialize real URL routing (restores route + locale and listens to Back/Forward).
    init_router(active_page, active_toc);

    // Sync any external/overview page change back to URL and scroll top.
    let last_pushed = signal(CompId::Overview);
    effect(move || {
        let id = active_page.get();
        scroll_y.set(0.0);
        main_scroll_ref.scroll_to_offset(px(0.0), false);
        if id != last_pushed.get_untracked() {
            last_pushed.set(id);
            let _ = nsh_core::element::set_app_url_with(
                crate::router::route_path(active_locale(), id, None),
                nsh_core::url_scheme::HistoryBehavior::Push,
            );
        }
    });

    let pct_full = Length::Definite(DefiniteLength::Fraction(Percentage(1.0)));

    let nav_sidebar_content = move |close_on_nav: bool| {
        view()
            .flex_col()
            .flex_1()
            .gap_3()
            .pt_4()
            .px_4()
            .pb_4()
            .bg(move || active_theme().background)
            // Sidebar Header (`HeroUILogo` + `VersionSelector` — NO Rust/TSX switcher)
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .h(px(32.0))
                    .pl_1()
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap_3()
                            .child(
                                view()
                                    .cursor_pointer()
                                    .on_press(move || {
                                        last_pushed.set(CompId::Overview);
                                        push_route(CompId::Overview, active_page, active_toc);
                                        if close_on_nav {
                                            mobile_nav_open.set(false);
                                        }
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
                    ),
            )
            // Sidebar Search Filter
            .child(
                hero::search_field()
                    .placeholder(move || tr("Filter...", "筛选..."))
                    .value(move || sidebar_filter.get())
                    .on_change(move |ev: &SearchFieldEvent| match ev {
                        SearchFieldEvent::Change { value } => sidebar_filter.set(value.to_string()),
                        SearchFieldEvent::Clear => sidebar_filter.set(String::new()),
                        SearchFieldEvent::Submit { value } => sidebar_filter.set(value.to_string()),
                    }),
            )
            // Scrollable Nav Tree with top 8px / bottom 48px fade mask (`sidebar.tsx:45`)
            .child(
                view()
                    .relative()
                    .flex_1()
                    .min_h(px(0.0))
                    .child(
                        scroll()
                            .flex_1()
                            .h(pct_full)
                            .scrollbar(nsh_core::ScrollbarSetting::Hidden)
                            .child(
                                view()
                                    .flex_col()
                                    .gap_3()
                                    .pt_1()
                                    .pb_14()
                                    .child(
                                        view()
                                            .flex_col()
                                            .gap(px(2.0))
                                            .child(nav_item(
                                                move || tr("Overview", "概览"),
                                                CompId::Overview,
                                                active_page,
                                                active_toc,
                                                last_pushed,
                                                mobile_nav_open,
                                                close_on_nav,
                                            ))
                                            .child(nav_item(
                                                move || tr("Themes", "主题"),
                                                CompId::Themes,
                                                active_page,
                                                active_toc,
                                                last_pushed,
                                                mobile_nav_open,
                                                close_on_nav,
                                            )),
                                    )
                                    .child(dynamic(move || {
                                        let q = sidebar_filter.get().trim().to_lowercase();
                                        let col_set = collapsed.get();
                                        let mut list = view().flex_col().gap_2();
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
                                            let mut section =
                                                view().flex_col().gap(px(2.0)).mt_2().child(
                                                    view()
                                                        .role(AccessibilityRole::Button)
                                                        .flex_row()
                                                        .items_center()
                                                        .justify_between()
                                                        .h(px(28.0))
                                                        .px_2()
                                                        .rounded(px(8.0))
                                                        .hover(|s| {
                                                            s.bg(move || docs_tokens().item_hover)
                                                        })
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
                                                                .text_size(px(13.0))
                                                                .line_height(px(18.0))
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
                                                            icon_chevron_down(
                                                                docs_tokens().fg_subtle,
                                                                11.0,
                                                            )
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
                                                        last_pushed,
                                                        mobile_nav_open,
                                                        close_on_nav,
                                                    ));
                                                }
                                            }
                                            list = list.child(section);
                                        }
                                        list.into_element()
                                    })),
                            ),
                    )
                    .child(
                        view()
                            .absolute()
                            .top(px(0.0))
                            .left(px(0.0))
                            .right(px(0.0))
                            .h(px(8.0))
                            .pointer_events(PointerEvents::None)
                            .bg_linear_to_b()
                            .gradient_from(move || AdaptiveColor::from(active_theme().background))
                            .gradient_to(move || {
                                AdaptiveColor::from(hero::with_alpha(
                                    active_theme().background,
                                    0.0,
                                ))
                            }),
                    )
                    .child(
                        view()
                            .absolute()
                            .bottom(px(0.0))
                            .left(px(0.0))
                            .right(px(0.0))
                            .h(px(48.0))
                            .pointer_events(PointerEvents::None)
                            .bg_linear_to_b()
                            .gradient_from(move || {
                                AdaptiveColor::from(hero::with_alpha(
                                    active_theme().background,
                                    0.0,
                                ))
                            })
                            .gradient_to(move || AdaptiveColor::from(active_theme().background)),
                    ),
            )
            // Mobile drawer footer: compact `DocsActions` (`GitHub` + `Language` + `AppearancePill`)
            .child(close_on_nav.then(|| {
                view()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .pt_3()
                    .border_t(px(1.0))
                    .border_color(move || docs_tokens().divider)
                    .child(github_pill())
                    .child(
                        view()
                            .role(AccessibilityRole::Button)
                            .h(px(32.0))
                            .px_3()
                            .items_center()
                            .justify_center()
                            .rounded(px(999.0))
                            .bg(move || docs_tokens().control)
                            .cursor_pointer()
                            .on_press(move || {
                                let next = match active_locale() {
                                    Locale::En => Locale::ZhCn,
                                    Locale::ZhCn => Locale::En,
                                };
                                set_locale(next);
                                replace_route(active_page.get_untracked(), next, None);
                            })
                            .child(
                                text(move || match active_locale() {
                                    Locale::En => "EN",
                                    Locale::ZhCn => "中文",
                                })
                                .text_size(px(12.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(move || active_theme().foreground),
                            ),
                    )
                    .child(
                        view()
                            .role(AccessibilityRole::Button)
                            .h(px(32.0))
                            .px_3()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .rounded(px(999.0))
                            .bg(move || docs_tokens().control)
                            .cursor_pointer()
                            .on_press(cycle_theme_preference)
                            .child(dynamic(move || match theme_preference() {
                                HeroThemePreference::Light => {
                                    icon_sun(active_theme().foreground, 14.0).into_element()
                                }
                                HeroThemePreference::Dark => {
                                    icon_moon(active_theme().foreground, 14.0).into_element()
                                }
                                HeroThemePreference::System => {
                                    icon_display(active_theme().foreground, 14.0).into_element()
                                }
                            }))
                            .child(
                                text(move || match theme_preference() {
                                    HeroThemePreference::Light => tr("Light", "浅色"),
                                    HeroThemePreference::Dark => tr("Dark", "深色"),
                                    HeroThemePreference::System => tr("System", "跟随系统"),
                                })
                                .text_size(px(12.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(move || active_theme().foreground),
                            ),
                    )
            }))
    };

    view()
        .relative()
        .flex_1()
        .flex_row()
        .w(pct_full)
        .h(pct_full)
        .bg(move || active_theme().background)
        .text_color(move || active_theme().foreground)
        // Left persistent sidebar (`>= 768px`, matching official `max-md:hidden`)
        .child(dynamic(move || {
            let wide = nsh_core::element::window().width.0 >= 768.0;
            wide.then(|| {
                view()
                    .w(px(264.0))
                    .h(pct_full)
                    .flex_col()
                    .flex_shrink_0()
                    .child(nav_sidebar_content(false))
                    .into_element()
            })
        }))
        // VersionSelector portal popover (shared by desktop & mobile)
        .child(dynamic(move || {
            version_open.get().then(|| {
                overlay()
                    .anchor(&version_ref)
                    .placement(Placement::Bottom)
                    .align(Align::Start)
                    .offset(px(6.0))
                    .on_press_outside(move |_: &Point<Points>| version_open.set(false))
                    .on_cancel(move || version_open.set(false))
                    .child(hero::motion::overlay_pop_in(
                        view()
                            .flex_col()
                            .min_w(px(184.0))
                            .p_1()
                            .gap_1()
                            .rounded(px(16.0))
                            .bg(move || docs_tokens().popover)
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
                                        text("heroui-nsh")
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(move || active_theme().foreground),
                                    )
                                    .child(
                                        text("v3.2.9")
                                            .text_size(px(12.0))
                                            .text_color(move || docs_tokens().fg_muted),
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
                                    .hover(|s| s.bg(move || docs_tokens().item_hover))
                                    .cursor_pointer()
                                    .on_press(move || {
                                        version_open.set(false);
                                        spawn(async move {
                                            let _ = open_url(REPO_URL).await;
                                        });
                                    })
                                    .child(
                                        text("GitHub")
                                            .text_size(px(13.0))
                                            .text_color(move || docs_tokens().fg_muted),
                                    )
                                    .child(
                                        text("lxhtt ↗")
                                            .text_size(px(12.0))
                                            .text_color(move || docs_tokens().fg_subtle),
                                    ),
                            ),
                        0.95,
                        0.0,
                        -4.0,
                        hero::motion::DUR_CONTROL,
                    ))
                    .into_element()
            })
        }))
        // Right side: responsive top bar + optional compact TOC bar + main column + right TOC
        .child(
            view()
                .flex_1()
                .flex_col()
                .h(pct_full)
                .min_w(px(0.0))
                // Top action bar: mobile `h-14` (`left Logo | right Search + Bars`, matching `notebook/index.tsx`), desktop `h-[72px]` sticky fade
                .child(dynamic(move || {
                    let is_mobile = nsh_core::element::window().width.0 < 768.0;
                    if is_mobile {
                        view()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .h(px(56.0))
                            .px_4()
                            .gap_2()
                            .bg(move || active_theme().background)
                            // LEFT: Logo
                            .child(
                                view()
                                    .cursor_pointer()
                                    .on_press(move || {
                                        last_pushed.set(CompId::Overview);
                                        push_route(CompId::Overview, active_page, active_toc);
                                    })
                                    .child(dynamic(move || heroui_logo(19.0).into_element())),
                            )
                            // RIGHT: Search icon pill + Bars menu button
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(6.0))
                                    .child(
                                        view()
                                            .role(AccessibilityRole::Button)
                                            .label(move || tr("Search", "搜索"))
                                            .w(px(32.0))
                                            .h(px(32.0))
                                            .items_center()
                                            .justify_center()
                                            .rounded(px(999.0))
                                            .bg(move || docs_tokens().control)
                                            .cursor_pointer()
                                            .on_press(move || search_open.set(true))
                                            .child(dynamic(move || {
                                                icon_search(docs_tokens().fg_muted, 15.0)
                                                    .into_element()
                                            })),
                                    )
                                    .child(
                                        view()
                                            .role(AccessibilityRole::Button)
                                            .label(move || tr("Open navigation", "打开导航"))
                                            .w(px(32.0))
                                            .h(px(32.0))
                                            .items_center()
                                            .justify_center()
                                            .rounded(px(999.0))
                                            .bg(move || docs_tokens().control)
                                            .cursor_pointer()
                                            .on_press(move || mobile_nav_open.set(true))
                                            .child(dynamic(move || {
                                                icon_menu(active_theme().foreground, 15.0)
                                                    .into_element()
                                            })),
                                    ),
                            )
                            .into_element()
                    } else {
                        view()
                            .relative()
                            .flex_row()
                            .items_center()
                            .justify_end()
                            .h(px(72.0))
                            .pr_10()
                            .pl_6()
                            .gap_2()
                            .bg(move || active_theme().background)
                            .child(dynamic(move || {
                                let is_compact = nsh_core::element::window().width.0 < 1280.0;
                                if is_compact {
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .label(move || tr("Search", "搜索"))
                                        .w(px(32.0))
                                        .h(px(32.0))
                                        .items_center()
                                        .justify_center()
                                        .rounded(px(999.0))
                                        .bg(move || docs_tokens().control)
                                        .hover(|s| s.bg(move || docs_tokens().control_hover))
                                        .transition_colors()
                                        .duration(150.0)
                                        .cursor_pointer()
                                        .on_press(move || search_open.set(true))
                                        .child(dynamic(move || {
                                            icon_search(docs_tokens().fg_muted, 15.0).into_element()
                                        }))
                                        .into_element()
                                } else {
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
                                        .child(hero::kbd("⌘K"))
                                        .into_element()
                                }
                            }))
                            .child(github_pill())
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
                                            Locale::ZhCn => "CN",
                                        })
                                        .text_size(px(12.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(move || active_theme().foreground),
                                    )
                                    .child(dynamic(move || {
                                        icon_chevron_down(docs_tokens().fg_muted, 11.0)
                                            .into_element()
                                    })),
                            )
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
                                            .label(move || match theme_preference() {
                                                HeroThemePreference::System => {
                                                    tr("System mode", "跟随系统")
                                                }
                                                HeroThemePreference::Light => {
                                                    tr("Light mode", "浅色模式")
                                                }
                                                HeroThemePreference::Dark => {
                                                    tr("Dark mode", "深色模式")
                                                }
                                            })
                                            .w(px(30.0))
                                            .h(px(28.0))
                                            .items_center()
                                            .justify_center()
                                            .rounded(px(999.0))
                                            .hover(|s| s.bg(move || docs_tokens().control_hover))
                                            .transition_colors()
                                            .duration(150.0)
                                            .cursor_pointer()
                                            .on_press(cycle_theme_preference)
                                            .child(dynamic(move || match theme_preference() {
                                                HeroThemePreference::Light => {
                                                    icon_sun(active_theme().foreground, 14.0)
                                                        .into_element()
                                                }
                                                HeroThemePreference::Dark => {
                                                    icon_moon(active_theme().foreground, 14.0)
                                                        .into_element()
                                                }
                                                HeroThemePreference::System => {
                                                    icon_display(active_theme().foreground, 14.0)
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
                            // Bottom 16px fade (matching `#nd-nav-actions::after`)
                            .child(
                                view()
                                    .absolute()
                                    .left(px(0.0))
                                    .right(px(0.0))
                                    .bottom(px(-16.0))
                                    .h(px(16.0))
                                    .pointer_events(PointerEvents::None)
                                    .bg_linear_to_b()
                                    .gradient_from(move || {
                                        AdaptiveColor::from(active_theme().background)
                                    })
                                    .gradient_to(move || {
                                        AdaptiveColor::from(hero::with_alpha(
                                            active_theme().background,
                                            0.0,
                                        ))
                                    }),
                            )
                            .into_element()
                    }
                }))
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
                            .child(hero::motion::overlay_pop_in(
                                view()
                                    .flex_col()
                                    .min_w(px(144.0))
                                    .p_1()
                                    .gap_1()
                                    .rounded(px(16.0))
                                    .bg(move || docs_tokens().popover)
                                    .border(px(1.0))
                                    .border_color(move || docs_tokens().divider)
                                    .shadow_xl()
                                    .child(lang_option(
                                        "English",
                                        Locale::En,
                                        lang_open,
                                        active_page,
                                    ))
                                    .child(lang_option(
                                        "简体中文",
                                        Locale::ZhCn,
                                        lang_open,
                                        active_page,
                                    )),
                                0.95,
                                0.0,
                                -4.0,
                                hero::motion::DUR_CONTROL,
                            ))
                            .into_element()
                    })
                }))
                // Theme Picker anchored portal popover (includes Light / Dark / System + Accent Swatches)
                .child(dynamic(move || {
                    theme_menu_open.get().then(|| {
                        let mut swatches = view().flex_row().flex_wrap().gap_2();
                        for &(label, hex) in QUICK_ACCENTS {
                            let parsed = parse_hex_color(hex).unwrap_or(hero::HERO_DEFAULT_ACCENT);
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
                            .on_press_outside(move |_: &Point<Points>| theme_menu_open.set(false))
                            .on_cancel(move || theme_menu_open.set(false))
                            .child(hero::motion::overlay_pop_in(
                                view()
                                    .w(px(280.0))
                                    .p_4()
                                    .flex_col()
                                    .gap_3()
                                    .rounded(px(24.0))
                                    .bg(move || docs_tokens().popover)
                                    .border(px(1.0))
                                    .border_color(move || docs_tokens().divider)
                                    .shadow_xl()
                                    .child(
                                        text(move || tr("Appearance", "外观模式"))
                                            .text_size(px(12.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(move || active_theme().foreground),
                                    )
                                    .child(
                                        view()
                                            .flex_row()
                                            .gap_1()
                                            .p(px(3.0))
                                            .rounded(px(999.0))
                                            .bg(move || docs_tokens().control)
                                            .child(mode_chip(
                                                move || tr("Light", "浅色"),
                                                HeroThemePreference::Light,
                                            ))
                                            .child(mode_chip(
                                                move || tr("Dark", "深色"),
                                                HeroThemePreference::Dark,
                                            ))
                                            .child(mode_chip(
                                                move || tr("System", "跟随系统"),
                                                HeroThemePreference::System,
                                            )),
                                    )
                                    .child(
                                        view()
                                            .h(px(1.0))
                                            .w(pct_full)
                                            .bg(move || docs_tokens().divider),
                                    )
                                    .child(
                                        text(move || tr("Theme Accent", "主题强调色"))
                                            .text_size(px(12.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(move || active_theme().foreground),
                                    )
                                    .child(swatches),
                                0.95,
                                0.0,
                                -4.0,
                                hero::motion::DUR_CONTROL,
                            ))
                            .into_element()
                    })
                }))
                // Compact TOC bar below topbar when `< 1280px` (floating overlay popover matching official `PageTOCPopover`)
                .child(dynamic(move || {
                    let narrow_toc = nsh_core::element::window().width.0 < 1280.0;
                    if !narrow_toc {
                        return None;
                    }
                    let meta = entry(active_page.get());
                    let items: Vec<(&'static str, &'static str, bool)> =
                        if let Some(doc) = crate::docs_ref::official_doc(meta.slug) {
                            doc.toc.iter().map(|t| (t.en, t.cn, t.is_h3)).collect()
                        } else {
                            meta.toc
                                .iter()
                                .map(|h| (*h, heading_label(h), false))
                                .collect()
                        };
                    let total_items = items.len().max(1);
                    let sel_idx = active_toc.get().min(total_items - 1);
                    let page_title = comp_title(meta.slug, meta.title);
                    let cur_section = items
                        .get(sel_idx)
                        .map(|(en, cn, _)| tr(en, cn))
                        .unwrap_or_else(|| tr("On this page", "本页目录"));
                    let is_open = mobile_toc_open.get();
                    let progress = ((sel_idx + 1) as f32) / (total_items as f32);
                    Some(
                        view()
                            .element_ref(&toc_bar_ref)
                            .flex_col()
                            .border_b(px(1.0))
                            .border_color(move || docs_tokens().divider)
                            .bg(move || hero::with_alpha(active_theme().background, 0.92))
                            .child(
                                view()
                                    .role(AccessibilityRole::Button)
                                    .flex_row()
                                    .items_center()
                                    .gap(px(10.0))
                                    .h(px(40.0))
                                    .px_4()
                                    .cursor_pointer()
                                    .on_press(move || mobile_toc_open.update(|o| *o = !*o))
                                    .child(dynamic(move || {
                                        let t = docs_tokens();
                                        let ring_fg = if mobile_toc_open.get() {
                                            active_theme().accent
                                        } else {
                                            t.fg_muted
                                        };
                                        icon_progress_ring(
                                            progress,
                                            hero::with_alpha(t.fg_muted, 0.25),
                                            ring_fg,
                                            16.0,
                                        )
                                        .into_element()
                                    }))
                                    .child(
                                        text(if is_open { page_title } else { cur_section })
                                            .flex_1()
                                            .text_size(px(13.5))
                                            .font_weight(if is_open {
                                                FontWeight::MEDIUM
                                            } else {
                                                FontWeight::NORMAL
                                            })
                                            .text_color(move || {
                                                if mobile_toc_open.get() {
                                                    active_theme().foreground
                                                } else {
                                                    docs_tokens().fg_muted
                                                }
                                            }),
                                    )
                                    .child(dynamic(move || {
                                        if mobile_toc_open.get() {
                                            icon_chevron_up(docs_tokens().fg_subtle, 13.0)
                                                .into_element()
                                        } else {
                                            icon_chevron_down(docs_tokens().fg_subtle, 13.0)
                                                .into_element()
                                        }
                                    })),
                            )
                            .child(dynamic(move || {
                                let w = nsh_core::element::window().width.0;
                                let card_w = if w < 768.0 {
                                    (w - 16.0).max(260.0)
                                } else {
                                    (w - 264.0 - 32.0).clamp(300.0, 560.0)
                                };
                                mobile_toc_open.get().then(|| {
                                    let items_pop = items.clone();
                                    let mut list = view().flex_col().px_4().py_3().gap(px(2.0));
                                    for (idx, (key, cn_lbl, is_h3)) in
                                        items_pop.into_iter().enumerate()
                                    {
                                        list = list.child(
                                            view()
                                                .role(AccessibilityRole::Button)
                                                .py(px(5.0))
                                                .px_2()
                                                .rounded(px(8.0))
                                                .hover(|s| s.bg(move || docs_tokens().item_hover))
                                                .cursor_pointer()
                                                .on_press(move || {
                                                    active_toc.set(idx);
                                                    mobile_toc_open.set(false);
                                                    push_anchor(active_page.get_untracked(), key);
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
                                                .pl(if is_h3 { px(20.0) } else { px(8.0) })
                                                .child(
                                                    text(move || tr(key, cn_lbl))
                                                        .text_size(px(13.0))
                                                        .font_weight(if active_toc.get() == idx {
                                                            FontWeight::MEDIUM
                                                        } else {
                                                            FontWeight::NORMAL
                                                        })
                                                        .text_color(move || {
                                                            if active_toc.get() == idx {
                                                                active_theme().foreground
                                                            } else {
                                                                docs_tokens().fg_subtle
                                                            }
                                                        }),
                                                ),
                                        );
                                    }
                                    overlay()
                                        .anchor(&toc_bar_ref)
                                        .placement(Placement::Bottom)
                                        .align(Align::Start)
                                        .offset(px(2.0))
                                        .on_press_outside(move |_: &Point<Points>| {
                                            mobile_toc_open.set(false)
                                        })
                                        .on_cancel(move || mobile_toc_open.set(false))
                                        .child(hero::motion::overlay_pop_in(
                                            view()
                                                .relative()
                                                .w(px(card_w))
                                                .max_h(px(360.0))
                                                .rounded(px(16.0))
                                                .bg(move || active_theme().overlay)
                                                .border(px(1.0))
                                                .border_color(move || docs_tokens().divider)
                                                .shadow_xl()
                                                .overflow_hidden()
                                                .child(scroll().max_h(px(360.0)).child(list))
                                                .child(
                                                    view()
                                                        .absolute()
                                                        .bottom(px(0.0))
                                                        .left(px(0.0))
                                                        .right(px(0.0))
                                                        .h(px(28.0))
                                                        .pointer_events(PointerEvents::None)
                                                        .bg_linear_to_b()
                                                        .gradient_from(move || {
                                                            AdaptiveColor::from(hero::with_alpha(
                                                                active_theme().overlay,
                                                                0.0,
                                                            ))
                                                        })
                                                        .gradient_to(move || {
                                                            AdaptiveColor::from(
                                                                active_theme().overlay,
                                                            )
                                                        }),
                                                ),
                                            0.98,
                                            0.0,
                                            -6.0,
                                            160.0,
                                        ))
                                })
                            }))
                            .into_element(),
                    )
                }))
                // Main column + Right TOC
                .child(
                    view()
                        .flex_1()
                        .flex_row()
                        .w(pct_full)
                        .min_h(px(0.0))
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
                                        .px(move || {
                                            if nsh_core::element::window().width.0 < 640.0 {
                                                px(16.0)
                                            } else {
                                                px(32.0)
                                            }
                                        })
                                        .pt_4()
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
                                            let is_phone =
                                                nsh_core::element::window().width.0 < 640.0;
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
                                                .child(render_official_doc(
                                                    meta.slug,
                                                    render_page(id, active_page).into_element(),
                                                    move |rslug| {
                                                        if let Some(target) = ALL_ENTRIES
                                                            .iter()
                                                            .find(|e| e.slug == rslug)
                                                        {
                                                            push_route(
                                                                target.id,
                                                                active_page,
                                                                active_toc,
                                                            );
                                                        }
                                                    },
                                                ))
                                                .child(
                                                    (if is_phone {
                                                        view().flex_col()
                                                    } else {
                                                        view().flex_row()
                                                    })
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
                                                                        docs_tokens().item_active
                                                                    })
                                                                })
                                                                .transition_colors()
                                                                .duration(150.0)
                                                                .cursor_pointer()
                                                                .on_press(move || {
                                                                    last_pushed.set(pid);
                                                                    push_route(
                                                                        pid,
                                                                        active_page,
                                                                        active_toc,
                                                                    );
                                                                })
                                                                .child(
                                                                    text(move || {
                                                                        tr("← Previous", "← 上一页")
                                                                    })
                                                                    .text_size(px(12.0))
                                                                    .text_color(move || {
                                                                        docs_tokens().fg_subtle
                                                                    }),
                                                                )
                                                                .child(
                                                                    text(move || {
                                                                        comp_title(pslug, ptitle)
                                                                    })
                                                                    .text_size(px(14.0))
                                                                    .font_weight(
                                                                        FontWeight::SEMIBOLD,
                                                                    )
                                                                    .text_color(move || {
                                                                        active_theme().foreground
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
                                                                        docs_tokens().item_active
                                                                    })
                                                                })
                                                                .transition_colors()
                                                                .duration(150.0)
                                                                .cursor_pointer()
                                                                .on_press(move || {
                                                                    last_pushed.set(nid);
                                                                    push_route(
                                                                        nid,
                                                                        active_page,
                                                                        active_toc,
                                                                    );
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
                                                                        comp_title(nslug, ntitle)
                                                                    })
                                                                    .text_size(px(14.0))
                                                                    .font_weight(
                                                                        FontWeight::SEMIBOLD,
                                                                    )
                                                                    .text_color(move || {
                                                                        active_theme().foreground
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
                        // Right "On this page" TOC (`>= 1280px`, `228px`, flat borderless matching `toc-items.tsx`)
                        .child(dynamic(move || {
                            let show_toc = nsh_core::element::window().width.0 >= 1280.0;
                            show_toc.then(|| {
                                view()
                                    .w(px(228.0))
                                    .flex_shrink_0()
                                    .flex_col()
                                    .gap_3()
                                    .px_5()
                                    .pt_4()
                                    .child(
                                        text(move || tr("On this page", "本页目录"))
                                            .text_size(px(12.5))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(move || docs_tokens().fg_subtle),
                                    )
                                    .child(dynamic(move || {
                                        let meta = entry(active_page.get());
                                        let items: Vec<(&'static str, &'static str, bool)> =
                                            if let Some(doc) =
                                                crate::docs_ref::official_doc(meta.slug)
                                            {
                                                doc.toc
                                                    .iter()
                                                    .map(|t| (t.en, t.cn, t.is_h3))
                                                    .collect()
                                            } else {
                                                meta.toc
                                                    .iter()
                                                    .map(|h| (*h, heading_label(h), false))
                                                    .collect()
                                            };
                                        let mut col = view().flex_col().gap(px(2.0));
                                        for (idx, (heading, cn_lbl, is_h3)) in
                                            items.into_iter().enumerate()
                                        {
                                            col = col.child(
                                                view()
                                                    .role(AccessibilityRole::Button)
                                                    .min_h(px(24.0))
                                                    .py(px(2.0))
                                                    .pl(if is_h3 { px(12.0) } else { px(0.0) })
                                                    .cursor_pointer()
                                                    .on_press(move || {
                                                        active_toc.set(idx);
                                                        let key = heading;
                                                        push_anchor(
                                                            active_page.get_untracked(),
                                                            key,
                                                        );
                                                        spawn(async move {
                                                            if let (Some(sec_ref), Some(sb)) = (
                                                                get_section_ref(key),
                                                                main_scroll_ref.measure().await,
                                                            ) && let Some(sec) =
                                                                sec_ref.measure().await
                                                            {
                                                                let cur = scroll_y.get_untracked();
                                                                let target = (sec.page.y.0
                                                                    - sb.page.y.0
                                                                    + cur
                                                                    - 16.0)
                                                                    .max(0.0);
                                                                main_scroll_ref.scroll_to_offset(
                                                                    px(target),
                                                                    true,
                                                                );
                                                            }
                                                        });
                                                    })
                                                    .child(dynamic(move || {
                                                        let active = active_toc.get() == idx;
                                                        text(tr(heading, cn_lbl))
                                                            .text_size(px(13.0))
                                                            .line_height(px(20.0))
                                                            .font_weight(if active {
                                                                FontWeight::MEDIUM
                                                            } else {
                                                                FontWeight::NORMAL
                                                            })
                                                            .text_color(if active {
                                                                active_theme().foreground
                                                            } else {
                                                                docs_tokens().fg_subtle
                                                            })
                                                            .hover(move |s| {
                                                                s.text_color(move || {
                                                                    if active {
                                                                        active_theme().foreground
                                                                    } else {
                                                                        docs_tokens().fg
                                                                    }
                                                                })
                                                            })
                                                            .transition_colors()
                                                            .duration(150.0)
                                                            .into_element()
                                                    })),
                                            );
                                        }
                                        col.into_element()
                                    }))
                                    .into_element()
                            })
                        })),
                ),
        )
        // Mobile Navigation Drawer (`< 768px`, RIGHT-SIDE `w-[85%] max-w-[320px]` matching `sidebar.tsx:101`)
        .child(
            hero::drawer()
                .open(move || mobile_nav_open.get())
                .placement(hero::DrawerPlacement::Right)
                .size(move || (nsh_core::element::window().width.0 * 0.85).min(320.0))
                .on_close(move || mobile_nav_open.set(false))
                .child(nav_sidebar_content(true)),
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
                                            last_pushed.set(id);
                                            push_route(id, active_page, active_toc);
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

fn github_pill() -> impl IntoElement {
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
                let _ = open_url(REPO_URL).await;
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
        )
}

fn mode_chip(
    label: impl Fn() -> &'static str + 'static,
    pref: HeroThemePreference,
) -> impl IntoElement {
    view()
        .role(AccessibilityRole::Button)
        .flex_1()
        .h(px(26.0))
        .items_center()
        .justify_center()
        .rounded(px(999.0))
        .bg(move || {
            if theme_preference() == pref {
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
        .cursor_pointer()
        .on_press(move || set_theme_preference(pref))
        .child(
            text(label)
                .text_size(px(11.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || {
                    if theme_preference() == pref {
                        active_theme().foreground
                    } else {
                        docs_tokens().fg_muted
                    }
                }),
        )
}

fn lang_option(
    label: &'static str,
    target: Locale,
    open: Signal<bool>,
    active_page: Signal<CompId>,
) -> impl IntoElement {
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
            replace_route(active_page.get_untracked(), target, None);
            open.set(false);
        })
        .child(
            text(label)
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || active_theme().foreground),
        )
}

fn sidebar_badge(slug: &str) -> Option<(&'static str, &'static str)> {
    match slug {
        "themes" | "avatar-group" | "tabs" | "combo-box" | "sheet" => Some(("NEW", "新")),
        "checkbox" | "checkbox-group" | "radio-group" | "calendar" | "table" | "tooltip"
        | "toast" | "switch" => Some(("UPDATED", "更新")),
        _ => None,
    }
}

fn nav_item(
    label: impl Fn() -> &'static str + 'static,
    id: CompId,
    active_page: Signal<CompId>,
    active_toc: Signal<usize>,
    last_pushed: Signal<CompId>,
    mobile_nav_open: Signal<bool>,
    close_on_nav: bool,
) -> impl IntoElement {
    let badge = sidebar_badge(entry(id).slug);
    view()
        .role(AccessibilityRole::Button)
        .flex_row()
        .items_center()
        .justify_between()
        .gap_2()
        .min_h(px(28.0))
        .px_2()
        .py(px(5.0))
        .rounded(px(8.0))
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
            last_pushed.set(id);
            push_route(id, active_page, active_toc);
            if close_on_nav {
                mobile_nav_open.set(false);
            }
        })
        .child(
            text(label)
                .flex_1()
                .text_size(px(13.0))
                .line_height(px(18.0))
                .font_weight(FontWeight::MEDIUM)
                // Official HeroUI v3 `sidebar.tsx`: default `--docs-fg` (90%), active `foreground` (100%)
                .text_color(move || {
                    if active_page.get() == id {
                        active_theme().foreground
                    } else {
                        docs_tokens().fg
                    }
                }),
        )
        .child(badge.map(|(en, cn)| {
            text(move || tr(en, cn))
                .text_size(px(10.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(move || docs_tokens().fg_faint)
        }))
}
