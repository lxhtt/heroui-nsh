//! 1:1 Gallery mirroring official HeroUI v3 demos (starting with Button, Card, Chip, Surface, Separator).

use heroui_nsh as hero;
use hero::{
    ButtonSize, ButtonVariant, CardVariant, ChipColor, ChipSize, ChipVariant, HERO_DEFAULT_ACCENT,
    HERO_DEFAULT_ACCENT_FG, HeroThemeMode, SeparatorOrientation, SeparatorVariant, SurfaceVariant,
    active_theme, hex_rgba, set_accent, toggle_theme_mode,
};
use nsh_core::element::desktop::window as app_window;
use nsh_core::prelude::*;

#[native_module("heroui-gallery/native")]
fn native(registry: &mut Registry) {
    registry.register::<GalleryApp>();
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Button,
    Card,
    Chip,
    Surface,
    Separator,
}

fn section_title(label: &'static str) -> impl IntoElement {
    text(label)
        .text_size(px(14.0))
        .text_color(move || active_theme().muted)
}

fn button_page() -> impl IntoElement {
    let clicks = signal(0_u32);
    view()
        .flex_col()
        .gap_5()
        .child(
            hero::card()
                .child(hero::card_header().child(hero::card_title("Variants")))
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .gap_2()
                        .child(hero::button("Primary").variant(ButtonVariant::Primary).on_press(move || clicks.update(|c| *c += 1)))
                        .child(hero::button("Secondary").variant(ButtonVariant::Secondary))
                        .child(hero::button("Tertiary").variant(ButtonVariant::Tertiary))
                        .child(hero::button("Outline").variant(ButtonVariant::Outline))
                        .child(hero::button("Ghost").variant(ButtonVariant::Ghost))
                        .child(hero::button("Danger").variant(ButtonVariant::Danger))
                        .child(hero::button("Danger Soft").variant(ButtonVariant::DangerSoft)),
                )
                .child(
                    text(move || format!("Primary clicks: {}", clicks.get()))
                        .text_size(px(12.0))
                        .text_color(move || active_theme().muted),
                ),
        )
        .child(
            hero::card()
                .child(hero::card_header().child(hero::card_title("Sizes & States")))
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(hero::button("Small").size(ButtonSize::Sm))
                        .child(hero::button("Medium").size(ButtonSize::Md))
                        .child(hero::button("Large").size(ButtonSize::Lg))
                        .child(hero::button("Disabled").disabled(true))
                        .child(hero::button("Pending").pending(true)),
                ),
        )
        .child(
            hero::card()
                .child(hero::card_header().child(hero::card_title("Full Width")))
                .child(hero::button("Full Width Action").full_width(true)),
        )
}

fn card_page() -> impl IntoElement {
    view()
        .flex_col()
        .gap_4()
        .child(
            hero::card()
                .variant(CardVariant::Default)
                .child(
                    hero::card_header()
                        .child(hero::card_title("Default Card"))
                        .child(hero::card_description("Matches card.css default surface + border.")),
                )
                .child(hero::card_content().child(text("Card content slot").text_size(px(14.0))))
                .child(
                    hero::card_footer()
                        .child(hero::button("Confirm").size(ButtonSize::Sm))
                        .child(hero::button("Cancel").size(ButtonSize::Sm).variant(ButtonVariant::Ghost)),
                ),
        )
        .child(
            hero::card()
                .variant(CardVariant::Secondary)
                .child(hero::card_title("Secondary Card"))
                .child(hero::card_description("Filled inset surface without shadow.")),
        )
        .child(
            hero::card()
                .variant(CardVariant::Tertiary)
                .child(hero::card_title("Tertiary Card"))
                .child(hero::card_description("Deepest filled inset surface.")),
        )
}

