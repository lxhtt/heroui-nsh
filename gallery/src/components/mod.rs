//! Reusable HeroUI v3 official `apps/docs` UI chrome, `--docs-*` surface tokens,
//! localized `doc_header`, and `preview_section` with Copy + Preview/Code + Rust/TSX.

use hero::{HeroThemeMode, active_theme, mix_rgba, with_alpha};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::highlight::code_block_dynamic;
use crate::i18n::{comp_desc, comp_title, heading_label, tr};

/// Exact `--docs-*` derived tokens matching `.ref/heroui/apps/docs/src/app/global.css`.
#[derive(Debug, Clone, Copy)]
pub struct DocsTokens {
    pub fg: Rgba,
    pub fg_muted: Rgba,
    pub fg_subtle: Rgba,
    #[allow(dead_code)]
    pub fg_faint: Rgba,
    pub item_hover: Rgba,
    pub item_active: Rgba,
    pub card: Rgba,
    pub control: Rgba,
    pub control_hover: Rgba,
    #[allow(dead_code)]
    pub control_open: Rgba,
    pub divider: Rgba,
    pub demo: Rgba,
    pub popover: Rgba,
}

pub fn docs_tokens() -> DocsTokens {
    let t = active_theme();
    let is_dark = t.mode == HeroThemeMode::Dark;
    if is_dark {
        DocsTokens {
            fg: mix_rgba(t.foreground, t.background, 0.90),
            fg_muted: t.muted,
            fg_subtle: mix_rgba(t.muted, t.background, 0.82),
            fg_faint: mix_rgba(t.muted, t.background, 0.62),
            item_hover: mix_rgba(t.foreground, t.background, 0.06),
            item_active: mix_rgba(t.foreground, t.background, 0.11),
            card: mix_rgba(t.foreground, t.background, 0.065),
            control: t.default,
            control_hover: t.default_hover,
            control_open: mix_rgba(t.default, t.foreground, 0.80),
            divider: with_alpha(t.foreground, 0.12),
            // Matches global.css line 130: `--docs-demo: color-mix(in oklab, var(--foreground) 10%, var(--background))`
            demo: mix_rgba(t.foreground, t.background, 0.10),
            popover: mix_rgba(t.foreground, t.background, 0.08),
        }
    } else {
        DocsTokens {
            fg: mix_rgba(t.foreground, t.background, 0.90),
            fg_muted: t.muted,
            fg_subtle: mix_rgba(t.muted, t.background, 0.82),
            fg_faint: mix_rgba(t.muted, t.background, 0.62),
            item_hover: mix_rgba(t.foreground, t.background, 0.03),
            item_active: mix_rgba(t.foreground, t.background, 0.05),
            card: mix_rgba(t.foreground, t.background, 0.03),
            control: t.default,
            control_hover: t.default_hover,
            control_open: mix_rgba(t.default, t.foreground, 0.80),
            divider: with_alpha(t.foreground, 0.12),
            demo: mix_rgba(t.foreground, t.background, 0.03),
            popover: t.overlay,
        }
    }
}

/// Global code language selected by `FrameworksTabs` in the sidebar (`Rust` / `TSX`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeLang {
    Rust,
    Tsx,
    Css,
}

thread_local! {
    static GLOBAL_LANG: std::cell::RefCell<Option<(nsh_core::element::reactive::Owner, Signal<CodeLang>)>> = const { std::cell::RefCell::new(None) };
    static SECTION_REFS: std::cell::RefCell<std::collections::HashMap<String, ElementRef>> = std::cell::RefCell::new(std::collections::HashMap::new());
    static CURRENT_DEMO_SLOT: std::cell::RefCell<Option<&'static str>> = const { std::cell::RefCell::new(None) };
}

pub fn clear_section_refs() {
    SECTION_REFS.with(|map| map.borrow_mut().clear());
}

pub fn register_section_ref(title: &str, r: ElementRef) {
    SECTION_REFS.with(|map| {
        map.borrow_mut().insert(title.to_owned(), r);
    });
}

pub fn get_section_ref(title: &str) -> Option<ElementRef> {
    SECTION_REFS.with(|map| map.borrow().get(title).copied())
}

pub fn global_lang_signal() -> Signal<CodeLang> {
    GLOBAL_LANG.with(|cell| {
        if let Some((owner, s)) = *cell.borrow()
            && owner.is_live()
        {
            return s;
        }
        let (owner, s) = nsh_core::element::reactive::create_root(|| signal(CodeLang::Rust));
        *cell.borrow_mut() = Some((owner, s));
        s
    })
}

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

pub fn icon_chevron_down(color: Rgba, size: f32) -> Svg {
    let hex = rgba_hex(color);
    let markup = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="{hex}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>"#
    );
    svg(nsh_core::element::ImageSrc::svg_markup(&markup))
        .w(px(size))
        .h(px(size))
}

pub fn icon_chevron_right(color: Rgba, size: f32) -> Svg {
    let hex = rgba_hex(color);
    let markup = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="{hex}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"/></svg>"#
    );
    svg(nsh_core::element::ImageSrc::svg_markup(&markup))
        .w(px(size))
        .h(px(size))
}

pub fn icon_github(color: Rgba, size: f32) -> Svg {
    let hex = rgba_hex(color);
    let markup = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="{hex}"><path d="M12 2C6.477 2 2 6.484 2 12.017c0 4.425 2.865 8.18 6.839 9.504.5.092.682-.217.682-.483 0-.237-.008-.868-.013-1.703-2.782.605-3.369-1.343-3.369-1.343-.454-1.158-1.11-1.466-1.11-1.466-.908-.62.069-.608.069-.608 1.003.07 1.53 1.032 1.53 1.032.892 1.53 2.341 1.088 2.91.832.092-.647.35-1.088.636-1.338-2.22-.253-4.555-1.113-4.555-4.951 0-1.093.39-1.988 1.029-2.688-.103-.253-.446-1.272.098-2.65 0 0 .84-.27 2.75 1.026A9.564 9.564 0 0 1 12 6.844a9.59 9.59 0 0 1 2.504.337c1.909-1.296 2.747-1.027 2.747-1.027.546 1.379.202 2.398.1 2.651.64.7 1.028 1.595 1.028 2.688 0 3.848-2.339 4.695-4.566 4.943.359.309.678.92.678 1.855 0 1.338-.012 2.419-.012 2.747 0 .268.18.58.688.482A10.02 10.02 0 0 0 22 12.017C22 6.484 17.522 2 12 2Z"/></svg>"#
    );
    svg(nsh_core::element::ImageSrc::svg_markup(&markup))
        .w(px(size))
        .h(px(size))
}

