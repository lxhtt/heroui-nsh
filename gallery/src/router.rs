//! Real URL routing built on NSH's native `app_url()` / `set_app_url_with()` /
//! `next_app_url_change()` (`history.pushState` + `popstate` on web, deep links on native).
//!
//! Route structure mirrors official HeroUI v3 `apps/docs`:
//! - `/<lang>/docs/components` (Overview)
//! - `/<lang>/docs/themes` (Themes)
//! - `/<lang>/docs/components/<slug>` (Every component doc page)
//! - Optional `#<anchor>` fragment for TOC sections

use nsh_core::element::{app_url, next_app_url_change, set_app_url_with};
use nsh_core::prelude::*;
use nsh_core::url_scheme::HistoryBehavior;

use crate::catalog::{ALL_ENTRIES, CompId, entry};
use crate::i18n::{Locale, active_locale, set_locale};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedRoute {
    pub locale: Option<Locale>,
    pub page: CompId,
    pub anchor: Option<String>,
}

pub fn locale_segment(locale: Locale) -> &'static str {
    match locale {
        Locale::En => "en",
        Locale::ZhCn => "zh-CN",
    }
}

pub fn route_path(locale: Locale, page: CompId, anchor: Option<&str>) -> String {
    let lang = locale_segment(locale);
    let base = match page {
        CompId::Overview => format!("/{lang}/docs/components"),
        CompId::Themes => format!("/{lang}/docs/themes"),
        CompId::HandbookColors => format!("/{lang}/docs/getting-started/colors"),
        CompId::HandbookTheming => format!("/{lang}/docs/getting-started/theming"),
        CompId::HandbookDarkMode => format!("/{lang}/docs/getting-started/dark-mode"),
        CompId::HandbookStyling => format!("/{lang}/docs/getting-started/styling"),
        CompId::HandbookAnimation => format!("/{lang}/docs/getting-started/animation"),
        CompId::HandbookComposition => format!("/{lang}/docs/getting-started/composition"),
        id => format!("/{lang}/docs/components/{}", entry(id).slug),
    };
    match anchor {
        Some(a) if !a.is_empty() => format!("{base}#{a}"),
        _ => base,
    }
}

pub fn slugify_heading(heading: &str) -> String {
    let mut out = String::with_capacity(heading.len());
    let mut prev_dash = false;
    for ch in heading.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

pub fn parse_url(raw: &str) -> ParsedRoute {
    // Strip scheme + origin if present (e.g. `http://127.0.0.1:8793/en/docs/components/button#sizes`)
    let after_scheme = raw
        .split_once("://")
        .map(|(_, rest)| rest.split_once('/').map(|(_, p)| p).unwrap_or(""))
        .unwrap_or_else(|| raw.strip_prefix('/').unwrap_or(raw));
    let (path_and_query, anchor_raw) = match after_scheme.split_once('#') {
        Some((p, h)) => (p, Some(h.trim().to_string()).filter(|s| !s.is_empty())),
        None => (after_scheme, None),
    };
    let path = path_and_query.split('?').next().unwrap_or(path_and_query);
    let segs: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();

    let (locale, rest): (Option<Locale>, &[&str]) = match segs.first().copied() {
        Some("en") => (Some(Locale::En), &segs[1..]),
        Some("zh-CN") | Some("zh-cn") | Some("cn") | Some("zh") => (Some(Locale::ZhCn), &segs[1..]),
        _ => (None, &segs[..]),
    };

    let page = match rest {
        [] | ["docs"] | ["docs", "components"] | ["components"] => CompId::Overview,
        ["docs", "themes"] | ["themes"] => CompId::Themes,
        ["docs", "getting-started", "colors"] | ["getting-started", "colors"] => {
            CompId::HandbookColors
        }
        ["docs", "getting-started", "theming"] | ["getting-started", "theming"] => {
            CompId::HandbookTheming
        }
        ["docs", "getting-started", "dark-mode"] | ["getting-started", "dark-mode"] => {
            CompId::HandbookDarkMode
        }
        ["docs", "getting-started", "styling"] | ["getting-started", "styling"] => {
            CompId::HandbookStyling
        }
        ["docs", "getting-started", "animation"] | ["getting-started", "animation"] => {
            CompId::HandbookAnimation
        }
        ["docs", "getting-started", "composition"] | ["getting-started", "composition"] => {
            CompId::HandbookComposition
        }
        ["docs", "components", slug] | ["components", slug] | [slug] => ALL_ENTRIES
            .iter()
            .find(|e| e.slug == *slug)
            .map(|e| e.id)
            .unwrap_or(CompId::Overview),
        _ => CompId::Overview,
    };

    ParsedRoute {
        locale,
        page,
        anchor: anchor_raw,
    }
}

pub fn push_route(page: CompId, active_page: Signal<CompId>, active_toc: Signal<usize>) {
    active_page.set(page);
    active_toc.set(0);
    let path = route_path(active_locale(), page, None);
    let _ = set_app_url_with(path, HistoryBehavior::Push);
}

pub fn replace_route(page: CompId, locale: Locale, anchor: Option<&str>) {
    let path = route_path(locale, page, anchor);
    let _ = set_app_url_with(path, HistoryBehavior::Replace);
}

pub fn push_anchor(page: CompId, heading: &str) {
    let anchor = slugify_heading(heading);
    let path = route_path(active_locale(), page, Some(&anchor));
    let _ = set_app_url_with(path, HistoryBehavior::Push);
}

/// Syncs initial URL -> signals and listens to browser Back/Forward (`popstate`) / deep links.
pub fn init_router(active_page: Signal<CompId>, active_toc: Signal<usize>) {
    spawn(async move {
        if let Some(url) = app_url().await {
            let parsed = parse_url(&url);
            if let Some(loc) = parsed.locale {
                set_locale(loc);
            }
            active_page.set(parsed.page);
            if let Some(anchor) = parsed.anchor
                && let Some(idx) = entry(parsed.page)
                    .toc
                    .iter()
                    .position(|h| slugify_heading(h) == anchor)
            {
                active_toc.set(idx);
            }
            // Ensure canonical route URL appears in the address bar without pushing a duplicate entry.
            replace_route(parsed.page, active_locale(), None);
        } else {
            replace_route(active_page.get_untracked(), active_locale(), None);
        }

        loop {
            let change = next_app_url_change().await;
            let parsed = parse_url(&change.url);
            if let Some(loc) = parsed.locale {
                set_locale(loc);
            }
            active_page.set(parsed.page);
            if let Some(anchor) = parsed.anchor
                && let Some(idx) = entry(parsed.page)
                    .toc
                    .iter()
                    .position(|h| slugify_heading(h) == anchor)
            {
                active_toc.set(idx);
            } else {
                active_toc.set(0);
            }
        }
    });
}
