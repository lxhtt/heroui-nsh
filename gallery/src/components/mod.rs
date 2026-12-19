//! Reusable HeroUI v3 official docs UI chrome (logo, preview container, code switcher, headers).

use hero::{ChipColor, ChipSize, ChipVariant, HeroThemeMode, active_theme};
use heroui_nsh as hero;
use nsh_core::prelude::*;

/// Convert an [`Rgba`] to CSS `#RRGGBB` for inline SVG icons.
pub fn rgba_hex(c: Rgba) -> String {
    let r = (c.r.clamp(0.0, 1.0) * 255.0).round() as u8;
    let g = (c.g.clamp(0.0, 1.0) * 255.0).round() as u8;
    let b = (c.b.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// Official HeroUI logo SVG matching `.ref/heroui/apps/docs/src/components/heroui-logo.tsx`.
pub fn heroui_logo(height: f32) -> Svg {
    let width = (height * (140.0 / 44.0)).round();
    let hex = rgba_hex(active_theme().foreground);
    let markup = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 140 44" fill="none">
<path d="M0.677734 11.3847V24.0405C0.677734 24.6387 0.985209 25.1946 1.49107 25.5109L10.1195 30.9067C11.2693 31.6257 12.7586 30.796 12.7586 29.4363V18.7981C12.7586 18.186 13.0803 17.6194 13.605 17.3074L18.8683 14.1785V41.4437C18.8683 42.7988 20.3486 43.6293 21.4988 42.9195L30.4044 37.4229C30.9152 37.1076 31.2264 36.549 31.2264 35.9471V9.76484C31.2264 8.41634 29.759 7.58483 28.6085 8.28139L18.8683 14.1785V2.55643C18.8683 1.21158 17.408 0.379537 16.2574 1.06878L1.51927 9.89703C0.997365 10.2097 0.677734 10.7747 0.677734 11.3847Z" fill="{hex}"/>
<path d="M63.8763 24.0707C63.8763 20.4817 62.4078 18.8253 59.4709 18.8253C56.1076 18.8253 53.7391 21.0799 53.7391 26.1412V37.7363H47.6756V5.52769H53.7391V17.3069C55.2075 14.9142 57.6234 13.7179 60.9394 13.7179C66.5764 13.7179 69.8924 17.1688 69.8924 22.9664V37.7363H63.8763V24.0707Z" fill="{hex}"/>
<path d="M84.8996 38.4725C77.3677 38.4725 72.5832 33.5952 72.5832 26.0952C72.5832 18.6872 77.3203 13.7179 84.8996 13.7179C93.0947 13.7179 97.5475 19.5154 96.3158 27.6596H78.6467C78.9783 31.5247 81.252 33.7333 84.8996 33.7333C87.8839 33.7333 89.684 32.2149 90.1577 30.6964H96.1737C95.2263 35.2057 91.0577 38.4725 84.8996 38.4725ZM78.7888 23.6566H90.4419C90.3945 20.4817 88.3102 18.3191 84.7574 18.3191C81.5836 18.3191 79.3572 20.1596 78.7888 23.6566Z" fill="{hex}"/>
<path d="M99.6225 20.3437C99.6225 16.5246 101.754 14.4541 105.828 14.4541H113.597V19.4234H105.686V37.7363H99.6225V20.3437Z" fill="{hex}"/>
<path d="M126.863 38.4725C119.189 38.4725 114.31 33.5492 114.31 26.0952C114.31 18.6412 119.189 13.7179 126.863 13.7179C134.442 13.7179 139.322 18.6412 139.322 26.0952C139.322 33.5492 134.442 38.4725 126.863 38.4725ZM126.863 33.4572C130.653 33.4572 133.163 30.5584 133.163 26.0952C133.163 21.632 130.653 18.6872 126.863 18.6872C123.026 18.6872 120.515 21.632 120.515 26.0952C120.515 30.5584 123.026 33.4572 126.863 33.4572Z" fill="{hex}"/>
</svg>"#
    );
    svg(nsh_core::element::ImageSrc::svg_markup(&markup))
        .w(px(width))
        .h(px(height))
}

pub fn icon_sun(color: Rgba, size: f32) -> Svg {
    let hex = rgba_hex(color);
    let markup = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="{hex}" stroke-width="2" stroke-linecap="round"><circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41"/></svg>"#
    );
    svg(nsh_core::element::ImageSrc::svg_markup(&markup))
        .w(px(size))
        .h(px(size))
}

pub fn icon_moon(color: Rgba, size: f32) -> Svg {
    let hex = rgba_hex(color);
    let markup = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="{hex}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/></svg>"#
    );
    svg(nsh_core::element::ImageSrc::svg_markup(&markup))
        .w(px(size))
        .h(px(size))
}

pub fn icon_search(color: Rgba, size: f32) -> Svg {
    let hex = rgba_hex(color);
    let markup = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="{hex}" stroke-width="2" stroke-linecap="round"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>"#
    );
    svg(nsh_core::element::ImageSrc::svg_markup(&markup))
        .w(px(size))
        .h(px(size))
}