pub fn icon_chevron_up(color: Rgba, size: f32) -> Svg {
    let hex = rgba_hex(color);
    let markup = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="{hex}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m18 15-6-6-6 6"/></svg>"#
    );
    svg(nsh_core::element::ImageSrc::svg_markup(&markup))
        .w(px(size))
        .h(px(size))
}

pub fn icon_display(color: Rgba, size: f32) -> Svg {
    let hex = rgba_hex(color);
    let markup = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="{hex}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="20" height="14" x="2" y="3" rx="2"/><path d="M8 21h8M12 17v4"/></svg>"#
    );
    svg(nsh_core::element::ImageSrc::svg_markup(&markup))
        .w(px(size))
        .h(px(size))
}

pub fn icon_menu(color: Rgba, size: f32) -> Svg {
    let hex = rgba_hex(color);
    let markup = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="{hex}" stroke-width="2" stroke-linecap="round"><path d="M4 7h16M4 12h16M4 17h16"/></svg>"#
    );
    svg(nsh_core::element::ImageSrc::svg_markup(&markup))
        .w(px(size))
        .h(px(size))
}

pub fn icon_sliders(color: Rgba, size: f32) -> Svg {
    let hex = rgba_hex(color);
    let markup = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="{hex}" stroke-width="2" stroke-linecap="round"><path d="M4 21v-7M4 10V3M12 21v-9M12 8V3M20 21v-5M20 12V3M1 14h6M9 8h6M17 16h6"/></svg>"#
    );
    svg(nsh_core::element::ImageSrc::svg_markup(&markup))
        .w(px(size))
        .h(px(size))
}

pub fn icon_rotate_ccw(color: Rgba, size: f32) -> Svg {
    let hex = rgba_hex(color);
    let markup = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="{hex}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12a9 9 0 1 0 3-6.7L3 8"/><path d="M3 3v5h5"/></svg>"#
    );
    svg(nsh_core::element::ImageSrc::svg_markup(&markup))
        .w(px(size))
        .h(px(size))
}

pub fn icon_check(color: Rgba, size: f32) -> Svg {
    let hex = rgba_hex(color);
    let markup = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="{hex}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="m5 12 5 5L20 7"/></svg>"#
    );
    svg(nsh_core::element::ImageSrc::svg_markup(&markup))
        .w(px(size))
        .h(px(size))
}

pub fn icon_copy(color: Rgba, size: f32) -> Svg {
    let hex = rgba_hex(color);
    let markup = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="{hex}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="14" height="14" x="8" y="8" rx="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/></svg>"#
    );
    svg(nsh_core::element::ImageSrc::svg_markup(&markup))
        .w(px(size))
        .h(px(size))
}

fn gravity_icon(body: &str, color: Rgba, size: f32) -> Svg {
    let hex = rgba_hex(color);
    let markup = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none">{}</svg>"#,
        body.replace("currentColor", &hex)
    );
    svg(nsh_core::element::ImageSrc::svg_markup(&markup))
        .w(px(size))
        .h(px(size))
        .flex_shrink_0()
}

/// Verbatim `@gravity-ui/icons` v2.24.1 `Bell`.
pub fn icon_bell(color: Rgba, size: f32) -> Svg {
    gravity_icon(
        r#"<path fill="currentColor" fill-rule="evenodd" d="m4.665 7.822.62-3.096a2.77 2.77 0 0 1 5.43 0l.62 3.096a4.8 4.8 0 0 0 1.305 2.44l.194.193a.567.567 0 0 1-.273.953l-.821.19a16.6 16.6 0 0 1-7.48 0l-.82-.19a.567.567 0 0 1-.274-.953l.194-.193a4.77 4.77 0 0 0 1.305-2.44m-1.47-.294.619-3.096a4.27 4.27 0 0 1 8.372 0l.62 3.096c.126.634.438 1.216.895 1.673l.194.194a2.066 2.066 0 0 1-.997 3.475l-.821.19q-1.053.24-2.12.358a2 2 0 0 1-3.913 0 18 18 0 0 1-2.12-.359l-.822-.19a2.067 2.067 0 0 1-.997-3.474L2.3 9.2c.457-.457.769-1.04.895-1.673" clip-rule="evenodd"/>"#,
        color,
        size,
    )
}

/// Verbatim `@gravity-ui/icons` v2.24.1 `ChevronLeft`.
pub fn icon_chevron_left(color: Rgba, size: f32) -> Svg {
    gravity_icon(
        r#"<path fill="currentColor" fill-rule="evenodd" d="M10.53 2.97a.75.75 0 0 1 0 1.06L6.56 8l3.97 3.97a.75.75 0 1 1-1.06 1.06l-4.5-4.5a.75.75 0 0 1 0-1.06l4.5-4.5a.75.75 0 0 1 1.06 0" clip-rule="evenodd"/>"#,
        color,
        size,
    )
}

/// Verbatim `@gravity-ui/icons` v2.24.1 `ChevronRight`.
pub fn icon_gravity_chevron_right(color: Rgba, size: f32) -> Svg {
    gravity_icon(
        r#"<path fill="currentColor" fill-rule="evenodd" d="M5.47 13.03a.75.75 0 0 1 0-1.06L9.44 8 5.47 4.03a.75.75 0 0 1 1.06-1.06l4.5 4.5a.75.75 0 0 1 0 1.06l-4.5 4.5a.75.75 0 0 1-1.06 0" clip-rule="evenodd"/>"#,
        color,
        size,
    )
}

/// Verbatim `@gravity-ui/icons` v2.24.1 `Ellipsis`.
pub fn icon_ellipsis(color: Rgba, size: f32) -> Svg {
    gravity_icon(
        r#"<path fill="currentColor" fill-rule="evenodd" d="M3 9.5a1.5 1.5 0 1 0 0-3 1.5 1.5 0 0 0 0 3M9.5 8a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0m5 0a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0" clip-rule="evenodd"/>"#,
        color,
        size,
    )
}

