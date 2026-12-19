//! Layout & Utilities category demos (6 groups: Card, Header, Separator, Surface, Toolbar, ScrollShadow).

use hero::{
    ButtonSize, ButtonVariant, CardVariant, ChipColor, ChipSize, ChipVariant, HeroColor,
    SeparatorOrientation, SeparatorVariant, SurfaceVariant, active_theme,
};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::preview_section;

pub fn card() -> impl IntoElement {
    let saved = signal(false);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Default Card",
            r#"hero::card()
    .child(hero::card_header()
        .child(hero::card_title("Default Card"))
        .child(hero::card_description("Semantic surface with border.")))
    .child(hero::card_content().child(text("Card body")))
    .child(hero::card_footer().child(hero::button("Confirm")))"#,
            r#"<Card>
  <Card.Header>
    <Card.Title>Default Card</Card.Title>
    <Card.Description>Semantic surface with border.</Card.Description>
  </Card.Header>
  <Card.Content>Card body</Card.Content>
  <Card.Footer><Button>Confirm</Button></Card.Footer>
</Card>"#,
            || {
                view().w(px(380.0)).child(
                    hero::card()
                        .variant(CardVariant::Default)
                        .child(
                            hero::card_header()
                                .child(hero::card_title("Default Card"))
                                .child(hero::card_description(
                                    "Matches card.css default surface + border.",
                                )),
                        )
                        .child(
                            hero::card_content()
                                .child(text("Card content slot").text_size(px(14.0))),
                        )
                        .child(
                            hero::card_footer()
                                .child(hero::button("Confirm").size(ButtonSize::Sm))
                                .child(
                                    hero::button("Cancel")
                                        .size(ButtonSize::Sm)
                                        .variant(ButtonVariant::Ghost),
                                ),
                        ),
                )
            },
        ))
        .child(preview_section(
            "Surface Variants",
            r#"hero::card().variant(CardVariant::Secondary)
hero::card().variant(CardVariant::Tertiary)"#,
            r#"<Card variant="secondary">...</Card>
<Card variant="tertiary">...</Card>"#,
            || {
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap_3()
                    .child(
                        hero::card()
                            .variant(CardVariant::Secondary)
                            .child(hero::card_title("Secondary Card"))
                            .child(hero::card_description("Inset surface without shadow.")),
                    )
                    .child(
                        hero::card()
                            .variant(CardVariant::Tertiary)
                            .child(hero::card_title("Tertiary Card"))
                            .child(hero::card_description("Deepest inset surface.")),
                    )
            },
        ))
        .child(preview_section(
            "Interactive",
            r#"hero::card()
    .child(hero::card_header().child(hero::avatar("Ada Lovelace"))...)
    .child(hero::card_footer().child(hero::button("Follow")...))"#,
            r#"<Card><Card.Header><Avatar name="Ada" /></Card.Header>...</Card>"#,
            move || {
                view().w(px(360.0)).child(
                    hero::card()
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .gap_3()
                                        .child(
                                            hero::avatar("Ada Lovelace").color(HeroColor::Accent),
                                        )
                                        .child(
                                            view()
                                                .flex_col()
                                                .child(hero::card_title("Ada Lovelace"))
                                                .child(hero::card_description("@ada · Systems")),
                                        ),
                                )
                                .child(
                                    hero::chip("Pro")
                                        .color(ChipColor::Success)
                                        .variant(ChipVariant::Soft)
                                        .size(ChipSize::Sm),
                                ),
                        )
                        .child(
                            hero::card_content().child(
                                text("Building native cross-platform interfaces with Rust.")
                                    .text_size(px(13.0))
                                    .text_color(move || active_theme().muted),
                            ),
                        )
                        .child(
                            hero::card_footer().child(
                                hero::button(
                                    move || {
                                        if saved.get() { "Following" } else { "Follow" }
                                    },
                                )
                                .variant(move || {
                                    if saved.get() {
                                        ButtonVariant::Secondary
                                    } else {
                                        ButtonVariant::Primary
                                    }
                                })
                                .size(ButtonSize::Sm)
                                .on_press(move || saved.update(|v| *v = !*v)),
                            ),
                        ),
                )
            },
        ))
}

