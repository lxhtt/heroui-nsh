//! Lightweight zero-dependency syntax highlighter matching HeroUI v3 `apps/docs`:
//! - Font stack from `.ref/heroui/apps/docs/src/app/global.css` (`--font-mono`)
//! - Exact palette from `.ref/heroui/apps/docs/src/lib/shiki-themes.ts`

use hero::{HeroThemeMode, active_theme, parse_hex_color};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::CodeLang;

/// Exact `--font-mono` stack from HeroUI v3 `apps/docs/src/app/global.css`.
pub const MONO_FONT: &str = "ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TokKind {
    Base,
    Comment,
    Keyword,
    StringLit,
    Fn,
    Tag,
}

#[derive(Debug, Clone, Copy)]
struct Palette {
    base: Rgba,
    comment: Rgba,
    keyword: Rgba,
    string: Rgba,
    fn_name: Rgba,
    tag: Rgba,
    bg: Rgba,
}

fn hex(s: &str) -> Rgba {
    parse_hex_color(s).unwrap_or(Rgba {
        r: 0.5,
        g: 0.5,
        b: 0.5,
        a: 1.0,
    })
}

fn palette(mode: HeroThemeMode) -> Palette {
    match mode {
        HeroThemeMode::Dark => Palette {
            base: hex("#A1A1AA"),
            bg: hex("#0E0E10"),
            comment: hex("#5C5C66"),
            fn_name: hex("#C4B5FD"),
            keyword: hex("#F38BA8"),
            string: hex("#7CC4FF"),
            tag: hex("#FAFAFA"),
        },
        HeroThemeMode::Light => Palette {
            base: hex("#52525B"),
            bg: hex("#FBFBFB"),
            comment: hex("#A1A1AA"),
            fn_name: hex("#7C3AED"),
            keyword: hex("#D6336C"),
            string: hex("#0369A1"),
            tag: hex("#18181B"),
        },
    }
}

fn tok_color(p: Palette, kind: TokKind) -> Rgba {
    match kind {
        TokKind::Base => p.base,
        TokKind::Comment => p.comment,
        TokKind::Keyword => p.keyword,
        TokKind::StringLit => p.string,
        TokKind::Fn => p.fn_name,
        TokKind::Tag => p.tag,
    }
}

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_' || b == b'$'
}

fn is_ident_continue(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'$' || b == b'-'
}

