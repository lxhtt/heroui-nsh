//! Media, Typography, and Data Display demos (6 groups: Avatar, AvatarGroup, Badge, Chip, Kbd, Typography).

use hero::{
    AvatarVariant, BadgePlacement, BadgeVariant, ChipColor, ChipSize, ChipVariant, HeroColor,
    HeroSize, TextVariant,
};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::preview_section;

pub fn avatar() -> impl IntoElement {
    preview_section(
        "Sizes & Colors",
        r#"hero::avatar("Ada Lovelace").size(HeroSize::Sm)
hero::avatar("Grace Hopper").color(HeroColor::Accent).variant(AvatarVariant::Soft)
hero::avatar("Linus Torvalds").size(HeroSize::Lg).color(HeroColor::Success)"#,
        r#"<Avatar name="Ada Lovelace" size="sm" />
<Avatar name="Grace Hopper" color="accent" variant="soft" />
<Avatar name="Linus Torvalds" size="lg" color="success" />"#,
        || {
            view()
                .flex_row()
                .items_center()
                .gap_3()
                .child(hero::avatar("Ada Lovelace").size(HeroSize::Sm))
                .child(
                    hero::avatar("Grace Hopper")
                        .color(HeroColor::Accent)
                        .variant(AvatarVariant::Soft),
                )
                .child(
                    hero::avatar("Linus Torvalds")
                        .size(HeroSize::Lg)
                        .color(HeroColor::Success),
                )
        },
    )
}

pub fn avatar_group() -> impl IntoElement {
    preview_section(
        "Stacked Group",
        r#"hero::avatar_group()
    .child(hero::avatar("AL").color(HeroColor::Accent))
    .child(hero::avatar("GH").color(HeroColor::Success))
    .child(hero::avatar("LT").color(HeroColor::Warning))"#,
        r#"<AvatarGroup>
  <Avatar name="AL" color="accent" />
  <Avatar name="GH" color="success" />
  <Avatar name="LT" color="warning" />
</AvatarGroup>"#,
        || {
            hero::avatar_group()
                .child(hero::avatar("AL").color(HeroColor::Accent))
                .child(hero::avatar("GH").color(HeroColor::Success))
                .child(hero::avatar("LT").color(HeroColor::Warning))
                .child(hero::avatar("KH").color(HeroColor::Danger))
        },
    )
}

pub fn badge() -> impl IntoElement {
    preview_section(
        "Variants & Placements",
        r#"hero::badge_anchor()
    .placement(BadgePlacement::TopRight)
    .badge(hero::badge("5").color(HeroColor::Danger).variant(BadgeVariant::Primary))
    .child(hero::avatar("JD"))"#,
        r#"<BadgeAnchor placement="top-right">
  <Badge label="5" color="danger" variant="primary" />
  <Avatar name="JD" />
</BadgeAnchor>"#,
        || {
            view()
                .flex_row()
                .items_center()
                .gap_6()
                .child(
                    hero::badge("New")
                        .color(HeroColor::Accent)
                        .variant(BadgeVariant::Soft),
                )
                .child(
                    hero::badge("Live")
                        .color(HeroColor::Success)
                        .variant(BadgeVariant::Primary),
                )
                .child(
                    hero::badge_anchor()
                        .child(hero::avatar("JD").color(HeroColor::Default))
                        .child(
                            hero::badge("3")
                                .color(HeroColor::Danger)
                                .placement(BadgePlacement::TopRight),
                        ),
                )
        },
    )
}

pub fn chip() -> impl IntoElement {
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Soft Statuses",
            r#"hero::chip("Accent").color(ChipColor::Accent).variant(ChipVariant::Soft)
hero::chip("Success").color(ChipColor::Success).variant(ChipVariant::Soft)"#,
            r#"<Chip label="Accent" color="accent" variant="soft" />
<Chip label="Success" color="success" variant="soft" />"#,
            || {
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap_2()
                    .child(hero::chip("Default").color(ChipColor::Default).variant(ChipVariant::Soft))
                    .child(hero::chip("Accent").color(ChipColor::Accent).variant(ChipVariant::Soft))
                    .child(hero::chip("Success").color(ChipColor::Success).variant(ChipVariant::Soft))
                    .child(hero::chip("Warning").color(ChipColor::Warning).variant(ChipVariant::Soft))
                    .child(hero::chip("Danger").color(ChipColor::Danger).variant(ChipVariant::Soft))
            },
        ))
        .child(preview_section(
            "Primary Solid & Sizes",
            r#"hero::chip("Accent").color(ChipColor::Accent).variant(ChipVariant::Primary).size(ChipSize::Sm)"#,
            r#"<Chip label="Accent" color="accent" variant="primary" size="sm" />"#,
            || {
                view()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(hero::chip("Small").color(ChipColor::Accent).variant(ChipVariant::Primary).size(ChipSize::Sm))
                    .child(hero::chip("Medium").color(ChipColor::Success).variant(ChipVariant::Primary).size(ChipSize::Md))
                    .child(hero::chip("Large").color(ChipColor::Warning).variant(ChipVariant::Primary).size(ChipSize::Lg))
                    .child(hero::chip("Danger").color(ChipColor::Danger).variant(ChipVariant::Primary).size(ChipSize::Md))
            },
        ))
}

pub fn kbd() -> impl IntoElement {
    preview_section(
        "Shortcuts",
        r#"hero::kbd("⌘ K")
hero::kbd("⇧ ⌘ P")"#,
        r#"<Kbd keys="⌘ K" />
<Kbd keys="⇧ ⌘ P" />"#,
        || {
            view()
                .flex_row()
                .items_center()
                .gap_3()
                .child(hero::kbd("⌘ K"))
                .child(hero::kbd("⇧ ⌘ P"))
                .child(hero::kbd("Enter"))
        },
    )
}

pub fn typography() -> impl IntoElement {
    preview_section(
        "Type Scale",
        r#"hero::typography("Heading 1").variant(TextVariant::H1)
hero::typography("Body text").variant(TextVariant::Body)"#,
        r#"<Typography content="Heading 1" variant="h1" />
<Typography content="Body text" variant="body" />"#,
        || {
            view()
                .flex_col()
                .gap_2()
                .child(hero::typography("Display").variant(TextVariant::Display))
                .child(hero::typography("Title").variant(TextVariant::Title))
                .child(hero::typography("Subtitle").variant(TextVariant::Subtitle))
                .child(
                    hero::typography("Body copy with balanced line height.")
                        .variant(TextVariant::Body),
                )
                .child(hero::typography("Caption text.").variant(TextVariant::Caption))
                .child(hero::typography("Muted helper text.").variant(TextVariant::Muted))
                .child(hero::typography("let x = 42;").variant(TextVariant::Code))
        },
    )
}