/// Verbatim `@gravity-ui/icons` v2.24.1 `Gear`.
pub fn icon_gear(color: Rgba, size: f32) -> Svg {
    gravity_icon(
        r#"<path fill="currentColor" fill-rule="evenodd" d="M7.199 2H8.8a.2.2 0 0 1 .2.2c0 1.808 1.958 2.939 3.524 2.034a.2.2 0 0 1 .271.073l.802 1.388a.2.2 0 0 1-.073.272c-1.566.904-1.566 3.164 0 4.069a.2.2 0 0 1 .073.271l-.802 1.388a.2.2 0 0 1-.271.073C10.958 10.863 9 11.993 9 13.8a.2.2 0 0 1-.199.2H7.2a.2.2 0 0 1-.2-.2c0-1.808-1.958-2.938-3.524-2.034a.2.2 0 0 1-.272-.073l-.8-1.388a.2.2 0 0 1 .072-.271c1.566-.905 1.566-3.165 0-4.07a.2.2 0 0 1-.073-.27l.801-1.389a.2.2 0 0 1 .272-.072C5.042 5.138 7 4.007 7 2.199c0-.11.089-.199.199-.199M5.5 2.2c0-.94.76-1.7 1.699-1.7H8.8c.94 0 1.7.76 1.7 1.7a.85.85 0 0 0 1.274.735 1.7 1.7 0 0 1 2.32.622l.802 1.388c.469.813.19 1.851-.622 2.32a.85.85 0 0 0 0 1.472 1.7 1.7 0 0 1 .622 2.32l-.802 1.388a1.7 1.7 0 0 1-2.32.622.85.85 0 0 0-1.274.735c0 .939-.76 1.7-1.699 1.7H7.2a1.7 1.7 0 0 1-1.699-1.7.85.85 0 0 0-1.274-.735 1.7 1.7 0 0 1-2.32-.622l-.802-1.388a1.7 1.7 0 0 1 .622-2.32.85.85 0 0 0 0-1.471 1.7 1.7 0 0 1-.622-2.32l.801-1.389a1.7 1.7 0 0 1 2.32-.622A.85.85 0 0 0 5.5 2.2m4 5.8a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0M11 8a3 3 0 1 1-6 0 3 3 0 0 1 6 0" clip-rule="evenodd"/>"#,
        color,
        size,
    )
}

/// Verbatim `@gravity-ui/icons` v2.24.1 `Magnifier`.
pub fn icon_magnifier(color: Rgba, size: f32) -> Svg {
    gravity_icon(
        r#"<path fill="currentColor" fill-rule="evenodd" d="M11.5 7a4.5 4.5 0 1 1-9 0 4.5 4.5 0 0 1 9 0m-.82 4.74a6 6 0 1 1 1.06-1.06l2.79 2.79a.75.75 0 1 1-1.06 1.06z" clip-rule="evenodd"/>"#,
        color,
        size,
    )
}

/// Verbatim `@gravity-ui/icons` v2.24.1 `Star`.
pub fn icon_star(color: Rgba, size: f32) -> Svg {
    gravity_icon(
        r#"<path fill="currentColor" fill-rule="evenodd" d="m9.194 5 .351.873.94.064 3.197.217-2.46 2.055-.722.603.23.914.782 3.108-2.714-1.704L8 10.629l-.798.5-2.714 1.705.782-3.108.23-.914-.723-.603-2.46-2.055 3.198-.217.94-.064.35-.874L8 2.025zm-7.723-.292 3.943-.268L6.886.773C7.29-.231 8.71-.231 9.114.773l1.472 3.667 3.943.268c1.08.073 1.518 1.424.688 2.118L12.185 9.36l.964 3.832c.264 1.05-.886 1.884-1.802 1.31L8 12.4l-3.347 2.101c-.916.575-2.066-.26-1.802-1.309l.964-3.832L.783 6.826c-.83-.694-.391-2.045.688-2.118" clip-rule="evenodd"/>"#,
        color,
        size,
    )
}

/// Verbatim `@gravity-ui/icons` v2.24.1 `StarFill`.
pub fn icon_star_fill(color: Rgba, size: f32) -> Svg {
    gravity_icon(
        r#"<path fill="currentColor" d="M6.886.773C7.29-.231 8.71-.231 9.114.773l1.472 3.667 3.943.268c1.08.073 1.518 1.424.688 2.118L12.185 9.36l.964 3.832c.264 1.05-.886 1.884-1.802 1.31L8 12.4l-3.347 2.101c-.916.575-2.066-.26-1.802-1.309l.964-3.832L.783 6.826c-.83-.694-.391-2.045.688-2.118l3.943-.268z"/>"#,
        color,
        size,
    )
}

/// Verbatim `@gravity-ui/icons` v2.24.1 `ThumbsUp`.
pub fn icon_thumbs_up(color: Rgba, size: f32) -> Svg {
    gravity_icon(
        r#"<path fill="currentColor" fill-rule="evenodd" d="m4 7 2.94-5.041a1.932 1.932 0 0 1 3.56 1.378L10.25 4.5 9.93 6h2.94a2 2 0 0 1 1.927 2.535l-.879 3.162A4 4 0 0 1 9.596 14.6L4.5 14zm5.771 6.11-3.863-.455-.379-5.3 2.708-4.64a.432.432 0 0 1 .796.308l-.571 2.663L8.073 7.5h4.796a.5.5 0 0 1 .482.634l-.879 3.162a2.5 2.5 0 0 1-2.7 1.814M2.748 7.447a.75.75 0 1 0-1.496.106l.5 7a.75.75 0 0 0 1.496-.106z" clip-rule="evenodd"/>"#,
        color,
        size,
    )
}

/// Verbatim `@gravity-ui/icons` v2.24.1 `Xmark`.
pub fn icon_xmark(color: Rgba, size: f32) -> Svg {
    gravity_icon(
        r#"<path fill="currentColor" fill-rule="evenodd" d="M3.47 3.47a.75.75 0 0 1 1.06 0L8 6.94l3.47-3.47a.75.75 0 1 1 1.06 1.06L9.06 8l3.47 3.47a.75.75 0 1 1-1.06 1.06L8 9.06l-3.47 3.47a.75.75 0 0 1-1.06-1.06L6.94 8 3.47 4.53a.75.75 0 0 1 0-1.06" clip-rule="evenodd"/>"#,
        color,
        size,
    )
}

