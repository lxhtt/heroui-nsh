//! Navigation category demos (7 groups).

use hero::{
    ButtonSize, ButtonVariant, ExpandedEvent, LinkUnderline, PageChangeEvent, active_theme,
};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::preview_section;

pub fn accordion() -> impl IntoElement {
    let a = signal(true);
    let b = signal(false);
    let s1 = signal(0_usize);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "FAQ Accordion",
            r#"hero::accordion()
    .child(hero::accordion_item("What is HeroUI v3?").expanded(move || a.get())...)"#,
            r#"<Accordion>
  <Accordion.Item id="1">
    <Accordion.Trigger>What is HeroUI v3?</Accordion.Trigger>
    <Accordion.Panel>A modern design system translated 1:1 to Native Shell.</Accordion.Panel>
  </Accordion.Item>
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
        ))
        .child(preview_section(
            "Controlled",
            r#"// Single-expanded controlled accordion
hero::accordion().child(...)"#,
            r#"<Accordion expandedKeys={keys} onExpandedChange={setKeys} />"#,
            move || {
                hero::accordion()
                    .child(
                        hero::accordion_item("1. Install")
                            .expanded(move || s1.get() == 0)
                            .on_change(move |_: &ExpandedEvent| s1.set(0))
                            .child(text("Add heroui-nsh to your Cargo.toml.").text_size(px(13.0))),
                    )
                    .child(
                        hero::accordion_item("2. Configure Theme")
                            .expanded(move || s1.get() == 1)
                            .on_change(move |_: &ExpandedEvent| s1.set(1))
                            .child(
                                text("Switch light/dark mode or override the accent token.")
                                    .text_size(px(13.0)),
                            ),
                    )
                    .child(
                        hero::accordion_item("3. Package for Web")
                            .expanded(move || s1.get() == 2)
                            .on_change(move |_: &ExpandedEvent| s1.set(2))
                            .child(
                                text("Run `nsh package --target web` for a ~1.4 MB brotli build.")
                                    .text_size(px(13.0)),
                            ),
                    )
            },
        ))
}

pub fn breadcrumbs() -> impl IntoElement {
    let active = signal("Breadcrumbs");
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Navigation Trail",
            r#"hero::breadcrumbs()
    .child(hero::breadcrumb_item("Home"))
    .child(hero::breadcrumb_item("Components"))
    .child(hero::breadcrumb_item("Breadcrumbs").current(true))"#,
            r#"<Breadcrumbs>
  <Breadcrumbs.Item>Home</Breadcrumbs.Item>
  <Breadcrumbs.Item>Components</Breadcrumbs.Item>
  <Breadcrumbs.Item>Breadcrumbs</Breadcrumbs.Item>
</Breadcrumbs>"#,
            || {
                hero::breadcrumbs()
                    .child(hero::breadcrumb_item("Home"))
                    .child(hero::breadcrumb_item("Components"))
                    .child(hero::breadcrumb_item("Breadcrumbs").current(true))
            },
        ))
        .child(preview_section(
            "Interactive",
            r#"hero::breadcrumbs().child(hero::breadcrumb_item("Home").on_press(...))"#,
            r#"<Breadcrumbs onAction={setActive}>...</Breadcrumbs>"#,
            move || {
                view()
                    .flex_col()
                    .gap_2()
                    .items_center()
                    .child(
                        hero::breadcrumbs()
                            .child(
                                hero::breadcrumb_item("Home")
                                    .current(move || active.get() == "Home")
                                    .on_press(move || active.set("Home")),
                            )
                            .child(
                                hero::breadcrumb_item("Docs")
                                    .current(move || active.get() == "Docs")
                                    .on_press(move || active.set("Docs")),
                            )
                            .child(
                                hero::breadcrumb_item("Navigation")
                                    .current(move || active.get() == "Navigation")
                                    .on_press(move || active.set("Navigation")),
                            )
                            .child(
                                hero::breadcrumb_item("Breadcrumbs")
                                    .current(move || active.get() == "Breadcrumbs")
                                    .on_press(move || active.set("Breadcrumbs")),
                            ),
                    )
                    .child(
                        text(move || format!("Current: {}", active.get()))
                            .text_size(px(12.0))
                            .text_color(move || active_theme().muted),
                    )
            },
        ))
}