pub fn header() -> impl IntoElement {
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Section Header",
            r#"hero::header("Preferences")"#,
            r#"<Header>Preferences</Header>"#,
            || hero::header("Preferences"),
        ))
        .child(preview_section(
            "Sections & Items",
            r#"view().flex_col().gap_2()
    .child(hero::header("Account"))
    .child(hero::button("Profile").variant(ButtonVariant::Ghost))"#,
            r#"<Header>Account</Header>"#,
            || {
                view()
                    .flex_col()
                    .gap_2()
                    .w(px(260.0))
                    .child(hero::header("Account"))
                    .child(
                        hero::button("Profile Settings")
                            .variant(ButtonVariant::Secondary)
                            .full_width(true),
                    )
                    .child(hero::header("Workspace"))
                    .child(
                        hero::button("Members & Roles")
                            .variant(ButtonVariant::Ghost)
                            .full_width(true),
                    )
            },
        ))
}

pub fn separator() -> impl IntoElement {
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Horizontal Variants",
            r#"hero::separator().variant(SeparatorVariant::Default)
hero::separator().variant(SeparatorVariant::Secondary)
hero::separator().variant(SeparatorVariant::Tertiary)"#,
            r#"<Separator variant="default" />
<Separator variant="secondary" />
<Separator variant="tertiary" />"#,
            || {
                view()
                    .flex_col()
                    .gap_3()
                    .w(px(360.0))
                    .child(hero::separator().variant(SeparatorVariant::Default))
                    .child(hero::separator().variant(SeparatorVariant::Secondary))
                    .child(hero::separator().variant(SeparatorVariant::Tertiary))
            },
        ))
        .child(preview_section(
            "Vertical",
            r#"hero::separator().orientation(SeparatorOrientation::Vertical)"#,
            r#"<Separator orientation="vertical" />"#,
            || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .h(px(24.0))
                    .child(text("Blog"))
                    .child(hero::separator().orientation(SeparatorOrientation::Vertical))
                    .child(text("Docs"))
                    .child(hero::separator().orientation(SeparatorOrientation::Vertical))
                    .child(text("Source"))
            },
        ))
}

pub fn surface() -> impl IntoElement {
    view()
        .flex_col()
        .gap_6()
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
                    .flex_col()
                    .gap_3()
                    .w(px(360.0))
                    .child(
                        hero::surface()
                            .variant(SurfaceVariant::Default)
                            .child(text("Surface Default")),
                    )
                    .child(
                        hero::surface()
                            .variant(SurfaceVariant::Secondary)
                            .child(text("Surface Secondary")),
                    )
                    .child(
                        hero::surface()
                            .variant(SurfaceVariant::Tertiary)
                            .child(text("Surface Tertiary")),
                    )
            },
        ))
        .child(preview_section(
            "With Form Components",
            r#"hero::surface()
    .variant(SurfaceVariant::Secondary)
    .child(hero::label("Workspace name"))
    .child(hero::input_field().placeholder("Acme Corp"))"#,
            r#"<Surface variant="secondary">
  <TextField><Label>Workspace name</Label><Input /></TextField>
</Surface>"#,
            || {
                view().w(px(360.0)).child(
                    hero::surface().variant(SurfaceVariant::Secondary).child(
                        view()
                            .flex_col()
                            .gap_3()
                            .w(Length::Definite(DefiniteLength::Fraction(Percentage(1.0))))
                            .child(hero::label(move || {
                                crate::i18n::tr("Workspace name", "工作空间名称")
                            }))
                            .child(hero::input_field().placeholder(move || {
                                crate::i18n::tr("Enter workspace...", "输入工作空间名称...")
                            }))
                            .child(hero::description(move || {
                                crate::i18n::tr(
                                    "Displayed across billing and invites.",
                                    "显示在账单与邀请邮件中。",
                                )
                            })),
                    ),
                )
            },
        ))
}

