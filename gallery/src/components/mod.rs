//! Reusable HeroUI v3 official `apps/docs` UI chrome, `--docs-*` surface tokens,
//! localized `doc_header`, and `preview_section` with Copy + Preview/Code + Rust/TSX.

use hero::{HeroThemeMode, active_theme, mix_rgba, with_alpha};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::i18n::{comp_desc, comp_title, tr};

/// Exact `--docs-*` derived tokens matching `.ref/heroui/apps/docs/src/app/global.css`.
#[derive(Debug, Clone, Copy)]
pub struct DocsTokens {
    pub fg: Rgba,
    pub fg_muted: Rgba,
    pub fg_subtle: Rgba,
    pub item_hover: Rgba,
    pub item_active: Rgba,
    pub card: Rgba,
    pub control: Rgba,
    pub control_hover: Rgba,
    pub divider: Rgba,
    pub demo: Rgba,
    pub code: Rgba,
}

pub fn docs_tokens() -> DocsTokens {
    let t = active_theme();
    let is_dark = t.mode == HeroThemeMode::Dark;
    if is_dark {
        DocsTokens {
            fg: mix_rgba(t.foreground, t.background, 0.90),
            fg_muted: t.muted,
            fg_subtle: mix_rgba(t.muted, t.background, 0.82),
            item_hover: mix_rgba(t.foreground, t.background, 0.06),
            item_active: mix_rgba(t.foreground, t.background, 0.11),
            card: mix_rgba(t.foreground, t.background, 0.065),
            control: t.default,
            control_hover: t.default_hover,
            divider: with_alpha(t.foreground, 0.12),
            demo: mix_rgba(t.foreground, t.background, 0.10),
            code: mix_rgba(t.foreground, t.background, 0.015),
        }
    } else {
        DocsTokens {
            fg: mix_rgba(t.foreground, t.background, 0.90),
            fg_muted: t.muted,
            fg_subtle: mix_rgba(t.muted, t.background, 0.82),
            item_hover: mix_rgba(t.foreground, t.background, 0.03),
            item_active: mix_rgba(t.foreground, t.background, 0.05),
            card: mix_rgba(t.foreground, t.background, 0.03),
            control: t.default,
            control_hover: t.default_hover,
            divider: with_alpha(t.foreground, 0.12),
            demo: mix_rgba(t.foreground, t.background, 0.03),
            code: mix_rgba(t.foreground, t.background, 0.015),
        }
    }
}

/// Global code language selected by `FrameworksTabs` in the sidebar (`Rust` / `TSX`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeLang {
    Rust,
    Tsx,
}

thread_local! {
    static GLOBAL_LANG: std::cell::RefCell<Option<(nsh_core::element::reactive::Owner, Signal<CodeLang>)>> = const { std::cell::RefCell::new(None) };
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

pub fn icon_copy(color: Rgba, size: f32) -> Svg {
    let hex = rgba_hex(color);
    let markup = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="{hex}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="14" height="14" x="8" y="8" rx="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/></svg>"#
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
                .text_color(move || docs_tokens().fg_muted),
        )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ContainerTab {
    Preview,
    Code,
}

/// Mirrors `.ref/heroui/apps/docs/src/components/component-preview-container.tsx`:
/// `--docs-demo` rounded-[20px] outer frame + `bg-background` rounded-[14px] stage + soft code panel + Copy button.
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
    let copied = signal(false);
    let global_lang = global_lang_signal();
    let pct_full = Length::Definite(DefiniteLength::Fraction(Percentage(1.0)));

    view()
        .flex_col()
        .gap_3()
        .w(pct_full)
        .child(
            text(title)
                .text_size(px(19.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(move || active_theme().foreground),
        )
        // Outer `--docs-demo` frame (`rounded-[20px] p-2`)
        .child(
            view()
                .flex_col()
                .gap_2()
                .p_2()
                .rounded(px(20.0))
                .bg(move || docs_tokens().demo)
                // Inner stage (`rounded-[14px] bg-background min-h-[220px]`) — no `.relative()` clipping!
                .child(
                    view()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .min_h(px(220.0))
                        .p_8()
                        .gap_3()
                        .rounded(px(14.0))
                        .bg(move || active_theme().background)
                        .child(render_demo()),
                )
                // Frame footer bar: Preview/Code toggle | Rust/TSX switch | Copy button
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .px_2()
                        .py_1()
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap_1()
                                .p(px(2.0))
                                .rounded(px(999.0))
                                .bg(move || docs_tokens().control)
                                .child(segmented_pill(
                                    move || tr("Preview", "预览"),
                                    move || tab.get() == ContainerTab::Preview,
                                    move || tab.set(ContainerTab::Preview),
                                ))
                                .child(segmented_pill(
                                    move || tr("Code", "代码"),
                                    move || tab.get() == ContainerTab::Code,
                                    move || tab.set(ContainerTab::Code),
                                )),
                        )
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .gap_1()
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
                                        )),
                                )
                                .child(
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .h(px(28.0))
                                        .px_3()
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
                                            let snippet = match global_lang.get() {
                                                CodeLang::Rust => rust_code,
                                                CodeLang::Tsx => tsx_code,
                                            };
                                            spawn(async move {
                                                let _ = set_clipboard_text(snippet).await;
                                            });
                                            copied.set(true);
                                        })
                                        .child(dynamic(move || {
                                            icon_copy(docs_tokens().fg_muted, 12.0).into_element()
                                        }))
                                        .child(
                                            text(move || {
                                                if copied.get() {
                                                    tr("Copied", "已复制")
                                                } else {
                                                    tr("Copy", "复制")
                                                }
                                            })
                                            .text_size(px(12.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(move || docs_tokens().fg),
                                        ),
                                ),
                        ),
                )
                // Expandable code panel (`--docs-code`)
                .child(dynamic(move || {
                    (tab.get() == ContainerTab::Code).then(|| {
                        view()
                            .flex_col()
                            .p_4()
                            .rounded(px(14.0))
                            .bg(move || docs_tokens().code)
                            .child(
                                text(move || match global_lang.get() {
                                    CodeLang::Rust => rust_code,
                                    CodeLang::Tsx => tsx_code,
                                })
                                .text_size(px(12.5))
                                .text_color(move || docs_tokens().fg),
                            )
                            .into_element()
                    })
                })),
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
    view()
        .flex_row()
        .items_center()
        .gap_3()
        .px_3()
        .py(px(10.0))
        .rounded(px(14.0))
        .bg(move || docs_tokens().card)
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
