//! Official 1:1 HeroUI v3.2.9 documentation gallery built on `heroui-nsh`.

mod catalog;
mod components;
mod demo_sources;
mod docs_ref;
mod handbook_colors;
mod handbook_ref;
mod highlight;
mod i18n;
mod pages;
mod router;
mod shell;

use nsh_core::element::desktop::window as app_window;
use nsh_core::prelude::*;

#[native_module("heroui-gallery/native")]
fn native(registry: &mut Registry) {
    registry.register::<GalleryApp>();
}

#[component]
pub fn GalleryApp() -> impl IntoElement {
    app_window().id("heroui-gallery").content(shell::docs_shell)
}

#[cfg(test)]
mod tests {
    use super::docs_ref::{DocBlock, HandbookColorSection, official_doc};

    #[test]
    fn color_handbook_renders_each_official_swatch_component_structurally() {
        let page = official_doc("handbook-colors").expect("official colors handbook");
        let sections: Vec<_> = page
            .blocks
            .iter()
            .filter_map(|block| match block {
                DocBlock::ColorSection(section) => Some(*section),
                _ => None,
            })
            .collect();
        assert_eq!(sections.len(), 12);
        assert!(
            matches!(sections[0], HandbookColorSection::SideBySide(s) if s.name_en == "Accent" && s.name_cn == "强调色")
        );
        assert!(
            matches!(sections[5], HandbookColorSection::Stacked { light, dark } if light.len() == 5 && dark.len() == 5)
        );
        assert!(matches!(sections[8], HandbookColorSection::FormField(_)));
        assert!(
            matches!(sections[11], HandbookColorSection::Primitive(swatches) if swatches.len() == 4)
        );
        assert!(page.blocks.iter().all(
            |block| !matches!(block, DocBlock::Prose { en, .. } if en.starts_with("<ColorSection"))
        ));
    }

    #[test]
    fn handbook_theme_css_uses_bilingual_collapsible_code_blocks() {
        let colors = official_doc("handbook-colors").unwrap();
        let theming = official_doc("handbook-theming").unwrap();
        let code: Vec<_> = colors
            .blocks
            .iter()
            .chain(theming.blocks.iter())
            .filter_map(|block| match block {
                DocBlock::CodeBi {
                    lang: "css",
                    en,
                    cn,
                } => Some((*en, *cn)),
                _ => None,
            })
            .collect();
        assert_eq!(code.len(), 3);
        assert!(code[0].0.contains("--backdrop: rgba(0, 0, 0, 0.6)"));
        assert!(code[0].1.contains("--backdrop: rgba(0, 0, 0, 0.6)"));
        assert!(code[1].0.contains("Ocean Light"));
        assert!(code[2].0.contains("@theme inline"));
    }

    #[test]
    fn dark_mode_preserves_install_tabs_and_callouts() {
        let page = official_doc("handbook-dark-mode").unwrap();
        let install = page
            .blocks
            .iter()
            .position(|block| {
                matches!(
                    block,
                    DocBlock::H3 {
                        en: "Install next-themes",
                        ..
                    }
                )
            })
            .unwrap();
        let DocBlock::CodeTabs { labels, code } = page.blocks[install + 1] else {
            panic!("installation commands must follow the install heading as tabs");
        };
        assert_eq!(labels, ["npm", "pnpm", "yarn", "bun"]);
        assert_eq!(
            code,
            [
                "npm i next-themes",
                "pnpm add next-themes",
                "yarn add next-themes",
                "bun add next-themes"
            ]
        );
        let callouts: Vec<_> = page
            .blocks
            .iter()
            .filter_map(|block| match *block {
                DocBlock::Callout { kind, en, cn } => {
                    assert!(!en.is_empty() && !cn.is_empty() && en != cn);
                    Some(kind)
                }
                _ => None,
            })
            .collect();
        assert_eq!(callouts, ["info", "warning"]);
        let switcher = page
            .blocks
            .iter()
            .position(|block| {
                matches!(
                    block,
                    DocBlock::H3 {
                        en: "Theme switcher",
                        ..
                    }
                )
            })
            .unwrap();
        assert!(matches!(page.blocks[switcher + 1], DocBlock::Prose { .. }));
        assert!(matches!(page.blocks[switcher + 2], DocBlock::Code { .. }));
        assert!(matches!(
            page.blocks[switcher + 3],
            DocBlock::HandbookExamples
        ));
        assert!(matches!(
            page.blocks[switcher + 4],
            DocBlock::H3 {
                en: "Pages Router",
                ..
            }
        ));
        assert_eq!(
            page.blocks
                .iter()
                .filter(|block| matches!(block, DocBlock::HandbookExamples))
                .count(),
            1
        );
    }

    #[test]
    fn all_bilingual_handbooks_have_official_content() {
        for slug in [
            "handbook-colors",
            "handbook-theming",
            "handbook-dark-mode",
            "handbook-styling",
            "handbook-animation",
            "handbook-composition",
        ] {
            let page = official_doc(slug).unwrap_or_else(|| panic!("missing {slug}"));
            assert!(page.blocks.len() > 20, "incomplete {slug}");
            assert!(page.toc.len() > 2, "missing TOC entries for {slug}");
        }
    }
}
