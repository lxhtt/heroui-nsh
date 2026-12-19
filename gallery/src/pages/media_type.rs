//! Media, Typography, and Data Display demos (6 groups: Avatar, AvatarGroup, Badge, Chip, Kbd, Typography).

use hero::{
    AvatarVariant, BadgePlacement, BadgeVariant, ChipColor, ChipSize, ChipVariant, HeroColor,
    HeroSize, TextVariant,
};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::preview_section;

pub fn avatar() -> impl IntoElement {
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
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
        ))
        .child(preview_section(
            "Variants",
            r#"hero::avatar("Default").variant(AvatarVariant::Default)
hero::avatar("Soft").variant(AvatarVariant::Soft).color(HeroColor::Warning)
hero::avatar("Danger").variant(AvatarVariant::Soft).color(HeroColor::Danger)"#,
            r#"<Avatar variant="default" /><Avatar variant="soft" color="warning" />"#,
            || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(hero::avatar("AL").color(HeroColor::Default))
                    .child(
                        hero::avatar("GH")
                            .variant(AvatarVariant::Soft)
                            .color(HeroColor::Warning),
                    )
                    .child(
                        hero::avatar("KH")
                            .variant(AvatarVariant::Soft)
                            .color(HeroColor::Danger),
                    )
            },
        ))
}

pub fn avatar_group() -> impl IntoElement {
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Stacked Group",
            r#"hero::avatar_group()
    .child(hero::avatar("AL").color(HeroColor::Accent))
    .child(hero::avatar("GH").color(HeroColor::Success))
    .child(hero::avatar("LT").color(HeroColor::Warning))
    .child(hero::avatar("KH").color(HeroColor::Danger))"#,
            r#"<AvatarGroup>
  <Avatar name="AL" color="accent" />
  <Avatar name="GH" color="success" />
  <Avatar name="LT" color="warning" />
  <Avatar name="KH" color="danger" />
</AvatarGroup>"#,
            || {
                hero::avatar_group()
                    .child(hero::avatar("AL").color(HeroColor::Accent))
                    .child(hero::avatar("GH").color(HeroColor::Success))
                    .child(hero::avatar("LT").color(HeroColor::Warning))
                    .child(hero::avatar("KH").color(HeroColor::Danger))
            },
        ))
        .child(preview_section(
            "Max & Grid",
            r#"hero::avatar_group().max_count(3).total(8)
    .child(hero::avatar("AL").color(HeroColor::Accent))
    .child(hero::avatar("GH").color(HeroColor::Success))
    .child(hero::avatar("LT").color(HeroColor::Warning))"#,
            r#"<AvatarGroup max={3} total={8} isGrid>...</AvatarGroup>"#,
            || {
                view()
                    .flex_col()
                    .gap_4()
                    .items_center()
                    .child(
                        hero::avatar_group()
                            .max_count(3)
                            .total(8)
                            .child(hero::avatar("AL").color(HeroColor::Accent))
                            .child(hero::avatar("GH").color(HeroColor::Success))
                            .child(hero::avatar("LT").color(HeroColor::Warning)),
                    )
                    .child(
                        hero::avatar_group()
                            .grid(true)
                            .max_count(4)
                            .total(12)
                            .child(hero::avatar("JD").color(HeroColor::Default))
                            .child(hero::avatar("MK").color(HeroColor::Accent))
                            .child(hero::avatar("RS").color(HeroColor::Success))
                            .child(hero::avatar("LW").color(HeroColor::Danger)),
                    )
            },
        ))
}

pub fn badge() -> impl IntoElement {
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Variants & Placements",
            r#"hero::badge_anchor()
    .child(hero::avatar("JD"))
    .child(hero::badge("3").color(HeroColor::Danger).placement(BadgePlacement::TopRight))"#,
            r#"<Badge.Anchor>
  <Avatar name="JD" />
  <Badge color="danger" placement="top-right">3</Badge>
</Badge.Anchor>"#,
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
        ))
        .child(preview_section(
            "Placements",
            r#"hero::badge("1").placement(BadgePlacement::TopRight)
hero::badge("2").placement(BadgePlacement::BottomRight)
hero::badge("3").placement(BadgePlacement::TopLeft)"#,
            r#"<Badge placement="top-right|bottom-right|top-left|bottom-left" />"#,
            || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_6()
                    .child(
                        hero::badge_anchor().child(hero::avatar("TR")).child(
                            hero::badge("1")
                                .color(HeroColor::Accent)
                                .placement(BadgePlacement::TopRight),
                        ),
                    )
                    .child(
                        hero::badge_anchor().child(hero::avatar("BR")).child(
                            hero::badge("2")
                                .color(HeroColor::Success)
                                .placement(BadgePlacement::BottomRight),
                        ),
                    )
                    .child(
                        hero::badge_anchor().child(hero::avatar("TL")).child(
                            hero::badge("3")
                                .color(HeroColor::Warning)
                                .placement(BadgePlacement::TopLeft),
                        ),
                    )
            },
        ))
}