/// Official HeroUI v3 page heading block (category chip, title, description).
pub fn doc_header(
    category: &'static str,
    title: &'static str,
    description: &'static str,
    css_only: bool,
) -> impl IntoElement {
    view()
        .flex_col()
        .gap_2()
        .pb_2()
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .child(
                    hero::chip(category)
                        .color(ChipColor::Default)
                        .variant(ChipVariant::Soft)
                        .size(ChipSize::Sm),
                )
                .child(if css_only {
                    hero::chip("@heroui/styles")
                        .color(ChipColor::Accent)
                        .variant(ChipVariant::Soft)
                        .size(ChipSize::Sm)
                        .into_element()
                } else {
                    hero::chip("Rust + TSX")
                        .color(ChipColor::Success)
                        .variant(ChipVariant::Soft)
                        .size(ChipSize::Sm)
                        .into_element()
                }),
        )
        .child(
            text(title)
                .text_size(px(30.0))
                .font_weight(FontWeight::BOLD)
                .text_color(move || active_theme().foreground),
        )
        .child(
            text(description)
                .text_size(px(15.0))
                .text_color(move || active_theme().muted),
        )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ContainerTab {
    Preview,
    Code,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CodeLang {
    Rust,
    Tsx,
}

/// Version of the preview container taking a factory closure so switching Preview ↔ Code
/// never loses or drops the live demo tree.
pub fn preview_section<F, E>(
    title: &'static str,
    rust_code: &'static str,
    tsx_code: &'static str,
    render_demo: F,
) -> impl IntoElement
where
    F: Fn() -> E + 'static,
    E: IntoElement + 'static,
{
    let tab = signal(ContainerTab::Preview);
    let lang = signal(CodeLang::Rust);

    view()
        .flex_col()
        .gap_3()
        .w(Length::Definite(DefiniteLength::Fraction(Percentage(1.0))))
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    text(title)
                        .text_size(px(18.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(move || active_theme().foreground),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .p_1()
                        .rounded(px(999.0))
                        .bg(move || active_theme().default_soft)
                        .child(tab_pill(
                            "Preview",
                            move || tab.get() == ContainerTab::Preview,
                            move || tab.set(ContainerTab::Preview),
                        ))
                        .child(tab_pill(
                            "Code",
                            move || tab.get() == ContainerTab::Code,
                            move || tab.set(ContainerTab::Code),
                        )),
                ),
        )
        .child(
            view()
                .flex_col()
                .p_2()
                .rounded(px(20.0))
                .bg(move || active_theme().surface_secondary)
                .border(px(1.0))
                .border_color(move || active_theme().border)
                .child(dynamic(move || {
                    if tab.get() == ContainerTab::Preview {
                        view()
                            .flex_col()
                            .items_start()
                            .justify_center()
                            .min_h(px(140.0))
                            .p_6()
                            .gap_3()
                            .rounded(px(14.0))
                            .bg(move || active_theme().background)
                            .border(px(1.0))
                            .border_color(move || active_theme().border_secondary)
                            .child(render_demo())
                            .into_element()
                    } else {
                        view()
                            .flex_col()
                            .gap_2()
                            .p_4()
                            .rounded(px(14.0))
                            .bg(move || match active_theme().mode {
                                HeroThemeMode::Light => active_theme().surface,
                                HeroThemeMode::Dark => active_theme().background,
                            })
                            .border(px(1.0))
                            .border_color(move || active_theme().border_secondary)
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap_1()
                                    .child(tab_pill(
                                        "Rust",
                                        move || lang.get() == CodeLang::Rust,
                                        move || lang.set(CodeLang::Rust),
                                    ))
                                    .child(tab_pill(
                                        "TSX",
                                        move || lang.get() == CodeLang::Tsx,
                                        move || lang.set(CodeLang::Tsx),
                                    )),
                            )
                            .child(hero::separator())
                            .child(
                                text(move || match lang.get() {
                                    CodeLang::Rust => rust_code,
                                    CodeLang::Tsx => tsx_code,
                                })
                                .text_size(px(12.5))
                                .text_color(move || active_theme().foreground),
                            )
                            .into_element()
                    }
                })),
        )
}

fn tab_pill(
    label: &'static str,
    active: impl Fn() -> bool + 'static,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    let active = std::rc::Rc::new(active);
    let active_bg_fn = active.clone();
    let active_fg_fn = active;
    let active_bg = move || {
        if active_bg_fn() {
            active_theme().segment
        } else {
            Rgba {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.0,
            }
        }
    };
    view()
        .px_3()
        .py_1()
        .rounded(px(999.0))
        .bg(active_bg)
        .cursor_pointer()
        .on_press(on_press)
        .child(
            text(label)
                .text_size(px(12.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || {
                    if active_fg_fn() {
                        active_theme().foreground
                    } else {
                        active_theme().muted
                    }
                }),
        )
}

/// Optional callout note documenting NSH 0.10.1 primitive differences honestly.
pub fn note_banner(message: &'static str) -> impl IntoElement {
    hero::alert("NSH 0.10.1 Note")
        .description(message)
        .status(hero::AlertStatus::Accent)
}

/// Small color swatch row helper for semantic theme pages.
pub fn swatch_card(name: &'static str, color: impl Fn() -> Rgba + 'static) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .gap_3()
        .p_3()
        .rounded(px(12.0))
        .bg(move || active_theme().surface)
        .border(px(1.0))
        .border_color(move || active_theme().border)
        .min_w(px(180.0))
        .child(
            view()
                .w(px(28.0))
                .h(px(28.0))
                .rounded(px(8.0))
                .bg(color)
                .border(px(1.0))
                .border_color(move || active_theme().border),
        )
        .child(
            text(name)
                .text_size(px(12.5))
                .text_color(move || active_theme().foreground),
        )
}
