//! AUTO-GENERATED 1:1 block stream from all 12 official Handbook MDX files:
//! `.ref/heroui/apps/docs/content/docs/{en,cn}/react/getting-started/(handbook)/*.mdx`.
//! Preserves every heading, paragraph, bullet, code block, and table verbatim.

use crate::docs_ref::{ComponentDoc, DocBlock, TocItem};

pub fn official_handbook_doc(slug: &str) -> Option<&'static ComponentDoc> {
    match slug {
        "handbook-colors" => Some(&ComponentDoc {
            toc: &[
                TocItem {
                    en: "Accent",
                    cn: "强调色",
                    is_h3: false,
                },
                TocItem {
                    en: "Default (neutrals)",
                    cn: "默认（中性色）",
                    is_h3: false,
                },
                TocItem {
                    en: "Success",
                    cn: "成功",
                    is_h3: false,
                },
                TocItem {
                    en: "Warning",
                    cn: "警告",
                    is_h3: false,
                },
                TocItem {
                    en: "Danger",
                    cn: "危险",
                    is_h3: false,
                },
                TocItem {
                    en: "Foreground",
                    cn: "前景色",
                    is_h3: false,
                },
                TocItem {
                    en: "Background",
                    cn: "背景色",
                    is_h3: false,
                },
                TocItem {
                    en: "Surface",
                    cn: "表面色",
                    is_h3: false,
                },
                TocItem {
                    en: "Form field",
                    cn: "表单字段",
                    is_h3: false,
                },
                TocItem {
                    en: "Separator",
                    cn: "分隔线",
                    is_h3: false,
                },
                TocItem {
                    en: "Other",
                    cn: "其他",
                    is_h3: false,
                },
                TocItem {
                    en: "Primitive",
                    cn: "基础色",
                    is_h3: false,
                },
                TocItem {
                    en: "How to Use Colors",
                    cn: "如何使用颜色",
                    is_h3: false,
                },
                TocItem {
                    en: "Default Theme",
                    cn: "默认主题",
                    is_h3: false,
                },
                TocItem {
                    en: "Customizing Colors",
                    cn: "自定义颜色",
                    is_h3: false,
                },
            ],
            blocks: &[
                DocBlock::Prose {
                    en: "HeroUI's color system is built around semantic intent, not visual abundance. Instead of exposing large raw palettes, the system defines a small, meaningful set of color roles that cover the majority of interface needs.",
                    cn: "HeroUI 的颜色体系围绕语义意图构建，而非堆砌视觉色板。系统不会暴露庞大的原始色表，而是定义一小套有意义的色彩角色，覆盖绝大多数界面需求。",
                },
                DocBlock::Prose {
                    en: "Most colors in the system are derived automatically from a limited number of base values. This allows HeroUI to maintain consistent contrast, hierarchy, and theming behavior while keeping the system easy to reason about and modify.",
                    cn: "系统中的多数颜色会由少量基础值自动派生。这样 HeroUI 能在保持对比度、层级与主题行为一致的同时，让整套体系易于理解与修改。",
                },
                DocBlock::Prose {
                    en: "Colors should communicate purpose and state first. Visual variation comes from scale, emphasis, and context.",
                    cn: "颜色应首先传达用途与状态；视觉变化来自尺度、强调与上下文。",
                },
                DocBlock::Prose {
                    en: "Want to create your own theme? Try the Theme Builder to visually customize colors, radius, fonts, and more - then export the CSS to use in your project.",
                    cn: "想要创建你自己的主题？ 试试 主题构建器，以可视化方式自定义颜色、圆角、字体等，然后导出 CSS 用于你的项目。",
                },
                DocBlock::H2 {
                    en: "Accent",
                    cn: "强调色",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "The accent color represents the primary brand or product identity. It is used to draw attention to key actions, highlights, and moments of emphasis.",
                    cn: "强调色代表品牌或产品的主识别色，用于吸引对关键操作、高亮与重点时刻的注意。",
                },
                DocBlock::Prose {
                    en: "Accent should be used intentionally and sparingly. Overuse reduces its impact and can harm visual hierarchy. In most cases, components derive multiple accent-related values (hover, subtle backgrounds, focus states) automatically from the base accent color.",
                    cn: "强调色应有意识地节制使用。滥用会削弱其冲击力，并破坏视觉层级。多数情况下，组件会从基础强调色自动派生悬停、柔和背景与聚焦等相关取值。",
                },
                DocBlock::Prose {
                    en: "<ColorSectionSideBySide",
                    cn: "<ColorSectionSideBySide",
                },
                DocBlock::Prose {
                    en: "name=\"Accent\"",
                    cn: "name=\"强调色\"",
                },
                DocBlock::Prose {
                    en: "baseVariable=\"--accent\"",
                    cn: "baseVariable=\"--accent\"",
                },
                DocBlock::Prose {
                    en: "baseTooltip={\"--accent: oklch(0.6204 0.195 253.83)\"}",
                    cn: "baseTooltip={\"--accent: oklch(0.6204 0.195 253.83)\"}",
                },
                DocBlock::Prose {
                    en: "hoverVariable=\"--accent\"",
                    cn: "hoverVariable=\"--accent\"",
                },
                DocBlock::Prose {
                    en: "hoverCssValue=\"color-mix(in oklab, var(--accent) 90%, var(--accent-foreground) 10%)\"",
                    cn: "hoverCssValue=\"color-mix(in oklab, var(--accent) 90%, var(--accent-foreground) 10%)\"",
                },
                DocBlock::Prose {
                    en: "hoverTooltip={\"--color-accent-hover:\\n  color-mix(\\n    in oklab,\\n    var(--accent) 90%,\\n    var(--accent-foreground) 10%\\n  )\"}",
                    cn: "hoverTooltip={\"--color-accent-hover:\\n  color-mix(\\n    in oklab,\\n    var(--accent) 90%,\\n    var(--accent-foreground) 10%\\n  )\"}",
                },
                DocBlock::Prose {
                    en: "foregroundVariable=\"--accent-foreground\"",
                    cn: "foregroundVariable=\"--accent-foreground\"",
                },
                DocBlock::Prose {
                    en: "foregroundTooltip={\"--accent-foreground: var(--snow)\"}",
                    cn: "foregroundTooltip={\"--accent-foreground: var(--snow)\"}",
                },
                DocBlock::Prose {
                    en: "soft={{",
                    cn: "soft={{",
                },
                DocBlock::Prose {
                    en: "baseVariable: \"--accent\",",
                    cn: "baseVariable: \"--accent\",",
                },
                DocBlock::Prose {
                    en: "baseCssValue: \"color-mix(in oklab, var(--accent) 15%, transparent)\",",
                    cn: "baseCssValue: \"color-mix(in oklab, var(--accent) 15%, transparent)\",",
                },
                DocBlock::Prose {
                    en: "baseTooltip: \"--color-accent-soft:\\n  color-mix(\\n    in oklab,\\n    var(--accent) 15%,\\n    transparent\\n  )\",",
                    cn: "baseTooltip: \"--color-accent-soft:\\n  color-mix(\\n    in oklab,\\n    var(--accent) 15%,\\n    transparent\\n  )\",",
                },
                DocBlock::Prose {
                    en: "hoverVariable: \"--accent\",",
                    cn: "hoverVariable: \"--accent\",",
                },
                DocBlock::Prose {
                    en: "hoverCssValue: \"color-mix(in oklab, var(--accent) 20%, transparent)\",",
                    cn: "hoverCssValue: \"color-mix(in oklab, var(--accent) 20%, transparent)\",",
                },
                DocBlock::Prose {
                    en: "hoverTooltip: \"--color-accent-soft-hover:\\n  color-mix(\\n    in oklab,\\n    var(--accent) 20%,\\n    transparent\\n  )\",",
                    cn: "hoverTooltip: \"--color-accent-soft-hover:\\n  color-mix(\\n    in oklab,\\n    var(--accent) 20%,\\n    transparent\\n  )\",",
                },
                DocBlock::Prose {
                    en: "foregroundVariable: \"--accent\",",
                    cn: "foregroundVariable: \"--accent\",",
                },
                DocBlock::Prose {
                    en: "foregroundCssValue: \"var(--accent)\",",
                    cn: "foregroundCssValue: \"var(--accent)\",",
                },
                DocBlock::Prose {
                    en: "foregroundTooltip: \"--color-accent-soft-foreground: var(--accent)\",",
                    cn: "foregroundTooltip: \"--color-accent-soft-foreground: var(--accent)\",",
                },
                DocBlock::Prose { en: "}}", cn: "}}" },
                DocBlock::Prose { en: "/>", cn: "/>" },
                DocBlock::H2 {
                    en: "Default (neutrals)",
                    cn: "默认（中性色）",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Default colors form the neutral backbone of the system. They are used for most non-emphasized UI elements.",
                    cn: "默认色构成系统的中性骨架，用于大多数非强调的界面元素。",
                },
                DocBlock::Prose {
                    en: "<ColorSectionSideBySide",
                    cn: "<ColorSectionSideBySide",
                },
                DocBlock::Prose {
                    en: "name=\"Default\"",
                    cn: "name=\"默认\"",
                },
                DocBlock::Prose {
                    en: "baseVariable=\"--default\"",
                    cn: "baseVariable=\"--default\"",
                },
                DocBlock::Prose {
                    en: "baseTooltip={\"--default: oklch(94% 0.001 286.375)\"}",
                    cn: "baseTooltip={\"--default: oklch(94% 0.001 286.375)\"}",
                },
                DocBlock::Prose {
                    en: "hoverVariable=\"--default\"",
                    cn: "hoverVariable=\"--default\"",
                },
                DocBlock::Prose {
                    en: "hoverCssValue=\"color-mix(in oklab, var(--default) 96%, var(--default-foreground) 4%)\"",
                    cn: "hoverCssValue=\"color-mix(in oklab, var(--default) 96%, var(--default-foreground) 4%)\"",
                },
                DocBlock::Prose {
                    en: "hoverTooltip={\"--color-default-hover:\\n  color-mix(\\n    in oklab,\\n    var(--default) 96%,\\n    var(--default-foreground) 4%\\n  )\"}",
                    cn: "hoverTooltip={\"--color-default-hover:\\n  color-mix(\\n    in oklab,\\n    var(--default) 96%,\\n    var(--default-foreground) 4%\\n  )\"}",
                },
                DocBlock::Prose {
                    en: "foregroundVariable=\"--default-foreground\"",
                    cn: "foregroundVariable=\"--default-foreground\"",
                },
                DocBlock::Prose {
                    en: "foregroundTooltip={\"--default-foreground: var(--eclipse)\"}",
                    cn: "foregroundTooltip={\"--default-foreground: var(--eclipse)\"}",
                },
                DocBlock::Prose { en: "/>", cn: "/>" },
                DocBlock::H2 {
                    en: "Success",
                    cn: "成功",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Success colors communicate positive outcomes, confirmations, and completed states. They are typically used in feedback components, status indicators, and validation states.",
                    cn: "成功色传达积极结果、确认与完成状态，常见于反馈组件、状态指示与校验通过等场景。",
                },
                DocBlock::Prose {
                    en: "<ColorSectionSideBySide",
                    cn: "<ColorSectionSideBySide",
                },
                DocBlock::Prose {
                    en: "name=\"Success\"",
                    cn: "name=\"成功\"",
                },
                DocBlock::Prose {
                    en: "baseVariable=\"--success\"",
                    cn: "baseVariable=\"--success\"",
                },
                DocBlock::Prose {
                    en: "baseTooltip={\"--success: oklch(0.7329 0.1935 150.81)\"}",
                    cn: "baseTooltip={\"--success: oklch(0.7329 0.1935 150.81)\"}",
                },
                DocBlock::Prose {
                    en: "hoverVariable=\"--success\"",
                    cn: "hoverVariable=\"--success\"",
                },
                DocBlock::Prose {
                    en: "hoverCssValue=\"color-mix(in oklab, var(--success) 90%, var(--success-foreground) 10%)\"",
                    cn: "hoverCssValue=\"color-mix(in oklab, var(--success) 90%, var(--success-foreground) 10%)\"",
                },
                DocBlock::Prose {
                    en: "hoverTooltip={\"--color-success-hover:\\n  color-mix(\\n    in oklab,\\n    var(--success) 90%,\\n    var(--success-foreground) 10%\\n  )\"}",
                    cn: "hoverTooltip={\"--color-success-hover:\\n  color-mix(\\n    in oklab,\\n    var(--success) 90%,\\n    var(--success-foreground) 10%\\n  )\"}",
                },
                DocBlock::Prose {
                    en: "foregroundVariable=\"--success-foreground\"",
                    cn: "foregroundVariable=\"--success-foreground\"",
                },
                DocBlock::Prose {
                    en: "foregroundTooltip={\"--success-foreground: var(--eclipse)\"}",
                    cn: "foregroundTooltip={\"--success-foreground: var(--eclipse)\"}",
                },
                DocBlock::Prose {
                    en: "soft={{",
                    cn: "soft={{",
                },
                DocBlock::Prose {
                    en: "baseVariable: \"--success\",",
                    cn: "baseVariable: \"--success\",",
                },
                DocBlock::Prose {
                    en: "baseCssValue: \"color-mix(in oklab, var(--success) 15%, transparent)\",",
                    cn: "baseCssValue: \"color-mix(in oklab, var(--success) 15%, transparent)\",",
                },
                DocBlock::Prose {
                    en: "baseTooltip: \"--color-success-soft:\\n  color-mix(\\n    in oklab,\\n    var(--success) 15%,\\n    transparent\\n  )\",",
                    cn: "baseTooltip: \"--color-success-soft:\\n  color-mix(\\n    in oklab,\\n    var(--success) 15%,\\n    transparent\\n  )\",",
                },
                DocBlock::Prose {
                    en: "hoverVariable: \"--success\",",
                    cn: "hoverVariable: \"--success\",",
                },
                DocBlock::Prose {
                    en: "hoverCssValue: \"color-mix(in oklab, var(--success) 20%, transparent)\",",
                    cn: "hoverCssValue: \"color-mix(in oklab, var(--success) 20%, transparent)\",",
                },
                DocBlock::Prose {
                    en: "hoverTooltip: \"--color-success-soft-hover:\\n  color-mix(\\n    in oklab,\\n    var(--success) 20%,\\n    transparent\\n  )\",",
                    cn: "hoverTooltip: \"--color-success-soft-hover:\\n  color-mix(\\n    in oklab,\\n    var(--success) 20%,\\n    transparent\\n  )\",",
                },
                DocBlock::Prose {
                    en: "foregroundVariable: \"--success\",",
                    cn: "foregroundVariable: \"--success\",",
                },
                DocBlock::Prose {
                    en: "foregroundCssValue: \"var(--success)\",",
                    cn: "foregroundCssValue: \"var(--success)\",",
                },
                DocBlock::Prose {
                    en: "foregroundTooltip: \"--color-success-soft-foreground: var(--success)\",",
                    cn: "foregroundTooltip: \"--color-success-soft-foreground: var(--success)\",",
                },
                DocBlock::Prose { en: "}}", cn: "}}" },
                DocBlock::Prose { en: "/>", cn: "/>" },
                DocBlock::H2 {
                    en: "Warning",
                    cn: "警告",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Warning colors indicate caution, risk, or actions that require attention but are not destructive. They are commonly used for alerts, messages, and transitional states where the user should pause or review information.",
                    cn: "警告色表示需谨慎、存在风险，或需要留意但非破坏性的操作，常用于提示、消息以及用户应暂停或复核信息的过渡状态。",
                },
                DocBlock::Prose {
                    en: "<ColorSectionSideBySide",
                    cn: "<ColorSectionSideBySide",
                },
                DocBlock::Prose {
                    en: "name=\"Warning\"",
                    cn: "name=\"警告\"",
                },
                DocBlock::Prose {
                    en: "baseVariable=\"--warning\"",
                    cn: "baseVariable=\"--warning\"",
                },
                DocBlock::Prose {
                    en: "baseTooltip={\"--warning: oklch(0.7819 0.1585 72.33)\"}",
                    cn: "baseTooltip={\"--warning: oklch(0.7819 0.1585 72.33)\"}",
                },
                DocBlock::Prose {
                    en: "hoverVariable=\"--warning\"",
                    cn: "hoverVariable=\"--warning\"",
                },
                DocBlock::Prose {
                    en: "hoverCssValue=\"color-mix(in oklab, var(--warning) 90%, var(--warning-foreground) 10%)\"",
                    cn: "hoverCssValue=\"color-mix(in oklab, var(--warning) 90%, var(--warning-foreground) 10%)\"",
                },
                DocBlock::Prose {
                    en: "hoverTooltip={\"--color-warning-hover:\\n  color-mix(\\n    in oklab,\\n    var(--warning) 90%,\\n    var(--warning-foreground) 10%\\n  )\"}",
                    cn: "hoverTooltip={\"--color-warning-hover:\\n  color-mix(\\n    in oklab,\\n    var(--warning) 90%,\\n    var(--warning-foreground) 10%\\n  )\"}",
                },
                DocBlock::Prose {
                    en: "foregroundVariable=\"--warning-foreground\"",
                    cn: "foregroundVariable=\"--warning-foreground\"",
                },
                DocBlock::Prose {
                    en: "foregroundTooltip={\"--warning-foreground: var(--eclipse)\"}",
                    cn: "foregroundTooltip={\"--warning-foreground: var(--eclipse)\"}",
                },
                DocBlock::Prose {
                    en: "soft={{",
                    cn: "soft={{",
                },
                DocBlock::Prose {
                    en: "baseVariable: \"--warning\",",
                    cn: "baseVariable: \"--warning\",",
                },
                DocBlock::Prose {
                    en: "baseCssValue: \"color-mix(in oklab, var(--warning) 15%, transparent)\",",
                    cn: "baseCssValue: \"color-mix(in oklab, var(--warning) 15%, transparent)\",",
                },
                DocBlock::Prose {
                    en: "baseTooltip: \"--color-warning-soft:\\n  color-mix(\\n    in oklab,\\n    var(--warning) 15%,\\n    transparent\\n  )\",",
                    cn: "baseTooltip: \"--color-warning-soft:\\n  color-mix(\\n    in oklab,\\n    var(--warning) 15%,\\n    transparent\\n  )\",",
                },
                DocBlock::Prose {
                    en: "hoverVariable: \"--warning\",",
                    cn: "hoverVariable: \"--warning\",",
                },
                DocBlock::Prose {
                    en: "hoverCssValue: \"color-mix(in oklab, var(--warning) 20%, transparent)\",",
                    cn: "hoverCssValue: \"color-mix(in oklab, var(--warning) 20%, transparent)\",",
                },
                DocBlock::Prose {
                    en: "hoverTooltip: \"--color-warning-soft-hover:\\n  color-mix(\\n    in oklab,\\n    var(--warning) 20%,\\n    transparent\\n  )\",",
                    cn: "hoverTooltip: \"--color-warning-soft-hover:\\n  color-mix(\\n    in oklab,\\n    var(--warning) 20%,\\n    transparent\\n  )\",",
                },
                DocBlock::Prose {
                    en: "foregroundVariable: \"--warning\",",
                    cn: "foregroundVariable: \"--warning\",",
                },
                DocBlock::Prose {
                    en: "foregroundCssValue: \"var(--warning)\",",
                    cn: "foregroundCssValue: \"var(--warning)\",",
                },
                DocBlock::Prose {
                    en: "foregroundTooltip: \"--color-warning-soft-foreground: var(--warning)\",",
                    cn: "foregroundTooltip: \"--color-warning-soft-foreground: var(--warning)\",",
                },
                DocBlock::Prose { en: "}}", cn: "}}" },
                DocBlock::Prose { en: "/>", cn: "/>" },
                DocBlock::H2 {
                    en: "Danger",
                    cn: "危险",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Danger colors represent destructive, irreversible, or critical actions and states. They should be immediately recognizable and used consistently for errors, destructive buttons, and critical alerts.",
                    cn: "危险色表示破坏性、不可逆或关键的操作与状态，应一眼可辨，并稳定用于错误、危险按钮与严重告警。",
                },
                DocBlock::Prose {
                    en: "<ColorSectionSideBySide",
                    cn: "<ColorSectionSideBySide",
                },
                DocBlock::Prose {
                    en: "name=\"Danger\"",
                    cn: "name=\"危险\"",
                },
                DocBlock::Prose {
                    en: "baseVariable=\"--danger\"",
                    cn: "baseVariable=\"--danger\"",
                },
                DocBlock::Prose {
                    en: "baseTooltip={\"--danger: oklch(0.6532 0.2328 25.74)\"}",
                    cn: "baseTooltip={\"--danger: oklch(0.6532 0.2328 25.74)\"}",
                },
                DocBlock::Prose {
                    en: "hoverVariable=\"--danger\"",
                    cn: "hoverVariable=\"--danger\"",
                },
                DocBlock::Prose {
                    en: "hoverCssValue=\"color-mix(in oklab, var(--danger) 90%, var(--danger-foreground) 10%)\"",
                    cn: "hoverCssValue=\"color-mix(in oklab, var(--danger) 90%, var(--danger-foreground) 10%)\"",
                },
                DocBlock::Prose {
                    en: "hoverTooltip={\"--color-danger-hover:\\n  color-mix(\\n    in oklab,\\n    var(--danger) 90%,\\n    var(--danger-foreground) 10%\\n  )\"}",
                    cn: "hoverTooltip={\"--color-danger-hover:\\n  color-mix(\\n    in oklab,\\n    var(--danger) 90%,\\n    var(--danger-foreground) 10%\\n  )\"}",
                },
                DocBlock::Prose {
                    en: "foregroundVariable=\"--danger-foreground\"",
                    cn: "foregroundVariable=\"--danger-foreground\"",
                },
                DocBlock::Prose {
                    en: "foregroundTooltip={\"--danger-foreground: var(--snow)\"}",
                    cn: "foregroundTooltip={\"--danger-foreground: var(--snow)\"}",
                },
                DocBlock::Prose {
                    en: "soft={{",
                    cn: "soft={{",
                },
                DocBlock::Prose {
                    en: "baseVariable: \"--danger\",",
                    cn: "baseVariable: \"--danger\",",
                },
                DocBlock::Prose {
                    en: "baseCssValue: \"color-mix(in oklab, var(--danger) 15%, transparent)\",",
                    cn: "baseCssValue: \"color-mix(in oklab, var(--danger) 15%, transparent)\",",
                },
                DocBlock::Prose {
                    en: "baseTooltip: \"--color-danger-soft:\\n  color-mix(\\n    in oklab,\\n    var(--danger) 15%,\\n    transparent\\n  )\",",
                    cn: "baseTooltip: \"--color-danger-soft:\\n  color-mix(\\n    in oklab,\\n    var(--danger) 15%,\\n    transparent\\n  )\",",
                },
                DocBlock::Prose {
                    en: "hoverVariable: \"--danger\",",
                    cn: "hoverVariable: \"--danger\",",
                },
                DocBlock::Prose {
                    en: "hoverCssValue: \"color-mix(in oklab, var(--danger) 20%, transparent)\",",
                    cn: "hoverCssValue: \"color-mix(in oklab, var(--danger) 20%, transparent)\",",
                },
                DocBlock::Prose {
                    en: "hoverTooltip: \"--color-danger-soft-hover:\\n  color-mix(\\n    in oklab,\\n    var(--danger) 20%,\\n    transparent\\n  )\",",
                    cn: "hoverTooltip: \"--color-danger-soft-hover:\\n  color-mix(\\n    in oklab,\\n    var(--danger) 20%,\\n    transparent\\n  )\",",
                },
                DocBlock::Prose {
                    en: "foregroundVariable: \"--danger\",",
                    cn: "foregroundVariable: \"--danger\",",
                },
                DocBlock::Prose {
                    en: "foregroundCssValue: \"var(--danger)\",",
                    cn: "foregroundCssValue: \"var(--danger)\",",
                },
                DocBlock::Prose {
                    en: "foregroundTooltip: \"--color-danger-soft-foreground: var(--danger)\",",
                    cn: "foregroundTooltip: \"--color-danger-soft-foreground: var(--danger)\",",
                },
                DocBlock::Prose { en: "}}", cn: "}}" },
                DocBlock::Prose { en: "/>", cn: "/>" },
                DocBlock::H2 {
                    en: "Foreground",
                    cn: "前景色",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Foreground colors are used for primary content such as text and icons. These colors are optimized for readability and accessibility and adapt automatically to background and surface contexts. Foreground colors should never be hard-coded at the component level.",
                    cn: "前景色用于正文级内容，如文字与图标。这些颜色针对可读性与无障碍优化，并会随背景与表面上下文自动适配。请勿在组件内硬编码前景色。",
                },
                DocBlock::Prose {
                    en: "<ColorSectionStacked",
                    cn: "<ColorSectionStacked",
                },
                DocBlock::Prose {
                    en: "lightColors={[",
                    cn: "lightColors={[",
                },
                DocBlock::Prose {
                    en: "{ label: \"Foreground\", variable: \"--foreground\", tooltip: \"--foreground: var(--eclipse)\" },",
                    cn: "{ label: \"前景\", variable: \"--foreground\", tooltip: \"--foreground: var(--eclipse)\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Muted\", variable: \"--muted\", tooltip: \"--muted: oklch(0.5517 0.0138 285.94)\" },",
                    cn: "{ label: \"弱化\", variable: \"--muted\", tooltip: \"--muted: oklch(0.5517 0.0138 285.94)\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Segment\", variable: \"--segment\", tooltip: \"--segment: var(--white)\" },",
                    cn: "{ label: \"分段\", variable: \"--segment\", tooltip: \"--segment: var(--white)\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Overlay\", variable: \"--overlay\", tooltip: \"--overlay: var(--white)\" },",
                    cn: "{ label: \"遮罩\", variable: \"--overlay\", tooltip: \"--overlay: var(--white)\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Link\", variable: \"--link\", tooltip: \"--link: var(--foreground)\" },",
                    cn: "{ label: \"链接\", variable: \"--link\", tooltip: \"--link: var(--foreground)\" },",
                },
                DocBlock::Prose { en: "]}", cn: "]}" },
                DocBlock::Prose {
                    en: "darkColors={[",
                    cn: "darkColors={[",
                },
                DocBlock::Prose {
                    en: "{ label: \"Foreground\", variable: \"--foreground\", border: true, tooltip: \"--foreground: var(--snow)\" },",
                    cn: "{ label: \"前景\", variable: \"--foreground\", border: true, tooltip: \"--foreground: var(--snow)\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Muted\", variable: \"--muted\", border: true, tooltip: \"--muted: oklch(70.5% 0.015 286.067)\" },",
                    cn: "{ label: \"弱化\", variable: \"--muted\", border: true, tooltip: \"--muted: oklch(70.5% 0.015 286.067)\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Segment\", variable: \"--segment\", border: true, tooltip: \"--segment: oklch(0.3964 0.01 285.93)\" },",
                    cn: "{ label: \"分段\", variable: \"--segment\", border: true, tooltip: \"--segment: oklch(0.3964 0.01 285.93)\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Overlay\", variable: \"--overlay\", border: true, tooltip: \"--overlay: oklch(0.2103 0.0059 285.89)\" },",
                    cn: "{ label: \"遮罩\", variable: \"--overlay\", border: true, tooltip: \"--overlay: oklch(0.2103 0.0059 285.89)\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Link\", variable: \"--link\", border: true, tooltip: \"--link: var(--foreground)\" },",
                    cn: "{ label: \"链接\", variable: \"--link\", border: true, tooltip: \"--link: var(--foreground)\" },",
                },
                DocBlock::Prose { en: "]}", cn: "]}" },
                DocBlock::Prose { en: "/>", cn: "/>" },
                DocBlock::H2 {
                    en: "Background",
                    cn: "背景色",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Background colors define the base canvas of the interface. They establish overall contrast and mood while staying visually quiet.",
                    cn: "背景色定义界面的基底画布，在保持视觉克制的前提下建立整体对比与氛围。",
                },
                DocBlock::Prose {
                    en: "<ColorSectionStacked",
                    cn: "<ColorSectionStacked",
                },
                DocBlock::Prose {
                    en: "lightColors={[",
                    cn: "lightColors={[",
                },
                DocBlock::Prose {
                    en: "{ label: \"Background\", variable: \"--background\", border: true, tooltip: \"--background: oklch(0.9702 0 0)\" },",
                    cn: "{ label: \"背景\", variable: \"--background\", border: true, tooltip: \"--background: oklch(0.9702 0 0)\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Secondary\", variable: \"--background\", cssValue: \"color-mix(in oklab, var(--background) 96%, var(--foreground) 4%)\", border: true, tooltip: \"--color-background-secondary:\\n  color-mix(\\n    in oklab,\\n    var(--background) 96%,\\n    var(--foreground) 4%\\n  )\" },",
                    cn: "{ label: \"次级\", variable: \"--background\", cssValue: \"color-mix(in oklab, var(--background) 96%, var(--foreground) 4%)\", border: true, tooltip: \"--color-background-secondary:\\n  color-mix(\\n    in oklab,\\n    var(--background) 96%,\\n    var(--foreground) 4%\\n  )\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Tertiary\", variable: \"--background\", cssValue: \"color-mix(in oklab, var(--background) 92%, var(--foreground) 8%)\", border: true, tooltip: \"--color-background-tertiary:\\n  color-mix(\\n    in oklab,\\n    var(--background) 92%,\\n    var(--foreground) 8%\\n  )\" },",
                    cn: "{ label: \"第三级\", variable: \"--background\", cssValue: \"color-mix(in oklab, var(--background) 92%, var(--foreground) 8%)\", border: true, tooltip: \"--color-background-tertiary:\\n  color-mix(\\n    in oklab,\\n    var(--background) 92%,\\n    var(--foreground) 8%\\n  )\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Inverse\", variable: \"--foreground\", tooltip: \"--color-background-inverse: var(--foreground)\" },",
                    cn: "{ label: \"反色\", variable: \"--foreground\", tooltip: \"--color-background-inverse: var(--foreground)\" },",
                },
                DocBlock::Prose { en: "]}", cn: "]}" },
                DocBlock::Prose {
                    en: "darkColors={[",
                    cn: "darkColors={[",
                },
                DocBlock::Prose {
                    en: "{ label: \"Background\", variable: \"--background\", border: true, tooltip: \"--background: oklch(12% 0.005 285.823)\" },",
                    cn: "{ label: \"背景\", variable: \"--background\", border: true, tooltip: \"--background: oklch(12% 0.005 285.823)\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Secondary\", variable: \"--background\", cssValue: \"color-mix(in oklab, var(--background) 96%, var(--foreground) 4%)\", border: true, tooltip: \"--color-background-secondary:\\n  color-mix(\\n    in oklab,\\n    var(--background) 96%,\\n    var(--foreground) 4%\\n  )\" },",
                    cn: "{ label: \"次级\", variable: \"--background\", cssValue: \"color-mix(in oklab, var(--background) 96%, var(--foreground) 4%)\", border: true, tooltip: \"--color-background-secondary:\\n  color-mix(\\n    in oklab,\\n    var(--background) 96%,\\n    var(--foreground) 4%\\n  )\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Tertiary\", variable: \"--background\", cssValue: \"color-mix(in oklab, var(--background) 92%, var(--foreground) 8%)\", border: true, tooltip: \"--color-background-tertiary:\\n  color-mix(\\n    in oklab,\\n    var(--background) 92%,\\n    var(--foreground) 8%\\n  )\" },",
                    cn: "{ label: \"第三级\", variable: \"--background\", cssValue: \"color-mix(in oklab, var(--background) 92%, var(--foreground) 8%)\", border: true, tooltip: \"--color-background-tertiary:\\n  color-mix(\\n    in oklab,\\n    var(--background) 92%,\\n    var(--foreground) 8%\\n  )\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Inverse\", variable: \"--foreground\", border: true, tooltip: \"--color-background-inverse: var(--foreground)\" },",
                    cn: "{ label: \"反色\", variable: \"--foreground\", border: true, tooltip: \"--color-background-inverse: var(--foreground)\" },",
                },
                DocBlock::Prose { en: "]}", cn: "]}" },
                DocBlock::Prose { en: "/>", cn: "/>" },
                DocBlock::H2 {
                    en: "Surface",
                    cn: "表面色",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Surface colors sit on top of backgrounds and are used for containers such as cards, panels, modals, and dropdown. Surfaces help create visual separation and hierarchy through elevation, contrast, and layering rather than strong color shifts.",
                    cn: "表面色叠在背景之上，用于卡片、面板、模态与下拉等容器。表面通过抬升、对比与分层形成区隔与层级，而非依赖强烈的色相跳跃。",
                },
                DocBlock::Prose {
                    en: "<ColorSectionStacked",
                    cn: "<ColorSectionStacked",
                },
                DocBlock::Prose {
                    en: "lightColors={[",
                    cn: "lightColors={[",
                },
                DocBlock::Prose {
                    en: "{ label: \"Surface\", variable: \"--surface\", border: true, tooltip: \"--surface: var(--white)\" },",
                    cn: "{ label: \"表面\", variable: \"--surface\", border: true, tooltip: \"--surface: var(--white)\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Secondary\", variable: \"--surface-secondary\", border: true, tooltip: \"--surface-secondary: oklch(0.9524 0.0013 286.37)\" },",
                    cn: "{ label: \"次级\", variable: \"--surface-secondary\", border: true, tooltip: \"--surface-secondary: oklch(0.9524 0.0013 286.37)\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Tertiary\", variable: \"--surface-tertiary\", border: true, tooltip: \"--surface-tertiary: oklch(0.9373 0.0013 286.37)\" },",
                    cn: "{ label: \"第三级\", variable: \"--surface-tertiary\", border: true, tooltip: \"--surface-tertiary: oklch(0.9373 0.0013 286.37)\" },",
                },
                DocBlock::Prose { en: "]}", cn: "]}" },
                DocBlock::Prose {
                    en: "darkColors={[",
                    cn: "darkColors={[",
                },
                DocBlock::Prose {
                    en: "{ label: \"Surface\", variable: \"--surface\", border: true, tooltip: \"--surface: oklch(0.2103 0.0059 285.89)\" },",
                    cn: "{ label: \"表面\", variable: \"--surface\", border: true, tooltip: \"--surface: oklch(0.2103 0.0059 285.89)\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Secondary\", variable: \"--surface-secondary\", border: true, tooltip: \"--surface-secondary: oklch(0.257 0.0037 286.14)\" },",
                    cn: "{ label: \"次级\", variable: \"--surface-secondary\", border: true, tooltip: \"--surface-secondary: oklch(0.257 0.0037 286.14)\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Tertiary\", variable: \"--surface-tertiary\", border: true, tooltip: \"--surface-tertiary: oklch(0.2721 0.0024 247.91)\" },",
                    cn: "{ label: \"第三级\", variable: \"--surface-tertiary\", border: true, tooltip: \"--surface-tertiary: oklch(0.2721 0.0024 247.91)\" },",
                },
                DocBlock::Prose { en: "]}", cn: "]}" },
                DocBlock::Prose { en: "/>", cn: "/>" },
                DocBlock::H2 {
                    en: "Form field",
                    cn: "表单字段",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Form field colors are specialized tokens used for inputs, controls, and interactive fields. They account for multiple states such as default, focus, and hover. Isolating them ensures form elements have a distinct visual language from buttons and the rest of the UI.",
                    cn: "表单字段色是面向输入、控件与可交互字段的专用令牌，覆盖默认、聚焦与悬停等多种状态。将其独立出来，可让表单元素在视觉上与按钮及界面其余部分保持清晰区分。",
                },
                DocBlock::Prose {
                    en: "<ColorSectionFormField",
                    cn: "<ColorSectionFormField",
                },
                DocBlock::Prose {
                    en: "colors={{",
                    cn: "colors={{",
                },
                DocBlock::Prose {
                    en: "bg: \"--field-background\",",
                    cn: "bg: \"--field-background\",",
                },
                DocBlock::Prose {
                    en: "bgTooltip: \"--field-background: var(--white)\",",
                    cn: "bgTooltip: \"--field-background: var(--white)\",",
                },
                DocBlock::Prose {
                    en: "bgHover: \"color-mix(in oklab, var(--field-background) 90%, var(--field-foreground) 10%)\",",
                    cn: "bgHover: \"color-mix(in oklab, var(--field-background) 90%, var(--field-foreground) 10%)\",",
                },
                DocBlock::Prose {
                    en: "bgHoverTooltip: \"--color-field-hover:\\n  color-mix(\\n    in oklab,\\n    var(--field-background, var(--default)) 90%,\\n    var(--field-foreground, var(--foreground)) 2%\\n  )\",",
                    cn: "bgHoverTooltip: \"--color-field-hover:\\n  color-mix(\\n    in oklab,\\n    var(--field-background, var(--default)) 90%,\\n    var(--field-foreground, var(--foreground)) 2%\\n  )\",",
                },
                DocBlock::Prose {
                    en: "bgFocusTooltip: \"--color-field-focus:\\n  var(--field-background, var(--default))\",",
                    cn: "bgFocusTooltip: \"--color-field-focus:\\n  var(--field-background, var(--default))\",",
                },
                DocBlock::Prose {
                    en: "placeholder: \"--field-placeholder\",",
                    cn: "placeholder: \"--field-placeholder\",",
                },
                DocBlock::Prose {
                    en: "placeholderTooltip: \"--field-placeholder: var(--muted)\",",
                    cn: "placeholderTooltip: \"--field-placeholder: var(--muted)\",",
                },
                DocBlock::Prose {
                    en: "foreground: \"--field-foreground\",",
                    cn: "foreground: \"--field-foreground\",",
                },
                DocBlock::Prose {
                    en: "foregroundTooltip: \"--field-foreground: oklch(0.2103 0.0059 285.89)\",",
                    cn: "foregroundTooltip: \"--field-foreground: oklch(0.2103 0.0059 285.89)\",",
                },
                DocBlock::Prose { en: "}}", cn: "}}" },
                DocBlock::Prose { en: "/>", cn: "/>" },
                DocBlock::H2 {
                    en: "Separator",
                    cn: "分隔线",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Separator colors are used for dividers, outlines, and subtle boundaries. They exist to structure content and guide the eye without adding noise. Separator colors should remain low contrast and unobtrusive.",
                    cn: "分隔线色用于分割线、描边与轻量边界，用来组织内容、引导视线而不增加噪点。分隔线色应保持低对比、不抢眼。",
                },
                DocBlock::Prose {
                    en: "<ColorSectionStacked",
                    cn: "<ColorSectionStacked",
                },
                DocBlock::Prose {
                    en: "lightColors={[",
                    cn: "lightColors={[",
                },
                DocBlock::Prose {
                    en: "{ label: \"Separator\", variable: \"--separator\", border: true, tooltip: \"--separator: oklch(92% 0.004 286.32)\" },",
                    cn: "{ label: \"分隔线\", variable: \"--separator\", border: true, tooltip: \"--separator: oklch(92% 0.004 286.32)\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Secondary\", variable: \"--surface\", cssValue: \"color-mix(in oklab, var(--surface) 85%, var(--surface-foreground) 15%)\", border: true, tooltip: \"--color-separator-secondary:\\n  color-mix(\\n    in oklab,\\n    var(--surface) 85%,\\n    var(--surface-foreground) 15%\\n  )\" },",
                    cn: "{ label: \"次级\", variable: \"--surface\", cssValue: \"color-mix(in oklab, var(--surface) 85%, var(--surface-foreground) 15%)\", border: true, tooltip: \"--color-separator-secondary:\\n  color-mix(\\n    in oklab,\\n    var(--surface) 85%,\\n    var(--surface-foreground) 15%\\n  )\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Tertiary\", variable: \"--surface\", cssValue: \"color-mix(in oklab, var(--surface) 81%, var(--surface-foreground) 19%)\", border: true, tooltip: \"--color-separator-tertiary:\\n  color-mix(\\n    in oklab,\\n    var(--surface) 81%,\\n    var(--surface-foreground) 19%\\n  )\" },",
                    cn: "{ label: \"第三级\", variable: \"--surface\", cssValue: \"color-mix(in oklab, var(--surface) 81%, var(--surface-foreground) 19%)\", border: true, tooltip: \"--color-separator-tertiary:\\n  color-mix(\\n    in oklab,\\n    var(--surface) 81%,\\n    var(--surface-foreground) 19%\\n  )\" },",
                },
                DocBlock::Prose { en: "]}", cn: "]}" },
                DocBlock::Prose {
                    en: "darkColors={[",
                    cn: "darkColors={[",
                },
                DocBlock::Prose {
                    en: "{ label: \"Separator\", variable: \"--separator\", border: true, tooltip: \"--separator: oklch(25% 0.006 286.033)\" },",
                    cn: "{ label: \"分隔线\", variable: \"--separator\", border: true, tooltip: \"--separator: oklch(25% 0.006 286.033)\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Secondary\", variable: \"--surface\", cssValue: \"color-mix(in oklab, var(--surface) 85%, var(--surface-foreground) 15%)\", border: true, tooltip: \"--color-separator-secondary:\\n  color-mix(\\n    in oklab,\\n    var(--surface) 85%,\\n    var(--surface-foreground) 15%\\n  )\" },",
                    cn: "{ label: \"次级\", variable: \"--surface\", cssValue: \"color-mix(in oklab, var(--surface) 85%, var(--surface-foreground) 15%)\", border: true, tooltip: \"--color-separator-secondary:\\n  color-mix(\\n    in oklab,\\n    var(--surface) 85%,\\n    var(--surface-foreground) 15%\\n  )\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Tertiary\", variable: \"--surface\", cssValue: \"color-mix(in oklab, var(--surface) 81%, var(--surface-foreground) 19%)\", border: true, tooltip: \"--color-separator-tertiary:\\n  color-mix(\\n    in oklab,\\n    var(--surface) 81%,\\n    var(--surface-foreground) 19%\\n  )\" },",
                    cn: "{ label: \"第三级\", variable: \"--surface\", cssValue: \"color-mix(in oklab, var(--surface) 81%, var(--surface-foreground) 19%)\", border: true, tooltip: \"--color-separator-tertiary:\\n  color-mix(\\n    in oklab,\\n    var(--surface) 81%,\\n    var(--surface-foreground) 19%\\n  )\" },",
                },
                DocBlock::Prose { en: "]}", cn: "]}" },
                DocBlock::Prose { en: "/>", cn: "/>" },
                DocBlock::H2 {
                    en: "Other",
                    cn: "其他",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Other colors serve specific utility roles across the interface. They exist to structure content and guide the eye without adding noise.",
                    cn: "其他颜色在界面中承担特定工具性角色，用于组织内容、引导视线而不增加噪点。",
                },
                DocBlock::Prose {
                    en: "<ColorSectionStacked",
                    cn: "<ColorSectionStacked",
                },
                DocBlock::Prose {
                    en: "lightColors={[",
                    cn: "lightColors={[",
                },
                DocBlock::Prose {
                    en: "{ label: \"Border\", variable: \"--border\", tooltip: \"--border: oklch(90% 0.004 286.32)\" },",
                    cn: "{ label: \"边框\", variable: \"--border\", tooltip: \"--border: oklch(90% 0.004 286.32)\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Backdrop\", variable: \"--backdrop\", tooltip: \"--backdrop: rgba(0, 0, 0, 0.5)\" },",
                    cn: "{ label: \"背衬\", variable: \"--backdrop\", tooltip: \"--backdrop: rgba(0, 0, 0, 0.5)\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Overlay\", variable: \"--overlay\", border: true, tooltip: \"--overlay: var(--white)\" },",
                    cn: "{ label: \"遮罩\", variable: \"--overlay\", border: true, tooltip: \"--overlay: var(--white)\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Segment\", variable: \"--segment\", border: true, tooltip: \"--segment: var(--white)\" },",
                    cn: "{ label: \"分段\", variable: \"--segment\", border: true, tooltip: \"--segment: var(--white)\" },",
                },
                DocBlock::Prose { en: "]}", cn: "]}" },
                DocBlock::Prose {
                    en: "darkColors={[",
                    cn: "darkColors={[",
                },
                DocBlock::Prose {
                    en: "{ label: \"Border\", variable: \"--border\", tooltip: \"--border: oklch(28% 0.006 286.033)\" },",
                    cn: "{ label: \"边框\", variable: \"--border\", tooltip: \"--border: oklch(28% 0.006 286.033)\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Backdrop\", variable: \"--backdrop\", tooltip: \"--backdrop: rgba(0, 0, 0, 0.6)\" },",
                    cn: "{ label: \"背衬\", variable: \"--backdrop\", tooltip: \"--backdrop: rgba(0, 0, 0, 0.6)\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Overlay\", variable: \"--overlay\", border: true, tooltip: \"--overlay: oklch(0.2103 0.0059 285.89)\" },",
                    cn: "{ label: \"遮罩\", variable: \"--overlay\", border: true, tooltip: \"--overlay: oklch(0.2103 0.0059 285.89)\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Segment\", variable: \"--segment\", border: true, tooltip: \"--segment: oklch(0.3964 0.01 285.93)\" },",
                    cn: "{ label: \"分段\", variable: \"--segment\", border: true, tooltip: \"--segment: oklch(0.3964 0.01 285.93)\" },",
                },
                DocBlock::Prose { en: "]}", cn: "]}" },
                DocBlock::Prose { en: "/>", cn: "/>" },
                DocBlock::H2 {
                    en: "Primitive",
                    cn: "基础色",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Primitive colors are mode agnostic values used as foundations for semantic color tokens. They do not change between light and dark themes.",
                    cn: "基础色是与模式无关的底层取值，作为语义色令牌的根基，在明暗主题之间不会改变。",
                },
                DocBlock::Prose {
                    en: "<ColorSectionPrimitive",
                    cn: "<ColorSectionPrimitive",
                },
                DocBlock::Prose {
                    en: "colors={[",
                    cn: "colors={[",
                },
                DocBlock::Prose {
                    en: "{ label: \"White\", variable: \"--white\", border: true, tooltip: \"--white: oklch(100% 0 0)\" },",
                    cn: "{ label: \"白\", variable: \"--white\", border: true, tooltip: \"--white: oklch(100% 0 0)\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Black\", variable: \"--black\", tooltip: \"--black: oklch(0% 0 0)\" },",
                    cn: "{ label: \"黑\", variable: \"--black\", tooltip: \"--black: oklch(0% 0 0)\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Snow\", variable: \"--snow\", border: true, tooltip: \"--snow: oklch(0.9911 0 0)\" },",
                    cn: "{ label: \"雪白\", variable: \"--snow\", border: true, tooltip: \"--snow: oklch(0.9911 0 0)\" },",
                },
                DocBlock::Prose {
                    en: "{ label: \"Eclipse\", variable: \"--eclipse\", tooltip: \"--eclipse: oklch(0.2103 0.0059 285.89)\" },",
                    cn: "{ label: \"月蚀\", variable: \"--eclipse\", tooltip: \"--eclipse: oklch(0.2103 0.0059 285.89)\" },",
                },
                DocBlock::Prose { en: "]}", cn: "]}" },
                DocBlock::Prose { en: "/>", cn: "/>" },
                DocBlock::H2 {
                    en: "How to Use Colors",
                    cn: "如何使用颜色",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "In your components:",
                    cn: "在组件中：",
                },
                DocBlock::Code {
                    lang: "jsx",
                    code: "<div className=\"bg-background text-foreground\">\n  <button className=\"bg-accent text-accent-foreground hover:bg-accent-hover\">\n    Click me\n  </button>\n</div>",
                },
                DocBlock::Prose {
                    en: "In CSS files:",
                    cn: "在 CSS 文件中：",
                },
                DocBlock::Code {
                    lang: "css",
                    code: "/* Direct CSS variables */\n.my-component {\n  background: var(--accent);\n  color: var(--accent-foreground);\n  border: 1px solid var(--border);\n}\n\n/* With @apply and @layer */\n@layer components {\n  .button {\n    @apply bg-accent text-accent-foreground;\n\n    &:hover,\n    &[data-hovered=\"true\"] {\n      @apply bg-accent-hover;\n    }\n\n    &:active,\n    &[data-pressed=\"true\"] {\n      @apply bg-accent-hover;\n      transform: scale(0.97);\n    }\n  }\n}",
                },
                DocBlock::H2 {
                    en: "Default Theme",
                    cn: "默认主题",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "The complete theme definition can be found in (variables.css). This theme automatically switches between light and dark modes based on the `class=\"dark\"` or `data-theme=\"dark\"` attributes.",
                    cn: "完整主题定义见仓库中的 variables.css。该主题会根据 `class=\"dark\"` 或 `data-theme=\"dark\"` 属性在明暗模式间自动切换。",
                },
                DocBlock::Prose {
                    en: "<CollapsibleCode lang=\"css\" code={`  @layer base {",
                    cn: "<CollapsibleCode lang=\"css\" code={`  @layer base {",
                },
                DocBlock::Prose {
                    en: "/* HeroUI Default Theme */",
                    cn: "/* HeroUI 默认主题 */",
                },
                DocBlock::Prose {
                    en: ":root {",
                    cn: ":root {",
                },
                DocBlock::Prose {
                    en: "color-scheme: light;",
                    cn: "color-scheme: light;",
                },
                DocBlock::Prose {
                    en: "/* == Common Variables == */",
                    cn: "/* == 通用变量 == */",
                },
                DocBlock::Prose {
                    en: "/* Primitive Colors (Do not change between light and dark) */",
                    cn: "/* 基础色（在明暗模式下勿改动） */",
                },
                DocBlock::Prose {
                    en: "--white: oklch(100% 0 0);",
                    cn: "--white: oklch(100% 0 0);",
                },
                DocBlock::Prose {
                    en: "--black: oklch(0% 0 0);",
                    cn: "--black: oklch(0% 0 0);",
                },
                DocBlock::Prose {
                    en: "--snow: oklch(0.9911 0 0);",
                    cn: "--snow: oklch(0.9911 0 0);",
                },
                DocBlock::Prose {
                    en: "--eclipse: oklch(0.2103 0.0059 285.89);",
                    cn: "--eclipse: oklch(0.2103 0.0059 285.89);",
                },
                DocBlock::Prose {
                    en: "/* Spacing scale */",
                    cn: "/* 间距刻度 */",
                },
                DocBlock::Prose {
                    en: "--spacing: 0.25rem;",
                    cn: "--spacing: 0.25rem;",
                },
                DocBlock::Prose {
                    en: "/* Border */",
                    cn: "/* 边框 */",
                },
                DocBlock::Prose {
                    en: "--border-width: 1px;",
                    cn: "--border-width: 1px;",
                },
                DocBlock::Prose {
                    en: "--field-border-width: 0px;",
                    cn: "--field-border-width: 0px;",
                },
                DocBlock::Prose {
                    en: "--disabled-opacity: 0.5;",
                    cn: "--disabled-opacity: 0.5;",
                },
                DocBlock::Prose {
                    en: "/* Ring offset - Used for focus ring */",
                    cn: "/* 聚焦环偏移，用于聚焦环 */",
                },
                DocBlock::Prose {
                    en: "--ring-offset-width: 2px;",
                    cn: "--ring-offset-width: 2px;",
                },
                DocBlock::Prose {
                    en: "/* Cursor */",
                    cn: "/* 光标 */",
                },
                DocBlock::Prose {
                    en: "--cursor-interactive: pointer;",
                    cn: "--cursor-interactive: pointer;",
                },
                DocBlock::Prose {
                    en: "--cursor-disabled: not-allowed;",
                    cn: "--cursor-disabled: not-allowed;",
                },
                DocBlock::Prose {
                    en: "/* Radius */",
                    cn: "/* 圆角 */",
                },
                DocBlock::Prose {
                    en: "--radius: 0.5rem;",
                    cn: "--radius: 0.5rem;",
                },
                DocBlock::Prose {
                    en: "--field-radius: calc(var(--radius) * 1.5);",
                    cn: "--field-radius: calc(var(--radius) * 1.5);",
                },
                DocBlock::Prose {
                    en: "/* == Light Theme Variables == */",
                    cn: "/* == 浅色主题变量 == */",
                },
                DocBlock::Prose {
                    en: "/* Base Colors */",
                    cn: "/* 基础颜色 */",
                },
                DocBlock::Prose {
                    en: "--background: oklch(0.9702 0 0);",
                    cn: "--background: oklch(0.9702 0 0);",
                },
                DocBlock::Prose {
                    en: "--foreground: var(--eclipse);",
                    cn: "--foreground: var(--eclipse);",
                },
                DocBlock::Prose {
                    en: "/* Surface: Used for non-overlay components (cards, accordions, disclosure groups) */",
                    cn: "/* 表面：用于非浮层组件（卡片、手风琴、折叠组等） */",
                },
                DocBlock::Prose {
                    en: "--surface: var(--white);",
                    cn: "--surface: var(--white);",
                },
                DocBlock::Prose {
                    en: "--surface-foreground: var(--foreground);",
                    cn: "--surface-foreground: var(--foreground);",
                },
                DocBlock::Prose {
                    en: "/* Overlay: Used for floating/overlay components (tooltips, popovers, modals, menus) */",
                    cn: "/* 遮罩层：用于悬浮/浮层组件（工具提示、气泡、模态框、菜单） */",
                },
                DocBlock::Prose {
                    en: "--overlay: var(--white);",
                    cn: "--overlay: var(--white);",
                },
                DocBlock::Prose {
                    en: "--overlay-foreground: var(--foreground);",
                    cn: "--overlay-foreground: var(--foreground);",
                },
                DocBlock::Prose {
                    en: "--muted: oklch(0.5517 0.0138 285.94);",
                    cn: "--muted: oklch(0.5517 0.0138 285.94);",
                },
                DocBlock::Prose {
                    en: "--scrollbar: oklch(87.1% 0.006 286.286);",
                    cn: "--scrollbar: oklch(87.1% 0.006 286.286);",
                },
                DocBlock::Prose {
                    en: "--default: oklch(94% 0.001 286.375);",
                    cn: "--default: oklch(94% 0.001 286.375);",
                },
                DocBlock::Prose {
                    en: "--default-foreground: var(--eclipse);",
                    cn: "--default-foreground: var(--eclipse);",
                },
                DocBlock::Prose {
                    en: "--accent: oklch(0.6204 0.195 253.83);",
                    cn: "--accent: oklch(0.6204 0.195 253.83);",
                },
                DocBlock::Prose {
                    en: "--accent-foreground: var(--snow);",
                    cn: "--accent-foreground: var(--snow);",
                },
                DocBlock::Prose {
                    en: "/* Form Field Defaults - Colors */",
                    cn: "/* 表单字段默认值 - 颜色 */",
                },
                DocBlock::Prose {
                    en: "--field-background: var(--white);",
                    cn: "--field-background: var(--white);",
                },
                DocBlock::Prose {
                    en: "--field-foreground: oklch(0.2103 0.0059 285.89);",
                    cn: "--field-foreground: oklch(0.2103 0.0059 285.89);",
                },
                DocBlock::Prose {
                    en: "--field-placeholder: var(--muted);",
                    cn: "--field-placeholder: var(--muted);",
                },
                DocBlock::Prose {
                    en: "--field-border: transparent; /* no border by default on form fields */",
                    cn: "--field-border: transparent; /* 表单字段默认无边框 */",
                },
                DocBlock::Prose {
                    en: "/* Status Colors */",
                    cn: "/* 状态色 */",
                },
                DocBlock::Prose {
                    en: "--success: oklch(0.7329 0.1935 150.81);",
                    cn: "--success: oklch(0.7329 0.1935 150.81);",
                },
                DocBlock::Prose {
                    en: "--success-foreground: var(--eclipse);",
                    cn: "--success-foreground: var(--eclipse);",
                },
                DocBlock::Prose {
                    en: "--warning: oklch(0.7819 0.1585 72.33);",
                    cn: "--warning: oklch(0.7819 0.1585 72.33);",
                },
                DocBlock::Prose {
                    en: "--warning-foreground: var(--eclipse);",
                    cn: "--warning-foreground: var(--eclipse);",
                },
                DocBlock::Prose {
                    en: "--danger: oklch(0.6532 0.2328 25.74);",
                    cn: "--danger: oklch(0.6532 0.2328 25.74);",
                },
                DocBlock::Prose {
                    en: "--danger-foreground: var(--snow);",
                    cn: "--danger-foreground: var(--snow);",
                },
                DocBlock::Prose {
                    en: "/* Component Colors */",
                    cn: "/* 组件颜色 */",
                },
                DocBlock::Prose {
                    en: "--segment: var(--white);",
                    cn: "--segment: var(--white);",
                },
                DocBlock::Prose {
                    en: "--segment-foreground: var(--eclipse);",
                    cn: "--segment-foreground: var(--eclipse);",
                },
                DocBlock::Prose {
                    en: "/* Misc Colors */",
                    cn: "/* 杂项颜色 */",
                },
                DocBlock::Prose {
                    en: "--border: oklch(92% 0.004 286.32);",
                    cn: "--border: oklch(92% 0.004 286.32);",
                },
                DocBlock::Prose {
                    en: "--separator: oklch(92% 0.004 286.32);",
                    cn: "--separator: oklch(92% 0.004 286.32);",
                },
                DocBlock::Prose {
                    en: "--focus: var(--accent);",
                    cn: "--focus: var(--accent);",
                },
                DocBlock::Prose {
                    en: "--link: var(--foreground);",
                    cn: "--link: var(--foreground);",
                },
                DocBlock::Prose {
                    en: "/* Backdrop */",
                    cn: "/* 背衬 */",
                },
                DocBlock::Prose {
                    en: "--backdrop: rgba(0, 0, 0, 0.5);",
                    cn: "--backdrop: rgba(0, 0, 0, 0.5);",
                },
                DocBlock::Prose {
                    en: "/* Shadows */",
                    cn: "/* 阴影 */",
                },
                DocBlock::Prose {
                    en: "--surface-shadow: 0 0 0 1px rgba(0, 0, 0, 0.04), 0 1px 2px 0 rgba(0, 0, 0, 0.04);",
                    cn: "--surface-shadow: 0 0 0 1px rgba(0, 0, 0, 0.04), 0 1px 2px 0 rgba(0, 0, 0, 0.04);",
                },
                DocBlock::Prose {
                    en: "/* Overlay shadow */",
                    cn: "/* 遮罩层阴影 */",
                },
                DocBlock::Prose {
                    en: "--overlay-shadow: 0 4px 16px 0 rgba(24, 24, 27, 0.08), 0 8px 24px 0 rgba(24, 24, 27, 0.09);",
                    cn: "--overlay-shadow: 0 4px 16px 0 rgba(24, 24, 27, 0.08), 0 8px 24px 0 rgba(24, 24, 27, 0.09);",
                },
                DocBlock::Prose {
                    en: "--field-shadow: 0 0 0 1px rgba(0, 0, 0, 0.04), 0 1px 2px 0 rgba(0, 0, 0, 0.04);",
                    cn: "--field-shadow: 0 0 0 1px rgba(0, 0, 0, 0.04), 0 1px 2px 0 rgba(0, 0, 0, 0.04);",
                },
                DocBlock::Prose {
                    en: "/* Skeleton Default Global Animation */",
                    cn: "/* 骨架屏全局默认动画 */",
                },
                DocBlock::Prose {
                    en: "--skeleton-animation: shimmer; /* shimmer, pulse, none */",
                    cn: "--skeleton-animation: shimmer; /* shimmer, pulse, none */",
                },
                DocBlock::Prose {
                    en: "/* Tooltip Default Delays */",
                    cn: "/* Tooltip 默认延迟 */",
                },
                DocBlock::Prose {
                    en: "--tooltip-delay: 1500ms;",
                    cn: "--tooltip-delay: 1500ms;",
                },
                DocBlock::Prose {
                    en: "--tooltip-close-delay: 500ms;",
                    cn: "--tooltip-close-delay: 500ms;",
                },
                DocBlock::Prose { en: "}", cn: "}" },
                DocBlock::Prose {
                    en: ".dark,",
                    cn: ".dark,",
                },
                DocBlock::Prose {
                    en: "[data-theme=\"dark\"] {",
                    cn: "[data-theme=\"dark\"] {",
                },
                DocBlock::Prose {
                    en: "color-scheme: dark;",
                    cn: "color-scheme: dark;",
                },
                DocBlock::Prose {
                    en: "/* == Dark Theme Variables == */",
                    cn: "/* == 深色主题变量 == */",
                },
                DocBlock::Prose {
                    en: "/* Base Colors */",
                    cn: "/* 基础颜色 */",
                },
                DocBlock::Prose {
                    en: "--background: oklch(12% 0.005 285.823);",
                    cn: "--background: oklch(12% 0.005 285.823);",
                },
                DocBlock::Prose {
                    en: "--foreground: var(--snow);",
                    cn: "--foreground: var(--snow);",
                },
                DocBlock::Prose {
                    en: "/* Surface: Used for non-overlay components (cards, accordions, disclosure groups) */",
                    cn: "/* 表面：用于非浮层组件（卡片、手风琴、折叠组等） */",
                },
                DocBlock::Prose {
                    en: "--surface: oklch(0.2103 0.0059 285.89);",
                    cn: "--surface: oklch(0.2103 0.0059 285.89);",
                },
                DocBlock::Prose {
                    en: "--surface-foreground: var(--foreground);",
                    cn: "--surface-foreground: var(--foreground);",
                },
                DocBlock::Prose {
                    en: "/* Overlay: Used for floating/overlay components (tooltips, popovers, modals, menus) - lighter for contrast */",
                    cn: "/* 遮罩层：用于悬浮/浮层组件（工具提示、气泡、模态框、菜单），略浅于表面以提高对比度 */",
                },
                DocBlock::Prose {
                    en: "--overlay: oklch(0.22 0.0059 285.89); /* A bit lighter than surface for visibility in dark mode */",
                    cn: "--overlay: oklch(0.22 0.0059 285.89); /* 比表面色略浅，便于在深色模式下辨识 */",
                },
                DocBlock::Prose {
                    en: "--overlay-foreground: var(--foreground);",
                    cn: "--overlay-foreground: var(--foreground);",
                },
                DocBlock::Prose {
                    en: "--muted: oklch(70.5% 0.015 286.067);",
                    cn: "--muted: oklch(70.5% 0.015 286.067);",
                },
                DocBlock::Prose {
                    en: "--scrollbar: oklch(70.5% 0.015 286.067);",
                    cn: "--scrollbar: oklch(70.5% 0.015 286.067);",
                },
                DocBlock::Prose {
                    en: "--default: oklch(27.4% 0.006 286.033);",
                    cn: "--default: oklch(27.4% 0.006 286.033);",
                },
                DocBlock::Prose {
                    en: "--default-foreground: var(--snow);",
                    cn: "--default-foreground: var(--snow);",
                },
                DocBlock::Prose {
                    en: "/* Form Field Defaults - Colors (only the ones that are different from light theme) */",
                    cn: "/* 表单字段默认值 - 颜色（仅列出与浅色主题不同的项） */",
                },
                DocBlock::Prose {
                    en: "--field-background: var(--default);",
                    cn: "--field-background: var(--default);",
                },
                DocBlock::Prose {
                    en: "--field-foreground: var(--foreground);",
                    cn: "--field-foreground: var(--foreground);",
                },
                DocBlock::Prose {
                    en: "/* Status Colors */",
                    cn: "/* 状态色 */",
                },
                DocBlock::Prose {
                    en: "--warning: oklch(0.8203 0.1388 76.34);",
                    cn: "--warning: oklch(0.8203 0.1388 76.34);",
                },
                DocBlock::Prose {
                    en: "--warning-foreground: var(--eclipse);",
                    cn: "--warning-foreground: var(--eclipse);",
                },
                DocBlock::Prose {
                    en: "--danger: oklch(0.594 0.1967 24.63);",
                    cn: "--danger: oklch(0.594 0.1967 24.63);",
                },
                DocBlock::Prose {
                    en: "--danger-foreground: var(--snow);",
                    cn: "--danger-foreground: var(--snow);",
                },
                DocBlock::Prose {
                    en: "/* Component Colors */",
                    cn: "/* 组件颜色 */",
                },
                DocBlock::Prose {
                    en: "--segment: oklch(0.3964 0.01 285.93);",
                    cn: "--segment: oklch(0.3964 0.01 285.93);",
                },
                DocBlock::Prose {
                    en: "--segment-foreground: var(--foreground);",
                    cn: "--segment-foreground: var(--foreground);",
                },
                DocBlock::Prose {
                    en: "/* Misc Colors */",
                    cn: "/* 杂项颜色 */",
                },
                DocBlock::Prose {
                    en: "--border: oklch(22% 0.006 286.033);",
                    cn: "--border: oklch(22% 0.006 286.033);",
                },
                DocBlock::Prose {
                    en: "--separator: oklch(22% 0.006 286.033);",
                    cn: "--separator: oklch(22% 0.006 286.033);",
                },
                DocBlock::Prose {
                    en: "--focus: var(--accent);",
                    cn: "--focus: var(--accent);",
                },
                DocBlock::Prose {
                    en: "--link: var(--foreground);",
                    cn: "--link: var(--foreground);",
                },
                DocBlock::Prose {
                    en: "/* Backdrop */",
                    cn: "/* 背衬 */",
                },
                DocBlock::Prose {
                    en: "--backdrop: rgba(0, 0, 0, 0.6);",
                    cn: "--backdrop: rgba(0, 0, 0, 0.6);",
                },
                DocBlock::Prose {
                    en: "/* Shadows */",
                    cn: "/* 阴影 */",
                },
                DocBlock::Prose {
                    en: "--surface-shadow: 0 0 0 1px rgba(255, 255, 255, 0.14), 0 1px 2px 0 rgba(0, 0, 0, 0.4);",
                    cn: "--surface-shadow: 0 0 0 1px rgba(255, 255, 255, 0.14), 0 1px 2px 0 rgba(0, 0, 0, 0.4);",
                },
                DocBlock::Prose {
                    en: "--overlay-shadow: 0 0 0 0 transparent inset; /* No shadow on dark mode */",
                    cn: "--overlay-shadow: 0 0 0 0 transparent inset; /* 深色模式下无阴影 */",
                },
                DocBlock::Prose {
                    en: "--field-shadow: 0 0 0 1px rgba(255, 255, 255, 0.14), 0 1px 2px 0 rgba(0, 0, 0, 0.4);",
                    cn: "--field-shadow: 0 0 0 1px rgba(255, 255, 255, 0.14), 0 1px 2px 0 rgba(0, 0, 0, 0.4);",
                },
                DocBlock::Prose { en: "}", cn: "}" },
                DocBlock::Prose { en: "}", cn: "}" },
                DocBlock::Prose { en: "`}", cn: "`}" },
                DocBlock::Prose { en: "/>", cn: "/>" },
                DocBlock::H2 {
                    en: "Customizing Colors",
                    cn: "自定义颜色",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Override existing colors:",
                    cn: "覆盖已有颜色：",
                },
                DocBlock::Code {
                    lang: "css",
                    code: ":root {\n  /* Override default colors */\n  --accent: oklch(0.7 0.15 250);\n  --success: oklch(0.65 0.15 155);\n}\n\n[data-theme=\"dark\"] {\n  /* Override dark theme colors */\n  --accent: oklch(0.8 0.12 250);\n  --success: oklch(0.75 0.12 155);\n}",
                },
                DocBlock::Prose {
                    en: "Tip: Convert colors at oklch.com",
                    cn: "提示： 可在 oklch.com 转换颜色。",
                },
                DocBlock::Prose {
                    en: "Add your own colors:",
                    cn: "添加自定义颜色：",
                },
                DocBlock::Code {
                    lang: "css",
                    code: ":root,\n[data-theme=\"light\"] {\n  --info: oklch(0.6 0.15 210);\n  --info-foreground: oklch(0.98 0 0);\n}\n\n.dark,\n[data-theme=\"dark\"] {\n  --info: oklch(0.7 0.12 210);\n  --info-foreground: oklch(0.15 0 0);\n}\n\n/* Make the color available to Tailwind */\n@theme inline {\n  --color-info: var(--info);\n  --color-info-foreground: var(--info-foreground);\n}",
                },
                DocBlock::Prose {
                    en: "Now you can use it:",
                    cn: "随后即可使用：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "<div className=\"bg-info text-info-foreground\">Info message</div>",
                },
                DocBlock::Prose {
                    en: "> Note: To learn more about theme variables and how they work in Tailwind CSS v4, see the Tailwind CSS Theme documentation.",
                    cn: "> 注意： 若要进一步了解主题变量及其在 Tailwind CSS v4 中的行为，请参阅 Tailwind CSS 主题文档。",
                },
            ],
        }),
        "handbook-theming" => Some(&ComponentDoc {
            toc: &[
                TocItem {
                    en: "How It Works",
                    cn: "工作原理",
                    is_h3: false,
                },
                TocItem {
                    en: "Quick Start",
                    cn: "快速开始",
                    is_h3: false,
                },
                TocItem {
                    en: "Customize Components",
                    cn: "自定义组件",
                    is_h3: false,
                },
                TocItem {
                    en: "Import Strategies",
                    cn: "导入策略",
                    is_h3: false,
                },
                TocItem {
                    en: "Adding Custom Colors",
                    cn: "添加自定义颜色",
                    is_h3: false,
                },
                TocItem {
                    en: "Variables Reference",
                    cn: "变量参考",
                    is_h3: false,
                },
                TocItem {
                    en: "Scrollbars",
                    cn: "滚动条",
                    is_h3: false,
                },
                TocItem {
                    en: "Vibrant Palette",
                    cn: "资源",
                    is_h3: false,
                },
                TocItem {
                    en: "Resources",
                    cn: "Resources",
                    is_h3: false,
                },
            ],
            blocks: &[
                DocBlock::Prose {
                    en: "HeroUI uses CSS variables and BEM classes for theming. Customize everything from colors to component styles using standard CSS.",
                    cn: "HeroUI 使用 CSS 变量和 BEM 类来实现主题化。你可以使用标准 CSS 自定义从颜色到组件样式的所有内容。",
                },
                DocBlock::Prose {
                    en: "Want to create your own theme? Try the Theme Builder to visually customize colors, radius, fonts, and more - then export the CSS to use in your project.",
                    cn: "想要创建你自己的主题？ 试试 主题构建器，以可视化方式自定义颜色、圆角、字体等，然后导出 CSS 用于你的项目。",
                },
                DocBlock::H2 {
                    en: "How It Works",
                    cn: "工作原理",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "HeroUI's theming system is built on top of Tailwind CSS v4's theme. When you import `@heroui/styles`, it uses Tailwind's built-in color palettes, maps them to semantic variables, automatically switches between light and dark themes, and uses CSS layers and the `@theme` directive for organization.",
                    cn: "HeroUI 的主题系统构建于 Tailwind CSS v4 的主题之上。当你导入 `@heroui/styles` 时，它会使用 Tailwind 的内置调色板，将其映射到语义化变量，自动在浅色和深色主题之间切换，并使用 CSS 层和 `@theme` 指令进行组织。",
                },
                DocBlock::Prose {
                    en: "Naming pattern:",
                    cn: "命名规则：",
                },
                DocBlock::Bullet {
                    en: "Colors without a suffix are backgrounds (e.g., `--accent`)",
                    cn: "不带后缀的颜色用作背景（例如 `--accent`）",
                },
                DocBlock::Bullet {
                    en: "Colors with `-foreground` are for text on that background (e.g., `--accent-foreground`)",
                    cn: "带 `-foreground` 后缀的颜色用于该背景上的文本（例如 `--accent-foreground`）",
                },
                DocBlock::H2 {
                    en: "Quick Start",
                    cn: "快速开始",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Apply a theme: Add a theme class to your HTML and apply colors to the body:",
                    cn: "应用主题： 将主题类添加到 HTML 并将颜色应用到 body 上：",
                },
                DocBlock::Code {
                    lang: "html",
                    code: "<html class=\"light\" data-theme=\"light\">\n  <body class=\"bg-background text-foreground\">\n    <!-- Your app -->\n  </body>\n</html>",
                },
                DocBlock::Prose {
                    en: "Switch themes:",
                    cn: "切换主题：",
                },
                DocBlock::Code {
                    lang: "html",
                    code: "<!-- Light theme -->\n<html class=\"light\" data-theme=\"light\">\n\n<!-- Dark theme -->\n<html class=\"dark\" data-theme=\"dark\">",
                },
                DocBlock::Prose {
                    en: "Switch themes programmatically with next-themes (For Next.js):",
                    cn: "使用 next-themes 以编程方式切换主题（适用于 Next.js）：",
                },
                DocBlock::Prose {
                    en: "First, wrap your app with `ThemeProvider`:",
                    cn: "首先，用 `ThemeProvider` 包装你的应用：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "// app/providers.tsx\n\"use client\";\n\nimport { ThemeProvider } from \"next-themes\";\n\nexport function Providers({ children }: { children: React.ReactNode }) {\n  return (\n    <ThemeProvider attribute=\"class\" defaultTheme=\"light\">\n      {children}\n    </ThemeProvider>\n  );\n}",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "// app/layout.tsx\nimport { Providers } from \"./providers\";\n\nexport default function RootLayout({ children }: { children: React.ReactNode }) {\n  return (\n    <html lang=\"en\" suppressHydrationWarning>\n      <body className=\"bg-background text-foreground\">\n        <Providers>{children}</Providers>\n      </body>\n    </html>\n  );\n}",
                },
                DocBlock::Prose {
                    en: "Then use `useTheme` to toggle between themes:",
                    cn: "然后使用 `useTheme` 在主题之间切换：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "\"use client\";\n\nimport { useTheme } from \"next-themes\";\n\nexport function ThemeSwitch() {\n  const { theme, setTheme } = useTheme();\n\n  return (\n    <button onClick={() => setTheme(theme === \"dark\" ? \"light\" : \"dark\")}>\n      Toggle {theme === \"dark\" ? \"Light\" : \"Dark\"} Mode\n    </button>\n  );\n}",
                },
                DocBlock::Prose {
                    en: "Override colors:",
                    cn: "覆盖颜色：",
                },
                DocBlock::Code {
                    lang: "css",
                    code: "/* app/globals.css */\n@import \"tailwindcss\";\n@import \"@heroui/styles\";\n\n:root {\n  /* Override any color variable */\n  --accent: oklch(0.7 0.25 260);\n  --success: oklch(0.65 0.15 155);\n}",
                },
                DocBlock::Prose {
                    en: "> Note: See Colors for the complete color palette and visual reference.",
                    cn: "> 注意：完整的调色板和视觉参考请参见 颜色。",
                },
                DocBlock::Prose {
                    en: "> Dark mode: For a complete setup guide with `next-themes` and HeroUI's `useTheme` hook, see Dark Mode.",
                    cn: "> 深色模式：如需基于 `next-themes` 与 HeroUI `useTheme` 钩子的完整配置指南，请参见 深色模式。",
                },
                DocBlock::Prose {
                    en: "Create your own theme:",
                    cn: "创建你自己的主题：",
                },
                DocBlock::Prose {
                    en: "<CollapsibleCode lang=\"css\" code={`/* src/themes/ocean.css */",
                    cn: "<CollapsibleCode lang=\"css\" code={`/* src/themes/ocean.css */",
                },
                DocBlock::Prose {
                    en: "@layer base {",
                    cn: "@layer base {",
                },
                DocBlock::Prose {
                    en: "/* Ocean Light */",
                    cn: "/* Ocean Light */",
                },
                DocBlock::Prose {
                    en: "[data-theme=\"ocean\"] {",
                    cn: "[data-theme=\"ocean\"] {",
                },
                DocBlock::Prose {
                    en: "color-scheme: light;",
                    cn: "color-scheme: light;",
                },
                DocBlock::Prose {
                    en: "/* Primitive Colors (Do not change between light and dark) */",
                    cn: "/* Primitive Colors (Do not change between light and dark) */",
                },
                DocBlock::Prose {
                    en: "--white: oklch(100% 0 0);",
                    cn: "--white: oklch(100% 0 0);",
                },
                DocBlock::Prose {
                    en: "--black: oklch(0% 0 0);",
                    cn: "--black: oklch(0% 0 0);",
                },
                DocBlock::Prose {
                    en: "--snow: oklch(0.9911 0 0);",
                    cn: "--snow: oklch(0.9911 0 0);",
                },
                DocBlock::Prose {
                    en: "--eclipse: oklch(0.2103 0.0059 285.89);",
                    cn: "--eclipse: oklch(0.2103 0.0059 285.89);",
                },
                DocBlock::Prose {
                    en: "/* Spacing & Layout */",
                    cn: "/* Spacing & Layout */",
                },
                DocBlock::Prose {
                    en: "--spacing: 0.25rem;",
                    cn: "--spacing: 0.25rem;",
                },
                DocBlock::Prose {
                    en: "--border-width: 1px;",
                    cn: "--border-width: 1px;",
                },
                DocBlock::Prose {
                    en: "--field-border-width: 0px;",
                    cn: "--field-border-width: 0px;",
                },
                DocBlock::Prose {
                    en: "--disabled-opacity: 0.5;",
                    cn: "--disabled-opacity: 0.5;",
                },
                DocBlock::Prose {
                    en: "--ring-offset-width: 2px;",
                    cn: "--ring-offset-width: 2px;",
                },
                DocBlock::Prose {
                    en: "--cursor-interactive: pointer;",
                    cn: "--cursor-interactive: pointer;",
                },
                DocBlock::Prose {
                    en: "--cursor-disabled: not-allowed;",
                    cn: "--cursor-disabled: not-allowed;",
                },
                DocBlock::Prose {
                    en: "/* Radius */",
                    cn: "/* Radius */",
                },
                DocBlock::Prose {
                    en: "--radius: 0.75rem;",
                    cn: "--radius: 0.75rem;",
                },
                DocBlock::Prose {
                    en: "--field-radius: calc(var(--radius) * 1.5);",
                    cn: "--field-radius: calc(var(--radius) * 1.5);",
                },
                DocBlock::Prose {
                    en: "/* Base Colors */",
                    cn: "/* Base Colors */",
                },
                DocBlock::Prose {
                    en: "--background: oklch(0.985 0.015 225);",
                    cn: "--background: oklch(0.985 0.015 225);",
                },
                DocBlock::Prose {
                    en: "--foreground: var(--eclipse);",
                    cn: "--foreground: var(--eclipse);",
                },
                DocBlock::Prose {
                    en: "/* Surface: Used for non-overlay components */",
                    cn: "/* Surface: Used for non-overlay components */",
                },
                DocBlock::Prose {
                    en: "--surface: var(--white);",
                    cn: "--surface: var(--white);",
                },
                DocBlock::Prose {
                    en: "--surface-foreground: var(--foreground);",
                    cn: "--surface-foreground: var(--foreground);",
                },
                DocBlock::Prose {
                    en: "/* Overlay: Used for floating/overlay components */",
                    cn: "/* Overlay: Used for floating/overlay components */",
                },
                DocBlock::Prose {
                    en: "--overlay: var(--white);",
                    cn: "--overlay: var(--white);",
                },
                DocBlock::Prose {
                    en: "--overlay-foreground: var(--foreground);",
                    cn: "--overlay-foreground: var(--foreground);",
                },
                DocBlock::Prose {
                    en: "--muted: oklch(0.5517 0.0138 285.94);",
                    cn: "--muted: oklch(0.5517 0.0138 285.94);",
                },
                DocBlock::Prose {
                    en: "--scrollbar-thumb: color-mix(in oklch, var(--foreground) 15%, transparent);",
                    cn: "--scrollbar-thumb: color-mix(in oklch, var(--foreground) 15%, transparent);",
                },
                DocBlock::Prose {
                    en: "--scrollbar-track: transparent;",
                    cn: "--scrollbar-track: transparent;",
                },
                DocBlock::Prose {
                    en: "--scrollbar-gutter: auto;",
                    cn: "--scrollbar-gutter: auto;",
                },
                DocBlock::Prose {
                    en: "--scrollbar-width: thin;",
                    cn: "--scrollbar-width: thin;",
                },
                DocBlock::Prose {
                    en: "--scrollbar-color: var(--scrollbar-thumb) var(--scrollbar-track);",
                    cn: "--scrollbar-color: var(--scrollbar-thumb) var(--scrollbar-track);",
                },
                DocBlock::Prose {
                    en: "--scrollbar: var(--scrollbar-thumb);",
                    cn: "--scrollbar: var(--scrollbar-thumb);",
                },
                DocBlock::Prose {
                    en: "--default: oklch(94% 0.001 286.375);",
                    cn: "--default: oklch(94% 0.001 286.375);",
                },
                DocBlock::Prose {
                    en: "--default-foreground: var(--eclipse);",
                    cn: "--default-foreground: var(--eclipse);",
                },
                DocBlock::Prose {
                    en: "/* Ocean accent */",
                    cn: "/* Ocean accent */",
                },
                DocBlock::Prose {
                    en: "--accent: oklch(0.450 0.150 230);",
                    cn: "--accent: oklch(0.450 0.150 230);",
                },
                DocBlock::Prose {
                    en: "--accent-foreground: var(--snow);",
                    cn: "--accent-foreground: var(--snow);",
                },
                DocBlock::Prose {
                    en: "/* Form Field Defaults */",
                    cn: "/* Form Field Defaults */",
                },
                DocBlock::Prose {
                    en: "--field-background: var(--white);",
                    cn: "--field-background: var(--white);",
                },
                DocBlock::Prose {
                    en: "--field-foreground: oklch(0.2103 0.0059 285.89);",
                    cn: "--field-foreground: oklch(0.2103 0.0059 285.89);",
                },
                DocBlock::Prose {
                    en: "--field-placeholder: var(--muted);",
                    cn: "--field-placeholder: var(--muted);",
                },
                DocBlock::Prose {
                    en: "--field-border: transparent;",
                    cn: "--field-border: transparent;",
                },
                DocBlock::Prose {
                    en: "/* Status (kept compatible) */",
                    cn: "/* Status (kept compatible) */",
                },
                DocBlock::Prose {
                    en: "--success: oklch(0.7329 0.1935 150.81);",
                    cn: "--success: oklch(0.7329 0.1935 150.81);",
                },
                DocBlock::Prose {
                    en: "--success-foreground: var(--eclipse);",
                    cn: "--success-foreground: var(--eclipse);",
                },
                DocBlock::Prose {
                    en: "--warning: oklch(0.7819 0.1585 72.33);",
                    cn: "--warning: oklch(0.7819 0.1585 72.33);",
                },
                DocBlock::Prose {
                    en: "--warning-foreground: var(--eclipse);",
                    cn: "--warning-foreground: var(--eclipse);",
                },
                DocBlock::Prose {
                    en: "--danger: oklch(0.6532 0.2328 25.74);",
                    cn: "--danger: oklch(0.6532 0.2328 25.74);",
                },
                DocBlock::Prose {
                    en: "--danger-foreground: var(--snow);",
                    cn: "--danger-foreground: var(--snow);",
                },
                DocBlock::Prose {
                    en: "/* Component Colors */",
                    cn: "/* Component Colors */",
                },
                DocBlock::Prose {
                    en: "--segment: var(--white);",
                    cn: "--segment: var(--white);",
                },
                DocBlock::Prose {
                    en: "--segment-foreground: var(--foreground);",
                    cn: "--segment-foreground: var(--foreground);",
                },
                DocBlock::Prose {
                    en: "/* Misc */",
                    cn: "/* Misc */",
                },
                DocBlock::Prose {
                    en: "--border: oklch(0.50 0.060 230 / 22%);",
                    cn: "--border: oklch(0.50 0.060 230 / 22%);",
                },
                DocBlock::Prose {
                    en: "--separator: oklch(92% 0.004 286.32);",
                    cn: "--separator: oklch(92% 0.004 286.32);",
                },
                DocBlock::Prose {
                    en: "--focus: var(--accent);",
                    cn: "--focus: var(--accent);",
                },
                DocBlock::Prose {
                    en: "--link: var(--accent);",
                    cn: "--link: var(--accent);",
                },
                DocBlock::Prose {
                    en: "/* Shadows */",
                    cn: "/* Shadows */",
                },
                DocBlock::Prose {
                    en: "--surface-shadow: 0 0 0 1px rgba(0, 0, 0, 0.04), 0 1px 2px 0 rgba(0, 0, 0, 0.04);",
                    cn: "--surface-shadow: 0 0 0 1px rgba(0, 0, 0, 0.04), 0 1px 2px 0 rgba(0, 0, 0, 0.04);",
                },
                DocBlock::Prose {
                    en: "--overlay-shadow: 0 4px 16px 0 rgba(24, 24, 27, 0.08), 0 8px 24px 0 rgba(24, 24, 27, 0.09);",
                    cn: "--overlay-shadow: 0 4px 16px 0 rgba(24, 24, 27, 0.08), 0 8px 24px 0 rgba(24, 24, 27, 0.09);",
                },
                DocBlock::Prose {
                    en: "--field-shadow: 0 0 0 1px rgba(0, 0, 0, 0.04), 0 1px 2px 0 rgba(0, 0, 0, 0.04);",
                    cn: "--field-shadow: 0 0 0 1px rgba(0, 0, 0, 0.04), 0 1px 2px 0 rgba(0, 0, 0, 0.04);",
                },
                DocBlock::Prose {
                    en: "/* Skeleton Default Global Animation */",
                    cn: "/* Skeleton Default Global Animation */",
                },
                DocBlock::Prose {
                    en: "--skeleton-animation: shimmer; /* Possible values: shimmer, pulse, none */",
                    cn: "--skeleton-animation: shimmer; /* Possible values: shimmer, pulse, none */",
                },
                DocBlock::Prose {
                    en: "/* Tooltip Default Delays */",
                    cn: "/* Tooltip Default Delays */",
                },
                DocBlock::Prose {
                    en: "--tooltip-delay: 1500ms;",
                    cn: "--tooltip-delay: 1500ms;",
                },
                DocBlock::Prose {
                    en: "--tooltip-close-delay: 500ms;",
                    cn: "--tooltip-close-delay: 500ms;",
                },
                DocBlock::Prose { en: "}", cn: "}" },
                DocBlock::Prose {
                    en: "/* Ocean Dark */",
                    cn: "/* Ocean Dark */",
                },
                DocBlock::Prose {
                    en: "[data-theme=\"ocean-dark\"] {",
                    cn: "[data-theme=\"ocean-dark\"] {",
                },
                DocBlock::Prose {
                    en: "color-scheme: dark;",
                    cn: "color-scheme: dark;",
                },
                DocBlock::Prose {
                    en: "/* Base Colors */",
                    cn: "/* Base Colors */",
                },
                DocBlock::Prose {
                    en: "--background: oklch(0.140 0.020 230);",
                    cn: "--background: oklch(0.140 0.020 230);",
                },
                DocBlock::Prose {
                    en: "--foreground: var(--snow);",
                    cn: "--foreground: var(--snow);",
                },
                DocBlock::Prose {
                    en: "/* Surface: Used for non-overlay components */",
                    cn: "/* Surface: Used for non-overlay components */",
                },
                DocBlock::Prose {
                    en: "--surface: oklch(0.2103 0.0059 285.89);",
                    cn: "--surface: oklch(0.2103 0.0059 285.89);",
                },
                DocBlock::Prose {
                    en: "--surface-foreground: var(--foreground);",
                    cn: "--surface-foreground: var(--foreground);",
                },
                DocBlock::Prose {
                    en: "/* Overlay: Used for floating/overlay components */",
                    cn: "/* Overlay: Used for floating/overlay components */",
                },
                DocBlock::Prose {
                    en: "--overlay: oklch(0.22 0.0059 285.89);",
                    cn: "--overlay: oklch(0.22 0.0059 285.89);",
                },
                DocBlock::Prose {
                    en: "--overlay-foreground: var(--foreground);",
                    cn: "--overlay-foreground: var(--foreground);",
                },
                DocBlock::Prose {
                    en: "--muted: oklch(70.5% 0.015 286.067);",
                    cn: "--muted: oklch(70.5% 0.015 286.067);",
                },
                DocBlock::Prose {
                    en: "--scrollbar-thumb: color-mix(in oklch, var(--foreground) 15%, transparent);",
                    cn: "--scrollbar-thumb: color-mix(in oklch, var(--foreground) 15%, transparent);",
                },
                DocBlock::Prose {
                    en: "--scrollbar-track: transparent;",
                    cn: "--scrollbar-track: transparent;",
                },
                DocBlock::Prose {
                    en: "--scrollbar-gutter: auto;",
                    cn: "--scrollbar-gutter: auto;",
                },
                DocBlock::Prose {
                    en: "--scrollbar-width: thin;",
                    cn: "--scrollbar-width: thin;",
                },
                DocBlock::Prose {
                    en: "--scrollbar-color: var(--scrollbar-thumb) var(--scrollbar-track);",
                    cn: "--scrollbar-color: var(--scrollbar-thumb) var(--scrollbar-track);",
                },
                DocBlock::Prose {
                    en: "--scrollbar: var(--scrollbar-thumb);",
                    cn: "--scrollbar: var(--scrollbar-thumb);",
                },
                DocBlock::Prose {
                    en: "--default: oklch(27.4% 0.006 286.033);",
                    cn: "--default: oklch(27.4% 0.006 286.033);",
                },
                DocBlock::Prose {
                    en: "--default-foreground: var(--snow);",
                    cn: "--default-foreground: var(--snow);",
                },
                DocBlock::Prose {
                    en: "/* Form Field Defaults */",
                    cn: "/* Form Field Defaults */",
                },
                DocBlock::Prose {
                    en: "--field-background: var(--default);",
                    cn: "--field-background: var(--default);",
                },
                DocBlock::Prose {
                    en: "--field-foreground: var(--foreground);",
                    cn: "--field-foreground: var(--foreground);",
                },
                DocBlock::Prose {
                    en: "/* Ocean accent */",
                    cn: "/* Ocean accent */",
                },
                DocBlock::Prose {
                    en: "--accent: oklch(0.860 0.080 230);",
                    cn: "--accent: oklch(0.860 0.080 230);",
                },
                DocBlock::Prose {
                    en: "--accent-foreground: var(--eclipse);",
                    cn: "--accent-foreground: var(--eclipse);",
                },
                DocBlock::Prose {
                    en: "/* Status */",
                    cn: "/* Status */",
                },
                DocBlock::Prose {
                    en: "--success: oklch(0.7329 0.1935 150.81);",
                    cn: "--success: oklch(0.7329 0.1935 150.81);",
                },
                DocBlock::Prose {
                    en: "--success-foreground: var(--eclipse);",
                    cn: "--success-foreground: var(--eclipse);",
                },
                DocBlock::Prose {
                    en: "--warning: oklch(0.8203 0.1388 76.34);",
                    cn: "--warning: oklch(0.8203 0.1388 76.34);",
                },
                DocBlock::Prose {
                    en: "--warning-foreground: var(--eclipse);",
                    cn: "--warning-foreground: var(--eclipse);",
                },
                DocBlock::Prose {
                    en: "--danger: oklch(0.594 0.1967 24.63);",
                    cn: "--danger: oklch(0.594 0.1967 24.63);",
                },
                DocBlock::Prose {
                    en: "--danger-foreground: var(--snow);",
                    cn: "--danger-foreground: var(--snow);",
                },
                DocBlock::Prose {
                    en: "/* Component Colors */",
                    cn: "/* Component Colors */",
                },
                DocBlock::Prose {
                    en: "--segment: oklch(0.3964 0.01 285.93);",
                    cn: "--segment: oklch(0.3964 0.01 285.93);",
                },
                DocBlock::Prose {
                    en: "--segment-foreground: var(--foreground);",
                    cn: "--segment-foreground: var(--foreground);",
                },
                DocBlock::Prose {
                    en: "/* Misc */",
                    cn: "/* Misc */",
                },
                DocBlock::Prose {
                    en: "--border: oklch(22% 0.006 286.033);",
                    cn: "--border: oklch(22% 0.006 286.033);",
                },
                DocBlock::Prose {
                    en: "--separator: oklch(22% 0.006 286.033);",
                    cn: "--separator: oklch(22% 0.006 286.033);",
                },
                DocBlock::Prose {
                    en: "--focus: var(--accent);",
                    cn: "--focus: var(--accent);",
                },
                DocBlock::Prose {
                    en: "--link: var(--accent);",
                    cn: "--link: var(--accent);",
                },
                DocBlock::Prose {
                    en: "/* Shadows */",
                    cn: "/* Shadows */",
                },
                DocBlock::Prose {
                    en: "--surface-shadow: 0 0 0 1px rgba(255, 255, 255, 0.14), 0 1px 2px 0 rgba(0, 0, 0, 0.4);",
                    cn: "--surface-shadow: 0 0 0 1px rgba(255, 255, 255, 0.14), 0 1px 2px 0 rgba(0, 0, 0, 0.4);",
                },
                DocBlock::Prose {
                    en: "--overlay-shadow: 0 0 0 0 transparent inset;",
                    cn: "--overlay-shadow: 0 0 0 0 transparent inset;",
                },
                DocBlock::Prose {
                    en: "--field-shadow: 0 0 0 1px rgba(255, 255, 255, 0.14), 0 1px 2px 0 rgba(0, 0, 0, 0.4);",
                    cn: "--field-shadow: 0 0 0 1px rgba(255, 255, 255, 0.14), 0 1px 2px 0 rgba(0, 0, 0, 0.4);",
                },
                DocBlock::Prose { en: "}", cn: "}" },
                DocBlock::Prose { en: "}", cn: "}" },
                DocBlock::Prose { en: "`}", cn: "`}" },
                DocBlock::Prose { en: "/>", cn: "/>" },
                DocBlock::Prose {
                    en: "Use your theme:",
                    cn: "使用你的主题：",
                },
                DocBlock::Code {
                    lang: "css",
                    code: "/* app/globals.css */\n@layer theme, base, components, utilities;\n\n@import \"tailwindcss\";\n@import \"@heroui/styles\";\n\n@import \"./src/themes/ocean.css\" layer(theme); /* [!code highlight]*/",
                },
                DocBlock::Prose {
                    en: "Apply your theme:",
                    cn: "应用你的主题：",
                },
                DocBlock::Code {
                    lang: "html",
                    code: "<!-- index.html -->\n\n<!-- Light ocean -->\n<html data-theme=\"ocean\">\n\n<!-- Dark ocean -->\n<html data-theme=\"ocean-dark\">",
                },
                DocBlock::H2 {
                    en: "Customize Components",
                    cn: "自定义组件",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Global component styles: Override any component using BEM classes:",
                    cn: "全局组件样式： 使用 BEM 类覆盖任何组件：",
                },
                DocBlock::Code {
                    lang: "css",
                    code: "@layer components {\n  /* Customize buttons */\n  .button {\n    @apply font-semibold tracking-wide;\n  }\n\n  .button--primary {\n    @apply bg-blue-600 hover:bg-blue-700;\n  }\n\n  /* Customize accordions */\n  .accordion__trigger {\n    @apply text-lg font-bold;\n  }\n}",
                },
                DocBlock::Prose {
                    en: "> Note: See Styling for the complete styling reference.",
                    cn: "> 注意：完整的样式参考请参见 样式。",
                },
                DocBlock::Prose {
                    en: "Find component classes: Each component docs page lists all available classes (base classes, modifiers, elements, states). Example: Button classes",
                    cn: "查找组件类名： 每个组件文档页面都会列出所有可用的类名（基类、修饰符、元素、状态）。示例：Button 类名",
                },
                DocBlock::H2 {
                    en: "Import Strategies",
                    cn: "导入策略",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Full import (recommended): Get everything with two lines:",
                    cn: "完整导入（推荐）： 两行代码即可获得全部内容：",
                },
                DocBlock::Code {
                    lang: "css",
                    code: "@import \"tailwindcss\";\n@import \"@heroui/styles\";",
                },
                DocBlock::Prose {
                    en: "Selective import: Import only what you need:",
                    cn: "按需导入： 只导入你需要的内容：",
                },
                DocBlock::Code {
                    lang: "css",
                    code: "/* Define layers */\n@layer theme, base, components, utilities;\n\n/* Base requirements */\n@import \"tailwindcss\";\n@import \"@heroui/styles/base\" layer(base);\n/* OR specific base file */\n@import \"@heroui/styles/base/base.css\" layer(base);\n\n/* Theme variables */\n@import \"@heroui/styles/themes/shared/theme.css\" layer(theme);\n@import \"@heroui/styles/themes/default\" layer(theme);\n/* OR specific theme files */\n@import \"@heroui/styles/themes/default/index.css\" layer(theme);\n@import \"@heroui/styles/themes/default/variables.css\" layer(theme);\n\n/* Components (all components) */\n@import \"@heroui/styles/components\" layer(components);\n/* OR specific component files */\n@import \"@heroui/styles/components/index.css\" layer(components);\n@import \"@heroui/styles/components/button.css\" layer(components);\n@import \"@heroui/styles/components/accordion.css\" layer(components);\n\n/* Utilities (optional) */\n@import \"@heroui/styles/utilities\" layer(utilities);\n\n/* Variants (optional) */\n@import \"@heroui/styles/variants\" layer(utilities);",
                },
                DocBlock::Prose {
                    en: "> Note: Directory imports (e.g., `@heroui/styles/components`) automatically resolve to their `index.css` file. Use explicit file paths (e.g., `@heroui/styles/components/button.css`) to import individual component styles.",
                    cn: "> 注意：目录导入（例如 `@heroui/styles/components`）会自动解析为其对应的 `index.css` 文件。使用显式文件路径（例如 `@heroui/styles/components/button.css`）来导入单个组件的样式。",
                },
                DocBlock::Prose {
                    en: "Headless mode: Build your own styles from scratch:",
                    cn: "Headless 模式： 从头开始构建你自己的样式：",
                },
                DocBlock::Code {
                    lang: "css",
                    code: "@import \"tailwindcss\";\n@import \"@heroui/styles/base/base.css\";\n\n/* Your custom styles */\n.button {\n  /* Your button styles */\n}",
                },
                DocBlock::H2 {
                    en: "Adding Custom Colors",
                    cn: "添加自定义颜色",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Add your own semantic colors to the theme:",
                    cn: "将你自己的语义化颜色添加到主题中：",
                },
                DocBlock::Code {
                    lang: "css",
                    code: "/* Define in both light and dark themes */\n:root,\n[data-theme=\"light\"] {\n  --info: oklch(0.6 0.15 210);\n  --info-foreground: oklch(0.98 0 0);\n}\n\n.dark,\n[data-theme=\"dark\"] {\n  --info: oklch(0.7 0.12 210);\n  --info-foreground: oklch(0.15 0 0);\n}\n\n/* Make the color available to Tailwind */\n@theme inline {\n  --color-info: var(--info);\n  --color-info-foreground: var(--info-foreground);\n}",
                },
                DocBlock::Prose {
                    en: "Now use it in your components:",
                    cn: "现在你可以在组件中使用它：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "<div className=\"bg-info text-info-foreground\">Info message</div>",
                },
                DocBlock::H2 {
                    en: "Variables Reference",
                    cn: "变量参考",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "HeroUI defines three types of variables in `variables.css`:",
                    cn: "HeroUI 在 `variables.css` 中定义了三种类型的变量：",
                },
                DocBlock::Prose {
                    en: "1. Base Variables: Non-changing values like `--white`, `--black`, spacing, and typography",
                    cn: "1. 基础变量（Base Variables）：不会变化的值，例如 `--white`、`--black`、间距以及排版",
                },
                DocBlock::Prose {
                    en: "2. Theme Variables: Colors that change between light/dark themes, plus scrollbar tokens (`--scrollbar-thumb`, `--scrollbar-width`, etc.)",
                    cn: "2. 主题变量（Theme Variables）：在浅色 / 深色主题之间切换的颜色，以及滚动条令牌（`--scrollbar-thumb`、`--scrollbar-width` 等）",
                },
                DocBlock::Prose {
                    en: "3. Calculated Variables: Hover states, soft variants, and border/separator levels (the Calculated Colors block in each light/dark theme, using `color-mix()`)",
                    cn: "3. 计算变量（Calculated Variables）：悬停状态、柔和（soft）变体以及边框 / 分隔线层级（每个浅色 / 深色主题中的 Calculated Colors 区块，使用 `color-mix()` 计算）",
                },
                DocBlock::Prose {
                    en: "For a complete reference, see: Colors Documentation, Default Theme Variables, Shared Theme Utilities",
                    cn: "如需完整参考，请查阅：颜色文档、默认主题变量、共享主题工具",
                },
                DocBlock::Prose {
                    en: "Tailwind theme bridge (`@theme inline`):",
                    cn: "Tailwind 主题桥接（`@theme inline`）：",
                },
                DocBlock::Prose {
                    en: "`themes/shared/theme.css` maps semantic variables to Tailwind tokens (`--color-*`, `--radius-*`, `--ease-*`). Calculated colors reference underlying vars (e.g. `--surface-hover`, `--accent-soft`) from `variables.css` - they are not inlined with `color-mix()` in this file:",
                    cn: "`themes/shared/theme.css` 将语义化变量映射为 Tailwind 令牌（`--color-*`、`--radius-*`、`--ease-*`）。计算颜色引用的是 `variables.css` 中的底层变量（例如 `--surface-hover`、`--accent-soft`），它们并不会在该文件中通过 `color-mix()` 内联展开：",
                },
                DocBlock::Prose {
                    en: "<CollapsibleCode lang=\"css\" code={`  @theme inline {",
                    cn: "<CollapsibleCode lang=\"css\" code={`  @theme inline {",
                },
                DocBlock::Prose {
                    en: "--color-background: var(--background);",
                    cn: "--color-background: var(--background);",
                },
                DocBlock::Prose {
                    en: "--color-foreground: var(--foreground);",
                    cn: "--color-foreground: var(--foreground);",
                },
                DocBlock::Prose {
                    en: "--color-surface: var(--surface);",
                    cn: "--color-surface: var(--surface);",
                },
                DocBlock::Prose {
                    en: "--color-surface-foreground: var(--surface-foreground);",
                    cn: "--color-surface-foreground: var(--surface-foreground);",
                },
                DocBlock::Prose {
                    en: "--color-surface-hover: var(--surface-hover);",
                    cn: "--color-surface-hover: var(--surface-hover);",
                },
                DocBlock::Prose {
                    en: "--color-surface-secondary: var(--surface-secondary);",
                    cn: "--color-surface-secondary: var(--surface-secondary);",
                },
                DocBlock::Prose {
                    en: "--color-surface-secondary-foreground: var(--surface-secondary-foreground);",
                    cn: "--color-surface-secondary-foreground: var(--surface-secondary-foreground);",
                },
                DocBlock::Prose {
                    en: "--color-surface-tertiary: var(--surface-tertiary);",
                    cn: "--color-surface-tertiary: var(--surface-tertiary);",
                },
                DocBlock::Prose {
                    en: "--color-surface-tertiary-foreground: var(--surface-tertiary-foreground);",
                    cn: "--color-surface-tertiary-foreground: var(--surface-tertiary-foreground);",
                },
                DocBlock::Prose {
                    en: "--color-overlay: var(--overlay);",
                    cn: "--color-overlay: var(--overlay);",
                },
                DocBlock::Prose {
                    en: "--color-overlay-foreground: var(--overlay-foreground);",
                    cn: "--color-overlay-foreground: var(--overlay-foreground);",
                },
                DocBlock::Prose {
                    en: "--color-muted: var(--muted);",
                    cn: "--color-muted: var(--muted);",
                },
                DocBlock::Prose {
                    en: "--color-accent: var(--accent);",
                    cn: "--color-accent: var(--accent);",
                },
                DocBlock::Prose {
                    en: "--color-accent-foreground: var(--accent-foreground);",
                    cn: "--color-accent-foreground: var(--accent-foreground);",
                },
                DocBlock::Prose {
                    en: "--color-segment: var(--segment);",
                    cn: "--color-segment: var(--segment);",
                },
                DocBlock::Prose {
                    en: "--color-segment-foreground: var(--segment-foreground);",
                    cn: "--color-segment-foreground: var(--segment-foreground);",
                },
                DocBlock::Prose {
                    en: "--color-border: var(--border);",
                    cn: "--color-border: var(--border);",
                },
                DocBlock::Prose {
                    en: "--color-separator: var(--separator);",
                    cn: "--color-separator: var(--separator);",
                },
                DocBlock::Prose {
                    en: "--color-focus: var(--focus);",
                    cn: "--color-focus: var(--focus);",
                },
                DocBlock::Prose {
                    en: "--color-link: var(--link);",
                    cn: "--color-link: var(--link);",
                },
                DocBlock::Prose {
                    en: "--color-default: var(--default);",
                    cn: "--color-default: var(--default);",
                },
                DocBlock::Prose {
                    en: "--color-default-foreground: var(--default-foreground);",
                    cn: "--color-default-foreground: var(--default-foreground);",
                },
                DocBlock::Prose {
                    en: "--color-success: var(--success);",
                    cn: "--color-success: var(--success);",
                },
                DocBlock::Prose {
                    en: "--color-success-foreground: var(--success-foreground);",
                    cn: "--color-success-foreground: var(--success-foreground);",
                },
                DocBlock::Prose {
                    en: "--color-warning: var(--warning);",
                    cn: "--color-warning: var(--warning);",
                },
                DocBlock::Prose {
                    en: "--color-warning-foreground: var(--warning-foreground);",
                    cn: "--color-warning-foreground: var(--warning-foreground);",
                },
                DocBlock::Prose {
                    en: "--color-danger: var(--danger);",
                    cn: "--color-danger: var(--danger);",
                },
                DocBlock::Prose {
                    en: "--color-danger-foreground: var(--danger-foreground);",
                    cn: "--color-danger-foreground: var(--danger-foreground);",
                },
                DocBlock::Prose {
                    en: "--color-backdrop: var(--backdrop);",
                    cn: "--color-backdrop: var(--backdrop);",
                },
                DocBlock::Prose {
                    en: "--shadow-surface: var(--surface-shadow);",
                    cn: "--shadow-surface: var(--surface-shadow);",
                },
                DocBlock::Prose {
                    en: "--shadow-overlay: var(--overlay-shadow);",
                    cn: "--shadow-overlay: var(--overlay-shadow);",
                },
                DocBlock::Prose {
                    en: "--shadow-field: var(--field-shadow);",
                    cn: "--shadow-field: var(--field-shadow);",
                },
                DocBlock::Prose {
                    en: "/* Form Field Tokens */",
                    cn: "/* 表单字段令牌 */",
                },
                DocBlock::Prose {
                    en: "--color-field: var(--field-background, var(--default));",
                    cn: "--color-field: var(--field-background, var(--default));",
                },
                DocBlock::Prose {
                    en: "--color-field-hover: var(--field-hover);",
                    cn: "--color-field-hover: var(--field-hover);",
                },
                DocBlock::Prose {
                    en: "--color-field-foreground: var(--field-foreground, var(--foreground));",
                    cn: "--color-field-foreground: var(--field-foreground, var(--foreground));",
                },
                DocBlock::Prose {
                    en: "--color-field-placeholder: var(--field-placeholder, var(--muted));",
                    cn: "--color-field-placeholder: var(--field-placeholder, var(--muted));",
                },
                DocBlock::Prose {
                    en: "--color-field-border: var(--field-border, var(--border));",
                    cn: "--color-field-border: var(--field-border, var(--border));",
                },
                DocBlock::Prose {
                    en: "--radius-field: var(--field-radius, calc(var(--radius) * 1.5));",
                    cn: "--radius-field: var(--field-radius, calc(var(--radius) * 1.5));",
                },
                DocBlock::Prose {
                    en: "--border-width-field: var(--field-border-width, var(--border-width));",
                    cn: "--border-width-field: var(--field-border-width, var(--border-width));",
                },
                DocBlock::Prose {
                    en: "/* Color Tokens */",
                    cn: "/* 颜色令牌 */",
                },
                DocBlock::Prose {
                    en: "--color-background-secondary: var(--background-secondary);",
                    cn: "--color-background-secondary: var(--background-secondary);",
                },
                DocBlock::Prose {
                    en: "--color-background-tertiary: var(--background-tertiary);",
                    cn: "--color-background-tertiary: var(--background-tertiary);",
                },
                DocBlock::Prose {
                    en: "--color-background-inverse: var(--background-inverse);",
                    cn: "--color-background-inverse: var(--background-inverse);",
                },
                DocBlock::Prose {
                    en: "--color-default-hover: var(--default-hover);",
                    cn: "--color-default-hover: var(--default-hover);",
                },
                DocBlock::Prose {
                    en: "--color-accent-hover: var(--accent-hover);",
                    cn: "--color-accent-hover: var(--accent-hover);",
                },
                DocBlock::Prose {
                    en: "--color-success-hover: var(--success-hover);",
                    cn: "--color-success-hover: var(--success-hover);",
                },
                DocBlock::Prose {
                    en: "--color-warning-hover: var(--warning-hover);",
                    cn: "--color-warning-hover: var(--warning-hover);",
                },
                DocBlock::Prose {
                    en: "--color-danger-hover: var(--danger-hover);",
                    cn: "--color-danger-hover: var(--danger-hover);",
                },
                DocBlock::Prose {
                    en: "/* Form Field Colors */",
                    cn: "/* 表单字段颜色 */",
                },
                DocBlock::Prose {
                    en: "--color-field-focus: var(--field-focus);",
                    cn: "--color-field-focus: var(--field-focus);",
                },
                DocBlock::Prose {
                    en: "--color-field-border-hover: var(--field-border-hover);",
                    cn: "--color-field-border-hover: var(--field-border-hover);",
                },
                DocBlock::Prose {
                    en: "--color-field-border-focus: var(--field-border-focus);",
                    cn: "--color-field-border-focus: var(--field-border-focus);",
                },
                DocBlock::Prose {
                    en: "/* Soft Colors */",
                    cn: "/* 柔和（Soft）颜色 */",
                },
                DocBlock::Prose {
                    en: "--color-default-soft: var(--default-soft);",
                    cn: "--color-default-soft: var(--default-soft);",
                },
                DocBlock::Prose {
                    en: "--color-default-soft-foreground: var(--default-soft-foreground);",
                    cn: "--color-default-soft-foreground: var(--default-soft-foreground);",
                },
                DocBlock::Prose {
                    en: "--color-default-soft-hover: var(--default-soft-hover);",
                    cn: "--color-default-soft-hover: var(--default-soft-hover);",
                },
                DocBlock::Prose {
                    en: "/* Fill Colors */",
                    cn: "/* 填充（Fill）颜色 */",
                },
                DocBlock::Prose {
                    en: "--color-fill: var(--fill);",
                    cn: "--color-fill: var(--fill);",
                },
                DocBlock::Prose {
                    en: "--color-fill-hover: var(--fill-hover);",
                    cn: "--color-fill-hover: var(--fill-hover);",
                },
                DocBlock::Prose {
                    en: "--color-accent-soft: var(--accent-soft);",
                    cn: "--color-accent-soft: var(--accent-soft);",
                },
                DocBlock::Prose {
                    en: "--color-accent-soft-foreground: var(--accent-soft-foreground);",
                    cn: "--color-accent-soft-foreground: var(--accent-soft-foreground);",
                },
                DocBlock::Prose {
                    en: "--color-accent-soft-hover: var(--accent-soft-hover);",
                    cn: "--color-accent-soft-hover: var(--accent-soft-hover);",
                },
                DocBlock::Prose {
                    en: "--color-danger-soft: var(--danger-soft);",
                    cn: "--color-danger-soft: var(--danger-soft);",
                },
                DocBlock::Prose {
                    en: "--color-danger-soft-foreground: var(--danger-soft-foreground);",
                    cn: "--color-danger-soft-foreground: var(--danger-soft-foreground);",
                },
                DocBlock::Prose {
                    en: "--color-danger-soft-hover: var(--danger-soft-hover);",
                    cn: "--color-danger-soft-hover: var(--danger-soft-hover);",
                },
                DocBlock::Prose {
                    en: "--color-warning-soft: var(--warning-soft);",
                    cn: "--color-warning-soft: var(--warning-soft);",
                },
                DocBlock::Prose {
                    en: "--color-warning-soft-foreground: var(--warning-soft-foreground);",
                    cn: "--color-warning-soft-foreground: var(--warning-soft-foreground);",
                },
                DocBlock::Prose {
                    en: "--color-warning-soft-hover: var(--warning-soft-hover);",
                    cn: "--color-warning-soft-hover: var(--warning-soft-hover);",
                },
                DocBlock::Prose {
                    en: "--color-success-soft: var(--success-soft);",
                    cn: "--color-success-soft: var(--success-soft);",
                },
                DocBlock::Prose {
                    en: "--color-success-soft-foreground: var(--success-soft-foreground);",
                    cn: "--color-success-soft-foreground: var(--success-soft-foreground);",
                },
                DocBlock::Prose {
                    en: "--color-success-soft-hover: var(--success-soft-hover);",
                    cn: "--color-success-soft-hover: var(--success-soft-hover);",
                },
                DocBlock::Prose {
                    en: "/* Separator Colors - Levels */",
                    cn: "/* 分隔线颜色 - 层级 */",
                },
                DocBlock::Prose {
                    en: "--color-separator-secondary: var(--separator-secondary);",
                    cn: "--color-separator-secondary: var(--separator-secondary);",
                },
                DocBlock::Prose {
                    en: "--color-separator-tertiary: var(--separator-tertiary);",
                    cn: "--color-separator-tertiary: var(--separator-tertiary);",
                },
                DocBlock::Prose {
                    en: "/* Border Colors - Levels */",
                    cn: "/* 边框颜色 - 层级 */",
                },
                DocBlock::Prose {
                    en: "--color-border-secondary: var(--border-secondary);",
                    cn: "--color-border-secondary: var(--border-secondary);",
                },
                DocBlock::Prose {
                    en: "--color-border-tertiary: var(--border-tertiary);",
                    cn: "--color-border-tertiary: var(--border-tertiary);",
                },
                DocBlock::Prose {
                    en: "/* Radius and default sizes - defaults can change by just changing the --radius */",
                    cn: "/* 圆角与默认尺寸 - 只需更改 --radius 即可调整默认值 */",
                },
                DocBlock::Prose {
                    en: "--radius-xs: calc(var(--radius) * 0.25); /* 0.125rem (2px) */",
                    cn: "--radius-xs: calc(var(--radius) * 0.25); /* 0.125rem (2px) */",
                },
                DocBlock::Prose {
                    en: "--radius-sm: calc(var(--radius) * 0.5); /* 0.25rem (4px) */",
                    cn: "--radius-sm: calc(var(--radius) * 0.5); /* 0.25rem (4px) */",
                },
                DocBlock::Prose {
                    en: "--radius-md: calc(var(--radius) * 0.75); /* 0.375rem (6px) */",
                    cn: "--radius-md: calc(var(--radius) * 0.75); /* 0.375rem (6px) */",
                },
                DocBlock::Prose {
                    en: "--radius-lg: calc(var(--radius) * 1); /* 0.5rem (8px) */",
                    cn: "--radius-lg: calc(var(--radius) * 1); /* 0.5rem (8px) */",
                },
                DocBlock::Prose {
                    en: "--radius-xl: calc(var(--radius) * 1.5); /* 0.75rem (12px) */",
                    cn: "--radius-xl: calc(var(--radius) * 1.5); /* 0.75rem (12px) */",
                },
                DocBlock::Prose {
                    en: "--radius-2xl: calc(var(--radius) * 2); /* 1rem (16px) */",
                    cn: "--radius-2xl: calc(var(--radius) * 2); /* 1rem (16px) */",
                },
                DocBlock::Prose {
                    en: "--radius-3xl: calc(var(--radius) * 3); /* 1.5rem (24px) */",
                    cn: "--radius-3xl: calc(var(--radius) * 3); /* 1.5rem (24px) */",
                },
                DocBlock::Prose {
                    en: "--radius-4xl: calc(var(--radius) * 4); /* 2rem (32px) */",
                    cn: "--radius-4xl: calc(var(--radius) * 4); /* 2rem (32px) */",
                },
                DocBlock::Prose {
                    en: "/* Transition Timing Functions  */",
                    cn: "/* 过渡缓动函数 */",
                },
                DocBlock::Prose {
                    en: "--ease-smooth: ease; /* same as transition: ease; */",
                    cn: "--ease-smooth: ease; /* 等同于 transition: ease; */",
                },
                DocBlock::Prose {
                    en: "/* These custom curves are made by https://twitter.com/bdc */",
                    cn: "/* 这些自定义曲线由 https://twitter.com/bdc 制作 */",
                },
                DocBlock::Prose {
                    en: "/* From smoother to faster */",
                    cn: "/* 由平缓到快速 */",
                },
                DocBlock::Prose {
                    en: "--ease-in-quad: cubic-bezier(0.55, 0.085, 0.68, 0.53);",
                    cn: "--ease-in-quad: cubic-bezier(0.55, 0.085, 0.68, 0.53);",
                },
                DocBlock::Prose {
                    en: "--ease-in-cubic: cubic-bezier(0.55, 0.055, 0.675, 0.19);",
                    cn: "--ease-in-cubic: cubic-bezier(0.55, 0.055, 0.675, 0.19);",
                },
                DocBlock::Prose {
                    en: "--ease-in-quart: cubic-bezier(0.895, 0.03, 0.685, 0.22);",
                    cn: "--ease-in-quart: cubic-bezier(0.895, 0.03, 0.685, 0.22);",
                },
                DocBlock::Prose {
                    en: "--ease-in-quint: cubic-bezier(0.755, 0.05, 0.855, 0.06);",
                    cn: "--ease-in-quint: cubic-bezier(0.755, 0.05, 0.855, 0.06);",
                },
                DocBlock::Prose {
                    en: "--ease-in-expo: cubic-bezier(0.95, 0.05, 0.795, 0.035);",
                    cn: "--ease-in-expo: cubic-bezier(0.95, 0.05, 0.795, 0.035);",
                },
                DocBlock::Prose {
                    en: "--ease-in-circ: cubic-bezier(0.6, 0.04, 0.98, 0.335);",
                    cn: "--ease-in-circ: cubic-bezier(0.6, 0.04, 0.98, 0.335);",
                },
                DocBlock::Prose {
                    en: "/* From slower to faster */",
                    cn: "/* 由慢到快 */",
                },
                DocBlock::Prose {
                    en: "--ease-out-quad: cubic-bezier(0.25, 0.46, 0.45, 0.94);",
                    cn: "--ease-out-quad: cubic-bezier(0.25, 0.46, 0.45, 0.94);",
                },
                DocBlock::Prose {
                    en: "--ease-out-cubic: cubic-bezier(0.215, 0.61, 0.355, 1);",
                    cn: "--ease-out-cubic: cubic-bezier(0.215, 0.61, 0.355, 1);",
                },
                DocBlock::Prose {
                    en: "--ease-out-quart: cubic-bezier(0.165, 0.84, 0.44, 1);",
                    cn: "--ease-out-quart: cubic-bezier(0.165, 0.84, 0.44, 1);",
                },
                DocBlock::Prose {
                    en: "--ease-out-quint: cubic-bezier(0.23, 1, 0.32, 1);",
                    cn: "--ease-out-quint: cubic-bezier(0.23, 1, 0.32, 1);",
                },
                DocBlock::Prose {
                    en: "--ease-out-expo: cubic-bezier(0.19, 1, 0.22, 1);",
                    cn: "--ease-out-expo: cubic-bezier(0.19, 1, 0.22, 1);",
                },
                DocBlock::Prose {
                    en: "--ease-out-circ: cubic-bezier(0.075, 0.82, 0.165, 1);",
                    cn: "--ease-out-circ: cubic-bezier(0.075, 0.82, 0.165, 1);",
                },
                DocBlock::Prose {
                    en: "/* Custom smooth-out curve: fast start, smooth stop - Apple style */",
                    cn: "/* 自定义的平滑收尾曲线：快速启动、平滑结束，Apple 风格 */",
                },
                DocBlock::Prose {
                    en: "--ease-out-fluid: cubic-bezier(0.32, 0.72, 0, 1);",
                    cn: "--ease-out-fluid: cubic-bezier(0.32, 0.72, 0, 1);",
                },
                DocBlock::Prose {
                    en: "/* From slower to faster */",
                    cn: "/* 由慢到快 */",
                },
                DocBlock::Prose {
                    en: "--ease-in-out-quad: cubic-bezier(0.455, 0.03, 0.515, 0.955);",
                    cn: "--ease-in-out-quad: cubic-bezier(0.455, 0.03, 0.515, 0.955);",
                },
                DocBlock::Prose {
                    en: "--ease-in-out-cubic: cubic-bezier(0.645, 0.045, 0.355, 1);",
                    cn: "--ease-in-out-cubic: cubic-bezier(0.645, 0.045, 0.355, 1);",
                },
                DocBlock::Prose {
                    en: "--ease-in-out-quart: cubic-bezier(0.77, 0, 0.175, 1);",
                    cn: "--ease-in-out-quart: cubic-bezier(0.77, 0, 0.175, 1);",
                },
                DocBlock::Prose {
                    en: "--ease-in-out-quint: cubic-bezier(0.86, 0, 0.07, 1);",
                    cn: "--ease-in-out-quint: cubic-bezier(0.86, 0, 0.07, 1);",
                },
                DocBlock::Prose {
                    en: "--ease-in-out-expo: cubic-bezier(1, 0, 0, 1);",
                    cn: "--ease-in-out-expo: cubic-bezier(1, 0, 0, 1);",
                },
                DocBlock::Prose {
                    en: "--ease-in-out-circ: cubic-bezier(0.785, 0.135, 0.15, 0.86);",
                    cn: "--ease-in-out-circ: cubic-bezier(0.785, 0.135, 0.15, 0.86);",
                },
                DocBlock::Prose {
                    en: "/* Linear */",
                    cn: "/* 线性 */",
                },
                DocBlock::Prose {
                    en: "--ease-linear: linear;",
                    cn: "--ease-linear: linear;",
                },
                DocBlock::Prose {
                    en: "/* Animations */",
                    cn: "/* 动画 */",
                },
                DocBlock::Prose {
                    en: "--animate-spin-fast: spin 0.75s linear infinite;",
                    cn: "--animate-spin-fast: spin 0.75s linear infinite;",
                },
                DocBlock::Prose {
                    en: "--animate-skeleton: skeleton 2s linear infinite;",
                    cn: "--animate-skeleton: skeleton 2s linear infinite;",
                },
                DocBlock::Prose {
                    en: "--animate-caret-blink: caret-blink 1.2s ease-out infinite;",
                    cn: "--animate-caret-blink: caret-blink 1.2s ease-out infinite;",
                },
                DocBlock::Prose {
                    en: "@keyframes skeleton {",
                    cn: "@keyframes skeleton {",
                },
                DocBlock::Prose {
                    en: "100% {",
                    cn: "100% {",
                },
                DocBlock::Prose {
                    en: "transform: translateX(200%);",
                    cn: "transform: translateX(200%);",
                },
                DocBlock::Prose { en: "}", cn: "}" },
                DocBlock::Prose { en: "}", cn: "}" },
                DocBlock::Prose {
                    en: "@keyframes caret-blink {",
                    cn: "@keyframes caret-blink {",
                },
                DocBlock::Prose {
                    en: "0%,",
                    cn: "0%,",
                },
                DocBlock::Prose {
                    en: "70%,",
                    cn: "70%,",
                },
                DocBlock::Prose {
                    en: "100% {",
                    cn: "100% {",
                },
                DocBlock::Prose {
                    en: "opacity: 1;",
                    cn: "opacity: 1;",
                },
                DocBlock::Prose { en: "}", cn: "}" },
                DocBlock::Prose {
                    en: "20%,",
                    cn: "20%,",
                },
                DocBlock::Prose {
                    en: "50% {",
                    cn: "50% {",
                },
                DocBlock::Prose {
                    en: "opacity: 0;",
                    cn: "opacity: 0;",
                },
                DocBlock::Prose { en: "}", cn: "}" },
                DocBlock::Prose { en: "}", cn: "}" },
                DocBlock::Prose { en: "}", cn: "}" },
                DocBlock::Prose { en: "`}", cn: "`}" },
                DocBlock::Prose { en: "/>", cn: "/>" },
                DocBlock::Prose {
                    en: "Form controls rely on `--field-*` theme variables. Hover, focus, and border variants are defined under Calculated Colors in `variables.css` and mapped to Tailwind in `theme.css` (e.g. `--color-field-hover: var(--field-hover)`). Override `--field-background`, `--field-hover`, and related tokens in your theme to restyle inputs, checkboxes, radios, and OTP slots without affecting surfaces like buttons or cards.",
                    cn: "表单控件依赖 `--field-*` 主题变量。悬停、聚焦及边框变体定义于 `variables.css` 的 Calculated Colors 区块中，并在 `theme.css` 中映射到 Tailwind 令牌（例如 `--color-field-hover: var(--field-hover)`）。在你的主题中覆盖 `--field-background`、`--field-hover` 及相关令牌，即可重新设计输入框、复选框、单选框和 OTP 输入槽的样式，而不会影响按钮或卡片等表面（surface）。",
                },
                DocBlock::Prose {
                    en: "The `secondary` variant of each field and the Tabs track use `--fill` instead: `--foreground` at low opacity. Because it is translucent, it keeps the same contrast on `--background` and inside cards, so the same variant works in both places. Override `--fill` and `--fill-hover` to make these insets stronger or softer.",
                    cn: "各表单控件的 `secondary` 变体以及 Tabs 的轨道改用 `--fill`：即低不透明度的 `--foreground`。由于它是半透明的，在 `--background` 上和卡片内都能保持相同的对比度，因此同一变体可以在两处使用。覆盖 `--fill` 和 `--fill-hover` 即可让这些内嵌区域更深或更浅。",
                },
                DocBlock::H2 {
                    en: "Scrollbars",
                    cn: "滚动条",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "HeroUI applies a shared scrollbar style to component scroll areas (tables, popovers, drawers, and similar). Scrollbars use standard CSS properties (`scrollbar-width`, `scrollbar-color`, `scrollbar-gutter`): no `::-webkit-scrollbar` overrides.",
                    cn: "HeroUI 为组件中的滚动区域（表格、弹出框、抽屉等）应用统一的滚动条样式。滚动条使用标准 CSS 属性（`scrollbar-width`、`scrollbar-color`、`scrollbar-gutter`），不再依赖 `::-webkit-scrollbar` 覆盖。",
                },
                DocBlock::Prose {
                    en: "Modes: set `data-scrollbar` on `<html>`, a component root, or a scroll slot:",
                    cn: "模式：在 `<html>`、组件根元素或滚动插槽上设置 `data-scrollbar`：",
                },
                DocBlock::Table {
                    headers_en: &["Mode", "`data-scrollbar`", "Behavior"],
                    headers_cn: &["模式", "`data-scrollbar`", "行为"],
                    rows_en: &[
                        &[
                            "HeroUI thin",
                            "*(unset)* or `thin`",
                            "Thin thumb from theme tokens",
                        ],
                        &["OS / browser", "`default`", "Native scrollbars (`auto`)"],
                        &[
                            "Hidden",
                            "`none`",
                            "No visible scrollbar (`scrollbar-width: none`)",
                        ],
                    ],
                    rows_cn: &[
                        &[
                            "HeroUI 纤细",
                            "*（未设置）* 或 `thin`",
                            "使用主题令牌呈现的纤细滑块",
                        ],
                        &["操作系统 / 浏览器", "`default`", "原生滚动条（`auto`）"],
                        &["隐藏", "`none`", "不显示滚动条（`scrollbar-width: none`）"],
                    ],
                },
                DocBlock::Code {
                    lang: "html",
                    code: "<!-- Native scrollbars everywhere -->\n<html data-scrollbar=\"default\">\n\n<!-- Restore HeroUI scrollbars in one subtree -->\n<main data-scrollbar=\"thin\">\n  ...\n</main>\n\n<!-- Hide scrollbars in one subtree (e.g. a popover) -->\n<div data-scrollbar=\"none\">\n  ...\n</div>",
                },
                DocBlock::Prose {
                    en: "Theme variables: defined in light and dark theme blocks in `variables.css`:",
                    cn: "主题变量：在 `variables.css` 的浅色与深色主题区块中定义：",
                },
                DocBlock::Table {
                    headers_en: &["Variable", "Description"],
                    headers_cn: &["变量", "描述"],
                    rows_en: &[
                        &[
                            "`--scrollbar-thumb`",
                            "Thumb color (default: 15% `--foreground` via `color-mix`)",
                        ],
                        &[
                            "`--scrollbar-track`",
                            "Track color (default: `transparent`)",
                        ],
                        &["`--scrollbar-gutter`", "Gutter (default: `auto`)"],
                        &["`--scrollbar-width`", "`scrollbar-width` (default: `thin`)"],
                        &[
                            "`--scrollbar-color`",
                            "`scrollbar-color` (default: thumb + track)",
                        ],
                        &["`--scrollbar`", "Legacy alias of `--scrollbar-thumb`"],
                    ],
                    rows_cn: &[
                        &[
                            "`--scrollbar-thumb`",
                            "滑块颜色（默认通过 `color-mix` 混入 15% 的 `--foreground`）",
                        ],
                        &["`--scrollbar-track`", "轨道颜色（默认 `transparent`）"],
                        &["`--scrollbar-gutter`", "滚动条间隙（默认 `auto`）"],
                        &[
                            "`--scrollbar-width`",
                            "`scrollbar-width` 属性（默认 `thin`）",
                        ],
                        &[
                            "`--scrollbar-color`",
                            "`scrollbar-color` 属性（默认为滑块颜色 + 轨道颜色）",
                        ],
                        &["`--scrollbar`", "`--scrollbar-thumb` 的旧版别名"],
                    ],
                },
                DocBlock::Prose {
                    en: "Customize globally:",
                    cn: "全局自定义：",
                },
                DocBlock::Code {
                    lang: "css",
                    code: "/* app/globals.css */\n:root {\n  --scrollbar-thumb: color-mix(in oklch, var(--accent) 30%, transparent);\n  --scrollbar-gutter: auto;\n}",
                },
                DocBlock::Prose {
                    en: "Per scroll slot: pass `data-scrollbar` on a component or override tokens on a wrapper:",
                    cn: "按滚动插槽：在组件上传入 `data-scrollbar`，或在外层包裹元素上覆盖相关令牌：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "<Table data-scrollbar=\"default\">\n  ...\n</Table>\n\n<Drawer.Content data-scrollbar=\"thin\" />\n\n<Calendar.YearPickerGrid data-scrollbar=\"none\" />",
                },
                DocBlock::Prose {
                    en: "Custom overflow areas: use the `scrollbar`, `scrollbar-thin`, `scrollbar-default`, or `scrollbar-none` utilities from `@heroui/styles` on your own elements. See Styling for class-based overrides.",
                    cn: "自定义溢出区域：在自己的元素上使用 `@heroui/styles` 提供的 `scrollbar`、`scrollbar-thin`、`scrollbar-default` 或 `scrollbar-none` 工具类。基于类的覆盖方式详见 样式。",
                },
                DocBlock::Prose {
                    en: "> Note: Some components hide scrollbars by default (date picker popovers, color picker, secondary tabs). Nested scroll slots (e.g. the calendar year picker inside a date picker) keep HeroUI scrollbars because `scrollbar-none` only affects the element it is applied to, not descendants using `@apply scrollbar`.",
                    cn: "> 注意：部分组件默认隐藏滚动条（日期选择器弹出框、颜色选择器、次级标签页）。嵌套的滚动插槽（例如日期选择器内部的日历年份选择器）会保留 HeroUI 滚动条，因为 `scrollbar-none` 只作用于其所在的元素本身，不会影响使用 `@apply scrollbar` 的后代元素。",
                },
                DocBlock::H2 {
                    en: "Vibrant Palette",
                    cn: "资源",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "By default, HeroUI uses accessible soft foreground colors that mix the semantic color with the foreground for better contrast. If you prefer more saturated, vibrant soft foreground colors, add the `data-vibrant-palette` attribute to your root element:",
                    cn: "By default, HeroUI uses accessible soft foreground colors that mix the semantic color with the foreground for better contrast. If you prefer more saturated, vibrant soft foreground colors, add the `data-vibrant-palette` attribute to your root element:",
                },
                DocBlock::Code {
                    lang: "html",
                    code: "<html data-vibrant-palette=\"true\">",
                },
                DocBlock::Prose {
                    en: "This switches all `*-soft-foreground` variables (accent, success, warning, danger) to use 92% of the semantic color with only 8% foreground mixed in: closer to the raw color but with a slight contrast boost.",
                    cn: "This switches all `*-soft-foreground` variables (accent, success, warning, danger) to use 92% of the semantic color with only 8% foreground mixed in: closer to the raw color but with a slight contrast boost.",
                },
                DocBlock::Table {
                    headers_en: &["Mode", "Accessible (default)", "Vibrant"],
                    headers_cn: &["Mode", "Accessible (default)", "Vibrant"],
                    rows_en: &[&[
                        "Soft foreground",
                        "`color-mix(color 70-80%, foreground 30-40%)`",
                        "`color-mix(color 92%, foreground 8%)`",
                    ]],
                    rows_cn: &[&[
                        "Soft foreground",
                        "`color-mix(color 70-80%, foreground 30-40%)`",
                        "`color-mix(color 92%, foreground 8%)`",
                    ]],
                },
                DocBlock::Prose {
                    en: "The vibrant palette prioritizes visual saturation over contrast. It may not meet WCAG accessibility guidelines for some color combinations, especially with lighter accent colors.",
                    cn: "The vibrant palette prioritizes visual saturation over contrast. It may not meet WCAG accessibility guidelines for some color combinations, especially with lighter accent colors.",
                },
                DocBlock::Prose {
                    en: "You can also enable vibrant palette in the Theme Builder via the \"Vibrant palette\" toggle in the theme popover.",
                    cn: "You can also enable vibrant palette in the Theme Builder via the \"Vibrant palette\" toggle in the theme popover.",
                },
                DocBlock::H2 {
                    en: "Resources",
                    cn: "Resources",
                    toc: true,
                },
                DocBlock::Bullet {
                    en: "Colors Documentation",
                    cn: "Colors Documentation",
                },
                DocBlock::Bullet {
                    en: "Styling Guide",
                    cn: "Styling Guide",
                },
                DocBlock::Bullet {
                    en: "Tailwind CSS v4 Theming",
                    cn: "Tailwind CSS v4 Theming",
                },
                DocBlock::Bullet {
                    en: "BEM Methodology",
                    cn: "BEM Methodology",
                },
                DocBlock::Bullet {
                    en: "OKLCH Color Tool",
                    cn: "OKLCH Color Tool",
                },
            ],
        }),
        "handbook-dark-mode" => Some(&ComponentDoc {
            toc: &[
                TocItem {
                    en: "Next.js with next-themes",
                    cn: "在 Next.js 中使用 next-themes",
                    is_h3: false,
                },
                TocItem {
                    en: "Install next-themes",
                    cn: "安装 next-themes",
                    is_h3: true,
                },
                TocItem {
                    en: "App Router",
                    cn: "App Router",
                    is_h3: true,
                },
                TocItem {
                    en: "Theme switcher",
                    cn: "主题切换器",
                    is_h3: true,
                },
                TocItem {
                    en: "Pages Router",
                    cn: "Pages Router",
                    is_h3: true,
                },
                TocItem {
                    en: "Using custom theme names",
                    cn: "使用自定义主题名称",
                    is_h3: false,
                },
                TocItem {
                    en: "React with useTheme",
                    cn: "在 React 中使用 useTheme",
                    is_h3: false,
                },
                TocItem {
                    en: "Styling for both themes",
                    cn: "同时为两种主题设置样式",
                    is_h3: false,
                },
            ],
            blocks: &[
                DocBlock::Prose {
                    en: "HeroUI dark mode is CSS-driven. Components read theme variables from the root element, so you do not need a HeroUI provider. Add the `dark` class or `data-theme=\"dark\"` to `<html>` and HeroUI will apply the dark theme.",
                    cn: "HeroUI 的深色模式由 CSS 驱动。组件会从根元素读取主题变量，因此你不需要使用 HeroUI Provider。只需在 `<html>` 上添加 `dark` 类或 `data-theme=\"dark\"`，HeroUI 就会应用深色主题。",
                },
                DocBlock::Code {
                    lang: "html",
                    code: "<html class=\"dark\" data-theme=\"dark\">\n  <body class=\"bg-background text-foreground\">\n    <!-- Your app -->\n  </body>\n</html>",
                },
                DocBlock::Prose {
                    en: "Keep the `bg-background` and `text-foreground` classes on your app shell so the page canvas changes with the active theme.",
                    cn: "请保持你的应用根元素上有 `bg-background` 与 `text-foreground` 类，这样页面画布才会随着当前主题变化。",
                },
                DocBlock::Prose {
                    en: "HeroUI's built-in light and dark themes respond to both `.light` / `.dark` classes and `data-theme=\"light\"` / `data-theme=\"dark\"` attributes. If you set both manually, keep the values in sync.",
                    cn: "HeroUI 内置的浅色和深色主题同时响应 `.light` / `.dark` 类以及 `data-theme=\"light\"` / `data-theme=\"dark\"` 属性。如果你手动同时设置两者，请确保它们的值保持一致。",
                },
                DocBlock::H2 {
                    en: "Next.js with next-themes",
                    cn: "在 Next.js 中使用 next-themes",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Use next-themes when you need theme persistence, system preference support, and no flash before hydration in a Next.js app.",
                    cn: "当你在 Next.js 应用中需要主题持久化、系统偏好支持，并希望在水合（hydration）前不出现闪烁时，请使用 next-themes。",
                },
                DocBlock::H3 {
                    en: "Install next-themes",
                    cn: "安装 next-themes",
                    toc: true,
                },
                DocBlock::Code {
                    lang: "bash",
                    code: "    npm i next-themes",
                },
                DocBlock::Code {
                    lang: "bash",
                    code: "    pnpm add next-themes",
                },
                DocBlock::Code {
                    lang: "bash",
                    code: "    yarn add next-themes",
                },
                DocBlock::Code {
                    lang: "bash",
                    code: "    bun add next-themes",
                },
                DocBlock::H3 {
                    en: "App Router",
                    cn: "App Router",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Create a client provider for `next-themes`.",
                    cn: "为 `next-themes` 创建一个客户端 Provider。",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "// app/providers.tsx\n\"use client\";\n\nimport {ThemeProvider as NextThemesProvider} from \"next-themes\";\n\nexport function Providers({children}: {children: React.ReactNode}) {\n  return (\n    <NextThemesProvider\n      attribute=\"class\"\n      defaultTheme=\"system\"\n      enableSystem\n      disableTransitionOnChange\n    >\n      {children}\n    </NextThemesProvider>\n  );\n}",
                },
                DocBlock::Prose {
                    en: "Wrap your app with the provider from the root layout. Add `suppressHydrationWarning` to `<html>` because `next-themes` updates that element before hydration.",
                    cn: "在根布局中用该 Provider 包裹你的应用。请在 `<html>` 上添加 `suppressHydrationWarning`，因为 `next-themes` 会在水合之前更新该元素。",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "// app/layout.tsx\nimport \"./globals.css\";\n\nimport {Providers} from \"./providers\";\n\nexport default function RootLayout({children}: {children: React.ReactNode}) {\n  return (\n    <html lang=\"en\" suppressHydrationWarning>\n      <body className=\"bg-background text-foreground\">\n        <Providers>{children}</Providers>\n      </body>\n    </html>\n  );\n}",
                },
                DocBlock::H3 {
                    en: "Theme switcher",
                    cn: "主题切换器",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Use `useTheme` from `next-themes` inside a client component. Delay rendering until mount because the active theme is not known during SSR.",
                    cn: "在客户端组件中使用 `next-themes` 提供的 `useTheme`。请等到组件挂载后再渲染，因为在 SSR 期间无法得知当前激活的主题。",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "// app/components/theme-switcher.tsx\n\"use client\";\n\nimport {Button} from \"@heroui/react\";\nimport {useTheme} from \"next-themes\";\nimport {useEffect, useState} from \"react\";\n\nexport function ThemeSwitcher() {\n  const [mounted, setMounted] = useState(false);\n  const {resolvedTheme, setTheme, theme} = useTheme();\n\n  useEffect(() => {\n    setMounted(true);\n  }, []);\n\n  if (!mounted) return null;\n\n  const activeTheme = theme === \"system\" ? resolvedTheme : theme;\n\n  return (\n    <div className=\"flex items-center gap-2\">\n      <Button\n        variant={activeTheme === \"light\" ? \"primary\" : \"secondary\"}\n        onPress={() => setTheme(\"light\")}\n      >\n        Light\n      </Button>\n      <Button\n        variant={activeTheme === \"dark\" ? \"primary\" : \"secondary\"}\n        onPress={() => setTheme(\"dark\")}\n      >\n        Dark\n      </Button>\n      <Button variant={theme === \"system\" ? \"primary\" : \"secondary\"} onPress={() => setTheme(\"system\")}>\n        System\n      </Button>\n    </div>\n  );\n}",
                },
                DocBlock::H3 {
                    en: "Pages Router",
                    cn: "Pages Router",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "For `pages/`, wrap your application in `pages/_app.tsx`.",
                    cn: "如果使用 `pages/`，请在 `pages/_app.tsx` 中包裹你的应用。",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "// pages/_app.tsx\nimport \"@/styles/globals.css\";\n\nimport type {AppProps} from \"next/app\";\nimport {ThemeProvider as NextThemesProvider} from \"next-themes\";\n\nexport default function App({Component, pageProps}: AppProps) {\n  return (\n    <NextThemesProvider\n      attribute=\"class\"\n      defaultTheme=\"system\"\n      enableSystem\n      disableTransitionOnChange\n    >\n      <Component {...pageProps} />\n    </NextThemesProvider>\n  );\n}",
                },
                DocBlock::H2 {
                    en: "Using custom theme names",
                    cn: "使用自定义主题名称",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "The `attribute=\"class\"` setup works well for the built-in `light` and `dark` themes. If your custom theme CSS is written with `data-theme` selectors, configure `next-themes` to write `data-theme` instead.",
                    cn: "`attribute=\"class\"` 这套配置非常适合内置的 `light` 和 `dark` 主题。如果你的自定义主题 CSS 是基于 `data-theme` 选择器编写的，请改为让 `next-themes` 写入 `data-theme`。",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "<NextThemesProvider\n  attribute=\"data-theme\"\n  defaultTheme=\"system\"\n  enableSystem\n  themes={[\"light\", \"dark\", \"ocean\", \"ocean-dark\"]}\n>\n  {children}\n</NextThemesProvider>",
                },
                DocBlock::Prose {
                    en: "When you pass a custom `themes` list, include `\"light\"` and `\"dark\"` if you still want the built-in themes available.",
                    cn: "当你传入自定义的 `themes` 列表时，如果仍然希望保留内置主题，请将 `\"light\"` 和 `\"dark\"` 一并包含进去。",
                },
                DocBlock::H2 {
                    en: "React with useTheme",
                    cn: "在 React 中使用 useTheme",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Use HeroUI's `useTheme` hook when you are building a plain React app, such as Vite or Create React App, and do not need `next-themes`.",
                    cn: "当你正在构建一个普通的 React 应用（例如 Vite 或 Create React App），并且不需要 `next-themes` 时，可以使用 HeroUI 提供的 `useTheme` 钩子。",
                },
                DocBlock::Prose {
                    en: "The hook is exported from `@heroui/react`. It stores the selected theme in `localStorage`, resolves `\"system\"` from the user's OS preference, and applies both the class and `data-theme` attribute to `<html>`.",
                    cn: "该钩子从 `@heroui/react` 中导出。它会将当前选择的主题保存到 `localStorage`，根据用户的操作系统偏好解析 `\"system\"`，并同时把对应的类与 `data-theme` 属性应用到 `<html>` 上。",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "// src/components/theme-switcher.tsx\nimport {Button, useTheme} from \"@heroui/react\";\n\nexport function ThemeSwitcher() {\n  const {resolvedTheme, setTheme, theme} = useTheme(\"system\");\n\n  return (\n    <div className=\"flex items-center gap-2\">\n      <Button\n        variant={resolvedTheme === \"light\" ? \"primary\" : \"secondary\"}\n        onPress={() => setTheme(\"light\")}\n      >\n        Light\n      </Button>\n      <Button\n        variant={resolvedTheme === \"dark\" ? \"primary\" : \"secondary\"}\n        onPress={() => setTheme(\"dark\")}\n      >\n        Dark\n      </Button>\n      <Button variant={theme === \"system\" ? \"primary\" : \"secondary\"} onPress={() => setTheme(\"system\")}>\n        System\n      </Button>\n    </div>\n  );\n}",
                },
                DocBlock::Prose {
                    en: "Use one theme controller per app. In Next.js, prefer `next-themes` and its `useTheme` hook. In plain React apps, use `useTheme` from `@heroui/react`.",
                    cn: "每个应用只应使用一个主题控制器。在 Next.js 中，推荐使用 `next-themes` 及其 `useTheme` 钩子；在普通的 React 应用中，请使用 `@heroui/react` 提供的 `useTheme`。",
                },
                DocBlock::H2 {
                    en: "Styling for both themes",
                    cn: "同时为两种主题设置样式",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Theme-aware utilities work automatically because they read CSS variables:",
                    cn: "主题相关的工具类会自动生效，因为它们读取的是 CSS 变量：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "<main className=\"min-h-screen bg-background text-foreground\">\n  <section className=\"bg-surface text-surface-foreground shadow-surface\">\n    Theme-aware content\n  </section>\n</main>",
                },
                DocBlock::Prose {
                    en: "Use the `dark:` variant for one-off changes that only apply in dark mode:",
                    cn: "对于仅在深色模式下生效的一次性样式调整，请使用 `dark:` 变体：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "<div className=\"bg-background text-foreground dark:border-default\">\n  Custom dark-mode adjustment\n</div>",
                },
            ],
        }),
        "handbook-styling" => Some(&ComponentDoc {
            toc: &[
                TocItem {
                    en: "Basic Styling",
                    cn: "基础样式",
                    is_h3: false,
                },
                TocItem {
                    en: "Scrollbars",
                    cn: "滚动条",
                    is_h3: false,
                },
                TocItem {
                    en: "State-Based Styling",
                    cn: "基于状态的样式",
                    is_h3: false,
                },
                TocItem {
                    en: "Render Props",
                    cn: "渲染属性",
                    is_h3: false,
                },
                TocItem {
                    en: "BEM Classes",
                    cn: "BEM 类名",
                    is_h3: false,
                },
                TocItem {
                    en: "Creating Wrapper Components",
                    cn: "创建包装组件",
                    is_h3: false,
                },
                TocItem {
                    en: "CSS-in-JS Integration",
                    cn: "CSS-in-JS 集成",
                    is_h3: false,
                },
                TocItem {
                    en: "Responsive Design",
                    cn: "响应式设计",
                    is_h3: false,
                },
                TocItem {
                    en: "CSS Modules",
                    cn: "CSS 模块",
                    is_h3: false,
                },
                TocItem {
                    en: "Component Classes Reference",
                    cn: "组件类名参考",
                    is_h3: false,
                },
                TocItem {
                    en: "Next Steps",
                    cn: "下一步",
                    is_h3: false,
                },
            ],
            blocks: &[
                DocBlock::Prose {
                    en: "HeroUI components provide flexible styling options: Tailwind CSS utilities, CSS with BEM classes or data attributes, CSS-in-JS libraries, and render props for dynamic styling.",
                    cn: "HeroUI 组件提供灵活的样式方案：Tailwind CSS 工具类、配合 BEM 类名或数据属性的 CSS、CSS-in-JS 库，以及用于动态样式的渲染属性。",
                },
                DocBlock::H2 {
                    en: "Basic Styling",
                    cn: "基础样式",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Using className: All HeroUI components accept `className` props:",
                    cn: "使用 className： 所有 HeroUI 组件都接受 `className` 属性：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "<Button className=\"bg-purple-500 hover:bg-purple-600\">\n  Custom Button\n</Button>\n\n<Accordion className=\"border-2 border-gray-200 rounded-xl\">\n  {/* content */}\n</Accordion>",
                },
                DocBlock::Prose {
                    en: "Using style: Components also accept inline styles:",
                    cn: "使用 style： 组件也接受内联样式：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "<Button style={{ backgroundColor: '#8B5CF6' }}>\n  Styled Button\n</Button>",
                },
                DocBlock::H2 {
                    en: "Scrollbars",
                    cn: "滚动条",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "HeroUI scroll slots use `@apply scrollbar` in component CSS. For your own overflow containers, use the utilities from `@heroui/styles`:",
                    cn: "HeroUI 的滚动插槽在组件 CSS 中使用 `@apply scrollbar`。对于你自己的溢出容器，可使用 `@heroui/styles` 提供的工具类：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "<div className=\"scrollbar h-64 overflow-y-auto\">\n  {/* long content */}\n</div>",
                },
                DocBlock::Table {
                    headers_en: &["Utility", "Effect"],
                    headers_cn: &["工具类", "效果"],
                    rows_en: &[
                        &[
                            "`scrollbar`",
                            "HeroUI thumb (reads theme `--scrollbar-*` variables)",
                        ],
                        &["`scrollbar-thin`", "HeroUI themed thin scrollbar"],
                        &["`scrollbar-default`", "OS / browser scrollbars"],
                        &["`scrollbar-none`", "Hidden scrollbar"],
                    ],
                    rows_cn: &[
                        &[
                            "`scrollbar`",
                            "HeroUI 滚动条滑块（读取主题的 `--scrollbar-*` 变量）",
                        ],
                        &["`scrollbar-thin`", "HeroUI 主题化纤细滚动条"],
                        &["`scrollbar-default`", "操作系统 / 浏览器默认滚动条"],
                        &["`scrollbar-none`", "隐藏滚动条"],
                    ],
                },
                DocBlock::Prose {
                    en: "Global and per-subtree control uses `data-scrollbar` on an ancestor. See Theming for tokens and modes.",
                    cn: "全局及子树级别的控制可通过在祖先元素上使用 `data-scrollbar` 实现。有关令牌（tokens）和模式的更多信息，请参阅 主题。",
                },
                DocBlock::H2 {
                    en: "State-Based Styling",
                    cn: "基于状态的样式",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "HeroUI components expose their state through data attributes, similar to CSS pseudo-classes:",
                    cn: "HeroUI 组件通过数据属性公开其状态，类似于 CSS 伪类：",
                },
                DocBlock::Code {
                    lang: "css",
                    code: "/* Target different states */\n.button[data-hovered=\"true\"], .button:hover {\n  background: var(--accent-hover);\n}\n\n.button[data-pressed=\"true\"], .button:active {\n  transform: scale(0.97);\n}\n\n.button[data-focus-visible=\"true\"], .button:focus-visible {\n  outline: 2px solid var(--focus);\n}",
                },
                DocBlock::H2 {
                    en: "Render Props",
                    cn: "渲染属性",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Apply dynamic styling based on component state:",
                    cn: "根据组件状态动态应用样式：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "// Dynamic classes\n<Button\n  className={({ isPressed }) =>\n    isPressed ? 'bg-blue-600' : 'bg-blue-500'\n  }\n>\n  Press me\n</Button>\n\n// Dynamic content\n<Button>\n  {({ isHovered, isPressed }) => (\n    <>\n      <Icon\n        icon=\"gravity-ui:heart\"\n        className={isPressed ? 'text-red-500' : 'text-neutral-400'}\n      />\n      <span className={isHovered ? 'underline' : ''}>\n        Like\n      </span>\n    </>\n  )}\n</Button>",
                },
                DocBlock::H2 {
                    en: "BEM Classes",
                    cn: "BEM 类名",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "HeroUI uses BEM methodology for consistent class naming:",
                    cn: "HeroUI 使用 BEM 方法论 来保持类名命名的一致性：",
                },
                DocBlock::Code {
                    lang: "css",
                    code: "/* Block */\n.button { }\n.accordion { }\n\n/* Element */\n.accordion__trigger { }\n.accordion__panel { }\n\n/* Modifier */\n.button--primary { }\n.button--lg { }\n.accordion--outline { }",
                },
                DocBlock::Prose {
                    en: "Customizing components globally:",
                    cn: "全局自定义组件：",
                },
                DocBlock::Code {
                    lang: "css",
                    code: "/* global.css */\n\n@layer components {\n  /* Override button styles */\n  .button {\n    @apply font-semibold uppercase;\n  }\n\n  .button--primary {\n    @apply bg-indigo-600 hover:bg-indigo-700;\n  }\n\n  /* Add custom variant */\n  .button--gradient {\n    @apply bg-gradient-to-r from-purple-500 to-pink-500;\n  }\n}",
                },
                DocBlock::H2 {
                    en: "Creating Wrapper Components",
                    cn: "创建包装组件",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Create reusable custom components using tailwind-variants - a Tailwind CSS first-class variant API:",
                    cn: "使用 tailwind-variants 创建可复用的自定义组件，它是 Tailwind CSS 的一等公民变体 API：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import { Button as HeroButton, type ButtonProps } from '@heroui/react';\nimport { buttonVariants, tv, type VariantProps } from '@heroui/styles';\n\nconst customButtonVariants = tv({\n  extend: buttonVariants,\n  base: 'font-medium transition-all',\n  variants: {\n    intent: {\n      primary: 'bg-blue-500 hover:bg-blue-600 text-white',\n      secondary: 'bg-gray-200 hover:bg-gray-300',\n      danger: 'bg-red-500 hover:bg-red-600 text-white',\n    },\n    size: {\n      small: 'text-sm px-2 py-1',\n      medium: 'text-base px-4 py-2',\n      large: 'text-lg px-6 py-3',\n    },\n  },\n  defaultVariants: {\n    intent: 'primary',\n    size: 'medium',\n  },\n});\n\ntype CustomButtonVariants = VariantProps<typeof customButtonVariants>;\ninterface CustomButtonProps\n  extends Omit<ButtonProps, 'className'>,\n  CustomButtonVariants {\n  className?: string;\n}\n\nexport function CustomButton({ intent, size, className, ...props }: CustomButtonProps) {\n  return (\n    <HeroButton\n      className={customButtonVariants({ intent, size, className })}\n      {...props}\n    />\n  );\n}",
                },
                DocBlock::H2 {
                    en: "CSS-in-JS Integration",
                    cn: "CSS-in-JS 集成",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Styled Components:",
                    cn: "Styled Components：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import styled from 'styled-components';\nimport { Button } from '@heroui/react';\n\nconst StyledButton = styled(Button)`\n  background: linear-gradient(45deg, #FE6B8B 30%, #FF8E53 90%);\n  border-radius: 8px;\n  color: white;\n  padding: 12px 24px;\n\n  &:hover {\n    box-shadow: 0 3px 10px rgba(255, 105, 135, 0.3);\n  }\n`;",
                },
                DocBlock::Prose {
                    en: "Emotion:",
                    cn: "Emotion：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import { css } from '@emotion/css';\nimport { Button } from '@heroui/react';\n\nconst buttonStyles = css`\n  background: linear-gradient(45deg, #FE6B8B 30%, #FF8E53 90%);\n  border-radius: 8px;\n  color: white;\n  padding: 12px 24px;\n\n  &:hover {\n    box-shadow: 0 3px 10px rgba(255, 105, 135, 0.3);\n  }\n`;\n\n<Button className={buttonStyles}>\n  Emotion Button\n</Button>",
                },
                DocBlock::H2 {
                    en: "Responsive Design",
                    cn: "响应式设计",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Using Tailwind utilities:",
                    cn: "使用 Tailwind 工具类：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "<Button className=\"text-sm md:text-base lg:text-lg px-3 md:px-4 lg:px-6\">\n  Responsive Button\n</Button>",
                },
                DocBlock::Prose {
                    en: "Or with CSS:",
                    cn: "或者使用 CSS：",
                },
                DocBlock::Code {
                    lang: "css",
                    code: ".button {\n  font-size: 0.875rem;\n  padding: 0.5rem 1rem;\n}\n\n@media (min-width: 768px) {\n  .button {\n    font-size: 1rem;\n    padding: 0.75rem 1.5rem;\n  }\n}",
                },
                DocBlock::H2 {
                    en: "CSS Modules",
                    cn: "CSS 模块",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "For scoped styles, use CSS Modules:",
                    cn: "如需作用域化的样式，可以使用 CSS 模块：",
                },
                DocBlock::Code {
                    lang: "css",
                    code: "/* Button.module.css */\n.button {\n  background: linear-gradient(135deg, #667eea, #764ba2);\n  color: white;\n  padding: 12px 24px;\n  border-radius: 8px;\n}\n\n.button:hover {\n  transform: translateY(-2px);\n}\n\n.button--primary {\n  background: linear-gradient(135deg, #667eea, #764ba2);\n  color: white;\n  padding: 12px 24px;\n  border-radius: 8px;\n}",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import styles from './Button.module.css';\nimport { Button } from '@heroui/react';\n\n<Button className={styles.button}>\n  Scoped Button\n</Button>",
                },
                DocBlock::H2 {
                    en: "Component Classes Reference",
                    cn: "组件类名参考",
                    toc: true,
                },
                DocBlock::Bullet {
                    en: "Button: `.button`, `.button--{variant}`, `.button--{size}`, `.button--icon-only`",
                    cn: "Button： `.button`、`.button--{variant}`、`.button--{size}`、`.button--icon-only`",
                },
                DocBlock::Bullet {
                    en: "Accordion: `.accordion`, `.accordionitem`, `.accordiontrigger`, `.accordionpanel`, `.accordion--outline`",
                    cn: "Accordion： `.accordion`、`.accordionitem`、`.accordiontrigger`、`.accordionpanel`、`.accordion--outline`",
                },
                DocBlock::Prose {
                    en: "> Note: See component docs for complete class references: Button, Accordion",
                    cn: "> 注意： 完整的类名参考请查看各组件文档：Button、Accordion",
                },
                DocBlock::Prose {
                    en: "View all component classes in @heroui/styles/components.",
                    cn: "所有组件的类名请查看 @heroui/styles/components。",
                },
                DocBlock::H2 {
                    en: "Next Steps",
                    cn: "下一步",
                    toc: true,
                },
                DocBlock::Bullet {
                    en: "Learn about Animation techniques",
                    cn: "了解 动画 相关技巧",
                },
                DocBlock::Bullet {
                    en: "Explore Theming system",
                    cn: "探索 主题 系统",
                },
                DocBlock::Bullet {
                    en: "Browse Component examples",
                    cn: "浏览 组件 示例",
                },
            ],
        }),
        "handbook-animation" => Some(&ComponentDoc {
            toc: &[
                TocItem {
                    en: "Built-in Animations",
                    cn: "内置动画",
                    is_h3: false,
                },
                TocItem {
                    en: "CSS Animations",
                    cn: "CSS 动画",
                    is_h3: false,
                },
                TocItem {
                    en: "Framer Motion",
                    cn: "Framer Motion",
                    is_h3: false,
                },
                TocItem {
                    en: "Render Props",
                    cn: "渲染属性",
                    is_h3: false,
                },
                TocItem {
                    en: "Accessibility",
                    cn: "无障碍",
                    is_h3: false,
                },
                TocItem {
                    en: "Performance Tips",
                    cn: "性能技巧",
                    is_h3: false,
                },
                TocItem {
                    en: "Next Steps",
                    cn: "下一步",
                    is_h3: false,
                },
            ],
            blocks: &[
                DocBlock::Prose {
                    en: "HeroUI components support multiple animation approaches: built-in CSS transitions, custom CSS animations, and JavaScript libraries like Framer Motion.",
                    cn: "HeroUI 组件支持多种动画方法：内置 CSS 过渡、自定义 CSS 动画以及 Framer Motion 等 JavaScript 库。",
                },
                DocBlock::H2 {
                    en: "Built-in Animations",
                    cn: "内置动画",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "HeroUI components use data attributes to expose their state for animation:",
                    cn: "HeroUI 组件使用数据属性来公开其动画状态：",
                },
                DocBlock::Code {
                    lang: "css",
                    code: "/* Popover entrance/exit */\n.popover[data-entering] {\n  @apply animate-in zoom-in-90 fade-in-0 duration-200;\n}\n\n.popover[data-exiting] {\n  @apply animate-out zoom-out-95 fade-out duration-150;\n}\n\n/* Button press effect */\n.button:active,\n.button[data-pressed=\"true\"] {\n  transform: scale(0.97);\n}\n\n/* Accordion expansion */\n.accordion__panel[aria-hidden=\"false\"] {\n  @apply h-[var(--panel-height)] opacity-100;\n}",
                },
                DocBlock::Prose {
                    en: "State attributes for styling:",
                    cn: "状态样式属性：",
                },
                DocBlock::Bullet {
                    en: "`[data-hovered=\"true\"]` - Hover state",
                    cn: "`[data-hovered=\"true\"]`- 悬停状态",
                },
                DocBlock::Bullet {
                    en: "`[data-pressed=\"true\"]` - Active/pressed state",
                    cn: "`[data-pressed=\"true\"]`- 活动/按下状态",
                },
                DocBlock::Bullet {
                    en: "`[data-focus-visible=\"true\"]` - Keyboard focus",
                    cn: "`[data-focus-visible=\"true\"]`- 键盘焦点",
                },
                DocBlock::Bullet {
                    en: "`[data-disabled=\"true\"]` - Disabled state",
                    cn: "`[data-disabled=\"true\"]`- 禁用状态",
                },
                DocBlock::Bullet {
                    en: "`[data-entering]` / `[data-exiting]` - Transition states",
                    cn: "`[data-entering]` / `[data-exiting]`- 过渡状态",
                },
                DocBlock::Bullet {
                    en: "`[aria-expanded=\"true\"]` - Expanded state",
                    cn: "`[aria-expanded=\"true\"]`- 展开状态",
                },
                DocBlock::H2 {
                    en: "CSS Animations",
                    cn: "CSS 动画",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Using Tailwind utilities:",
                    cn: "使用 Tailwind 实用程序：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "// Pulse on hover\n<Button className=\"hover:animate-pulse\">\n  Hover me\n</Button>\n\n// Fade in entrance\n<Alert className=\"animate-fade-in\">\n  Welcome message\n</Alert>\n\n// Staggered list\n<div className=\"space-y-2\">\n  <Card className=\"animate-fade-in animate-delay-100\">Item 1</Card>\n  <Card className=\"animate-fade-in animate-delay-200\">Item 2</Card>\n</div>",
                },
                DocBlock::Prose {
                    en: "Custom transitions:",
                    cn: "自定义过渡：",
                },
                DocBlock::Code {
                    lang: "css",
                    code: "/* Slower accordion */\n.accordion__panel {\n  @apply transition-all duration-500;\n}\n\n/* Bouncy button */\n.button:active {\n  animation: bounce 0.3s;\n}\n\n@keyframes bounce {\n  50% { transform: scale(0.95); }\n}",
                },
                DocBlock::H2 {
                    en: "Framer Motion",
                    cn: "Framer Motion",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "HeroUI components work seamlessly with Framer Motion for advanced animations.",
                    cn: "HeroUI 组件与 Framer Motion 无缝协作，实现高级动画。",
                },
                DocBlock::Prose {
                    en: "Basic usage:",
                    cn: "基本用法：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import { motion } from 'framer-motion';\nimport { Button } from '@heroui/react';\n\nconst MotionButton = motion(Button);\n\n<MotionButton\n  whileHover={{ scale: 1.05 }}\n  whileTap={{ scale: 0.95 }}\n>\n  Animated Button\n</MotionButton>",
                },
                DocBlock::Prose {
                    en: "Entrance animations:",
                    cn: "入口动画：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "<motion.div\n  initial={{ opacity: 0, y: 20 }}\n  animate={{ opacity: 1, y: 0 }}\n  transition={{ duration: 0.5 }}\n>\n  <Alert>\n    <Alert.Title>Welcome!</Alert.Title>\n  </Alert>\n</motion.div>",
                },
                DocBlock::Prose {
                    en: "Layout animations:",
                    cn: "布局动画：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import { AnimatePresence, motion } from 'framer-motion';\n\nfunction Tabs({ items, selected }) {\n  return (\n    <div className=\"flex gap-2\">\n      {items.map((item, i) => (\n        <Button key={i} onPress={() => setSelected(i)}>\n          {item}\n          {selected === i && (\n            <motion.div\n              layoutId=\"active\"\n              className=\"absolute inset-0 bg-accent\"\n              transition={{ type: \"spring\", bounce: 0.2 }}\n            />\n          )}\n        </Button>\n      ))}\n    </div>\n  );\n}",
                },
                DocBlock::H2 {
                    en: "Render Props",
                    cn: "渲染属性",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Apply dynamic animations based on component state:",
                    cn: "根据组件状态应用动态动画：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "<Button>\n  {({ isPressed, isHovered }) => (\n    <motion.span\n      animate={{\n        scale: isPressed ? 0.95 : isHovered ? 1.05 : 1\n      }}\n    >\n      Interactive Button\n    </motion.span>\n  )}\n</Button>",
                },
                DocBlock::H2 {
                    en: "Accessibility",
                    cn: "无障碍",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Respecting motion preferences: HeroUI automatically respects user motion preferences using Tailwind's `motion-reduce:` utility. All built-in transitions and animations are disabled when users enable \"reduce motion\" in their system settings.",
                    cn: "尊重动态偏好： HeroUI 使用 Tailwind 的 motion-reduce 工具自动尊重用户动态效果偏好。当用户在系统设置中启用“减少动态效果”时，所有内置的过渡和动画效果都将被禁用。",
                },
                DocBlock::Prose {
                    en: "HeroUI extends Tailwind's `motion-reduce:` variant to support both the native `prefers-reduced-motion` media query and the `data-reduce-motion` attribute.",
                    cn: "HeroUI 扩展了 Tailwind 的 motion-reduce: 变体，以同时支持原生 `prefers-reduced-motion` 媒体查询和 `data-reduce-motion` 属性。",
                },
                DocBlock::Code {
                    lang: "css",
                    code: "/* HeroUI pattern - uses Tailwind's motion-reduce: */\n.button {\n  @apply transition-colors motion-reduce:transition-none;\n}\n\n/* Expands to support both approaches: */\n@media (prefers-reduced-motion: reduce) {\n  .button {\n    transition: none;\n  }\n}\n\n[data-reduce-motion=\"true\"] .button {\n  transition: none;\n}",
                },
                DocBlock::Prose {
                    en: "With Framer Motion:",
                    cn: "使用Framer Motion：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import { useReducedMotion } from 'framer-motion';\n\nfunction AnimatedCard() {\n  const shouldReduceMotion = useReducedMotion();\n\n  return (\n    <motion.div\n      initial={{ opacity: 0 }}\n      animate={{ opacity: 1 }}\n      transition={{ duration: shouldReduceMotion ? 0 : 0.5 }}\n    >\n      <Card>Content</Card>\n    </motion.div>\n  );\n}",
                },
                DocBlock::Prose {
                    en: "Disabling animations globally: Add `data-reduce-motion=\"true\"` to the `<html>` or `<body>` tag:",
                    cn: "全局禁用动画： 添加`data-reduce-motion=\"true\"`到`<html>`或者`<body>`标签：",
                },
                DocBlock::Code {
                    lang: "html",
                    code: "<html data-reduce-motion=\"true\">\n  <!-- All HeroUI animations will be disabled -->\n</html>",
                },
                DocBlock::Prose {
                    en: "HeroUI automatically detects the user's `prefers-reduced-motion: reduce` setting and disables animations accordingly.",
                    cn: "HeroUI自动检测用户的`prefers-reduced-motion: reduce`相应地设置并禁用动画。",
                },
                DocBlock::H2 {
                    en: "Performance Tips",
                    cn: "性能技巧",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Use GPU-accelerated properties: Prefer `transform` and `opacity` for smooth animations:",
                    cn: "使用 GPU 加速属性： 首选`transform`和`opacity`对于流畅的动画：",
                },
                DocBlock::Code {
                    lang: "css",
                    code: "/* Good - GPU accelerated */\n.slide-in {\n  transform: translateX(-100%);\n  transition: transform 0.3s;\n}\n\n/* Avoid - Triggers layout */\n.slide-in {\n  left: -100%;\n  transition: left 0.3s;\n}",
                },
                DocBlock::Prose {
                    en: "Will-change optimization: Use `will-change` to optimize animations, but remove it when not animating:",
                    cn: "`will-change`优化： 使用`will-change`优化动画，但在不设置动画时将其删除：",
                },
                DocBlock::Code {
                    lang: "css",
                    code: ".button {\n  will-change: transform;\n}\n\n.button:not(:hover) {\n  will-change: auto;\n}",
                },
                DocBlock::H2 {
                    en: "Next Steps",
                    cn: "下一步",
                    toc: true,
                },
                DocBlock::Bullet {
                    en: "Learn about Styling approaches",
                    cn: "了解样式方法",
                },
                DocBlock::Bullet {
                    en: "Explore Component examples",
                    cn: "探索组件示例",
                },
                DocBlock::Bullet {
                    en: "View Theming documentation",
                    cn: "查看主题文档",
                },
            ],
        }),
        "handbook-composition" => Some(&ComponentDoc {
            toc: &[
                TocItem {
                    en: "Framework-Agnostic Styles",
                    cn: "与框架无关的样式",
                    is_h3: false,
                },
                TocItem {
                    en: "Polymorphic Styling",
                    cn: "多态样式",
                    is_h3: false,
                },
                TocItem {
                    en: "Direct Class Application",
                    cn: "直接应用类名",
                    is_h3: false,
                },
                TocItem {
                    en: "Using Variant Functions",
                    cn: "使用变体函数",
                    is_h3: false,
                },
                TocItem {
                    en: "Compound Components",
                    cn: "复合组件",
                    is_h3: false,
                },
                TocItem {
                    en: "Mixing Variant Functions",
                    cn: "混合使用变体函数",
                    is_h3: false,
                },
                TocItem {
                    en: "Custom Components",
                    cn: "自定义组件",
                    is_h3: false,
                },
                TocItem {
                    en: "Custom Variants",
                    cn: "自定义变体",
                    is_h3: false,
                },
                TocItem {
                    en: "Custom DOM Element",
                    cn: "自定义 DOM 元素",
                    is_h3: false,
                },
                TocItem {
                    en: "Framework Integration",
                    cn: "框架集成",
                    is_h3: false,
                },
                TocItem {
                    en: "Next Steps",
                    cn: "下一步",
                    is_h3: false,
                },
            ],
            blocks: &[
                DocBlock::Prose {
                    en: "HeroUI uses composition patterns to create flexible, customizable components. Change the rendered element, compose components together, and maintain full control over markup.",
                    cn: "HeroUI 使用组合模式来创建灵活、可定制的组件。你可以更换渲染的元素、把组件组合在一起，并完全掌控最终的标记结构。",
                },
                DocBlock::H2 {
                    en: "Framework-Agnostic Styles",
                    cn: "与框架无关的样式",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "HeroUI's variant functions are available in the `@heroui/styles` package, which can be used independently of React. This enables Vue, Svelte, and other frameworks to use HeroUI's design system:",
                    cn: "HeroUI 的变体函数位于 `@heroui/styles` 包中，可以独立于 React 使用。这使得 Vue、Svelte 等其他框架也能使用 HeroUI 的设计系统：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "// Import directly from @heroui/styles (framework-agnostic)\nimport { buttonVariants } from '@heroui/styles';\n\n// Or import from @heroui/react (re-exports the same functions)\nimport { buttonVariants } from '@heroui/react';",
                },
                DocBlock::Prose {
                    en: "Both imports work identically. Use `@heroui/styles` when building for non-React frameworks or when you want to avoid pulling in React dependencies.",
                    cn: "两种导入方式的工作原理完全相同。在为非 React 框架构建，或希望避免引入 React 依赖时，请使用 `@heroui/styles`。",
                },
                DocBlock::H2 {
                    en: "Polymorphic Styling",
                    cn: "多态样式",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Apply HeroUI styles to any element using variant functions or BEM classes. Extend component styles to framework components, native HTML elements, or custom components with full type safety.",
                    cn: "使用变体函数或 BEM 类，将 HeroUI 样式应用到任何元素上。可以把组件样式扩展到框架组件、原生 HTML 元素或自定义组件，并保持完整的类型安全。",
                },
                DocBlock::Prose {
                    en: "Example: Styling a Link as a Button",
                    cn: "示例：将 Link 设置为按钮样式",
                },
                DocBlock::Prose {
                    en: "You can use `buttonVariants` to style a Link component with button styles:",
                    cn: "你可以使用 `buttonVariants` 为 Link 组件应用按钮样式：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import { buttonVariants } from '@heroui/styles';\nimport Link from 'next/link';\n\n// Style a Next.js Link as a primary button\n<Link\n  className={buttonVariants({ variant: \"primary\" })}\n  href=\"/about\"\n>\n  About\n</Link>\n\n// Style a native anchor as a secondary button with custom size\n<a\n  className={buttonVariants({ variant: \"secondary\", size: \"lg\" })}\n  href=\"https://example.com\"\n>\n  External Link\n</a>",
                },
                DocBlock::Prose {
                    en: "Using BEM classes directly:",
                    cn: "直接使用 BEM 类：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import Link from 'next/link';\n\n// Apply button styles directly using BEM classes\n<Link className=\"button button--primary\" href=\"/about\">\n  About\n</Link>",
                },
                DocBlock::Prose {
                    en: "Working with Compound Components",
                    cn: "配合复合组件使用",
                },
                DocBlock::Prose {
                    en: "When using a custom root element instead of HeroUI's Root component, child components cannot access context slots. You can manually pass `className` to child components using variant functions or BEM classes:",
                    cn: "当使用自定义根元素而非 HeroUI 的 Root 组件时，子组件无法访问 context slot。你可以使用变体函数或 BEM 类，手动将 `className` 传递给子组件：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import { Link } from '@heroui/react';\nimport { linkVariants } from '@heroui/styles';\nimport NextLink from 'next/link';\n\n// With custom root - pass className manually\nconst slots = linkVariants();\n\n<NextLink className={slots.base()} href=\"/about\">\n  About Page\n  <Link.Icon className={slots.icon()} />\n</NextLink>\n\n<NextLink className=\"link\" href=\"/about\">\n  About Page\n  <Link.Icon className=\"link__icon\" />\n</NextLink>",
                },
                DocBlock::Prose {
                    en: "This approach works because HeroUI's variant functions and BEM classes can be applied to any element, giving you complete flexibility to style framework components, native elements, or custom components with HeroUI's design system.",
                    cn: "这种方法之所以可行，是因为 HeroUI 的变体函数和 BEM 类可以应用到任何元素上，让你能够灵活地用 HeroUI 的设计系统为框架组件、原生元素或自定义组件设置样式。",
                },
                DocBlock::H2 {
                    en: "Direct Class Application",
                    cn: "直接应用类名",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "The simplest way to style links or other elements is to apply HeroUI's BEM classes directly. This approach is straightforward and works with any framework or vanilla HTML.",
                    cn: "为链接或其他元素设置样式最简单的方法，就是直接使用 HeroUI 的 BEM 类。这种方法简单直接，适用于任何框架或纯 HTML。",
                },
                DocBlock::Prose {
                    en: "With Next.js Link:",
                    cn: "配合 Next.js Link 使用：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import Link from 'next/link';\n\n<Link className=\"button button--tertiary\" href=\"/\">\n  Return Home\n</Link>",
                },
                DocBlock::Prose {
                    en: "With native anchor:",
                    cn: "配合原生 anchor 使用：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "<a className=\"button button--primary\" href=\"/dashboard\">\n  Go to Dashboard\n</a>",
                },
                DocBlock::Prose {
                    en: "Available button classes:",
                    cn: "可用的按钮类名：",
                },
                DocBlock::Bullet {
                    en: "`.button`: Base button styles",
                    cn: "`.button`：基础按钮样式",
                },
                DocBlock::Bullet {
                    en: "`.button--primary`, `.button--secondary`, `.button--tertiary`, `.button--danger`, `.button--ghost`: Variants",
                    cn: "`.button--primary`、`.button--secondary`、`.button--tertiary`、`.button--danger`、`.button--ghost`：变体",
                },
                DocBlock::Bullet {
                    en: "`.button--sm`, `.button--md`, `.button--lg`: Sizes",
                    cn: "`.button--sm`、`.button--md`、`.button--lg`：尺寸",
                },
                DocBlock::Bullet {
                    en: "`.button--icon-only`: Icon-only button",
                    cn: "`.button--icon-only`：仅图标按钮",
                },
                DocBlock::Prose {
                    en: "This approach works because HeroUI uses BEM classes that can be applied to any element. It's perfect when you don't need the component's interactive features (like `onPress` handlers) and just want the visual styling.",
                    cn: "这种方法之所以可行，是因为 HeroUI 使用了 BEM 类，可以应用到任何元素上。当你不需要组件的交互功能（例如 `onPress` 事件处理器）、只想要视觉样式时，这种方式非常合适。",
                },
                DocBlock::H2 {
                    en: "Using Variant Functions",
                    cn: "使用变体函数",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "For more control and type safety, use variant functions to apply HeroUI styles to framework-specific components or custom elements. Variant functions are available from both `@heroui/styles` (framework-agnostic) and `@heroui/react` (re-exports).",
                    cn: "如需更多控制和类型安全，可以使用变体函数将 HeroUI 样式应用到特定框架的组件或自定义元素上。`@heroui/styles`（与框架无关）和 `@heroui/react`（重新导出）都提供了变体函数。",
                },
                DocBlock::Prose {
                    en: "With Next.js Link:",
                    cn: "配合 Next.js Link 使用：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import { Link } from '@heroui/react';\nimport { linkVariants } from '@heroui/styles';\nimport NextLink from 'next/link';\n\nconst slots = linkVariants();\n\n<NextLink className={slots.base()} href=\"/about\">\n  About Page\n  <Link.Icon className={slots.icon()} />\n</NextLink>",
                },
                DocBlock::Prose {
                    en: "With Button styles:",
                    cn: "配合 Button 样式：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import { buttonVariants } from '@heroui/styles';\nimport Link from 'next/link';\n\n<Link\n  className={buttonVariants({ variant: \"primary\", size: \"md\" })}\n  href=\"/dashboard\"\n>\n  Dashboard\n</Link>",
                },
                DocBlock::Prose {
                    en: "Available variant functions: Each component exports its variant function (`buttonVariants`, `chipVariants`, `linkVariants`, `spinnerVariants`, and more) from `@heroui/styles`. Use them to apply HeroUI's design system to any element while maintaining type safety.",
                    cn: "可用的变体函数： 每个组件都从 `@heroui/styles` 导出其变体函数（`buttonVariants`、`chipVariants`、`linkVariants`、`spinnerVariants` 等）。使用它们可以在保持类型安全的同时，将 HeroUI 的设计系统应用到任何元素上。",
                },
                DocBlock::H2 {
                    en: "Compound Components",
                    cn: "复合组件",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "HeroUI components are built as compound components: they export multiple parts that work together. Use them in three flexible ways:",
                    cn: "HeroUI 组件以复合组件的方式构建，它们会导出多个协同工作的子部件。你可以通过三种灵活的方式来使用它们：",
                },
                DocBlock::Prose {
                    en: "Option 1: Compound pattern (recommended): Use the main component directly without `.Root` suffix:",
                    cn: "选项 1：复合模式（推荐），直接使用主组件，无需 `.Root` 后缀：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import { Alert } from '@heroui/react';\n\n<Alert>\n  <Alert.Icon />\n  <Alert.Content>\n    <Alert.Title>Success</Alert.Title>\n    <Alert.Description>Your changes have been saved.</Alert.Description>\n  </Alert.Content>\n  <Alert.Close />\n</Alert>",
                },
                DocBlock::Prose {
                    en: "Option 2: Compound pattern with .Root: Use the `.Root` suffix if you prefer explicit naming:",
                    cn: "选项 2：使用 .Root 的复合模式，如果你喜欢显式命名，可以添加 `.Root` 后缀：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import { Alert } from '@heroui/react';\n\n<Alert.Root>\n  <Alert.Icon />\n  <Alert.Content>\n    <Alert.Title>Success</Alert.Title>\n    <Alert.Description>Your changes have been saved.</Alert.Description>\n  </Alert.Content>\n  <Alert.Close />\n</Alert.Root>",
                },
                DocBlock::Prose {
                    en: "Option 3: Named exports: Import each part separately:",
                    cn: "选项 3：命名导出，单独导入每个部分：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import {\n  AlertRoot,\n  AlertIcon,\n  AlertContent,\n  AlertTitle,\n  AlertDescription,\n  AlertClose\n} from '@heroui/react';\n\n<AlertRoot>\n  <AlertIcon />\n  <AlertContent>\n    <AlertTitle>Success</AlertTitle>\n    <AlertDescription>Your changes have been saved.</AlertDescription>\n  </AlertContent>\n  <AlertClose />\n</AlertRoot>",
                },
                DocBlock::Prose {
                    en: "Mixed syntax: Mix compound and named exports in the same component:",
                    cn: "混合语法： 在同一组件中混合复合和命名导出：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import { Alert, AlertTitle, AlertDescription } from '@heroui/react';\n\n<Alert>\n  <Alert.Icon />\n  <Alert.Content>\n    <AlertTitle>Success</AlertTitle>\n    <AlertDescription>Your changes have been saved.</AlertDescription>\n  </Alert.Content>\n  <Alert.Close />\n</Alert>",
                },
                DocBlock::Prose {
                    en: "Simple components: Simple components like `Button` work the same way - no `.Root` needed:",
                    cn: "简单组件： 像 `Button` 这样的简单组件以同样的方式工作，无需 `.Root`：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import { Button } from '@heroui/react';\n\n// Recommended - no .Root needed\n<Button>Click me</Button>\n\n// Or with .Root\n<Button.Root>Click me</Button.Root>\n\n// Or named export\nimport { ButtonRoot } from '@heroui/react';\n<ButtonRoot>Click me</ButtonRoot>",
                },
                DocBlock::Prose {
                    en: "Benefits: All three patterns provide flexibility, customization, control, and consistency. Choose the pattern that fits your codebase.",
                    cn: "优点： 这三种模式都能提供灵活性、可定制性、可控性和一致性。选择最适合你代码库的那一种即可。",
                },
                DocBlock::H2 {
                    en: "Mixing Variant Functions",
                    cn: "混合使用变体函数",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "You can combine variant functions from different components to create unique styles:",
                    cn: "你可以组合来自不同组件的变体函数，以创建独特的样式：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import { Link } from '@heroui/react';\nimport { linkVariants, buttonVariants } from '@heroui/styles';\n\n// Link styled with button variants\nconst buttonStyles = buttonVariants({ variant: \"tertiary\", size: \"md\" });\n\n<Link\n  className={buttonStyles}\n  href=\"https://heroui.com\"\n>\n  HeroUI\n</Link>",
                },
                DocBlock::H2 {
                    en: "Custom Components",
                    cn: "自定义组件",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Create your own components by composing HeroUI primitives:",
                    cn: "通过组合 HeroUI 原语，创建你自己的组件：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import { Button, Tooltip } from '@heroui/react';\nimport { buttonVariants } from '@heroui/styles';\n\n// Link button component using variant functions\nfunction LinkButton({ href, children, variant = \"primary\", ...props }) {\n  return (\n    <a\n      href={href}\n      className={buttonVariants({ variant, ...props })}\n      {...props}\n    >\n      {children}\n    </a>\n  );\n}\n\n// Icon button with tooltip\nfunction IconButton({ icon, label, ...props }) {\n  return (\n    <Tooltip>\n      <Tooltip.Trigger>\n        <Button isIconOnly aria-label={label} {...props}>\n          <Icon icon={icon} />\n        </Button>\n      </Tooltip.Trigger>\n      <Tooltip.Content>{label}</Tooltip.Content>\n    </Tooltip>\n  );\n}",
                },
                DocBlock::H2 {
                    en: "Custom Variants",
                    cn: "自定义变体",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Create custom variants by extending the component's variant function:",
                    cn: "通过扩展组件的变体函数来创建自定义变体：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import type { ButtonRootProps } from \"@heroui/react\";\nimport type { VariantProps } from \"tailwind-variants\";\n\nimport { Button } from \"@heroui/react\";\nimport { buttonVariants, tv } from \"@heroui/styles\";\n\nconst myButtonVariants = tv({\n  extend: buttonVariants,\n  base: \"text-md text-shadow-lg font-semibold shadow-md data-[pending=true]:opacity-40\",\n  variants: {\n    radius: {\n      lg: \"rounded-lg\",\n      md: \"rounded-md\",\n      sm: \"rounded-sm\",\n      full: \"rounded-full\",\n    },\n    size: {\n      sm: \"h-10 px-4\",\n      md: \"h-11 px-6\",\n      lg: \"h-12 px-8\",\n      xl: \"h-13 px-10\",\n    },\n    variant: {\n      primary: \"text-white dark:bg-white/10 dark:text-white dark:hover:bg-white/15\",\n    },\n  },\n  defaultVariants: {\n    radius: \"full\",\n    variant: \"primary\",\n  },\n});\n\ntype MyButtonVariants = VariantProps<typeof myButtonVariants>;\nexport type MyButtonProps = Omit<ButtonRootProps, \"className\"> &\n  MyButtonVariants & { className?: string };\n\nfunction CustomButton({ className, radius, variant, ...props }: MyButtonProps) {\n  return <Button className={myButtonVariants({ className, radius, variant })} {...props} />;\n}\n\nexport function CustomVariants() {\n  return <CustomButton>Custom Button</CustomButton>;\n}",
                },
                DocBlock::Prose {
                    en: "Type references: When working with component types, use named type imports or object-style syntax.",
                    cn: "类型引用： 在使用组件类型时，可以使用命名类型导入或对象样式语法。",
                },
                DocBlock::Prose {
                    en: "Recommended - Named type imports:",
                    cn: "推荐，命名类型导入：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import type { ButtonRootProps, AvatarRootProps } from \"@heroui/react\";\n\ntype MyButtonProps = ButtonRootProps;\ntype MyAvatarProps = AvatarRootProps;",
                },
                DocBlock::Prose {
                    en: "Alternative - Object-style syntax:",
                    cn: "替代方案，对象样式语法：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import { Button, Avatar } from \"@heroui/react\";\n\ntype MyButtonProps = Button[\"RootProps\"];\ntype MyAvatarProps = Avatar[\"RootProps\"];",
                },
                DocBlock::Prose {
                    en: "Note: The namespace syntax `Button.RootProps` is no longer supported. Use `Button[\"RootProps\"]` or named imports instead.",
                    cn: "注意： 不再支持 `Button.RootProps` 这种命名空间语法。请使用 `Button[\"RootProps\"]` 或命名导入。",
                },
                DocBlock::H2 {
                    en: "Custom DOM Element",
                    cn: "自定义 DOM 元素",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "Use the `render` prop on the following components to render a custom component in place of the default DOM element.",
                    cn: "在以下组件上使用 `render` prop，可以渲染自定义组件来代替默认的 DOM 元素。",
                },
                DocBlock::Prose {
                    en: "For example, you can render a Motion button and use the state to drive an animation.",
                    cn: "例如，你可以渲染一个 Motion 按钮，并利用其状态来驱动动画。",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import {Button} from '@heroui/react';\nimport {motion} from 'motion/react';\n\n<Button\n  render={(domProps, {isPressed}) => (\n    <motion.button\n      {...domProps}\n      animate={{scale: isPressed ? 0.9 : 1}} />\n  )}>\n  Press me\n</Button>",
                },
                DocBlock::Prose {
                    en: "The `render` prop is also useful for rendering link components from client-side routers, or reusing existing presentational components.",
                    cn: "`render` prop 对于从客户端路由库渲染链接组件，或复用已有的展示型组件也很有用。",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import {Link} from '@heroui/react';\nimport NextLink from 'next/link';\n\n<Link\n  render={({ref, ...domProps}) => (\n    <NextLink {...domProps} ref={ref as React.Ref<HTMLAnchorElement>} href=\"/privacy-policy\" />\n  )}\n>\n  Privacy Policy\n</Link>",
                },
                DocBlock::Prose {
                    en: "Follow these rules to avoid breaking the behavior and accessibility of the component:",
                    cn: "请遵循以下规则，以免破坏组件的行为和无障碍能力：",
                },
                DocBlock::Bullet {
                    en: "Always render the expected element type (e.g. if `<button>` is expected, do not render an `<a>`). You will see a warning in development if a mismatch is detected.",
                    cn: "始终渲染期望的元素类型（例如，如果期望的是 `<button>`，就不要渲染 `<a>`）。如果检测到不匹配，开发期间你会看到警告。",
                },
                DocBlock::Bullet {
                    en: "Only render a single root DOM element (no fragments).",
                    cn: "只渲染单个根 DOM 元素（不要使用 fragment）。",
                },
                DocBlock::Bullet {
                    en: "Always pass the provided props the underlying DOM element, merging with your own props via `mergeProps` as needed.",
                    cn: "始终将传入的 props 传递给底层 DOM 元素，并根据需要通过 `mergeProps` 与你自己的 props 合并。",
                },
                DocBlock::H2 {
                    en: "Framework Integration",
                    cn: "框架集成",
                    toc: true,
                },
                DocBlock::Prose {
                    en: "With Next.js:",
                    cn: "配合 Next.js 使用：",
                },
                DocBlock::Prose {
                    en: "Use variant functions for type-safe styling:",
                    cn: "使用变体函数获得类型安全的样式：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import { buttonVariants } from '@heroui/styles';\nimport Link from 'next/link';\n\n<Link\n  className={buttonVariants({ variant: \"primary\" })}\n  href=\"/dashboard\"\n>\n  Dashboard\n</Link>",
                },
                DocBlock::Prose {
                    en: "Or apply BEM classes directly (simplest):",
                    cn: "或者直接应用 BEM 类（最简单）：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import Link from 'next/link';\n\n<Link className=\"button button--primary\" href=\"/dashboard\">\n  Dashboard\n</Link>",
                },
                DocBlock::Prose {
                    en: "With React Router:",
                    cn: "配合 React Router 使用：",
                },
                DocBlock::Prose {
                    en: "Use variant functions:",
                    cn: "使用变体函数：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import { buttonVariants } from '@heroui/styles';\nimport { Link } from 'react-router-dom';\n\n<Link\n  className={buttonVariants({ variant: \"primary\" })}\n  to=\"/dashboard\"\n>\n  Dashboard\n</Link>",
                },
                DocBlock::Prose {
                    en: "Or apply BEM classes directly (simplest):",
                    cn: "或者直接应用 BEM 类（最简单）：",
                },
                DocBlock::Code {
                    lang: "tsx",
                    code: "import { Link } from 'react-router-dom';\n\n<Link className=\"button button--primary\" to=\"/dashboard\">\n  Dashboard\n</Link>",
                },
                DocBlock::Prose {
                    en: "With Vue, Svelte, or Other Frameworks:",
                    cn: "配合 Vue、Svelte 或其他框架使用：",
                },
                DocBlock::Prose {
                    en: "Since `@heroui/styles` has no React dependencies, you can use it directly in any framework:",
                    cn: "由于 `@heroui/styles` 没有 React 依赖，你可以直接在任何框架中使用它：",
                },
                DocBlock::Code {
                    lang: "vue",
                    code: "<script setup>\nimport { buttonVariants } from '@heroui/styles';\n\nconst primaryButton = buttonVariants({ variant: \"primary\" });\n</script>\n\n<template>\n  <button :class=\"primaryButton\">Click me</button>\n</template>",
                },
                DocBlock::H2 {
                    en: "Next Steps",
                    cn: "下一步",
                    toc: true,
                },
                DocBlock::Bullet {
                    en: "Learn about Styling components",
                    cn: "了解组件的 样式",
                },
                DocBlock::Bullet {
                    en: "Explore Animation options",
                    cn: "探索 动画 选项",
                },
                DocBlock::Bullet {
                    en: "Browse Components for more examples",
                    cn: "浏览 组件 获取更多示例",
                },
            ],
        }),
        _ => None,
    }
}
