//! Navigation category demos (7 groups).

use hero::{ExpandedEvent, LinkUnderline, PageChangeEvent, active_theme};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::preview_section;

pub fn accordion() -> impl IntoElement {
    let a = signal(true);
    let b = signal(false);
    preview_section(
        "FAQ Accordion",
        r#"hero::accordion()
    .child(hero::accordion_item("What is HeroUI v3?").expanded(move || a.get())...)"#,
        r#"<Accordion>
  <AccordionItem title="What is HeroUI v3?" expanded={a()}>...</AccordionItem>
</Accordion>"#,
        move || {
            hero::accordion()
                .child(
                    hero::accordion_item("What is HeroUI v3?")
                        .expanded(move || a.get())
                        .on_change(move |ev: &ExpandedEvent| {
                            let ExpandedEvent::Change { expanded } = ev;
                            a.set(*expanded);
                        })
                        .child(
                            text("A modern design system translated 1:1 to Native Shell.")
                                .text_size(px(13.5)),
                        ),
                )
                .child(
                    hero::accordion_item("Does it work from both Rust and TSX?")
                        .expanded(move || b.get())
                        .on_change(move |ev: &ExpandedEvent| {
                            let ExpandedEvent::Change { expanded } = ev;
                            b.set(*expanded);
                        })
                        .child(
                            text("Yes. One Rust crate registers every component for both callers.")
                                .text_size(px(13.5)),
                        ),
                )
        },
    )
}

pub fn breadcrumbs() -> impl IntoElement {
    preview_section(
        "Navigation Trail",
        r#"hero::breadcrumbs()
    .child(hero::breadcrumb_item("Home"))
    .child(hero::breadcrumb_item("Components"))
    .child(hero::breadcrumb_item("Breadcrumbs").current(true))"#,
        r#"<Breadcrumbs>
  <BreadcrumbItem label="Home" />
  <BreadcrumbItem label="Components" />
  <BreadcrumbItem label="Breadcrumbs" current />
</Breadcrumbs>"#,
        || {
            hero::breadcrumbs()
                .child(hero::breadcrumb_item("Home"))
                .child(hero::breadcrumb_item("Components"))
                .child(hero::breadcrumb_item("Breadcrumbs").current(true))
        },
    )
}

pub fn disclosure() -> impl IntoElement {
    let open = signal(false);
    preview_section(
        "Collapsible",
        r#"hero::disclosure("Release notes").expanded(move || open.get())"#,
        r#"<Disclosure title="Release notes" expanded={open()}>...</Disclosure>"#,
        move || {
            hero::disclosure("Release notes")
                .expanded(move || open.get())
                .on_change(move |ev: &ExpandedEvent| {
                    let ExpandedEvent::Change { expanded } = ev;
                    open.set(*expanded);
                })
                .child(
                    text("v3.2.9 tokens ported with exact light and dark palettes.")
                        .text_size(px(13.5)),
                )
        },
    )
}

pub fn disclosure_group() -> impl IntoElement {
    let g1 = signal(true);
    let g2 = signal(false);
    preview_section(
        "Grouped Panels",
        r#"hero::disclosure_group()
    .child(hero::disclosure("Design Tokens")...)
    .child(hero::disclosure("Accessibility")...)"#,
        r#"<DisclosureGroup>
  <Disclosure title="Design Tokens">...</Disclosure>
  <Disclosure title="Accessibility">...</Disclosure>
</DisclosureGroup>"#,
        move || {
            hero::disclosure_group()
                .child(
                    hero::disclosure("Design Tokens")
                        .expanded(move || g1.get())
                        .on_change(move |ev: &ExpandedEvent| {
                            let ExpandedEvent::Change { expanded } = ev;
                            g1.set(*expanded);
                        })
                        .child(
                            text("Semantic colors derived from @heroui/styles 3.2.9.")
                                .text_size(px(13.0)),
                        ),
                )
                .child(
                    hero::disclosure("Accessibility")
                        .expanded(move || g2.get())
                        .on_change(move |ev: &ExpandedEvent| {
                            let ExpandedEvent::Change { expanded } = ev;
                            g2.set(*expanded);
                        })
                        .child(
                            text("Roles and checked/selected states wired via NSH.")
                                .text_size(px(13.0)),
                        ),
                )
        },
    )
}

pub fn link() -> impl IntoElement {
    preview_section(
        "Underline Modes",
        r#"hero::link("Default link").href("https://heroui.com")
hero::link("Always underlined").underline(LinkUnderline::Always)"#,
        r#"<Link label="Default link" href="https://heroui.com" />
<Link label="Always underlined" underline="always" />"#,
        || {
            view()
                .flex_row()
                .flex_wrap()
                .gap_4()
                .child(hero::link("HeroUI Docs").href("https://heroui.com"))
                .child(
                    hero::link("Always underlined")
                        .underline(LinkUnderline::Always)
                        .href("https://heroui.com"),
                )
                .child(
                    hero::link("No underline")
                        .underline(LinkUnderline::None)
                        .href("https://heroui.com"),
                )
        },
    )
}

pub fn pagination() -> impl IntoElement {
    let page = signal(2_u32);
    preview_section(
        "Interactive Pages",
        r#"hero::pagination().page(move || page.get()).total(8).on_change(...)"#,
        r#"<Pagination page={page()} total={8} onChange={(e) => page.set(e.page)} />"#,
        move || {
            view()
                .flex_col()
                .gap_3()
                .child(
                    hero::pagination()
                        .page(move || page.get())
                        .total(8)
                        .on_change(move |ev: &PageChangeEvent| {
                            let PageChangeEvent::Change { page: p } = ev;
                            page.set(*p);
                        }),
                )
                .child(
                    text(move || format!("Current page: {} of 8", page.get()))
                        .text_size(px(12.5))
                        .text_color(move || active_theme().muted),
                )
        },
    )
}

pub fn tabs() -> impl IntoElement {
    let active = signal(0_usize);
    preview_section(
        "Segmented Tabs",
        r#"hero::tabs()
    .child(hero::tab_list()
        .child(hero::tab("Overview").selected(move || active.get() == 0))
        .child(hero::tab("API").selected(move || active.get() == 1)))"#,
        r#"<Tabs>
  <TabList>
    <Tab label="Overview" selected={active() === 0} />
    <Tab label="API" selected={active() === 1} />
  </TabList>
</Tabs>"#,
        move || {
            hero::tabs()
                .child(
                    hero::tab_list()
                        .child(
                            hero::tab("Overview")
                                .selected(move || active.get() == 0)
                                .on_press(move || active.set(0)),
                        )
                        .child(
                            hero::tab("API")
                                .selected(move || active.get() == 1)
                                .on_press(move || active.set(1)),
                        )
                        .child(
                            hero::tab("Examples")
                                .selected(move || active.get() == 2)
                                .on_press(move || active.set(2)),
                        ),
                )
                .child(hero::tab_panel().child(text(move || match active.get() {
                    0 => "Overview tab panel content.",
                    1 => "API reference tab panel content.",
                    _ => "Interactive examples tab panel content.",
                })))
        },
    )
}