pub fn disclosure() -> impl IntoElement {
    let open = signal(false);
    let ctrl = signal(true);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Collapsible",
            r#"hero::disclosure("Release notes").expanded(move || open.get())"#,
            r#"<Disclosure isExpanded={open} onExpandedChange={setOpen}>
  <Disclosure.Trigger>Release notes</Disclosure.Trigger>
  <Disclosure.Content>v3.2.9 tokens ported.</Disclosure.Content>
</Disclosure>"#,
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
        ))
        .child(preview_section(
            "Controlled",
            r#"hero::disclosure("Advanced options").expanded(move || ctrl.get())"#,
            r#"<Disclosure isExpanded={expanded} onExpandedChange={setExpanded} />"#,
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .w(px(380.0))
                    .child(
                        hero::button(move || {
                            if ctrl.get() {
                                "Collapse Panel"
                            } else {
                                "Expand Panel"
                            }
                        })
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm)
                        .on_press(move || ctrl.update(|v| *v = !*v)),
                    )
                    .child(
                        hero::disclosure("Advanced options")
                            .expanded(move || ctrl.get())
                            .on_change(move |ev: &ExpandedEvent| {
                                let ExpandedEvent::Change { expanded } = ev;
                                ctrl.set(*expanded);
                            })
                            .child(
                                text("Toggle programmatically or click the disclosure header.")
                                    .text_size(px(13.0)),
                            ),
                    )
            },
        ))
}

pub fn disclosure_group() -> impl IntoElement {
    let g1 = signal(true);
    let g2 = signal(false);
    let g3 = signal(false);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Grouped Panels",
            r#"hero::disclosure_group()
    .child(hero::disclosure("Design Tokens")...)
    .child(hero::disclosure("Accessibility")...)
    .child(hero::disclosure("Packaging")...)"#,
            r#"<DisclosureGroup>
  <Disclosure id="tokens">...</Disclosure>
  <Disclosure id="a11y">...</Disclosure>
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
                    .child(
                        hero::disclosure("Packaging")
                            .expanded(move || g3.get())
                            .on_change(move |ev: &ExpandedEvent| {
                                let ExpandedEvent::Change { expanded } = ev;
                                g3.set(*expanded);
                            })
                            .child(
                                text("Pre-compressed brotli/gzip web output via nsh package.")
                                    .text_size(px(13.0)),
                            ),
                    )
            },
        ))
        .child(preview_section(
            "Controlled",
            r#"hero::disclosure_group()
    .child(hero::disclosure("General").expanded(move || active_idx.get() == 0))
    .child(hero::disclosure("Billing").expanded(move || active_idx.get() == 1))"#,
            r#"<DisclosureGroup expandedKeys={keys} onExpandedChange={setKeys}>...</DisclosureGroup>"#,
            || {
                let active_idx = signal(0_u8);
                view()
                    .flex_col()
                    .gap_3()
                    .w(Length::Definite(DefiniteLength::Fraction(Percentage(1.0))))
                    .child(
                        view()
                            .flex_row()
                            .gap_2()
                            .child(
                                hero::button(move || crate::i18n::tr("Open 1st", "展开第 1 项"))
                                    .variant(hero::ButtonVariant::Secondary)
                                    .size(hero::ButtonSize::Sm)
                                    .on_press(move || active_idx.set(0)),
                            )
                            .child(
                                hero::button(move || crate::i18n::tr("Open 2nd", "展开第 2 项"))
                                    .variant(hero::ButtonVariant::Secondary)
                                    .size(hero::ButtonSize::Sm)
                                    .on_press(move || active_idx.set(1)),
                            ),
                    )
                    .child(
                        hero::disclosure_group()
                            .child(
                                hero::disclosure(move || crate::i18n::tr("General", "常规设置"))
                                    .expanded(move || active_idx.get() == 0)
                                    .on_change(move |ev: &ExpandedEvent| {
                                        let ExpandedEvent::Change { expanded } = ev;
                                        active_idx.set(if *expanded { 0 } else { 99 });
                                    })
                                    .child(
                                        text(move || {
                                            crate::i18n::tr(
                                                "Workspace name, theme preference, and language.",
                                                "工作空间名称、主题偏好与界面语言。",
                                            )
                                        })
                                        .text_size(px(13.0)),
                                    ),
                            )
                            .child(
                                hero::disclosure(move || crate::i18n::tr("Billing", "账单与订阅"))
                                    .expanded(move || active_idx.get() == 1)
                                    .on_change(move |ev: &ExpandedEvent| {
                                        let ExpandedEvent::Change { expanded } = ev;
                                        active_idx.set(if *expanded { 1 } else { 99 });
                                    })
                                    .child(
                                        text(move || {
                                            crate::i18n::tr(
                                                "Invoices, seats, and payment methods.",
                                                "发票记录、成员席位与支付方式。",
                                            )
                                        })
                                        .text_size(px(13.0)),
                                    ),
                            ),
                    )
            },
        ))
}