fn chip_page() -> impl IntoElement {
    view()
        .flex_col()
        .gap_4()
        .child(
            hero::card()
                .child(hero::card_title("Soft Statuses"))
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .gap_2()
                        .child(hero::chip("Default").color(ChipColor::Default).variant(ChipVariant::Soft))
                        .child(hero::chip("Accent").color(ChipColor::Accent).variant(ChipVariant::Soft))
                        .child(hero::chip("Success").color(ChipColor::Success).variant(ChipVariant::Soft))
                        .child(hero::chip("Warning").color(ChipColor::Warning).variant(ChipVariant::Soft))
                        .child(hero::chip("Danger").color(ChipColor::Danger).variant(ChipVariant::Soft)),
                ),
        )
        .child(
            hero::card()
                .child(hero::card_title("Primary Solid & Sizes"))
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(hero::chip("Accent").color(ChipColor::Accent).variant(ChipVariant::Primary).size(ChipSize::Sm))
                        .child(hero::chip("Success").color(ChipColor::Success).variant(ChipVariant::Primary).size(ChipSize::Md))
                        .child(hero::chip("Warning").color(ChipColor::Warning).variant(ChipVariant::Primary).size(ChipSize::Lg))
                        .child(hero::chip("Danger").color(ChipColor::Danger).variant(ChipVariant::Primary).size(ChipSize::Md)),
                ),
        )
}

fn surface_page() -> impl IntoElement {
    view()
        .flex_col()
        .gap_4()
        .child(hero::surface().variant(SurfaceVariant::Default).child(text("Surface Default")))
        .child(hero::surface().variant(SurfaceVariant::Secondary).child(text("Surface Secondary")))
        .child(hero::surface().variant(SurfaceVariant::Tertiary).child(text("Surface Tertiary")))
}

fn separator_page() -> impl IntoElement {
    hero::card()
        .child(hero::card_title("Horizontal Variants"))
        .child(section_title("Default"))
        .child(hero::separator().variant(SeparatorVariant::Default))
        .child(section_title("Secondary"))
        .child(hero::separator().variant(SeparatorVariant::Secondary))
        .child(section_title("Tertiary"))
        .child(hero::separator().variant(SeparatorVariant::Tertiary))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_3()
                .h(px(24.0))
                .child(text("Left"))
                .child(hero::separator().orientation(SeparatorOrientation::Vertical))
                .child(text("Right")),
        )
}

#[component]
pub fn GalleryApp() -> impl IntoElement {
    let page = signal(Page::Button);
    let content = move || {
        view()
            .flex_1()
            .flex_row()
            .bg(move || active_theme().background)
            .text_color(move || active_theme().foreground)
            .child(
                // Sidebar
                view()
                    .w(px(220.0))
                    .p_4()
                    .gap_2()
                    .bg(move || active_theme().surface)
                    .child(text("HeroUI v3 · NSH").text_size(px(16.0)))
                    .child(text("1:1 Rust + TSX Port").text_size(px(12.0)).text_color(move || active_theme().muted))
                    .child(hero::separator())
                    .child(hero::button("Button").variant(ButtonVariant::Ghost).full_width(true).on_press(move || page.set(Page::Button)))
                    .child(hero::button("Card").variant(ButtonVariant::Ghost).full_width(true).on_press(move || page.set(Page::Card)))
                    .child(hero::button("Chip").variant(ButtonVariant::Ghost).full_width(true).on_press(move || page.set(Page::Chip)))
                    .child(hero::button("Surface").variant(ButtonVariant::Ghost).full_width(true).on_press(move || page.set(Page::Surface)))
                    .child(hero::button("Separator").variant(ButtonVariant::Ghost).full_width(true).on_press(move || page.set(Page::Separator)))
                    .child(hero::separator())
                    .child(
                        hero::button(move || match active_theme().mode {
                            HeroThemeMode::Light => "Switch Dark",
                            HeroThemeMode::Dark => "Switch Light",
                        })
                        .variant(ButtonVariant::Secondary)
                        .full_width(true)
                        .on_press(toggle_theme_mode),
                    )
                    .child(
                        hero::button("HeroUI Blue")
                            .variant(ButtonVariant::Outline)
                            .full_width(true)
                            .on_press(|| set_accent(HERO_DEFAULT_ACCENT, HERO_DEFAULT_ACCENT_FG)),
                    )
                    .child(
                        hero::button("MCSL Green")
                            .variant(ButtonVariant::Outline)
                            .full_width(true)
                            .on_press(|| set_accent(hex_rgba(0x22e8b5ff), hex_rgba(0x052e23ff))),
                    ),
            )
            .child(
                view()
                    .flex_1()
                    .p_6()
                    .gap_4()
                    .child(dynamic(move || match page.get() {
                        Page::Button => button_page().into_element(),
                        Page::Card => card_page().into_element(),
                        Page::Chip => chip_page().into_element(),
                        Page::Surface => surface_page().into_element(),
                        Page::Separator => separator_page().into_element(),
                    })),
            )
    };
    app_window().id("heroui-gallery").content(content)
}
