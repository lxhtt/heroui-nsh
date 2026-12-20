// Generated from the official EN/CN ColorSection components in the React Handbook MDX.
use crate::docs_ref::{
    HandbookColorFormField, HandbookColorSection, HandbookColorSideBySide, HandbookColorSoft,
    HandbookColorSwatch, HandbookColorValue,
};

pub const COLOR_0: HandbookColorSection = HandbookColorSection::SideBySide(
    HandbookColorSideBySide {
        name_en: "Accent",
        name_cn: "强调色",
        base: HandbookColorValue {
            variable: "--accent",
            css_value: None,
            tooltip_en: Some("--accent: oklch(0.6204 0.195 253.83)"),
            tooltip_cn: Some("--accent: oklch(0.6204 0.195 253.83)"),
        },
        hover: HandbookColorValue {
            variable: "--accent",
            css_value: Some("color-mix(in oklab, var(--accent) 90%, var(--accent-foreground) 10%)"),
            tooltip_en: Some(
                "--color-accent-hover:\n  color-mix(\n    in oklab,\n    var(--accent) 90%,\n    var(--accent-foreground) 10%\n  )",
            ),
            tooltip_cn: Some(
                "--color-accent-hover:\n  color-mix(\n    in oklab,\n    var(--accent) 90%,\n    var(--accent-foreground) 10%\n  )",
            ),
        },
        foreground: HandbookColorValue {
            variable: "--accent-foreground",
            css_value: None,
            tooltip_en: Some("--accent-foreground: var(--snow)"),
            tooltip_cn: Some("--accent-foreground: var(--snow)"),
        },
        soft: Some(HandbookColorSoft {
            base: HandbookColorValue {
                variable: "--accent",
                css_value: Some("color-mix(in oklab, var(--accent) 15%, transparent)"),
                tooltip_en: Some(
                    "--color-accent-soft:\n  color-mix(\n    in oklab,\n    var(--accent) 15%,\n    transparent\n  )",
                ),
                tooltip_cn: Some(
                    "--color-accent-soft:\n  color-mix(\n    in oklab,\n    var(--accent) 15%,\n    transparent\n  )",
                ),
            },
            hover: HandbookColorValue {
                variable: "--accent",
                css_value: Some("color-mix(in oklab, var(--accent) 20%, transparent)"),
                tooltip_en: Some(
                    "--color-accent-soft-hover:\n  color-mix(\n    in oklab,\n    var(--accent) 20%,\n    transparent\n  )",
                ),
                tooltip_cn: Some(
                    "--color-accent-soft-hover:\n  color-mix(\n    in oklab,\n    var(--accent) 20%,\n    transparent\n  )",
                ),
            },
            foreground: HandbookColorValue {
                variable: "--accent",
                css_value: Some("var(--accent)"),
                tooltip_en: Some("--color-accent-soft-foreground: var(--accent)"),
                tooltip_cn: Some("--color-accent-soft-foreground: var(--accent)"),
            },
        }),
    },
);
pub const COLOR_1: HandbookColorSection = HandbookColorSection::SideBySide(
    HandbookColorSideBySide {
        name_en: "Default",
        name_cn: "默认",
        base: HandbookColorValue {
            variable: "--default",
            css_value: None,
            tooltip_en: Some("--default: oklch(94% 0.001 286.375)"),
            tooltip_cn: Some("--default: oklch(94% 0.001 286.375)"),
        },
        hover: HandbookColorValue {
            variable: "--default",
            css_value: Some(
                "color-mix(in oklab, var(--default) 96%, var(--default-foreground) 4%)",
            ),
            tooltip_en: Some(
                "--color-default-hover:\n  color-mix(\n    in oklab,\n    var(--default) 96%,\n    var(--default-foreground) 4%\n  )",
            ),
            tooltip_cn: Some(
                "--color-default-hover:\n  color-mix(\n    in oklab,\n    var(--default) 96%,\n    var(--default-foreground) 4%\n  )",
            ),
        },
        foreground: HandbookColorValue {
            variable: "--default-foreground",
            css_value: None,
            tooltip_en: Some("--default-foreground: var(--eclipse)"),
            tooltip_cn: Some("--default-foreground: var(--eclipse)"),
        },
        soft: None,
    },
);
pub const COLOR_2: HandbookColorSection = HandbookColorSection::SideBySide(
    HandbookColorSideBySide {
        name_en: "Success",
        name_cn: "成功",
        base: HandbookColorValue {
            variable: "--success",
            css_value: None,
            tooltip_en: Some("--success: oklch(0.7329 0.1935 150.81)"),
            tooltip_cn: Some("--success: oklch(0.7329 0.1935 150.81)"),
        },
        hover: HandbookColorValue {
            variable: "--success",
            css_value: Some(
                "color-mix(in oklab, var(--success) 90%, var(--success-foreground) 10%)",
            ),
            tooltip_en: Some(
                "--color-success-hover:\n  color-mix(\n    in oklab,\n    var(--success) 90%,\n    var(--success-foreground) 10%\n  )",
            ),
            tooltip_cn: Some(
                "--color-success-hover:\n  color-mix(\n    in oklab,\n    var(--success) 90%,\n    var(--success-foreground) 10%\n  )",
            ),
        },
        foreground: HandbookColorValue {
            variable: "--success-foreground",
            css_value: None,
            tooltip_en: Some("--success-foreground: var(--eclipse)"),
            tooltip_cn: Some("--success-foreground: var(--eclipse)"),
        },
        soft: Some(HandbookColorSoft {
            base: HandbookColorValue {
                variable: "--success",
                css_value: Some("color-mix(in oklab, var(--success) 15%, transparent)"),
                tooltip_en: Some(
                    "--color-success-soft:\n  color-mix(\n    in oklab,\n    var(--success) 15%,\n    transparent\n  )",
                ),
                tooltip_cn: Some(
                    "--color-success-soft:\n  color-mix(\n    in oklab,\n    var(--success) 15%,\n    transparent\n  )",
                ),
            },
            hover: HandbookColorValue {
                variable: "--success",
                css_value: Some("color-mix(in oklab, var(--success) 20%, transparent)"),
                tooltip_en: Some(
                    "--color-success-soft-hover:\n  color-mix(\n    in oklab,\n    var(--success) 20%,\n    transparent\n  )",
                ),
                tooltip_cn: Some(
                    "--color-success-soft-hover:\n  color-mix(\n    in oklab,\n    var(--success) 20%,\n    transparent\n  )",
                ),
            },
            foreground: HandbookColorValue {
                variable: "--success",
                css_value: Some("var(--success)"),
                tooltip_en: Some("--color-success-soft-foreground: var(--success)"),
                tooltip_cn: Some("--color-success-soft-foreground: var(--success)"),
            },
        }),
    },
);
pub const COLOR_3: HandbookColorSection = HandbookColorSection::SideBySide(
    HandbookColorSideBySide {
        name_en: "Warning",
        name_cn: "警告",
        base: HandbookColorValue {
            variable: "--warning",
            css_value: None,
            tooltip_en: Some("--warning: oklch(0.7819 0.1585 72.33)"),
            tooltip_cn: Some("--warning: oklch(0.7819 0.1585 72.33)"),
        },
        hover: HandbookColorValue {
            variable: "--warning",
            css_value: Some(
                "color-mix(in oklab, var(--warning) 90%, var(--warning-foreground) 10%)",
            ),
            tooltip_en: Some(
                "--color-warning-hover:\n  color-mix(\n    in oklab,\n    var(--warning) 90%,\n    var(--warning-foreground) 10%\n  )",
            ),
            tooltip_cn: Some(
                "--color-warning-hover:\n  color-mix(\n    in oklab,\n    var(--warning) 90%,\n    var(--warning-foreground) 10%\n  )",
            ),
        },
        foreground: HandbookColorValue {
            variable: "--warning-foreground",
            css_value: None,
            tooltip_en: Some("--warning-foreground: var(--eclipse)"),
            tooltip_cn: Some("--warning-foreground: var(--eclipse)"),
        },
        soft: Some(HandbookColorSoft {
            base: HandbookColorValue {
                variable: "--warning",
                css_value: Some("color-mix(in oklab, var(--warning) 15%, transparent)"),
                tooltip_en: Some(
                    "--color-warning-soft:\n  color-mix(\n    in oklab,\n    var(--warning) 15%,\n    transparent\n  )",
                ),
                tooltip_cn: Some(
                    "--color-warning-soft:\n  color-mix(\n    in oklab,\n    var(--warning) 15%,\n    transparent\n  )",
                ),
            },
            hover: HandbookColorValue {
                variable: "--warning",
                css_value: Some("color-mix(in oklab, var(--warning) 20%, transparent)"),
                tooltip_en: Some(
                    "--color-warning-soft-hover:\n  color-mix(\n    in oklab,\n    var(--warning) 20%,\n    transparent\n  )",
                ),
                tooltip_cn: Some(
                    "--color-warning-soft-hover:\n  color-mix(\n    in oklab,\n    var(--warning) 20%,\n    transparent\n  )",
                ),
            },
            foreground: HandbookColorValue {
                variable: "--warning",
                css_value: Some("var(--warning)"),
                tooltip_en: Some("--color-warning-soft-foreground: var(--warning)"),
                tooltip_cn: Some("--color-warning-soft-foreground: var(--warning)"),
            },
        }),
    },
);
pub const COLOR_4: HandbookColorSection = HandbookColorSection::SideBySide(
    HandbookColorSideBySide {
        name_en: "Danger",
        name_cn: "危险",
        base: HandbookColorValue {
            variable: "--danger",
            css_value: None,
            tooltip_en: Some("--danger: oklch(0.6532 0.2328 25.74)"),
            tooltip_cn: Some("--danger: oklch(0.6532 0.2328 25.74)"),
        },
        hover: HandbookColorValue {
            variable: "--danger",
            css_value: Some("color-mix(in oklab, var(--danger) 90%, var(--danger-foreground) 10%)"),
            tooltip_en: Some(
                "--color-danger-hover:\n  color-mix(\n    in oklab,\n    var(--danger) 90%,\n    var(--danger-foreground) 10%\n  )",
            ),
            tooltip_cn: Some(
                "--color-danger-hover:\n  color-mix(\n    in oklab,\n    var(--danger) 90%,\n    var(--danger-foreground) 10%\n  )",
            ),
        },
        foreground: HandbookColorValue {
            variable: "--danger-foreground",
            css_value: None,
            tooltip_en: Some("--danger-foreground: var(--snow)"),
            tooltip_cn: Some("--danger-foreground: var(--snow)"),
        },
        soft: Some(HandbookColorSoft {
            base: HandbookColorValue {
                variable: "--danger",
                css_value: Some("color-mix(in oklab, var(--danger) 15%, transparent)"),
                tooltip_en: Some(
                    "--color-danger-soft:\n  color-mix(\n    in oklab,\n    var(--danger) 15%,\n    transparent\n  )",
                ),
                tooltip_cn: Some(
                    "--color-danger-soft:\n  color-mix(\n    in oklab,\n    var(--danger) 15%,\n    transparent\n  )",
                ),
            },
            hover: HandbookColorValue {
                variable: "--danger",
                css_value: Some("color-mix(in oklab, var(--danger) 20%, transparent)"),
                tooltip_en: Some(
                    "--color-danger-soft-hover:\n  color-mix(\n    in oklab,\n    var(--danger) 20%,\n    transparent\n  )",
                ),
                tooltip_cn: Some(
                    "--color-danger-soft-hover:\n  color-mix(\n    in oklab,\n    var(--danger) 20%,\n    transparent\n  )",
                ),
            },
            foreground: HandbookColorValue {
                variable: "--danger",
                css_value: Some("var(--danger)"),
                tooltip_en: Some("--color-danger-soft-foreground: var(--danger)"),
                tooltip_cn: Some("--color-danger-soft-foreground: var(--danger)"),
            },
        }),
    },
);
pub const COLOR_5: HandbookColorSection = HandbookColorSection::Stacked {
    light: &[
        HandbookColorSwatch {
            label_en: "Foreground",
            label_cn: "前景",
            value: HandbookColorValue {
                variable: "--foreground",
                css_value: None,
                tooltip_en: Some("--foreground: var(--eclipse)"),
                tooltip_cn: Some("--foreground: var(--eclipse)"),
            },
            border: false,
        },
        HandbookColorSwatch {
            label_en: "Muted",
            label_cn: "弱化",
            value: HandbookColorValue {
                variable: "--muted",
                css_value: None,
                tooltip_en: Some("--muted: oklch(0.5517 0.0138 285.94)"),
                tooltip_cn: Some("--muted: oklch(0.5517 0.0138 285.94)"),
            },
            border: false,
        },
        HandbookColorSwatch {
            label_en: "Segment",
            label_cn: "分段",
            value: HandbookColorValue {
                variable: "--segment",
                css_value: None,
                tooltip_en: Some("--segment: var(--white)"),
                tooltip_cn: Some("--segment: var(--white)"),
            },
            border: false,
        },
        HandbookColorSwatch {
            label_en: "Overlay",
            label_cn: "遮罩",
            value: HandbookColorValue {
                variable: "--overlay",
                css_value: None,
                tooltip_en: Some("--overlay: var(--white)"),
                tooltip_cn: Some("--overlay: var(--white)"),
            },
            border: false,
        },
        HandbookColorSwatch {
            label_en: "Link",
            label_cn: "链接",
            value: HandbookColorValue {
                variable: "--link",
                css_value: None,
                tooltip_en: Some("--link: var(--foreground)"),
                tooltip_cn: Some("--link: var(--foreground)"),
            },
            border: false,
        },
    ],
    dark: &[
        HandbookColorSwatch {
            label_en: "Foreground",
            label_cn: "前景",
            value: HandbookColorValue {
                variable: "--foreground",
                css_value: None,
                tooltip_en: Some("--foreground: var(--snow)"),
                tooltip_cn: Some("--foreground: var(--snow)"),
            },
            border: true,
        },
        HandbookColorSwatch {
            label_en: "Muted",
            label_cn: "弱化",
            value: HandbookColorValue {
                variable: "--muted",
                css_value: None,
                tooltip_en: Some("--muted: oklch(70.5% 0.015 286.067)"),
                tooltip_cn: Some("--muted: oklch(70.5% 0.015 286.067)"),
            },
            border: true,
        },
        HandbookColorSwatch {
            label_en: "Segment",
            label_cn: "分段",
            value: HandbookColorValue {
                variable: "--segment",
                css_value: None,
                tooltip_en: Some("--segment: oklch(0.3964 0.01 285.93)"),
                tooltip_cn: Some("--segment: oklch(0.3964 0.01 285.93)"),
            },
            border: true,
        },
        HandbookColorSwatch {
            label_en: "Overlay",
            label_cn: "遮罩",
            value: HandbookColorValue {
                variable: "--overlay",
                css_value: None,
                tooltip_en: Some("--overlay: oklch(0.2103 0.0059 285.89)"),
                tooltip_cn: Some("--overlay: oklch(0.2103 0.0059 285.89)"),
            },
            border: true,
        },
        HandbookColorSwatch {
            label_en: "Link",
            label_cn: "链接",
            value: HandbookColorValue {
                variable: "--link",
                css_value: None,
                tooltip_en: Some("--link: var(--foreground)"),
                tooltip_cn: Some("--link: var(--foreground)"),
            },
            border: true,
        },
    ],
};
pub const COLOR_6: HandbookColorSection = HandbookColorSection::Stacked {
    light: &[
        HandbookColorSwatch {
            label_en: "Background",
            label_cn: "背景",
            value: HandbookColorValue {
                variable: "--background",
                css_value: None,
                tooltip_en: Some("--background: oklch(0.9702 0 0)"),
                tooltip_cn: Some("--background: oklch(0.9702 0 0)"),
            },
            border: true,
        },
        HandbookColorSwatch {
            label_en: "Secondary",
            label_cn: "次级",
            value: HandbookColorValue {
                variable: "--background",
                css_value: Some("color-mix(in oklab, var(--background) 96%, var(--foreground) 4%)"),
                tooltip_en: Some(
                    "--color-background-secondary:\n  color-mix(\n    in oklab,\n    var(--background) 96%,\n    var(--foreground) 4%\n  )",
                ),
                tooltip_cn: Some(
                    "--color-background-secondary:\n  color-mix(\n    in oklab,\n    var(--background) 96%,\n    var(--foreground) 4%\n  )",
                ),
            },
            border: true,
        },
        HandbookColorSwatch {
            label_en: "Tertiary",
            label_cn: "第三级",
            value: HandbookColorValue {
                variable: "--background",
                css_value: Some("color-mix(in oklab, var(--background) 92%, var(--foreground) 8%)"),
                tooltip_en: Some(
                    "--color-background-tertiary:\n  color-mix(\n    in oklab,\n    var(--background) 92%,\n    var(--foreground) 8%\n  )",
                ),
                tooltip_cn: Some(
                    "--color-background-tertiary:\n  color-mix(\n    in oklab,\n    var(--background) 92%,\n    var(--foreground) 8%\n  )",
                ),
            },
            border: true,
        },
        HandbookColorSwatch {
            label_en: "Inverse",
            label_cn: "反色",
            value: HandbookColorValue {
                variable: "--foreground",
                css_value: None,
                tooltip_en: Some("--color-background-inverse: var(--foreground)"),
                tooltip_cn: Some("--color-background-inverse: var(--foreground)"),
            },
            border: false,
        },
    ],
    dark: &[
        HandbookColorSwatch {
            label_en: "Background",
            label_cn: "背景",
            value: HandbookColorValue {
                variable: "--background",
                css_value: None,
                tooltip_en: Some("--background: oklch(12% 0.005 285.823)"),
                tooltip_cn: Some("--background: oklch(12% 0.005 285.823)"),
            },
            border: true,
        },
        HandbookColorSwatch {
            label_en: "Secondary",
            label_cn: "次级",
            value: HandbookColorValue {
                variable: "--background",
                css_value: Some("color-mix(in oklab, var(--background) 96%, var(--foreground) 4%)"),
                tooltip_en: Some(
                    "--color-background-secondary:\n  color-mix(\n    in oklab,\n    var(--background) 96%,\n    var(--foreground) 4%\n  )",
                ),
                tooltip_cn: Some(
                    "--color-background-secondary:\n  color-mix(\n    in oklab,\n    var(--background) 96%,\n    var(--foreground) 4%\n  )",
                ),
            },
            border: true,
        },
        HandbookColorSwatch {
            label_en: "Tertiary",
            label_cn: "第三级",
            value: HandbookColorValue {
                variable: "--background",
                css_value: Some("color-mix(in oklab, var(--background) 92%, var(--foreground) 8%)"),
                tooltip_en: Some(
                    "--color-background-tertiary:\n  color-mix(\n    in oklab,\n    var(--background) 92%,\n    var(--foreground) 8%\n  )",
                ),
                tooltip_cn: Some(
                    "--color-background-tertiary:\n  color-mix(\n    in oklab,\n    var(--background) 92%,\n    var(--foreground) 8%\n  )",
                ),
            },
            border: true,
        },
        HandbookColorSwatch {
            label_en: "Inverse",
            label_cn: "反色",
            value: HandbookColorValue {
                variable: "--foreground",
                css_value: None,
                tooltip_en: Some("--color-background-inverse: var(--foreground)"),
                tooltip_cn: Some("--color-background-inverse: var(--foreground)"),
            },
            border: true,
        },
    ],
};
pub const COLOR_7: HandbookColorSection = HandbookColorSection::Stacked {
    light: &[
        HandbookColorSwatch {
            label_en: "Surface",
            label_cn: "表面",
            value: HandbookColorValue {
                variable: "--surface",
                css_value: None,
                tooltip_en: Some("--surface: var(--white)"),
                tooltip_cn: Some("--surface: var(--white)"),
            },
            border: true,
        },
        HandbookColorSwatch {
            label_en: "Secondary",
            label_cn: "次级",
            value: HandbookColorValue {
                variable: "--surface-secondary",
                css_value: None,
                tooltip_en: Some("--surface-secondary: oklch(0.9524 0.0013 286.37)"),
                tooltip_cn: Some("--surface-secondary: oklch(0.9524 0.0013 286.37)"),
            },
            border: true,
        },
        HandbookColorSwatch {
            label_en: "Tertiary",
            label_cn: "第三级",
            value: HandbookColorValue {
                variable: "--surface-tertiary",
                css_value: None,
                tooltip_en: Some("--surface-tertiary: oklch(0.9373 0.0013 286.37)"),
                tooltip_cn: Some("--surface-tertiary: oklch(0.9373 0.0013 286.37)"),
            },
            border: true,
        },
    ],
    dark: &[
        HandbookColorSwatch {
            label_en: "Surface",
            label_cn: "表面",
            value: HandbookColorValue {
                variable: "--surface",
                css_value: None,
                tooltip_en: Some("--surface: oklch(0.2103 0.0059 285.89)"),
                tooltip_cn: Some("--surface: oklch(0.2103 0.0059 285.89)"),
            },
            border: true,
        },
        HandbookColorSwatch {
            label_en: "Secondary",
            label_cn: "次级",
            value: HandbookColorValue {
                variable: "--surface-secondary",
                css_value: None,
                tooltip_en: Some("--surface-secondary: oklch(0.257 0.0037 286.14)"),
                tooltip_cn: Some("--surface-secondary: oklch(0.257 0.0037 286.14)"),
            },
            border: true,
        },
        HandbookColorSwatch {
            label_en: "Tertiary",
            label_cn: "第三级",
            value: HandbookColorValue {
                variable: "--surface-tertiary",
                css_value: None,
                tooltip_en: Some("--surface-tertiary: oklch(0.2721 0.0024 247.91)"),
                tooltip_cn: Some("--surface-tertiary: oklch(0.2721 0.0024 247.91)"),
            },
            border: true,
        },
    ],
};
pub const COLOR_8: HandbookColorSection = HandbookColorSection::FormField(HandbookColorFormField {
    bg: HandbookColorValue {
        variable: "--field-background",
        css_value: None,
        tooltip_en: Some("--field-background: var(--white)"),
        tooltip_cn: Some("--field-background: var(--white)"),
    },
    bg_hover: HandbookColorValue {
        variable: "color-mix(in oklab, var(--field-background) 90%, var(--field-foreground) 10%)",
        css_value: None,
        tooltip_en: Some(
            "--color-field-hover:\n  color-mix(\n    in oklab,\n    var(--field-background, var(--default)) 90%,\n    var(--field-foreground, var(--foreground)) 2%\n  )",
        ),
        tooltip_cn: Some(
            "--color-field-hover:\n  color-mix(\n    in oklab,\n    var(--field-background, var(--default)) 90%,\n    var(--field-foreground, var(--foreground)) 2%\n  )",
        ),
    },
    bg_focus: HandbookColorValue {
        variable: "--field-background",
        css_value: None,
        tooltip_en: Some("--color-field-focus:\n  var(--field-background, var(--default))"),
        tooltip_cn: Some("--color-field-focus:\n  var(--field-background, var(--default))"),
    },
    placeholder: HandbookColorValue {
        variable: "--field-placeholder",
        css_value: None,
        tooltip_en: Some("--field-placeholder: var(--muted)"),
        tooltip_cn: Some("--field-placeholder: var(--muted)"),
    },
    foreground: HandbookColorValue {
        variable: "--field-foreground",
        css_value: None,
        tooltip_en: Some("--field-foreground: oklch(0.2103 0.0059 285.89)"),
        tooltip_cn: Some("--field-foreground: oklch(0.2103 0.0059 285.89)"),
    },
});
pub const COLOR_9: HandbookColorSection = HandbookColorSection::Stacked {
    light: &[
        HandbookColorSwatch {
            label_en: "Separator",
            label_cn: "分隔线",
            value: HandbookColorValue {
                variable: "--separator",
                css_value: None,
                tooltip_en: Some("--separator: oklch(92% 0.004 286.32)"),
                tooltip_cn: Some("--separator: oklch(92% 0.004 286.32)"),
            },
            border: true,
        },
        HandbookColorSwatch {
            label_en: "Secondary",
            label_cn: "次级",
            value: HandbookColorValue {
                variable: "--surface",
                css_value: Some(
                    "color-mix(in oklab, var(--surface) 85%, var(--surface-foreground) 15%)",
                ),
                tooltip_en: Some(
                    "--color-separator-secondary:\n  color-mix(\n    in oklab,\n    var(--surface) 85%,\n    var(--surface-foreground) 15%\n  )",
                ),
                tooltip_cn: Some(
                    "--color-separator-secondary:\n  color-mix(\n    in oklab,\n    var(--surface) 85%,\n    var(--surface-foreground) 15%\n  )",
                ),
            },
            border: true,
        },
        HandbookColorSwatch {
            label_en: "Tertiary",
            label_cn: "第三级",
            value: HandbookColorValue {
                variable: "--surface",
                css_value: Some(
                    "color-mix(in oklab, var(--surface) 81%, var(--surface-foreground) 19%)",
                ),
                tooltip_en: Some(
                    "--color-separator-tertiary:\n  color-mix(\n    in oklab,\n    var(--surface) 81%,\n    var(--surface-foreground) 19%\n  )",
                ),
                tooltip_cn: Some(
                    "--color-separator-tertiary:\n  color-mix(\n    in oklab,\n    var(--surface) 81%,\n    var(--surface-foreground) 19%\n  )",
                ),
            },
            border: true,
        },
    ],
    dark: &[
        HandbookColorSwatch {
            label_en: "Separator",
            label_cn: "分隔线",
            value: HandbookColorValue {
                variable: "--separator",
                css_value: None,
                tooltip_en: Some("--separator: oklch(25% 0.006 286.033)"),
                tooltip_cn: Some("--separator: oklch(25% 0.006 286.033)"),
            },
            border: true,
        },
        HandbookColorSwatch {
            label_en: "Secondary",
            label_cn: "次级",
            value: HandbookColorValue {
                variable: "--surface",
                css_value: Some(
                    "color-mix(in oklab, var(--surface) 85%, var(--surface-foreground) 15%)",
                ),
                tooltip_en: Some(
                    "--color-separator-secondary:\n  color-mix(\n    in oklab,\n    var(--surface) 85%,\n    var(--surface-foreground) 15%\n  )",
                ),
                tooltip_cn: Some(
                    "--color-separator-secondary:\n  color-mix(\n    in oklab,\n    var(--surface) 85%,\n    var(--surface-foreground) 15%\n  )",
                ),
            },
            border: true,
        },
        HandbookColorSwatch {
            label_en: "Tertiary",
            label_cn: "第三级",
            value: HandbookColorValue {
                variable: "--surface",
                css_value: Some(
                    "color-mix(in oklab, var(--surface) 81%, var(--surface-foreground) 19%)",
                ),
                tooltip_en: Some(
                    "--color-separator-tertiary:\n  color-mix(\n    in oklab,\n    var(--surface) 81%,\n    var(--surface-foreground) 19%\n  )",
                ),
                tooltip_cn: Some(
                    "--color-separator-tertiary:\n  color-mix(\n    in oklab,\n    var(--surface) 81%,\n    var(--surface-foreground) 19%\n  )",
                ),
            },
            border: true,
        },
    ],
};
pub const COLOR_10: HandbookColorSection = HandbookColorSection::Stacked {
    light: &[
        HandbookColorSwatch {
            label_en: "Border",
            label_cn: "边框",
            value: HandbookColorValue {
                variable: "--border",
                css_value: None,
                tooltip_en: Some("--border: oklch(90% 0.004 286.32)"),
                tooltip_cn: Some("--border: oklch(90% 0.004 286.32)"),
            },
            border: false,
        },
        HandbookColorSwatch {
            label_en: "Backdrop",
            label_cn: "背衬",
            value: HandbookColorValue {
                variable: "--backdrop",
                css_value: None,
                tooltip_en: Some("--backdrop: rgba(0, 0, 0, 0.5)"),
                tooltip_cn: Some("--backdrop: rgba(0, 0, 0, 0.5)"),
            },
            border: false,
        },
        HandbookColorSwatch {
            label_en: "Overlay",
            label_cn: "遮罩",
            value: HandbookColorValue {
                variable: "--overlay",
                css_value: None,
                tooltip_en: Some("--overlay: var(--white)"),
                tooltip_cn: Some("--overlay: var(--white)"),
            },
            border: true,
        },
        HandbookColorSwatch {
            label_en: "Segment",
            label_cn: "分段",
            value: HandbookColorValue {
                variable: "--segment",
                css_value: None,
                tooltip_en: Some("--segment: var(--white)"),
                tooltip_cn: Some("--segment: var(--white)"),
            },
            border: true,
        },
    ],
    dark: &[
        HandbookColorSwatch {
            label_en: "Border",
            label_cn: "边框",
            value: HandbookColorValue {
                variable: "--border",
                css_value: None,
                tooltip_en: Some("--border: oklch(28% 0.006 286.033)"),
                tooltip_cn: Some("--border: oklch(28% 0.006 286.033)"),
            },
            border: false,
        },
        HandbookColorSwatch {
            label_en: "Backdrop",
            label_cn: "背衬",
            value: HandbookColorValue {
                variable: "--backdrop",
                css_value: None,
                tooltip_en: Some("--backdrop: rgba(0, 0, 0, 0.6)"),
                tooltip_cn: Some("--backdrop: rgba(0, 0, 0, 0.6)"),
            },
            border: false,
        },
        HandbookColorSwatch {
            label_en: "Overlay",
            label_cn: "遮罩",
            value: HandbookColorValue {
                variable: "--overlay",
                css_value: None,
                tooltip_en: Some("--overlay: oklch(0.2103 0.0059 285.89)"),
                tooltip_cn: Some("--overlay: oklch(0.2103 0.0059 285.89)"),
            },
            border: true,
        },
        HandbookColorSwatch {
            label_en: "Segment",
            label_cn: "分段",
            value: HandbookColorValue {
                variable: "--segment",
                css_value: None,
                tooltip_en: Some("--segment: oklch(0.3964 0.01 285.93)"),
                tooltip_cn: Some("--segment: oklch(0.3964 0.01 285.93)"),
            },
            border: true,
        },
    ],
};
pub const COLOR_11: HandbookColorSection = HandbookColorSection::Primitive(&[
    HandbookColorSwatch {
        label_en: "White",
        label_cn: "白",
        value: HandbookColorValue {
            variable: "--white",
            css_value: None,
            tooltip_en: Some("--white: oklch(100% 0 0)"),
            tooltip_cn: Some("--white: oklch(100% 0 0)"),
        },
        border: true,
    },
    HandbookColorSwatch {
        label_en: "Black",
        label_cn: "黑",
        value: HandbookColorValue {
            variable: "--black",
            css_value: None,
            tooltip_en: Some("--black: oklch(0% 0 0)"),
            tooltip_cn: Some("--black: oklch(0% 0 0)"),
        },
        border: false,
    },
    HandbookColorSwatch {
        label_en: "Snow",
        label_cn: "雪白",
        value: HandbookColorValue {
            variable: "--snow",
            css_value: None,
            tooltip_en: Some("--snow: oklch(0.9911 0 0)"),
            tooltip_cn: Some("--snow: oklch(0.9911 0 0)"),
        },
        border: true,
    },
    HandbookColorSwatch {
        label_en: "Eclipse",
        label_cn: "月蚀",
        value: HandbookColorValue {
            variable: "--eclipse",
            css_value: None,
            tooltip_en: Some("--eclipse: oklch(0.2103 0.0059 285.89)"),
            tooltip_cn: Some("--eclipse: oklch(0.2103 0.0059 285.89)"),
        },
        border: false,
    },
]);