pub fn link() -> impl IntoElement {
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Underline Modes",
            r#"hero::link("Default link").href("https://github.com/lxhtt/heroui-nsh")
hero::link("Always underlined").underline(LinkUnderline::Always)
hero::link("No underline").underline(LinkUnderline::None)"#,
            r#"<Link href="https://github.com/lxhtt/heroui-nsh">heroui-nsh</Link>
<Link underline="always" href="https://github.com/lxhtt/heroui-nsh">Always underlined</Link>
<Link underline="none" href="https://github.com/lxhtt/heroui-nsh">No underline</Link>"#,
            || {
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap_4()
                    .child(hero::link("heroui-nsh").href("https://github.com/lxhtt/heroui-nsh"))
                    .child(
                        hero::link("Always underlined")
                            .underline(LinkUnderline::Always)
                            .href("https://github.com/lxhtt/heroui-nsh"),
                    )
                    .child(
                        hero::link("No underline")
                            .underline(LinkUnderline::None)
                            .href("https://github.com/lxhtt/heroui-nsh"),
                    )
            },
        ))
        .child(preview_section(
            "With Icons",
            r#"hero::link("GitHub Repository ↗").href("https://github.com/lxhtt/heroui-nsh")"#,
            r#"<Link href="https://github.com/lxhtt/heroui-nsh">GitHub <Link.Icon /></Link>"#,
            || {
                view()
                    .flex_row()
                    .gap_4()
                    .child(
                        hero::link("GitHub Repository ↗")
                            .href("https://github.com/lxhtt/heroui-nsh"),
                    )
                    .child(hero::link("NSH Runtime ↗").href("https://nsh.dev"))
            },
        ))
}

pub fn pagination() -> impl IntoElement {
    let page = signal(2_u32);
    let jump = signal(1_u32);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Interactive Pages",
            r#"hero::pagination().page(move || page.get()).total(8).on_change(...)"#,
            r#"<Pagination page={page} total={8} onChange={setPage} />"#,
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .items_center()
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
        ))
        .child(preview_section(
            "Controlled",
            r#"hero::pagination().page(move || jump.get()).total(5)"#,
            r#"<Pagination page={jump} total={5} onChange={setJump} />"#,
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .items_center()
                    .child(
                        hero::pagination()
                            .page(move || jump.get())
                            .total(5)
                            .on_change(move |ev: &PageChangeEvent| {
                                let PageChangeEvent::Change { page: p } = ev;
                                jump.set(*p);
                            }),
                    )
                    .child(
                        view()
                            .flex_row()
                            .gap_2()
                            .child(
                                hero::button("First")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || jump.set(1)),
                            )
                            .child(
                                hero::button("Middle")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || jump.set(3)),
                            )
                            .child(
                                hero::button("Last")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || jump.set(5)),
                            ),
                    )
            },
        ))
}

pub fn tabs() -> impl IntoElement {
    let active = signal(0_usize);
    let ctrl = signal(1_usize);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Segmented Tabs",
            r#"hero::tabs()
    .child(hero::tab_list()
        .child(hero::tab("Overview").selected(move || active.get() == 0))
        .child(hero::tab("API").selected(move || active.get() == 1)))"#,
            r#"<Tabs>
  <Tabs.List>
    <Tabs.Tab id="overview">Overview</Tabs.Tab>
    <Tabs.Tab id="api">API</Tabs.Tab>
    <Tabs.Tab id="examples">Examples</Tabs.Tab>
  </Tabs.List>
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
        ))
        .child(preview_section(
            "Controlled",
            r#"hero::tabs().child(hero::tab_list()...) // synced with external buttons"#,
            r#"<Tabs selectedKey={tab} onSelectionChange={setTab} />"#,
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .items_center()
                    .child(
                        hero::tabs()
                            .child(
                                hero::tab_list()
                                    .child(
                                        hero::tab("Design")
                                            .selected(move || ctrl.get() == 0)
                                            .on_press(move || ctrl.set(0)),
                                    )
                                    .child(
                                        hero::tab("Code")
                                            .selected(move || ctrl.get() == 1)
                                            .on_press(move || ctrl.set(1)),
                                    )
                                    .child(
                                        hero::tab("Preview")
                                            .selected(move || ctrl.get() == 2)
                                            .on_press(move || ctrl.set(2)),
                                    ),
                            )
                            .child(hero::tab_panel().child(text(move || match ctrl.get() {
                                0 => "Design tokens and spacing rules.",
                                1 => "Rust builder and TSX bindings.",
                                _ => "Live interactive component stage.",
                            }))),
                    )
                    .child(
                        hero::button("Jump to Preview")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_press(move || ctrl.set(2)),
                    )
            },
        ))
}