pub fn chip() -> impl IntoElement {
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Soft Statuses",
            r#"hero::chip("Accent").color(ChipColor::Accent).variant(ChipVariant::Soft)
hero::chip("Success").color(ChipColor::Success).variant(ChipVariant::Soft)"#,
            r#"<Chip color="accent" variant="soft">Accent</Chip>
<Chip color="success" variant="soft">Success</Chip>"#,
            || {
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        hero::chip("Default")
                            .color(ChipColor::Default)
                            .variant(ChipVariant::Soft),
                    )
                    .child(
                        hero::chip("Accent")
                            .color(ChipColor::Accent)
                            .variant(ChipVariant::Soft),
                    )
                    .child(
                        hero::chip("Success")
                            .color(ChipColor::Success)
                            .variant(ChipVariant::Soft),
                    )
                    .child(
                        hero::chip("Warning")
                            .color(ChipColor::Warning)
                            .variant(ChipVariant::Soft),
                    )
                    .child(
                        hero::chip("Danger")
                            .color(ChipColor::Danger)
                            .variant(ChipVariant::Soft),
                    )
            },
        ))
        .child(preview_section(
            "Primary Solid & Sizes",
            r#"hero::chip("Accent").color(ChipColor::Accent).variant(ChipVariant::Primary).size(ChipSize::Sm)"#,
            r#"<Chip color="accent" variant="primary" size="sm">Accent</Chip>"#,
            || {
                view()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        hero::chip("Small")
                            .color(ChipColor::Accent)
                            .variant(ChipVariant::Primary)
                            .size(ChipSize::Sm),
                    )
                    .child(
                        hero::chip("Medium")
                            .color(ChipColor::Success)
                            .variant(ChipVariant::Primary)
                            .size(ChipSize::Md),
                    )
                    .child(
                        hero::chip("Large")
                            .color(ChipColor::Warning)
                            .variant(ChipVariant::Primary)
                            .size(ChipSize::Lg),
                    )
                    .child(
                        hero::chip("Danger")
                            .color(ChipColor::Danger)
                            .variant(ChipVariant::Primary)
                            .size(ChipSize::Md),
                    )
            },
        ))
        .child(preview_section(
            "Variants",
            r#"hero::chip("Secondary").variant(ChipVariant::Secondary)
hero::chip("Tertiary").variant(ChipVariant::Tertiary)"#,
            r#"<Chip variant="secondary">Secondary</Chip>
<Chip variant="tertiary">Tertiary</Chip>"#,
            || {
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        hero::chip("Secondary")
                            .color(ChipColor::Accent)
                            .variant(ChipVariant::Secondary),
                    )
                    .child(
                        hero::chip("Tertiary")
                            .color(ChipColor::Success)
                            .variant(ChipVariant::Tertiary),
                    )
                    .child(
                        hero::chip("Default Soft")
                            .color(ChipColor::Default)
                            .variant(ChipVariant::Soft),
                    )
            },
        ))
}

pub fn kbd() -> impl IntoElement {
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Shortcuts",
            r#"hero::kbd("⌘ K")
hero::kbd("⇧ ⌘ P")
hero::kbd("Enter")"#,
            r#"<Kbd>⌘ K</Kbd>
<Kbd>⇧ ⌘ P</Kbd>
<Kbd>Enter</Kbd>"#,
            || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(hero::kbd("⌘ K"))
                    .child(hero::kbd("⇧ ⌘ P"))
                    .child(hero::kbd("Enter"))
            },
        ))
        .child(preview_section(
            "Usage",
            r#"view().flex_row().gap_2().child(text("Save")).child(hero::kbd("⌘ S"))"#,
            r#"<span>Save <Kbd>⌘ S</Kbd></span>"#,
            || {
                view()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap_5()
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(text("Copy").text_size(px(13.0)))
                            .child(hero::kbd("⌘ C")),
                    )
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(text("Paste").text_size(px(13.0)))
                            .child(hero::kbd("⌘ V")),
                    )
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(text("Undo").text_size(px(13.0)))
                            .child(hero::kbd("⌘ Z")),
                    )
            },
        ))
}

pub fn typography() -> impl IntoElement {
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Type Scale",
            r#"hero::typography("Heading 1").variant(TextVariant::Display)
hero::typography("Body text").variant(TextVariant::Body)
hero::typography("let x = 42;").variant(TextVariant::Code)"#,
            r#"<Typography variant="display">Display</Typography>
<Typography variant="body">Body copy</Typography>
<Typography variant="code">let x = 42;</Typography>"#,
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
        ))
        .child(preview_section(
            "Prose",
            r#"view().flex_col().gap_2()
    .child(hero::typography("Design Principles").variant(TextVariant::Title))
    .child(hero::typography("Balanced contrast and clear hierarchy.").variant(TextVariant::Body))"#,
            r#"<article className="prose">
  <h2>Design Principles</h2>
  <p>Balanced contrast and clear hierarchy.</p>
</article>"#,
            || {
                view()
                    .flex_col()
                    .gap_2()
                    .w(px(360.0))
                    .child(
                        hero::typography(move || {
                            crate::i18n::tr("Design Principles", "设计原则")
                        })
                        .variant(TextVariant::Title),
                    )
                    .child(
                        hero::typography(move || {
                            crate::i18n::tr(
                                "HeroUI v3 pairs crisp contrast, semantic surfaces, and responsive rhythm.",
                                "HeroUI v3 结合了清晰的对比度、语义表面层次与一致的排版节奏。",
                            )
                        })
                        .variant(TextVariant::Body),
                    )
                    .child(
                        hero::typography(move || {
                            crate::i18n::tr(
                                "Updated for NSH 0.10.1 · @heroui/styles 3.2.9",
                                "适配 NSH 0.10.1 · @heroui/styles 3.2.9",
                            )
                        })
                        .variant(TextVariant::Muted),
                    )
            },
        ))
}