fn is_rust_ident_continue(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn is_rust_keyword(w: &str) -> bool {
    matches!(
        w,
        "fn" | "let"
            | "mut"
            | "pub"
            | "struct"
            | "enum"
            | "impl"
            | "use"
            | "mod"
            | "const"
            | "static"
            | "match"
            | "if"
            | "else"
            | "for"
            | "in"
            | "while"
            | "loop"
            | "return"
            | "move"
            | "async"
            | "await"
            | "true"
            | "false"
            | "self"
            | "Self"
            | "where"
            | "trait"
            | "type"
            | "as"
            | "ref"
            | "Some"
            | "None"
            | "Ok"
            | "Err"
    )
}

fn is_tsx_keyword(w: &str) -> bool {
    matches!(
        w,
        "import"
            | "export"
            | "from"
            | "const"
            | "let"
            | "var"
            | "function"
            | "return"
            | "if"
            | "else"
            | "for"
            | "of"
            | "in"
            | "while"
            | "new"
            | "true"
            | "false"
            | "null"
            | "undefined"
            | "async"
            | "await"
            | "type"
            | "interface"
            | "class"
            | "default"
            | "as"
    )
}

fn push_merged(out: &mut Vec<(TokKind, usize, usize)>, kind: TokKind, start: usize, end: usize) {
    if start >= end {
        return;
    }
    if let Some((last_kind, _, last_end)) = out.last_mut()
        && *last_kind == kind
        && *last_end == start
    {
        *last_end = end;
        return;
    }
    out.push((kind, start, end));
}

fn tokenize_line(line: &str, lang: CodeLang) -> Vec<(TokKind, &str)> {
    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut spans = Vec::new();
    let mut in_jsx_open_tag = false;

    while i < len {
        let b = bytes[i];

        // Line comment `// ...`
        if b == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
            push_merged(&mut spans, TokKind::Comment, i, len);
            break;
        }

        // Inline block comment `/* ... */`
        if b == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
            let start = i;
            i += 2;
            while i + 1 < len && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(len);
            push_merged(&mut spans, TokKind::Comment, start, i);
            continue;
        }

        // Rust attribute `#[...]`
        if lang == CodeLang::Rust && b == b'#' && i + 1 < len && bytes[i + 1] == b'[' {
            let start = i;
            i += 2;
            while i < len && bytes[i] != b']' {
                i += 1;
            }
            if i < len {
                i += 1;
            }
            push_merged(&mut spans, TokKind::Fn, start, i);
            continue;
        }

        // Rust raw string `r#"..."#`
        if lang == CodeLang::Rust && b == b'r' && i + 1 < len && bytes[i + 1] == b'"' {
            let start = i;
            i += 2;
            while i < len && bytes[i] != b'"' {
                i += 1;
            }
            if i < len {
                i += 1;
            }
            push_merged(&mut spans, TokKind::StringLit, start, i);
            continue;
        }

        // Quoted strings ("...", '...', `...`)
        if b == b'"' || b == b'`' || (b == b'\'' && lang == CodeLang::Tsx) {
            let quote = b;
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                    continue;
                }
                if bytes[i] == quote {
                    i += 1;
                    break;
                }
                i += 1;
            }
            push_merged(&mut spans, TokKind::StringLit, start, i);
            continue;
        }

        // JSX tag start `<Button` or `</Button`
        if lang == CodeLang::Tsx && b == b'<' {
            let mut j = i + 1;
            let is_close = j < len && bytes[j] == b'/';
            if is_close {
                j += 1;
            }
            if j < len && is_ident_start(bytes[j]) {
                push_merged(&mut spans, TokKind::Base, i, j);
                let name_start = j;
                while j < len && (is_ident_continue(bytes[j]) || bytes[j] == b'.') {
                    j += 1;
                }
                push_merged(&mut spans, TokKind::Tag, name_start, j);
                in_jsx_open_tag = !is_close;
                i = j;
                continue;
            }
        }

        if lang == CodeLang::Tsx && b == b'>' {
            in_jsx_open_tag = false;
            push_merged(&mut spans, TokKind::Base, i, i + 1);
            i += 1;
            continue;
        }

        // Numbers
        if b.is_ascii_digit() {
            let start = i;
            i += 1;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'.') {
                i += 1;
            }
            push_merged(&mut spans, TokKind::StringLit, start, i);
            continue;
        }

        // Identifiers / keywords / functions / types / JSX attributes
        if is_ident_start(b) {
            let start = i;
            i += 1;
            let cont = match lang {
                CodeLang::Rust => is_rust_ident_continue,
                CodeLang::Tsx => is_ident_continue,
            };
            while i < len && cont(bytes[i]) {
                i += 1;
            }
            // Rust macro call `foo!`
            if lang == CodeLang::Rust && i < len && bytes[i] == b'!' {
                i += 1;
                push_merged(&mut spans, TokKind::Fn, start, i);
                continue;
            }
            let word = &line[start..i];
            let next_non_ws = bytes[i..]
                .iter()
                .copied()
                .find(|c| !c.is_ascii_whitespace());
            let kind = match lang {
                CodeLang::Rust => {
                    if is_rust_keyword(word) {
                        TokKind::Keyword
                    } else if next_non_ws == Some(b'(') {
                        TokKind::Fn
                    } else if word.as_bytes()[0].is_ascii_uppercase() {
                        TokKind::Tag
                    } else {
                        TokKind::Base
                    }
                }
                CodeLang::Tsx => {
                    if is_tsx_keyword(word) {
                        TokKind::Keyword
                    } else if (in_jsx_open_tag && next_non_ws == Some(b'='))
                        || next_non_ws == Some(b'(')
                    {
                        TokKind::Fn
                    } else if word.as_bytes()[0].is_ascii_uppercase() {
                        TokKind::Tag
                    } else {
                        TokKind::Base
                    }
                }
            };
            push_merged(&mut spans, kind, start, i);
            continue;
        }

        // Whitespace / UTF-8 / punctuation (advance by full UTF-8 char)
        let ch_len = line[i..].chars().next().map_or(1, char::len_utf8);
        push_merged(&mut spans, TokKind::Base, i, i + ch_len);
        i += ch_len;
    }

    spans
        .into_iter()
        .map(|(k, s, e)| (k, &line[s..e]))
        .collect()
}

/// Renders syntax-highlighted code using HeroUI v3's exact monospace stack and palette.
pub fn code_block(
    rust_code: &'static str,
    tsx_code: &'static str,
    lang: Signal<CodeLang>,
) -> impl IntoElement {
    let pct_full = Length::Definite(DefiniteLength::Fraction(Percentage(1.0)));

    view()
        .w(pct_full)
        .rounded(px(14.0))
        .bg(move || palette(active_theme().mode).bg)
        .border(px(1.0))
        .border_color(move || hero::with_alpha(active_theme().foreground, 0.06))
        .overflow_hidden()
        .child(scroll().horizontal().w(pct_full).child(dynamic(move || {
            let cur_lang = lang.get();
            let p = palette(active_theme().mode);
            let source = match cur_lang {
                CodeLang::Rust => rust_code,
                CodeLang::Tsx => tsx_code,
            };
            let mut lines = view().flex_col().px_4().py_3();
            for line in source.lines() {
                if line.is_empty() {
                    lines = lines.child(
                        text(" ")
                            .font_family(MONO_FONT)
                            .text_size(px(12.5))
                            .line_height(px(21.0)),
                    );
                    continue;
                }
                let mut line_text = text("")
                    .font_family(MONO_FONT)
                    .text_size(px(12.5))
                    .line_height(px(21.0))
                    .whitespace_nowrap()
                    .text_color(p.base);
                for (kind, slice) in tokenize_line(line, cur_lang) {
                    line_text = line_text.child(
                        text(slice.to_owned())
                            .font_family(MONO_FONT)
                            .text_size(px(12.5))
                            .line_height(px(21.0))
                            .text_color(tok_color(p, kind)),
                    );
                }
                lines = lines.child(line_text);
            }
            lines.into_element()
        })))
}