/// Circular reading-progress ring matching official `PageTOCPopoverTrigger`.
pub fn icon_progress_ring(progress: f32, track: Rgba, color: Rgba, size: f32) -> Svg {
    let p = progress.clamp(0.0, 1.0);
    let stroke_w = 2.0_f32;
    let r = (size - stroke_w) / 2.0;
    let circ = 2.0 * std::f32::consts::PI * r;
    let dash_offset = circ * (1.0 - p);
    let c = size / 2.0;
    let track_hex = rgba_hex(track);
    let fg_hex = rgba_hex(color);
    let markup = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {size} {size}" fill="none"><circle cx="{c}" cy="{c}" r="{r}" stroke="{track_hex}" stroke-width="{stroke_w}"/><circle cx="{c}" cy="{c}" r="{r}" stroke="{fg_hex}" stroke-width="{stroke_w}" stroke-dasharray="{circ:.2}" stroke-dashoffset="{dash_offset:.2}" stroke-linecap="round" transform="rotate(-90 {c} {c})"/></svg>"#
    );
    svg(nsh_core::element::ImageSrc::svg_markup(&markup))
        .w(px(size))
        .h(px(size))
}

/// Clean HeroUI v3 page heading block localized from official EN/CN MDX frontmatter.
pub fn doc_header(
    slug: &'static str,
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
                .gap_3()
                .child(
                    text(move || comp_title(slug, title))
                        .text_size(px(32.0))
                        .line_height(px(38.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(move || active_theme().foreground),
                )
                .child(if css_only {
                    hero::chip("@heroui/styles")
                        .color(hero::ChipColor::Accent)
                        .variant(hero::ChipVariant::Soft)
                        .size(hero::ChipSize::Sm)
                        .into_element()
                } else {
                    view().into_element()
                }),
        )
        .child(
            text(move || comp_desc(slug, description))
                .text_size(px(15.0))
                .line_height(px(24.0))
                .text_color(move || docs_tokens().fg_muted),
        )
}

/// Mirrors `.ref/heroui/apps/docs/src/components/component-preview-container.tsx` & `codeblock-client.tsx`:
/// `--docs-demo` rounded-[20px] outer frame + `bg-background` rounded-[14px] stage + always-visible
/// syntax-highlighted code panel below (line numbers, collapsible 5-line peek, Rust/TSX switch, Copy button).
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
    let copied = signal(false);
    let global_lang = global_lang_signal();
    let section_ref = element_ref();
    if !title.is_empty() {
        register_section_ref(title, section_ref);
    }
    let demo_key = CURRENT_DEMO_SLOT.with(|c| *c.borrow());
    let pct_full = Length::Definite(DefiniteLength::Fraction(Percentage(1.0)));

    view()
        .element_ref(&section_ref)
        .flex_col()
        .gap_3()
        .w(pct_full)
        .child((!title.is_empty()).then(|| {
            text(move || heading_label(title))
                .text_size(px(19.0))
                .line_height(px(26.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(move || active_theme().foreground)
        }))
        // Outer `--docs-demo` frame (`rounded-[20px] p-2`)
        .child(
            view()
                .flex_col()
                .p_2()
                .rounded(px(20.0))
                .bg(move || docs_tokens().demo)
                // Inner stage (`rounded-[14px] bg-background min-h-[220px]`) — no clipping of popovers!
                .child(
                    view()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .min_h(px(220.0))
                        .p(move || {
                            if nsh_core::element::window().width.0 < 640.0 {
                                px(16.0)
                            } else {
                                px(32.0)
                            }
                        })
                        .gap_3()
                        .rounded(px(14.0))
                        .bg(move || active_theme().background)
                        .child(render_demo()),
                )
                // Code section directly below the stage (`codeblock-client.tsx` style)
                .child(
                    view()
                        .relative()
                        .flex_col()
                        .w(pct_full)
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .justify_end()
                                .gap_2()
                                .px_3()
                                .pt_2()
                                .child(code_lang_switch(global_lang, copied))
                                .child(copy_pill(copied, move || match global_lang.get() {
                                    CodeLang::Rust => rust_code.to_owned(),
                                    CodeLang::Tsx | CodeLang::Css => demo_key
                                        .and_then(|d| {
                                            crate::demo_sources::official_tsx(
                                                d,
                                                crate::i18n::active_locale()
                                                    == crate::i18n::Locale::ZhCn,
                                            )
                                        })
                                        .unwrap_or(tsx_code)
                                        .to_owned(),
                                })),
                        )
                        .child(code_block_dynamic(
                            move || match global_lang.get() {
                                CodeLang::Rust => rust_code.to_owned(),
                                CodeLang::Tsx | CodeLang::Css => demo_key
                                    .and_then(|d| {
                                        crate::demo_sources::official_tsx(
                                            d,
                                            crate::i18n::active_locale()
                                                == crate::i18n::Locale::ZhCn,
                                        )
                                    })
                                    .unwrap_or(tsx_code)
                                    .to_owned(),
                            },
                            global_lang,
                            true,
                            true,
                        )),
                ),
        )
}

/// HeroUI v3 `ComponentPreviewContainer` with an interactive `DemoControlsPanel`
/// (top-right `Sliders` toggle button + responsive 240px right panel + live-updated code).
#[allow(dead_code)]
pub fn preview_section_with_controls<D, DE, P, PE, RC, TC, R>(
    title: &'static str,
    rust_code_fn: RC,
    tsx_code_fn: TC,
    is_dirty: impl Fn() -> bool + 'static,
    on_reset: R,
    render_demo: D,
    render_controls: P,
) -> impl IntoElement
where
    D: Fn() -> DE + 'static,
    DE: IntoElement + 'static,
    P: Fn() -> PE + 'static,
    PE: IntoElement + 'static,
    RC: Fn() -> String + 'static,
    TC: Fn() -> String + 'static,
    R: Fn() + 'static,
{
    let controls_open = signal(false);
    let copied = signal(false);
    let global_lang = global_lang_signal();
    let section_ref = element_ref();
    register_section_ref(title, section_ref);
    let pct_full = Length::Definite(DefiniteLength::Fraction(Percentage(1.0)));

    let rust_rc = std::rc::Rc::new(rust_code_fn);
    let tsx_rc = std::rc::Rc::new(tsx_code_fn);
    let rust_for_code = rust_rc.clone();
    let tsx_for_code = tsx_rc.clone();
    let rust_for_copy = rust_rc;
    let tsx_for_copy = tsx_rc;
    let is_dirty = std::rc::Rc::new(is_dirty);
    let on_reset = std::rc::Rc::new(on_reset);
    let render_controls = std::rc::Rc::new(render_controls);

    view()
        .element_ref(&section_ref)
        .flex_col()
        .gap_3()
        .w(pct_full)
        .child((!title.is_empty()).then(|| {
            text(move || heading_label(title))
                .text_size(px(19.0))
                .line_height(px(26.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(move || active_theme().foreground)
        }))
        .child(
            view()
                .flex_col()
                .p_2()
                .rounded(px(20.0))
                .bg(move || docs_tokens().demo)
                // Inner stage with optional side/stacked DemoControlsPanel
                .child(
                    view()
                        .relative()
                        .w(pct_full)
                        .min_h(px(260.0))
                        .rounded(px(14.0))
                        .bg(move || active_theme().background)
                        .flex_col()
                        .child(dynamic({
                            let is_dirty = is_dirty.clone();
                            let on_reset = on_reset.clone();
                            let render_controls = render_controls.clone();
                            let render_demo = std::rc::Rc::new(render_demo);
                            move || {
                                let is_mobile = nsh_core::element::window().width.0 < 768.0;
                                let stage_row = if is_mobile {
                                    view().flex_col()
                                } else {
                                    view().flex_row()
                                };
                                let stage_row = stage_row.w(pct_full).min_h(px(260.0)).child(
                                    view()
                                        .flex_1()
                                        .min_h(px(240.0))
                                        .items_center()
                                        .justify_center()
                                        .p(move || {
                                            if nsh_core::element::window().width.0 < 640.0 {
                                                px(16.0)
                                            } else {
                                                px(32.0)
                                            }
                                        })
                                        .child(render_demo()),
                                );
                                let stage_row = if controls_open.get() {
                                    let dirty = is_dirty();
                                    let on_reset_btn = on_reset.clone();
                                    let panel = view()
                                        .flex_col()
                                        .gap_4()
                                        .px_4()
                                        .pt_3()
                                        .pb_5()
                                        .border_color(move || docs_tokens().divider)
                                        .child(
                                            view()
                                                .flex_row()
                                                .h(px(32.0))
                                                .pr_10()
                                                .items_center()
                                                .child(
                                                    view()
                                                        .role(AccessibilityRole::Button)
                                                        .disabled(!dirty)
                                                        .h(px(28.0))
                                                        .px(px(10.0))
                                                        .flex_row()
                                                        .items_center()
                                                        .gap(px(6.0))
                                                        .rounded(px(999.0))
                                                        .opacity(if dirty { 1.0 } else { 0.4 })
                                                        .hover(|s| {
                                                            s.bg(move || docs_tokens().item_hover)
                                                        })
                                                        .cursor_pointer()
                                                        .on_press(move || {
                                                            if dirty {
                                                                on_reset_btn();
                                                            }
                                                        })
                                                        .child(dynamic(move || {
                                                            icon_rotate_ccw(
                                                                docs_tokens().fg_muted,
                                                                13.0,
                                                            )
                                                            .into_element()
                                                        }))
                                                        .child(
                                                            text(move || tr("Reset", "重置"))
                                                                .text_size(px(12.0))
                                                                .font_weight(FontWeight::MEDIUM)
                                                                .text_color(move || {
                                                                    docs_tokens().fg_muted
                                                                }),
                                                        ),
                                                ),
                                        )
                                        .child(render_controls());
                                    let panel = if is_mobile {
                                        panel.w(pct_full).border_t(px(1.0))
                                    } else {
                                        panel.w(px(240.0)).border_l(px(1.0))
                                    };
                                    stage_row.child(hero::motion::overlay_pop_in(
                                        panel,
                                        0.98,
                                        if is_mobile { 0.0 } else { 8.0 },
                                        if is_mobile { -4.0 } else { 0.0 },
                                        hero::motion::DUR_PANEL,
                                    ))
                                } else {
                                    stage_row
                                };
                                stage_row.into_element()
                            }
                        }))
                        // Top-right `Sliders` toggle button matching `DemoControlsToggle`
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label(move || {
                                    if controls_open.get() {
                                        tr("Hide controls", "隐藏选项")
                                    } else {
                                        tr("Show controls", "调整选项")
                                    }
                                })
                                .absolute()
                                .top(px(12.0))
                                .right(px(12.0))
                                .w(px(32.0))
                                .h(px(32.0))
                                .items_center()
                                .justify_center()
                                .rounded(px(999.0))
                                .bg(move || {
                                    if controls_open.get() {
                                        docs_tokens().control
                                    } else {
                                        Rgba {
                                            r: 0.0,
                                            g: 0.0,
                                            b: 0.0,
                                            a: 0.0,
                                        }
                                    }
                                })
                                .hover(|s| s.bg(move || docs_tokens().control))
                                .transition_colors()
                                .duration(150.0)
                                .cursor_pointer()
                                .on_press(move || controls_open.update(|o| *o = !*o))
                                .child(dynamic(move || {
                                    let c = if controls_open.get() {
                                        docs_tokens().fg
                                    } else {
                                        docs_tokens().fg_subtle
                                    };
                                    icon_sliders(c, 15.0).into_element()
                                })),
                        ),
                )
                // Code section directly below stage (live-regenerates when controls change!)
                .child(
                    view()
                        .relative()
                        .flex_col()
                        .w(pct_full)
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .justify_end()
                                .gap_2()
                                .px_3()
                                .pt_2()
                                .child(code_lang_switch(global_lang, copied))
                                .child(copy_pill(copied, move || match global_lang.get() {
                                    CodeLang::Rust => rust_for_copy(),
                                    CodeLang::Tsx | CodeLang::Css => tsx_for_copy(),
                                })),
                        )
                        .child(code_block_dynamic(
                            move || match global_lang.get() {
                                CodeLang::Rust => rust_for_code(),
                                CodeLang::Tsx | CodeLang::Css => tsx_for_code(),
                            },
                            global_lang,
                            true,
                            true,
                        )),
                ),
        )
}

/// Helper: compact labeled switch row for `DemoControlsPanel`.
#[allow(dead_code)]
pub fn control_switch(prop_name: &'static str, checked: Signal<bool>) -> impl IntoElement {
    let pct_full = Length::Definite(DefiniteLength::Fraction(Percentage(1.0)));
    view()
        .flex_row()
        .items_center()
        .justify_between()
        .w(pct_full)
        .h(px(26.0))
        .child(
            text(prop_name)
                .font_family(crate::highlight::MONO_FONT)
                .text_size(px(12.0))
                .text_color(move || docs_tokens().fg_muted),
        )
        .child(
            hero::switch("")
                .size(hero::HeroSize::Sm)
                .checked(move || checked.get())
                .on_change(move |ev: &hero::ToggleChangeEvent| {
                    let hero::ToggleChangeEvent::Change { checked: c } = ev;
                    checked.set(*c);
                }),
        )
}

/// Helper: compact labeled segmented enum control for `DemoControlsPanel`.
#[allow(dead_code)]
pub fn control_segmented<T: Copy + PartialEq + 'static>(
    prop_name: &'static str,
    sig: Signal<T>,
    options: &'static [(&'static str, T)],
) -> impl IntoElement {
    let pct_full = Length::Definite(DefiniteLength::Fraction(Percentage(1.0)));
    let mut track = view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(2.0))
        .p(px(2.0))
        .rounded(px(14.0))
        .bg(move || docs_tokens().control);
    for &(label, val) in options {
        track = track.child(
            view()
                .role(AccessibilityRole::Button)
                .h(px(26.0))
                .px_2()
                .items_center()
                .justify_center()
                .rounded(px(12.0))
                .bg(move || {
                    if sig.get() == val {
                        if active_theme().mode == HeroThemeMode::Dark {
                            mix_rgba(active_theme().default, active_theme().foreground, 0.88)
                        } else {
                            active_theme().surface
                        }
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
                .on_press(move || sig.set(val))
                .child(
                    text(label)
                        .text_size(px(11.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || {
                            if sig.get() == val {
                                active_theme().foreground
                            } else {
                                docs_tokens().fg_muted
                            }
                        }),
                ),
        );
    }
    view()
        .flex_col()
        .gap(px(6.0))
        .w(pct_full)
        .child(
            text(prop_name)
                .font_family(crate::highlight::MONO_FONT)
                .text_size(px(12.0))
                .text_color(move || docs_tokens().fg_muted),
        )
        .child(track)
}

fn code_lang_switch(global_lang: Signal<CodeLang>, copied: Signal<bool>) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .gap(px(2.0))
        .p(px(2.0))
        .rounded(px(999.0))
        .bg(move || docs_tokens().control)
        .child(segmented_pill(
            || "Rust",
            move || global_lang.get() == CodeLang::Rust,
            move || {
                copied.set(false);
                global_lang.set(CodeLang::Rust);
            },
        ))
        .child(segmented_pill(
            || "TSX",
            move || global_lang.get() == CodeLang::Tsx,
            move || {
                copied.set(false);
                global_lang.set(CodeLang::Tsx);
            },
        ))
}

fn copy_pill(copied: Signal<bool>, text_fn: impl Fn() -> String + 'static) -> impl IntoElement {
    view()
        .role(AccessibilityRole::Button)
        .h(px(26.0))
        .px(px(10.0))
        .flex_row()
        .items_center()
        .gap_1()
        .rounded(px(999.0))
        .bg(move || docs_tokens().control)
        .hover(|s| s.bg(move || docs_tokens().control_hover))
        .transition_colors()
        .duration(150.0)
        .cursor_pointer()
        .on_press(move || {
            let snippet = text_fn();
            spawn(async move {
                let _ = set_clipboard_text(&snippet).await;
            });
            copied.set(true);
        })
        .child(dynamic(move || {
            if copied.get() {
                icon_check(active_theme().success, 12.0).into_element()
            } else {
                icon_copy(docs_tokens().fg_muted, 12.0).into_element()
            }
        }))
        .child(
            text(move || {
                if copied.get() {
                    tr("Copied", "已复制")
                } else {
                    tr("Copy", "复制")
                }
            })
            .text_size(px(11.5))
            .font_weight(FontWeight::MEDIUM)
            .text_color(move || docs_tokens().fg),
        )
}

fn segmented_pill(
    label: impl Fn() -> &'static str + 'static,
    active: impl Fn() -> bool + 'static,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    let active = std::rc::Rc::new(active);
    let bg_active = active.clone();
    let fg_active = active.clone();
    let hover_active = active;
    view()
        .h(px(26.0))
        .px_3()
        .items_center()
        .justify_center()
        .rounded(px(999.0))
        .bg(move || {
            if bg_active() {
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
        .hover(move |s| {
            s.bg(move || {
                if hover_active() {
                    active_theme().surface
                } else {
                    docs_tokens().item_hover
                }
            })
        })
        .transition_colors()
        .duration(150.0)
        .ease_out()
        .cursor_pointer()
        .on_press(on_press)
        .child(
            text(label)
                .text_size(px(12.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || {
                    if fg_active() {
                        active_theme().foreground
                    } else {
                        docs_tokens().fg_muted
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

/// Soft borderless color swatch tile matching official HeroUI v3 docs styling.
pub fn swatch_card(name: &'static str, color: impl Fn() -> Rgba + 'static) -> impl IntoElement {
    let pct_full = Length::Definite(DefiniteLength::Fraction(Percentage(1.0)));
    view()
        .flex_row()
        .items_center()
        .gap_3()
        .px_3()
        .py(px(10.0))
        .rounded(px(14.0))
        .bg(move || docs_tokens().card)
        .w(move || {
            if nsh_core::element::window().width.0 < 640.0 {
                pct_full
            } else {
                auto()
            }
        })
        .min_w(px(180.0))
        .child(
            view()
                .w(px(28.0))
                .h(px(28.0))
                .rounded(px(8.0))
                .bg(color)
                .border(px(1.0))
                .border_color(move || docs_tokens().divider),
        )
        .child(
            text(name)
                .text_size(px(12.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || docs_tokens().fg),
        )
}

/// Inline monospace code badge matching official `global.css` (`--docs-code-inline`, `0.85em`).
pub fn inline_code(label: &'static str) -> impl IntoElement {
    view()
        .px(px(6.0))
        .py(px(2.0))
        .rounded(px(6.0))
        .bg(move || {
            let t = active_theme();
            let alpha = if t.mode == HeroThemeMode::Dark {
                0.09
            } else {
                0.05
            };
            mix_rgba(t.foreground, t.background, alpha)
        })
        .self_start()
        .flex_shrink_0()
        .child(
            text(label)
                .font_family(crate::highlight::MONO_FONT)
                .text_size(px(12.0))
                .text_color(move || docs_tokens().fg),
        )
}

/// Renders an exact 1:1 official HeroUI v3 MDX component documentation page
/// (`Usage`, `Examples`, `Customization`, `Styling Reference`, `API Reference`, `Related Components`)
/// strictly following `.ref/heroui/apps/docs/content/docs/{en,cn}/react/components/**/*.mdx`.
/// Zero secondary categorization and zero invented wrapper headings.
pub fn render_official_doc<F>(
    slug: &'static str,
    interactive_view: AnyElement,
    on_open_slug: F,
) -> impl IntoElement
where
    F: Fn(&'static str) + Copy + 'static,
{
    let pct_full = Length::Definite(DefiniteLength::Fraction(Percentage(1.0)));
    let Some(doc) = crate::docs_ref::official_doc(slug) else {
        return interactive_view;
    };

    let mut root = view().flex_col().gap_4().w(pct_full);
    let mut mounted_interactive = false;
    let mut pending_bullets: Vec<(&'static str, &'static str)> = Vec::new();
    let flush_bullets = |root: &mut View, items: &mut Vec<(&'static str, &'static str)>| {
        if items.is_empty() {
            return;
        }
        let mut list = view().flex_col().gap_2().pl_2().w(pct_full);
        for (en, cn) in items.drain(..) {
            list = list.child(
                view()
                    .flex_row()
                    .items_start()
                    .gap_2()
                    .w(pct_full)
                    .child(
                        text("•")
                            .text_size(px(14.0))
                            .line_height(px(24.0))
                            .text_color(move || docs_tokens().fg_subtle),
                    )
                    .child(
                        text(move || tr(en, cn))
                            .flex_1()
                            .min_w(px(0.0))
                            .text_size(px(14.5))
                            .line_height(px(24.0))
                            .text_color(move || docs_tokens().fg),
                    ),
            );
        }
        let prev = std::mem::replace(root, view());
        *root = prev.child(list);
    };

    let mut interactive_opt = Some(interactive_view);

    // Handbook previews are inserted at their corresponding documentation section.
    for block in doc.blocks {
        if !matches!(block, crate::docs_ref::DocBlock::Bullet { .. }) {
            flush_bullets(&mut root, &mut pending_bullets);
        }

        match *block {
            crate::docs_ref::DocBlock::H2 { en, cn, toc } => {
                let mut wrap = view().pt_6().pb_1().w(pct_full);
                if toc {
                    let sref = element_ref();
                    register_section_ref(en, sref);
                    wrap = wrap.element_ref(&sref);
                }
                root = root.child(
                    wrap.child(
                        text(move || tr(en, cn))
                            .text_size(px(20.0))
                            .line_height(px(28.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(move || active_theme().foreground),
                    ),
                );
                let interactive_after = match slug {
                    "handbook-theming" if en == "How It Works" => true,
                    "handbook-styling" if en == "State-Based Styling" => true,
                    "handbook-animation" if en == "Built-in Animations" => true,
                    "handbook-composition" if en == "Compound Components" => true,
                    _ => false,
                };
                if interactive_after && let Some(iv) = interactive_opt.take() {
                    root = root.child(iv);
                    mounted_interactive = true;
                }
            }
            crate::docs_ref::DocBlock::H3 { en, cn, toc } => {
                let mut wrap = view().pt_4().w(pct_full);
                if toc {
                    let sref = element_ref();
                    register_section_ref(en, sref);
                    wrap = wrap.element_ref(&sref);
                }
                root = root.child(
                    wrap.child(
                        text(move || tr(en, cn))
                            .text_size(px(17.5))
                            .line_height(px(25.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(move || active_theme().foreground),
                    ),
                );
            }
            crate::docs_ref::DocBlock::H4 { en, cn } => {
                root = root.child(
                    view().pt_3().w(pct_full).child(
                        text(move || tr(en, cn))
                            .text_size(px(14.5))
                            .line_height(px(22.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(move || docs_tokens().fg),
                    ),
                );
            }
            crate::docs_ref::DocBlock::Prose { en, cn } => {
                let is_phone = nsh_core::element::window().width.0 < 640.0;
                root = root.child(
                    text(move || tr(en, cn))
                        .text_size(if is_phone { px(16.0) } else { px(15.0) })
                        .line_height(px(26.0))
                        .text_color(move || docs_tokens().fg),
                );
            }
            crate::docs_ref::DocBlock::Callout { kind, en, cn } => {
                let warning = matches!(kind, "warn" | "warning");
                let color = move || {
                    let theme = active_theme();
                    if warning { theme.warning } else { theme.accent }
                };
                root = root.child(
                    view()
                        .w(pct_full)
                        .border_l(px(3.0))
                        .border_color(color)
                        .rounded(px(8.0))
                        .bg(move || with_alpha(color(), 0.1))
                        .px_4()
                        .py_3()
                        .child(
                            text(move || tr(en, cn))
                                .text_size(px(15.0))
                                .line_height(px(24.0))
                                .text_color(move || docs_tokens().fg),
                        ),
                );
            }
            crate::docs_ref::DocBlock::CodeTabs { labels, code } => {
                let selected = signal(0usize);
                let list = labels.iter().zip(code).enumerate().fold(
                    hero::tab_list(),
                    |list, (index, (&label, _))| {
                        list.child(
                            hero::tab(label)
                                .selected(move || selected.get() == index)
                                .on_press(move || selected.set(index)),
                        )
                    },
                );
                root = root.child(
                    hero::tabs().child(list).child(
                        hero::tab_panel().child(
                            view()
                                .w(pct_full)
                                .rounded(px(12.0))
                                .bg(move || docs_tokens().demo)
                                .overflow_hidden()
                                .child(code_block_dynamic(
                                    move || {
                                        code.get(selected.get())
                                            .copied()
                                            .unwrap_or_default()
                                            .to_owned()
                                    },
                                    signal(CodeLang::Tsx),
                                    false,
                                    false,
                                )),
                        ),
                    ),
                );
            }
            crate::docs_ref::DocBlock::Bullet { en, cn } => {
                pending_bullets.push((en, cn));
            }
            crate::docs_ref::DocBlock::CodeBi { lang, en, cn } => {
                let code_lang = signal(match lang {
                    "rust" | "rs" => CodeLang::Rust,
                    "css" => CodeLang::Css,
                    _ => CodeLang::Tsx,
                });
                root = root.child(
                    view()
                        .w(pct_full)
                        .rounded(px(16.0))
                        .bg(move || docs_tokens().demo)
                        .border(px(1.0))
                        .border_color(move || docs_tokens().divider)
                        .overflow_hidden()
                        .child(code_block_dynamic(
                            move || tr(en, cn).to_owned(),
                            code_lang,
                            false,
                            true,
                        )),
                );
            }
            crate::docs_ref::DocBlock::Code { lang, code } => {
                let code_lang = signal(match lang {
                    "rust" | "rs" => CodeLang::Rust,
                    "css" => CodeLang::Css,
                    _ => CodeLang::Tsx,
                });
                root = root.child(
                    view()
                        .w(pct_full)
                        .rounded(px(16.0))
                        .bg(move || docs_tokens().demo)
                        .border(px(1.0))
                        .border_color(move || docs_tokens().divider)
                        .overflow_hidden()
                        .child(code_block_dynamic(
                            move || code.to_owned(),
                            code_lang,
                            false,
                            true,
                        )),
                );
            }
            crate::docs_ref::DocBlock::Preview { demo } => {
                CURRENT_DEMO_SLOT.with(|c| *c.borrow_mut() = Some(demo));
                let slot_opt = crate::pages::demo_slot(slug, demo);
                CURRENT_DEMO_SLOT.with(|c| *c.borrow_mut() = None);
                if let Some(slot) = slot_opt {
                    mounted_interactive = true;
                    root = root.child(slot);
                } else if !mounted_interactive {
                    mounted_interactive = true;
                    if let Some(el) = interactive_opt.take() {
                        root = root.child(el);
                    }
                } else {
                    root = root.child(
                        view()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .px_4()
                            .py_3()
                            .w(pct_full)
                            .rounded(px(14.0))
                            .bg(move || docs_tokens().demo)
                            .child(inline_code(demo))
                            .child(
                                text(move || {
                                    tr(
                                        "Official demo slot (source in .ref/heroui)",
                                        "官方示例槽位（源码见 .ref/heroui）",
                                    )
                                })
                                .text_size(px(12.5))
                                .text_color(move || docs_tokens().fg_subtle),
                            ),
                    );
                }
            }
            crate::docs_ref::DocBlock::Table {
                headers_en,
                headers_cn,
                rows_en,
                rows_cn,
            } => {
                let tbl_view = dynamic(move || {
                    let is_zh = crate::i18n::active_locale() == crate::i18n::Locale::ZhCn;
                    let headers = if is_zh { headers_cn } else { headers_en };
                    let rows = if is_zh { rows_cn } else { rows_en };
                    let col_count = headers.len().max(1);
                    let min_table_w = (col_count as f32) * 165.0;

                    let mut grid = view()
                        .flex_col()
                        .min_w(px(min_table_w))
                        .w(pct_full)
                        .rounded(px(14.0))
                        .border(px(1.0))
                        .border_color(move || docs_tokens().divider)
                        .overflow_hidden();

                    let mut hrow = view()
                        .flex_row()
                        .w(pct_full)
                        .bg(move || docs_tokens().card)
                        .border_b(px(1.0))
                        .border_color(move || docs_tokens().divider);
                    for (ci, h) in headers.iter().enumerate() {
                        let flex_w = if ci + 1 == col_count { 2.0 } else { 1.0 };
                        hrow = hrow.child(
                            view().flex_grow(flex_w).basis(px(0.0)).px_3().py_2().child(
                                text(*h)
                                    .text_size(px(12.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(move || docs_tokens().fg_subtle),
                            ),
                        );
                    }
                    grid = grid.child(hrow);

                    for (ri, r) in rows.iter().enumerate() {
                        let is_last = ri + 1 == rows.len();
                        let mut brow = view().flex_row().w(pct_full);
                        if !is_last {
                            brow = brow
                                .border_b(px(1.0))
                                .border_color(move || docs_tokens().divider);
                        }
                        for (ci, cell) in r.iter().enumerate() {
                            let flex_w = if ci + 1 == col_count { 2.0 } else { 1.0 };
                            let cell_el = if ci == 0 || (ci == 1 && col_count >= 3) {
                                text(*cell)
                                    .font_family(crate::highlight::MONO_FONT)
                                    .text_size(px(12.0))
                                    .line_height(px(18.0))
                                    .text_color(move || {
                                        if ci == 0 {
                                            active_theme().foreground
                                        } else {
                                            active_theme().accent_soft_foreground
                                        }
                                    })
                                    .into_element()
                            } else {
                                text(*cell)
                                    .text_size(px(12.5))
                                    .line_height(px(19.0))
                                    .text_color(move || docs_tokens().fg_muted)
                                    .into_element()
                            };
                            brow = brow.child(
                                view()
                                    .flex_grow(flex_w)
                                    .basis(px(0.0))
                                    .px_3()
                                    .py(px(9.0))
                                    .child(cell_el),
                            );
                        }
                        grid = grid.child(brow);
                    }

                    grid.into_element()
                });

                root = root.child(scroll().horizontal().w(pct_full).child(tbl_view));
            }
            crate::docs_ref::DocBlock::HandbookExamples => {
                if let Some(examples) = interactive_opt.take() {
                    root = root.child(examples);
                    mounted_interactive = true;
                }
            }
            crate::docs_ref::DocBlock::ColorSection(section) => {
                mounted_interactive = true;
                root = root.child(crate::pages::handbook::color_section(*section));
            }
            crate::docs_ref::DocBlock::Related { slugs } => {
                let mut row = view().flex_row().flex_wrap().gap_3().w(pct_full);
                for &rel_slug in slugs {
                    if let Some(meta) = crate::catalog::ALL_ENTRIES
                        .iter()
                        .find(|e| e.slug == rel_slug)
                    {
                        let rslug = meta.slug;
                        let rtitle = meta.title;
                        let rdesc = meta.description;
                        row = row.child(
                            view()
                                .role(AccessibilityRole::Button)
                                .w(move || {
                                    if nsh_core::element::window().width.0 < 640.0 {
                                        pct_full
                                    } else {
                                        Length::from(px(268.0))
                                    }
                                })
                                .flex_col()
                                .gap_1()
                                .p_4()
                                .rounded(px(16.0))
                                .bg(move || docs_tokens().card)
                                .hover(|s| s.bg(move || docs_tokens().item_active))
                                .transition_colors()
                                .duration(150.0)
                                .cursor_pointer()
                                .on_press(move || on_open_slug(rslug))
                                .child(
                                    text(move || comp_title(rslug, rtitle))
                                        .text_size(px(14.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(move || active_theme().foreground),
                                )
                                .child(
                                    text(move || comp_desc(rslug, rdesc))
                                        .text_size(px(12.5))
                                        .text_color(move || docs_tokens().fg_muted),
                                ),
                        );
                    }
                }
                root = root.child(row);
            }
        }
    }

    flush_bullets(&mut root, &mut pending_bullets);
    if !mounted_interactive && let Some(el) = interactive_opt.take() {
        root = root.child(el);
    }

    root.into_element()
}
