//! Layout & Utilities category demos (6 groups: Card, Header, Separator, Surface, Toolbar, ScrollShadow).

use hero::{
    ButtonSize, ButtonVariant, CardVariant, SeparatorOrientation, SeparatorVariant, SurfaceVariant,
};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::{note_banner, preview_section};

pub fn card() -> impl IntoElement {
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
  <CardHeader>
    <CardTitle text="Default Card" />
    <CardDescription text="Semantic surface with border." />
  </CardHeader>
  <CardContent>...</CardContent>
  <CardFooter><Button label="Confirm" /></CardFooter>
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
}

pub fn header() -> impl IntoElement {
    preview_section(
        "Section Header",
        r#"hero::header("Preferences")"#,
        r#"<Header title="Preferences" />"#,
        || hero::header("Preferences"),
    )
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
                    .child(text("Left"))
                    .child(hero::separator().orientation(SeparatorOrientation::Vertical))
                    .child(text("Right"))
            },
        ))
}

pub fn surface() -> impl IntoElement {
    preview_section(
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
    )
}

pub fn toolbar() -> impl IntoElement {
    preview_section(
        "Action Toolbar",
        r#"hero::toolbar()
    .child(hero::button("Cut").variant(ButtonVariant::Ghost).size(ButtonSize::Sm))
    .child(hero::button("Copy").variant(ButtonVariant::Ghost).size(ButtonSize::Sm))
    .child(hero::button("Paste").variant(ButtonVariant::Ghost).size(ButtonSize::Sm))"#,
        r#"<Toolbar>
  <Button label="Cut" variant="ghost" size="sm" />
  <Button label="Copy" variant="ghost" size="sm" />
  <Button label="Paste" variant="ghost" size="sm" />
</Toolbar>"#,
        || {
            hero::toolbar()
                .child(
                    hero::button("Cut")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm),
                )
                .child(
                    hero::button("Copy")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm),
                )
                .child(
                    hero::button("Paste")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm),
                )
        },
    )
}

pub fn scroll_shadow() -> impl IntoElement {
    view()
        .flex_col()
        .gap_4()
        .child(preview_section(
            "Overflow Container",
            r#"hero::scroll_shadow().max_height(140.0).child(...)"#,
            r#"<ScrollShadow maxHeight={140}>...</ScrollShadow>"#,
            || {
                let mut rows = view().flex_col().gap_2().p_3();
                for i in 1..=8 {
                    rows = rows.child(text(format!("Scrollable item #{i}")).text_size(px(13.5)));
                }
                view()
                    .w(px(320.0))
                    .child(hero::scroll_shadow().max_height(140.0).child(rows))
            },
        ))
        .child(note_banner(
            "ScrollShadow uses translucent edge overlays rather than CSS mask-image gradients.",
        ))
}