pub fn toolbar() -> impl IntoElement {
    let last = signal("Ready".to_string());
    let mode = signal("Bold".to_string());
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Action Toolbar",
            r#"hero::toolbar()
    .child(hero::button("Cut").variant(ButtonVariant::Ghost).size(ButtonSize::Sm))
    .child(hero::button("Copy").variant(ButtonVariant::Ghost).size(ButtonSize::Sm))
    .child(hero::button("Paste").variant(ButtonVariant::Ghost).size(ButtonSize::Sm))"#,
            r#"<Toolbar>
  <Button variant="ghost" size="sm">Cut</Button>
  <Button variant="ghost" size="sm">Copy</Button>
  <Button variant="ghost" size="sm">Paste</Button>
</Toolbar>"#,
            move || {
                view()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .child(
                        hero::toolbar()
                            .child(
                                hero::button("Cut")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || last.set("Cut".to_string())),
                            )
                            .child(
                                hero::button("Copy")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || last.set("Copy".to_string())),
                            )
                            .child(hero::separator().orientation(SeparatorOrientation::Vertical))
                            .child(
                                hero::button("Paste")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || last.set("Paste".to_string())),
                            ),
                    )
                    .child(
                        text(move || format!("Action: {}", last.get()))
                            .text_size(px(12.0))
                            .text_color(move || active_theme().muted),
                    )
            },
        ))
        .child(preview_section(
            "With ButtonGroup",
            r#"hero::toolbar().child(hero::button_group().child(...))"#,
            r#"<Toolbar>
  <ButtonGroup><Button>B</Button><Button>I</Button><Button>U</Button></ButtonGroup>
</Toolbar>"#,
            move || {
                view()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .child(
                        hero::toolbar().child(
                            hero::button_group()
                                .child(
                                    hero::button("B")
                                        .variant(move || {
                                            if mode.get() == "Bold" {
                                                ButtonVariant::Primary
                                            } else {
                                                ButtonVariant::Secondary
                                            }
                                        })
                                        .size(ButtonSize::Sm)
                                        .on_press(move || mode.set("Bold".to_string())),
                                )
                                .child(
                                    hero::button("I")
                                        .variant(move || {
                                            if mode.get() == "Italic" {
                                                ButtonVariant::Primary
                                            } else {
                                                ButtonVariant::Secondary
                                            }
                                        })
                                        .size(ButtonSize::Sm)
                                        .on_press(move || mode.set("Italic".to_string())),
                                )
                                .child(
                                    hero::button("U")
                                        .variant(move || {
                                            if mode.get() == "Underline" {
                                                ButtonVariant::Primary
                                            } else {
                                                ButtonVariant::Secondary
                                            }
                                        })
                                        .size(ButtonSize::Sm)
                                        .on_press(move || mode.set("Underline".to_string())),
                                ),
                        ),
                    )
                    .child(
                        text(move || format!("Style: {}", mode.get()))
                            .text_size(px(12.0))
                            .text_color(move || active_theme().muted),
                    )
            },
        ))
}

pub fn scroll_shadow() -> impl IntoElement {
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Overflow Container",
            r#"hero::scroll_shadow().max_height(140.0).child(...)"#,
            r#"<ScrollShadow className="h-[140px]">...</ScrollShadow>"#,
            || {
                let mut rows = view().flex_col().gap_2().p_3();
                for i in 1..=12 {
                    rows = rows.child(text(format!("Scrollable item #{i}")).text_size(px(13.5)));
                }
                view()
                    .w(px(320.0))
                    .child(hero::scroll_shadow().max_height(140.0).child(rows))
            },
        ))
        .child(preview_section(
            "With Card",
            r#"hero::card().child(hero::scroll_shadow().max_height(150.0).child(...))"#,
            r#"<Card><ScrollShadow className="h-[150px]">...</ScrollShadow></Card>"#,
            || {
                let mut items = view().flex_col().gap_2().p_2();
                for i in 1..=10 {
                    items = items.child(
                        view()
                            .flex_row()
                            .justify_between()
                            .py_1()
                            .child(text(format!("Release v3.2.{i}")).text_size(px(13.0)))
                            .child(
                                hero::chip("Stable")
                                    .size(ChipSize::Sm)
                                    .variant(ChipVariant::Soft)
                                    .color(ChipColor::Success),
                            ),
                    );
                }
                view().w(px(340.0)).child(
                    hero::card()
                        .child(hero::card_header().child(hero::card_title(move || {
                            crate::i18n::tr("Changelog", "更新日志")
                        })))
                        .child(hero::scroll_shadow().max_height(150.0).child(items)),
                )
            },
        ))
}
