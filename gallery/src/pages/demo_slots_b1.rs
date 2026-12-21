//! Inline official MDX `<ComponentPreview name="..." />` slots for Batch 1
//! (`button-group`, `close-button`, `toggle-button`, `toggle-button-group`,
//! `slider`, `switch`) plus `skeleton` and `toast`.
//! Zero duplicate headings — each box renders directly beneath its exact official MDX heading.

use std::rc::Rc;
use std::time::Duration;

use hero::{
    ButtonSize, ButtonVariant, HeroColor, HeroSize, SkeletonAnimationType, SliderEvent,
    ToastOptions, ToastPlacement, ToggleButtonEvent, ToggleChangeEvent, active_theme,
    dismiss_toast, push_toast_with, set_toast_placement, toast_placement, update_toast,
};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::{
    control_segmented, control_switch, icon_star, icon_star_fill, icon_thumbs_up, icon_xmark,
    preview_section, preview_section_with_controls,
};
use crate::i18n::tr;

fn pct_full() -> Length {
    Length::Definite(DefiniteLength::Fraction(Percentage(1.0)))
}

pub fn demo_slot_b1(slug: &str, demo: &str) -> Option<AnyElement> {
    match slug {
        "button-group" => button_group_slot(demo),
        "close-button" => close_button_slot(demo),
        "toggle-button" => toggle_button_slot(demo),
        "toggle-button-group" => toggle_button_group_slot(demo),
        "slider" => slider_slot(demo),
        "switch" => switch_slot(demo),
        "skeleton" => skeleton_slot(demo),
        "toast" => toast_slot(demo),
        _ => None,
    }
}

fn button_group_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "button-group-basic" => {
            let merge_open = signal(false);
            let merge_mode = signal(0usize);
            let merge_trigger_ref = element_ref();
            Some(
                preview_section(
                    "",
                    r#"hero::button_group()
    .child(hero::button("Merge pull request"))
    .child(hero::button("▾").icon_only(true))"#,
                    r#"<ButtonGroup>
  <Button>Merge pull request</Button>
  <Dropdown><Button isIconOnly><ChevronDown /></Button>...</Dropdown>
</ButtonGroup>"#,
                    move || {
                        let modes = [
                            tr("Merge pull request", "合并拉取请求"),
                            tr("Squash and merge", "压缩并合并"),
                            tr("Rebase and merge", "变基并合并"),
                        ];
                        view()
                            .flex_col()
                            .items_start()
                            .gap_5()
                            .child(
                                hero::button_group()
                                    .child(hero::button(move || modes[merge_mode.get() % 3]))
                                    .child(
                                        hero::button("")
                                            .element_ref(&merge_trigger_ref)
                                            .icon_only(true)
                                            .aria_label(move || tr("More options", "更多选项"))
                                            .child(dynamic(move || hero::gravity_icon(hero::GravityIcon::ChevronDown, active_theme().foreground, 14.0).into_element()))
                                            .on_press(move || merge_open.update(|o| *o = !*o)),
                                    ),
                            )
                            .child(dynamic(move || {
                                merge_open.get().then(|| {
                                    overlay()
                                        .anchor(&merge_trigger_ref)
                                        .placement(Placement::Bottom)
                                        .align(Align::End)
                                        .offset(px(6.0))
                                        .on_press_outside(move |_: &Point<Points>| {
                                            merge_open.set(false);
                                            merge_trigger_ref.focus();
                                        })
                                        .on_cancel(move || {
                                            merge_open.set(false);
                                            merge_trigger_ref.focus();
                                        })
                                        .child(
                                            view()
                                                .role(AccessibilityRole::Menu)
                                                .flex_col()
                                                .gap_1()
                                                .p_2()
                                                .rounded(px(14.0))
                                                .bg(move || active_theme().overlay)
                                                .border(px(1.0))
                                                .border_color(move || active_theme().border)
                                                .shadow_lg()
                                                .child(
                                                    hero::button(move || tr("Create a merge commit", "创建合并提交"))
                                                        .variant(ButtonVariant::Ghost)
                                                        .size(ButtonSize::Sm)
                                                        .on_press(move || {
                                                            merge_mode.set(0);
                                                            merge_open.set(false);
                                                            merge_trigger_ref.focus();
                                                        }),
                                                )
                                                .child(
                                                    hero::button(move || tr("Squash and merge", "压缩并合并"))
                                                        .variant(ButtonVariant::Ghost)
                                                        .size(ButtonSize::Sm)
                                                        .on_press(move || {
                                                            merge_mode.set(1);
                                                            merge_open.set(false);
                                                            merge_trigger_ref.focus();
                                                        }),
                                                )
                                                .child(
                                                    hero::button(move || tr("Rebase and merge", "变基并合并"))
                                                        .variant(ButtonVariant::Ghost)
                                                        .size(ButtonSize::Sm)
                                                        .on_press(move || {
                                                            merge_mode.set(2);
                                                            merge_open.set(false);
                                                            merge_trigger_ref.focus();
                                                        }),
                                                ),
                                        )
                                        .into_element()
                                })
                            }))
                            .child(
                                view()
                                    .flex_row()
                                    .flex_wrap()
                                    .gap_2()
                                    .child(
                                        hero::button_group()
                                            .child(hero::button("Fork · 24").variant(ButtonVariant::Tertiary).size(ButtonSize::Sm))
                                            .child(hero::button("").icon_only(true).variant(ButtonVariant::Tertiary).size(ButtonSize::Sm).child(dynamic(move || hero::gravity_icon(hero::GravityIcon::ChevronDown, active_theme().foreground, 12.0).into_element()))),
                                    )
                                    .child(
                                        hero::button_group()
                                            .child(
                                                hero::button("2.4K")
                                                    .variant(ButtonVariant::Tertiary)
                                                    .size(ButtonSize::Sm)
                                                    .child(dynamic(move || {
                                                        icon_thumbs_up(
                                                            active_theme().default_foreground,
                                                            14.0,
                                                        )
                                                        .into_element()
                                                    })),
                                            )
                                            .child(hero::button("").icon_only(true).variant(ButtonVariant::Tertiary).size(ButtonSize::Sm).child(dynamic(move || hero::gravity_icon(hero::GravityIcon::ThumbsDown, active_theme().foreground, 14.0).into_element()))),
                                    )
                                    .child(
                                        hero::button_group()
                                            .child(
                                                hero::button("Star")
                                                    .variant(ButtonVariant::Tertiary)
                                                    .size(ButtonSize::Sm)
                                                    .child(dynamic(move || {
                                                        icon_star(
                                                            active_theme().default_foreground,
                                                            14.0,
                                                        )
                                                        .into_element()
                                                    })),
                                            )
                                            .child(hero::button("104").variant(ButtonVariant::Tertiary).size(ButtonSize::Sm)),
                                    ),
                            )
                            .child(
                                hero::button_group()
                                    .child(hero::button(move || tr("Previous", "上一页")).variant(ButtonVariant::Tertiary).size(ButtonSize::Sm).child(dynamic(move || hero::gravity_icon(hero::GravityIcon::ChevronLeft, active_theme().foreground, 13.0).into_element())))
                                    .child(hero::button(move || tr("Next", "下一页")).variant(ButtonVariant::Tertiary).size(ButtonSize::Sm).child(dynamic(move || hero::gravity_icon(hero::GravityIcon::ChevronRight, active_theme().foreground, 13.0).into_element()))),
                            )
                            .child(
                                hero::button_group()
                                    .child(hero::button(move || tr("Left", "左")).variant(ButtonVariant::Tertiary).size(ButtonSize::Sm))
                                    .child(hero::button(move || tr("Center", "中")).variant(ButtonVariant::Tertiary).size(ButtonSize::Sm))
                                    .child(hero::button(move || tr("Right", "右")).variant(ButtonVariant::Tertiary).size(ButtonSize::Sm)),
                            )
                    },
                )
                .into_element(),
            )
        }
        "button-group-variants" => Some(
            preview_section(
                "",
                r#"// Primary, Secondary, Tertiary, Outline, Ghost, Danger"#,
                r#"<ButtonGroup variant="primary|secondary|tertiary|outline|ghost|danger">
  <Button>First</Button><Button>Second</Button><Button>Third</Button>
</ButtonGroup>"#,
                || {
                    let vars = [
                        ("Primary", "主要", ButtonVariant::Primary),
                        ("Secondary", "次要", ButtonVariant::Secondary),
                        ("Tertiary", "第三", ButtonVariant::Tertiary),
                        ("Outline", "线框", ButtonVariant::Outline),
                        ("Ghost", "幽灵", ButtonVariant::Ghost),
                        ("Danger", "危险", ButtonVariant::Danger),
                    ];
                    let mut col = view().flex_col().gap_4();
                    for (en, cn, v) in vars {
                        col = col.child(
                            view()
                                .flex_col()
                                .items_start()
                                .gap_1()
                                .child(
                                    text(move || tr(en, cn))
                                        .text_size(px(12.5))
                                        .text_color(move || active_theme().muted),
                                )
                                .child(
                                    hero::button_group()
                                        .child(hero::button(move || tr("First", "第一项")).variant(v))
                                        .child(hero::button(move || tr("Second", "第二项")).variant(v))
                                        .child(hero::button(move || tr("Third", "第三项")).variant(v)),
                                ),
                        );
                    }
                    col
                },
            )
            .into_element(),
        ),
        "button-group-sizes" => Some(
            preview_section(
                "",
                r#"hero::button_group().child(hero::button("First").size(ButtonSize::Sm | Md | Lg))..."#,
                r#"<ButtonGroup size="sm|md|lg"><Button>First</Button>...</ButtonGroup>"#,
                || {
                    let sizes = [
                        ("Small", "小", ButtonSize::Sm),
                        ("Medium (default)", "中（默认）", ButtonSize::Md),
                        ("Large", "大", ButtonSize::Lg),
                    ];
                    let mut col = view().flex_col().gap_4();
                    for (en, cn, s) in sizes {
                        col = col.child(
                            view()
                                .flex_col()
                                .items_start()
                                .gap_1()
                                .child(
                                    text(move || tr(en, cn))
                                        .text_size(px(12.5))
                                        .text_color(move || active_theme().muted),
                                )
                                .child(
                                    hero::button_group()
                                        .child(hero::button(move || tr("First", "第一项")).size(s).variant(ButtonVariant::Secondary))
                                        .child(hero::button(move || tr("Second", "第二项")).size(s).variant(ButtonVariant::Secondary))
                                        .child(hero::button(move || tr("Third", "第三项")).size(s).variant(ButtonVariant::Secondary)),
                                ),
                        );
                    }
                    col
                },
            )
            .into_element(),
        ),
        "button-group-orientation" => Some(
            preview_section(
                "",
                r#"hero::button_group() // horizontal
hero::button_group().vertical(true) // vertical"#,
                r#"<ButtonGroup orientation="horizontal" />
<ButtonGroup orientation="vertical" />"#,
                || {
                    view()
                        .flex_col()
                        .items_start()
                        .gap_4()
                        .child(
                            view()
                                .flex_col()
                                .items_start()
                                .gap_1()
                                .child(text(move || tr("Horizontal", "横向")).text_size(px(12.5)).text_color(move || active_theme().muted))
                                .child(
                                    hero::button_group()
                                        .child(hero::button(move || tr("First", "第一项")).variant(ButtonVariant::Secondary))
                                        .child(hero::button(move || tr("Second", "第二项")).variant(ButtonVariant::Secondary))
                                        .child(hero::button(move || tr("Third", "第三项")).variant(ButtonVariant::Secondary)),
                                ),
                        )
                        .child(
                            view()
                                .flex_col()
                                .items_start()
                                .gap_1()
                                .child(text(move || tr("Vertical", "纵向")).text_size(px(12.5)).text_color(move || active_theme().muted))
                                .child(
                                    hero::button_group()
                                        .vertical(true)
                                        .child(hero::button(move || tr("First", "第一项")).variant(ButtonVariant::Secondary))
                                        .child(hero::button(move || tr("Second", "第二项")).variant(ButtonVariant::Secondary))
                                        .child(hero::button(move || tr("Third", "第三项")).variant(ButtonVariant::Secondary)),
                                ),
                        )
                },
            )
            .into_element(),
        ),
        "button-group-disabled" => Some(
            preview_section(
                "",
                r#"// All buttons disabled vs single button override"#,
                r#"<ButtonGroup isDisabled>...</ButtonGroup>
<ButtonGroup isDisabled><Button isDisabled={false}>Third (enabled)</Button></ButtonGroup>"#,
                || {
                    view()
                        .flex_col()
                        .items_start()
                        .gap_4()
                        .child(
                            view()
                                .flex_col()
                                .items_start()
                                .gap_1()
                                .child(text(move || tr("All buttons disabled", "全部禁用")).text_size(px(12.5)).text_color(move || active_theme().muted))
                                .child(
                                    hero::button_group()
                                        .disabled(true)
                                        .child(hero::button(move || tr("First", "第一项")).disabled(true))
                                        .child(hero::button(move || tr("Second", "第二项")).disabled(true))
                                        .child(hero::button(move || tr("Third", "第三项")).disabled(true)),
                                ),
                        )
                        .child(
                            view()
                                .flex_col()
                                .items_start()
                                .gap_1()
                                .child(text(move || tr("Group disabled, but one button overrides", "组已禁用，但单个按钮可覆盖")).text_size(px(12.5)).text_color(move || active_theme().muted))
                                .child(
                                    hero::button_group()
                                        .disabled(true)
                                        .child(hero::button(move || tr("First", "第一项")).disabled(true))
                                        .child(hero::button(move || tr("Second", "第二项")).disabled(true))
                                        .child(hero::button(move || tr("Third (enabled)", "第三项（启用）"))),
                                ),
                        )
                },
            )
            .into_element(),
        ),
        "button-group-with-icons" => {
            let active = signal("left".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::button_group()
    .child(hero::button("Align Left").variant(ButtonVariant::Secondary))
    .child(hero::button("Align Center").variant(ButtonVariant::Secondary))
    .child(hero::button("Align Right").variant(ButtonVariant::Secondary))"#,
                    r#"<ButtonGroup variant="secondary">
  <Button><IconAlignLeft /> Left</Button>
  <Button><IconAlignCenter /> Center</Button>
  <Button><IconAlignRight /> Right</Button>
</ButtonGroup>"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_3()
                            .child(
                                hero::button_group()
                                    .child(
                                        hero::button(move || tr("≡ Left", "≡ 左对齐"))
                                            .variant(move || if active.get() == "left" { ButtonVariant::Primary } else { ButtonVariant::Secondary })
                                            .size(ButtonSize::Sm)
                                            .on_press(move || active.set("left".to_string())),
                                    )
                                    .child(
                                        hero::button(move || tr("☰ Center", "☰ 居中"))
                                            .variant(move || if active.get() == "center" { ButtonVariant::Primary } else { ButtonVariant::Secondary })
                                            .size(ButtonSize::Sm)
                                            .on_press(move || active.set("center".to_string())),
                                    )
                                    .child(
                                        hero::button(move || tr("≣ Right", "≣ 右对齐"))
                                            .variant(move || if active.get() == "right" { ButtonVariant::Primary } else { ButtonVariant::Secondary })
                                            .size(ButtonSize::Sm)
                                            .on_press(move || active.set("right".to_string())),
                                    ),
                            )
                            .child(
                                hero::button_group()
                                    .child(hero::button("").variant(ButtonVariant::Outline).size(ButtonSize::Sm).child(dynamic(move || hero::gravity_icon(hero::GravityIcon::ChevronLeft, active_theme().foreground, 14.0).into_element())).on_press(move || active.set("left".to_string())))
                                    .child(hero::button("").variant(ButtonVariant::Outline).size(ButtonSize::Sm).child(dynamic(move || hero::gravity_icon(hero::GravityIcon::CircleFill, active_theme().foreground, 8.0).into_element())).on_press(move || active.set("center".to_string())))
                                    .child(hero::button("").variant(ButtonVariant::Outline).size(ButtonSize::Sm).child(dynamic(move || hero::gravity_icon(hero::GravityIcon::ChevronRight, active_theme().foreground, 14.0).into_element())).on_press(move || active.set("right".to_string()))),
                            )
                    },
                )
                .into_element(),
            )
        }
        "button-group-full-width" => Some(
            preview_section(
                "",
                r#"view().w(px(360.0)).child(hero::button_group().child(...))"#,
                r#"<ButtonGroup fullWidth>
  <Button>First</Button>
  <Button>Second</Button>
  <Button>Third</Button>
</ButtonGroup>"#,
                || {
                    view().w(px(360.0)).max_w(pct_full()).child(
                        hero::button_group()
                            .full_width(true)
                            .child(hero::button(move || tr("First", "第一项")).variant(ButtonVariant::Secondary).full_width(true))
                            .child(hero::button(move || tr("Second", "第二项")).variant(ButtonVariant::Secondary).full_width(true))
                            .child(hero::button(move || tr("Third", "第三项")).variant(ButtonVariant::Secondary).full_width(true)),
                    )
                },
            )
            .into_element(),
        ),
        "button-group-without-separator" => Some(
            preview_section(
                "",
                r#"view().flex_row().gap_2()
    .child(hero::button("First").variant(ButtonVariant::Tertiary))
    .child(hero::button("Second").variant(ButtonVariant::Tertiary))
    .child(hero::button("Third").variant(ButtonVariant::Tertiary))"#,
                r#"<ButtonGroup hideSeparator variant="tertiary">
  <Button>First</Button>
  <Button>Second</Button>
  <Button>Third</Button>
</ButtonGroup>"#,
                || {
                    view()
                        .flex_row()
                        .gap_1()
                        .p_1()
                        .rounded(px(999.0))
                        .bg(move || active_theme().default)
                        .child(hero::button(move || tr("First", "第一")).variant(ButtonVariant::Tertiary).size(ButtonSize::Sm))
                        .child(hero::button(move || tr("Second", "第二")).variant(ButtonVariant::Tertiary).size(ButtonSize::Sm))
                        .child(hero::button(move || tr("Third", "第三")).variant(ButtonVariant::Tertiary).size(ButtonSize::Sm))
                },
            )
            .into_element(),
        ),
        "button-group-custom-styles" => {
            let mode = signal(0usize);
            Some(
                preview_section(
                    "",
                    r#"// GitHub-style merge action split button group"#,
                    r#"<ButtonGroup className="rounded-lg shadow-sm">
  <Button>Create a merge commit</Button>
  <Button isIconOnly><ChevronDown /></Button>
</ButtonGroup>"#,
                    move || {
                        let labels = [
                            tr("Create a merge commit", "创建合并提交"),
                            tr("Squash and merge", "压缩并合并"),
                            tr("Rebase and merge", "变基并合并"),
                        ];
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(
                                view()
                                    .flex_row()
                                    .rounded(px(12.0))
                                    .overflow_hidden()
                                    .shadow_sm()
                                    .border(px(1.0))
                                    .border_color(move || hero::with_alpha(active_theme().accent, 0.35))
                                    .child(
                                        hero::button(move || labels[mode.get() % 3])
                                            .variant(ButtonVariant::Primary)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || mode.update(|m| *m = (*m + 1) % 3)),
                                    )
                                    .child(
                                        hero::button("")
                                            .variant(ButtonVariant::Primary)
                                            .size(ButtonSize::Sm)
                                            .child(dynamic(move || hero::gravity_icon(hero::GravityIcon::ChevronDown, active_theme().accent_foreground, 12.0).into_element()))
                                            .on_press(move || mode.update(|m| *m = (*m + 1) % 3)),
                                    ),
                            )
                            .child(
                                text(move || tr("Click to cycle merge strategy", "点击切换合并策略"))
                                    .text_size(px(12.0))
                                    .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        _ => None,
    }
}

fn close_button_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "close-button-default" => Some(
            preview_section(
                "",
                r#"hero::close_button().variant(CloseButtonVariant::Default)
hero::close_button().variant(CloseButtonVariant::Outline)"#,
                r#"<CloseButton />
<CloseButton variant="outline" />"#,
                || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap_4()
                        .child(hero::close_button())
                        .child(hero::close_button().disabled(true))
                },
            )
            .into_element(),
        ),
        "close-button-interactive" => {
            let count = signal(0_u32);
            Some(
                preview_section(
                    "",
                    r#"hero::close_button().on_press(move || count.update(|c| *c += 1))"#,
                    r#"<CloseButton onPress={() => setCount(c => c + 1)} />"#,
                    move || {
                        view()
                            .flex_row()
                            .items_center()
                            .gap_3()
                            .child(hero::close_button().on_press(move || count.update(|c| *c += 1)))
                            .child(
                                text(move || {
                                    format!("{}: {}", tr("Dismissed", "点击次数"), count.get())
                                })
                                .text_size(px(13.0))
                                .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "close-button-with-custom-icon" => {
            let last = signal("None".to_string());
            Some(
                preview_section(
                    "",
                    r#"// Custom icon close buttons with accessible labels"#,
                    r#"<CloseButton><XmarkCircle /></CloseButton>
<CloseButton><ArrowUturnLeft /></CloseButton>"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap_3()
                                    .child(
                                        view()
                                            .role(AccessibilityRole::Button)
                                            .w(px(32.0))
                                            .h(px(32.0))
                                            .rounded(px(999.0))
                                            .bg(move || active_theme().default)
                                            .hover(move |s| s.bg(active_theme().default_hover))
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .on_press(move || last.set("Custom Icon".to_string()))
                                            .child(dynamic(move || {
                                                hero::gravity_icon(
                                                    hero::GravityIcon::Xmark,
                                                    active_theme().foreground,
                                                    15.0,
                                                )
                                                .into_element()
                                            })),
                                    )
                                    .child(
                                        view()
                                            .role(AccessibilityRole::Button)
                                            .w(px(32.0))
                                            .h(px(32.0))
                                            .rounded(px(999.0))
                                            .border(px(1.0))
                                            .border_color(move || active_theme().border)
                                            .hover(move |s| s.bg(active_theme().default))
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .on_press(move || {
                                                last.set("Alternative Icon".to_string())
                                            })
                                            .child(dynamic(move || {
                                                icon_xmark(active_theme().muted, 13.0)
                                                    .into_element()
                                            })),
                                    ),
                            )
                            .child(
                                text(move || {
                                    format!("{}: {}", tr("Clicked", "已点击"), last.get())
                                })
                                .text_size(px(12.0))
                                .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "close-button-custom-styles" => Some(
            preview_section(
                "",
                r#"// Styled square & soft-danger close buttons"#,
                r#"<CloseButton className="rounded-lg bg-danger-soft text-danger" />"#,
                || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .w(px(32.0))
                                .h(px(32.0))
                                .rounded(px(8.0))
                                .bg(move || hero::with_alpha(active_theme().danger, 0.14))
                                .hover(move |s| s.bg(hero::with_alpha(active_theme().danger, 0.24)))
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .child(dynamic(move || {
                                    hero::gravity_icon(
                                        hero::GravityIcon::Xmark,
                                        active_theme().danger,
                                        18.0,
                                    )
                                    .into_element()
                                })),
                        )
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .w(px(32.0))
                                .h(px(32.0))
                                .rounded(px(999.0))
                                .bg(move || active_theme().foreground)
                                .hover(move |s| s.opacity(0.85))
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .child(dynamic(move || {
                                    hero::gravity_icon(
                                        hero::GravityIcon::Xmark,
                                        active_theme().background,
                                        18.0,
                                    )
                                    .into_element()
                                })),
                        )
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn toggle_button_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "toggle-button-basic" => {
            let sel = signal(false);
            let tb_size = signal(HeroSize::Md);
            let tb_dis = signal(false);
            Some(
                preview_section_with_controls(
                    "",
                    move || {
                        format!(
                            "hero::toggle_button(\"Pin\")\n    .selected({})\n    .disabled({})\n    .size(ButtonSize::{:?})",
                            sel.get(),
                            tb_dis.get(),
                            tb_size.get()
                        )
                    },
                    move || {
                        format!(
                            "<ToggleButton isSelected={{{}}} isDisabled={{{}}}>Pin</ToggleButton>",
                            sel.get(),
                            tb_dis.get()
                        )
                    },
                    move || sel.get() || tb_dis.get() || tb_size.get() != HeroSize::Md,
                    move || {
                        sel.set(false);
                        tb_dis.set(false);
                        tb_size.set(HeroSize::Md);
                    },
                    move || {
                        hero::toggle_button(move || tr("Pin", "固定"))
                            .selected(move || sel.get())
                            .size(move || tb_size.get())
                            .disabled(move || tb_dis.get())
                            .on_change(move |ev: &ToggleButtonEvent| {
                                let ToggleButtonEvent::Change { selected } = ev;
                                sel.set(*selected);
                            })
                    },
                    move || {
                        view()
                            .flex_col()
                            .gap_4()
                            .child(control_segmented(
                                "size",
                                tb_size,
                                &[
                                    ("sm", HeroSize::Sm),
                                    ("md", HeroSize::Md),
                                    ("lg", HeroSize::Lg),
                                ],
                            ))
                            .child(control_switch("isDisabled", tb_dis))
                    },
                )
                .into_element(),
            )
        }
        "toggle-button-sizes" => {
            let s1 = signal(true);
            let s2 = signal(false);
            let s3 = signal(true);
            Some(
                preview_section(
                    "",
                    r#"hero::toggle_button("Small").size(ButtonSize::Sm)
hero::toggle_button("Medium").size(ButtonSize::Md)
hero::toggle_button("Large").size(ButtonSize::Lg)"#,
                    r#"<ToggleButton size="sm" /> <ToggleButton size="md" /> <ToggleButton size="lg" />"#,
                    move || {
                        view()
                            .flex_row()
                            .items_center()
                            .gap_3()
                            .child(
                                hero::toggle_button("Small")
                                    .size(HeroSize::Sm)
                                    .selected(move || s1.get())
                                    .on_change(move |ev: &ToggleButtonEvent| {
                                        let ToggleButtonEvent::Change { selected } = ev;
                                        s1.set(*selected);
                                    }),
                            )
                            .child(
                                hero::toggle_button("Medium")
                                    .size(HeroSize::Md)
                                    .selected(move || s2.get())
                                    .on_change(move |ev: &ToggleButtonEvent| {
                                        let ToggleButtonEvent::Change { selected } = ev;
                                        s2.set(*selected);
                                    }),
                            )
                            .child(
                                hero::toggle_button("Large")
                                    .size(HeroSize::Lg)
                                    .selected(move || s3.get())
                                    .on_change(move |ev: &ToggleButtonEvent| {
                                        let ToggleButtonEvent::Change { selected } = ev;
                                        s3.set(*selected);
                                    }),
                            )
                    },
                )
                .into_element(),
            )
        }
        "toggle-button-disabled" => Some(
            preview_section(
                "",
                r#"hero::toggle_button("Disabled").disabled(true)
hero::toggle_button("Selected Disabled").selected(true).disabled(true)"#,
                r#"<ToggleButton isDisabled>Disabled</ToggleButton>"#,
                || {
                    view()
                        .flex_row()
                        .gap_3()
                        .child(hero::toggle_button("Disabled").disabled(true))
                        .child(
                            hero::toggle_button("Selected")
                                .selected(true)
                                .disabled(true),
                        )
                },
            )
            .into_element(),
        ),
        "toggle-button-variants" => {
            let a = signal(true);
            let b = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::toggle_button("Default").selected(move || a.get())
hero::toggle_button("Ghost").selected(move || b.get())"#,
                    r#"<ToggleButton variant="default">Default</ToggleButton>
<ToggleButton variant="ghost">Ghost</ToggleButton>"#,
                    move || {
                        view()
                            .flex_row()
                            .items_center()
                            .gap_3()
                            .child(
                                hero::toggle_button(move || tr("Default", "默认"))
                                    .selected(move || a.get())
                                    .on_change(move |e: &ToggleButtonEvent| {
                                        let ToggleButtonEvent::Change { selected } = e;
                                        a.set(*selected);
                                    }),
                            )
                            .child(
                                hero::toggle_button(move || tr("Ghost", "幽灵"))
                                    .selected(move || b.get())
                                    .on_change(move |e: &ToggleButtonEvent| {
                                        let ToggleButtonEvent::Change { selected } = e;
                                        b.set(*selected);
                                    }),
                            )
                    },
                )
                .into_element(),
            )
        }
        "toggle-button-icon-only" => {
            let pin = signal(false);
            let star = signal(true);
            let mute = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::toggle_button("★").selected(move || star.get())"#,
                    r#"<ToggleButton isIconOnly aria-label="Pin"><Pin /></ToggleButton>
<ToggleButton isIconOnly aria-label="Star"><Star /></ToggleButton>"#,
                    move || {
                        view()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(
                                hero::toggle_button("")
                                    .selected(move || pin.get())
                                    .on_change(move |e: &ToggleButtonEvent| {
                                        let ToggleButtonEvent::Change { selected } = e;
                                        pin.set(*selected);
                                    })
                                    .child(dynamic(move || {
                                        hero::gravity_icon(
                                            hero::GravityIcon::Pin,
                                            active_theme().foreground,
                                            15.0,
                                        )
                                        .into_element()
                                    })),
                            )
                            .child(
                                hero::toggle_button("")
                                    .selected(move || star.get())
                                    .on_change(move |e: &ToggleButtonEvent| {
                                        let ToggleButtonEvent::Change { selected } = e;
                                        star.set(*selected);
                                    })
                                    .child(dynamic(move || {
                                        if star.get() {
                                            icon_star_fill(
                                                active_theme().accent_soft_foreground,
                                                15.0,
                                            )
                                            .into_element()
                                        } else {
                                            icon_star(active_theme().default_foreground, 15.0)
                                                .into_element()
                                        }
                                    })),
                            )
                            .child(
                                hero::toggle_button("")
                                    .selected(move || mute.get())
                                    .on_change(move |e: &ToggleButtonEvent| {
                                        let ToggleButtonEvent::Change { selected } = e;
                                        mute.set(*selected);
                                    })
                                    .child(dynamic(move || {
                                        let icon = if mute.get() {
                                            hero::GravityIcon::VolumeSlashFill
                                        } else {
                                            hero::GravityIcon::VolumeFill
                                        };
                                        hero::gravity_icon(icon, active_theme().foreground, 15.0)
                                            .into_element()
                                    })),
                            )
                    },
                )
                .into_element(),
            )
        }
        "toggle-button-controlled" => {
            let on = signal(true);
            Some(
                preview_section(
                    "",
                    r#"let on = signal(true);
hero::toggle_button("Auto-save")
    .selected(move || on.get())
    .on_change(move |e: &ToggleButtonEvent| { let ToggleButtonEvent::Change { selected } = e; on.set(*selected); })"#,
                    r#"const [selected, setSelected] = useState(true);
<ToggleButton isSelected={selected} onChange={setSelected}>Auto-save</ToggleButton>"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(
                                hero::toggle_button(move || tr("Auto-save", "自动保存"))
                                    .selected(move || on.get())
                                    .on_change(move |e: &ToggleButtonEvent| { let ToggleButtonEvent::Change { selected } = e; on.set(*selected); }),
                            )
                            .child(
                                text(move || {
                                    format!(
                                        "{}: {}",
                                        tr("Selected", "状态"),
                                        if on.get() { "true" } else { "false" }
                                    )
                                })
                                .text_size(px(12.0))
                                .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "toggle-button-custom-styles" => {
            let saved = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// Pill ToggleButton with custom active accent border & background"#,
                    r#"<ToggleButton className="rounded-full border px-4 data-[selected=true]:bg-accent data-[selected=true]:text-accent-foreground" />"#,
                    move || {
                        view()
                            .role(AccessibilityRole::Button)
                            .h(px(36.0))
                            .px_4()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .rounded(px(999.0))
                            .border(px(1.0))
                            .border_color(move || {
                                if saved.get() {
                                    active_theme().accent
                                } else {
                                    active_theme().border
                                }
                            })
                            .bg(move || {
                                if saved.get() {
                                    hero::with_alpha(active_theme().accent, 0.14)
                                } else {
                                    active_theme().surface
                                }
                            })
                            .cursor_pointer()
                            .on_press(move || saved.update(|s| *s = !*s))
                            .child(dynamic(move || {
                                if saved.get() {
                                    icon_star_fill(active_theme().accent, 14.0).into_element()
                                } else {
                                    icon_star(active_theme().foreground, 14.0).into_element()
                                }
                            }))
                            .child(
                                text(move || {
                                    if saved.get() {
                                        tr("Bookmarked", "已收藏")
                                    } else {
                                        tr("Bookmark", "收藏")
                                    }
                                })
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(move || {
                                    if saved.get() {
                                        active_theme().accent
                                    } else {
                                        active_theme().foreground
                                    }
                                }),
                            )
                    },
                )
                .into_element(),
            )
        }
        _ => None,
    }
}

fn toggle_button_group_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "toggle-button-group-basic" => {
            let fmt = signal("bold".to_string());
            let vertical = signal(false);
            let detached = signal(false);
            Some(
                preview_section_with_controls(
                    "",
                    move || {
                        format!(
                            "hero::toggle_button_group()\n    .vertical({})\n    .detached({})",
                            vertical.get(),
                            detached.get()
                        )
                    },
                    move || {
                        format!(
                            "<ToggleButtonGroup orientation=\"{}\" isDetached={{{}}}>...</ToggleButtonGroup>",
                            if vertical.get() { "vertical" } else { "horizontal" },
                            detached.get()
                        )
                    },
                    move || vertical.get() || detached.get(),
                    move || {
                        vertical.set(false);
                        detached.set(false);
                    },
                    move || {
                        hero::toggle_button_group()
                            .vertical(move || vertical.get())
                            .child(
                                hero::toggle_button("B")
                                    .selected(move || fmt.get() == "bold")
                                    .on_change(move |_: &ToggleButtonEvent| fmt.set("bold".to_string())),
                            )
                            .child(
                                hero::toggle_button("I")
                                    .selected(move || fmt.get() == "italic")
                                    .on_change(move |_: &ToggleButtonEvent| fmt.set("italic".to_string())),
                            )
                            .child(
                                hero::toggle_button("U")
                                    .selected(move || fmt.get() == "underline")
                                    .on_change(move |_: &ToggleButtonEvent| fmt.set("underline".to_string())),
                            )
                    },
                    move || {
                        view()
                            .flex_col()
                            .gap_4()
                            .child(control_switch("vertical", vertical))
                            .child(control_switch("isDetached", detached))
                    },
                )
                .into_element(),
            )
        }
        "toggle-button-group-orientation" => {
            let align = signal("top".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::toggle_button_group().vertical(true)..."#,
                    r#"<ToggleButtonGroup orientation="vertical">...</ToggleButtonGroup>"#,
                    move || {
                        hero::toggle_button_group()
                            .vertical(true)
                            .child(
                                hero::toggle_button("Top")
                                    .selected(move || align.get() == "top")
                                    .on_change(move |_: &ToggleButtonEvent| {
                                        align.set("top".to_string())
                                    }),
                            )
                            .child(
                                hero::toggle_button("Middle")
                                    .selected(move || align.get() == "mid")
                                    .on_change(move |_: &ToggleButtonEvent| {
                                        align.set("mid".to_string())
                                    }),
                            )
                            .child(
                                hero::toggle_button("Bottom")
                                    .selected(move || align.get() == "bot")
                                    .on_change(move |_: &ToggleButtonEvent| {
                                        align.set("bot".to_string())
                                    }),
                            )
                    },
                )
                .into_element(),
            )
        }
        "toggle-button-group-sizes" => Some(
            preview_section(
                "",
                r#"hero::toggle_button_group().child(hero::toggle_button("Day").size(HeroSize::Sm))..."#,
                r#"<ToggleButtonGroup size="sm|md|lg">...</ToggleButtonGroup>"#,
                || {
                    view()
                        .flex_col()
                        .items_center()
                        .gap_3()
                        .child(
                            hero::toggle_button_group()
                                .child(hero::toggle_button("Sm").size(HeroSize::Sm).selected(true))
                                .child(hero::toggle_button("Mid").size(HeroSize::Sm))
                                .child(hero::toggle_button("End").size(HeroSize::Sm)),
                        )
                        .child(
                            hero::toggle_button_group()
                                .child(hero::toggle_button("Md").size(HeroSize::Md).selected(true))
                                .child(hero::toggle_button("Mid").size(HeroSize::Md))
                                .child(hero::toggle_button("End").size(HeroSize::Md)),
                        )
                        .child(
                            hero::toggle_button_group()
                                .child(hero::toggle_button("Lg").size(HeroSize::Lg).selected(true))
                                .child(hero::toggle_button("Mid").size(HeroSize::Lg))
                                .child(hero::toggle_button("End").size(HeroSize::Lg)),
                        )
                },
            )
            .into_element(),
        ),
        "toggle-button-group-full-width" => {
            let idx = signal(1usize);
            Some(
                preview_section(
                    "",
                    r#"view().w(px(360.0)).child(hero::toggle_button_group()...)"#,
                    r#"<ToggleButtonGroup fullWidth>...</ToggleButtonGroup>"#,
                    move || {
                        view().w(px(360.0)).max_w(pct_full()).child(
                            hero::toggle_button_group()
                                .child(hero::toggle_button(move || tr("Day", "日")).selected(move || idx.get() == 0).on_change(move |_: &ToggleButtonEvent| idx.set(0)))
                                .child(hero::toggle_button(move || tr("Week", "周")).selected(move || idx.get() == 1).on_change(move |_: &ToggleButtonEvent| idx.set(1)))
                                .child(hero::toggle_button(move || tr("Month", "月")).selected(move || idx.get() == 2).on_change(move |_: &ToggleButtonEvent| idx.set(2))),
                        )
                    },
                )
                .into_element(),
            )
        }
        "toggle-button-group-disabled" => Some(
            preview_section(
                "",
                r#"hero::toggle_button_group().child(hero::toggle_button("Read").disabled(true))..."#,
                r#"<ToggleButtonGroup isDisabled>...</ToggleButtonGroup>"#,
                || {
                    view()
                        .flex_col()
                        .items_center()
                        .gap_3()
                        .child(
                            hero::toggle_button_group()
                                .child(hero::toggle_button(move || tr("Read", "只读")).selected(true).disabled(true))
                                .child(hero::toggle_button(move || tr("Write", "写入")).disabled(true)),
                        )
                        .child(
                            hero::toggle_button_group()
                                .child(hero::toggle_button("A").selected(true))
                                .child(hero::toggle_button("B").disabled(true))
                                .child(hero::toggle_button("C")),
                        )
                },
            )
            .into_element(),
        ),
        "toggle-button-group-without-separator" => {
            let idx = signal(0usize);
            Some(
                preview_section(
                    "",
                    r#"hero::toggle_button_group().detached(true)..."#,
                    r#"<ToggleButtonGroup hideSeparator>...</ToggleButtonGroup>"#,
                    move || {
                        hero::toggle_button_group()
                            .detached(true)
                            .child(hero::toggle_button("1x").selected(move || idx.get() == 0).on_change(move |_: &ToggleButtonEvent| idx.set(0)))
                            .child(hero::toggle_button("2x").selected(move || idx.get() == 1).on_change(move |_: &ToggleButtonEvent| idx.set(1)))
                            .child(hero::toggle_button("3x").selected(move || idx.get() == 2).on_change(move |_: &ToggleButtonEvent| idx.set(2)))
                    },
                )
                .into_element(),
            )
        }
        "toggle-button-group-attached" => {
            let a = signal(0usize);
            let b = signal(1usize);
            Some(
                preview_section(
                    "",
                    r#"hero::toggle_button_group() // attached (default)
hero::toggle_button_group().detached(true) // detached"#,
                    r#"<ToggleButtonGroup isDetached={false}>...</ToggleButtonGroup>
<ToggleButtonGroup isDetached>...</ToggleButtonGroup>"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_3()
                            .child(
                                hero::toggle_button_group()
                                    .child(hero::toggle_button("Left").selected(move || a.get() == 0).on_change(move |_: &ToggleButtonEvent| a.set(0)))
                                    .child(hero::toggle_button("Mid").selected(move || a.get() == 1).on_change(move |_: &ToggleButtonEvent| a.set(1)))
                                    .child(hero::toggle_button("Right").selected(move || a.get() == 2).on_change(move |_: &ToggleButtonEvent| a.set(2))),
                            )
                            .child(
                                hero::toggle_button_group()
                                    .detached(true)
                                    .child(hero::toggle_button("Left").selected(move || b.get() == 0).on_change(move |_: &ToggleButtonEvent| b.set(0)))
                                    .child(hero::toggle_button("Mid").selected(move || b.get() == 1).on_change(move |_: &ToggleButtonEvent| b.set(1)))
                                    .child(hero::toggle_button("Right").selected(move || b.get() == 2).on_change(move |_: &ToggleButtonEvent| b.set(2))),
                            )
                    },
                )
                .into_element(),
            )
        }
        "toggle-button-group-selection-mode" => {
            let single = signal(0usize);
            let multi = signal(1u8);
            Some(
                preview_section(
                    "",
                    r#"// Single vs Multiple selection toggle groups"#,
                    r#"<ToggleButtonGroup selectionMode="single" />
<ToggleButtonGroup selectionMode="multiple" />"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_3()
                            .child(
                                hero::toggle_button_group()
                                    .child(hero::toggle_button("List").selected(move || single.get() == 0).on_change(move |_: &ToggleButtonEvent| single.set(0)))
                                    .child(hero::toggle_button("Grid").selected(move || single.get() == 1).on_change(move |_: &ToggleButtonEvent| single.set(1))),
                            )
                            .child(
                                hero::toggle_button_group()
                                    .detached(true)
                                    .child(hero::toggle_button("B").selected(move || multi.get() & 1 != 0).on_change(move |_: &ToggleButtonEvent| multi.update(|m| *m ^= 1)))
                                    .child(hero::toggle_button("I").selected(move || multi.get() & 2 != 0).on_change(move |_: &ToggleButtonEvent| multi.update(|m| *m ^= 2)))
                                    .child(hero::toggle_button("U").selected(move || multi.get() & 4 != 0).on_change(move |_: &ToggleButtonEvent| multi.update(|m| *m ^= 4))),
                            )
                    },
                )
                .into_element(),
            )
        }
        "toggle-button-group-controlled" => {
            let val = signal("week".to_string());
            Some(
                preview_section(
                    "",
                    r#"let val = signal("week".to_string());"#,
                    r#"<ToggleButtonGroup selectedKeys={[view]} onSelectionChange={...} />"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(
                                hero::toggle_button_group()
                                    .child(hero::toggle_button("Day").selected(move || val.get() == "day").on_change(move |_: &ToggleButtonEvent| val.set("day".to_string())))
                                    .child(hero::toggle_button("Week").selected(move || val.get() == "week").on_change(move |_: &ToggleButtonEvent| val.set("week".to_string())))
                                    .child(hero::toggle_button("Month").selected(move || val.get() == "month").on_change(move |_: &ToggleButtonEvent| val.set("month".to_string()))),
                            )
                            .child(
                                text(move || format!("{}: {}", tr("Selected key", "当前值"), val.get()))
                                    .text_size(px(12.0))
                                    .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "toggle-button-group-custom-styles" => {
            let sel = signal(1usize);
            Some(
                preview_section(
                    "",
                    r#"// Surface pill segmented toggle group"#,
                    r#"<ToggleButtonGroup className="rounded-full bg-surface p-1 shadow-xs" />"#,
                    move || {
                        view()
                            .p_1()
                            .rounded(px(999.0))
                            .bg(move || active_theme().surface)
                            .border(px(1.0))
                            .border_color(move || active_theme().border)
                            .shadow_xs()
                            .child(
                                hero::toggle_button_group()
                                    .detached(true)
                                    .child(hero::toggle_button(move || tr("Overview", "概览")).size(HeroSize::Sm).selected(move || sel.get() == 0).on_change(move |_: &ToggleButtonEvent| sel.set(0)))
                                    .child(hero::toggle_button(move || tr("Analytics", "分析")).size(HeroSize::Sm).selected(move || sel.get() == 1).on_change(move |_: &ToggleButtonEvent| sel.set(1)))
                                    .child(hero::toggle_button(move || tr("Settings", "设置")).size(HeroSize::Sm).selected(move || sel.get() == 2).on_change(move |_: &ToggleButtonEvent| sel.set(2))),
                            )
                    },
                )
                .into_element(),
            )
        }
        _ => None,
    }
}

fn slider_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "slider-default" => {
            let vol = signal(30.0_f32);
            Some(
                preview_section(
                    "",
                    r#"hero::slider().label("Volume").value(move || vol.get()).min(0.0).max(100.0)"#,
                    r#"<Slider label="Volume" value={vol} onChange={setVol} />"#,
                    move || {
                        view().w(px(320.0)).child(
                            hero::slider()
                                .label(move || tr("Volume", "音量"))
                                .value(move || vol.get())
                                .min(0.0)
                                .max(100.0)
                                .on_change(move |ev: &SliderEvent| {
                                    let SliderEvent::Change { value, .. } = ev;
                                    vol.set(*value);
                                }),
                        )
                    },
                )
                .into_element(),
            )
        }
        "slider-with-steps" => {
            let val = signal(40.0_f32);
            Some(
                preview_section(
                    "",
                    r#"hero::slider().label("Volume").step(10.0).show_steps(true).value(move || val.get())"#,
                    r#"<Slider defaultValue={40} step={10}>...</Slider>"#,
                    move || {
                        view().w(px(320.0)).child(
                            hero::slider()
                                .label(move || tr("Steps", "步进"))
                                .value(move || val.get())
                                .min(0.0)
                                .max(100.0)
                                .step(10.0)
                                .show_steps(true)
                                .on_change(move |ev: &SliderEvent| {
                                    let SliderEvent::Change { value, .. } = ev;
                                    val.set(*value);
                                }),
                        )
                    },
                )
                .into_element(),
            )
        }
        "slider-disabled" => Some(
            preview_section(
                "",
                r#"hero::slider().label("Disabled").value(35.0).disabled(true)"#,
                r#"<Slider label="Disabled" value={35} isDisabled />"#,
                || {
                    view().w(px(320.0)).child(
                        hero::slider()
                            .label(move || tr("Disabled", "禁用"))
                            .value(35.0)
                            .disabled(true),
                    )
                },
            )
            .into_element(),
        ),
        "slider-with-marks" => {
            let value = signal(40.0_f32);
            Some(
                preview_section(
                    "",
                    r#"hero::slider().label("Volume").value(move || value.get()).min(0.0).max(100.0)
    .marks(vec![0.0, 20.0, 60.0, 100.0])
    .mark_labels(vec!["Off".into(), "Quiet".into(), "Loud".into(), "Max".into()])"#,
                    r#"<Slider defaultValue={40}><Slider.Marks>...</Slider.Marks></Slider>"#,
                    move || {
                        view().w(px(300.0)).max_w(pct_full()).child(
                            hero::slider()
                                .label(move || tr("Volume", "音量"))
                                .min(0.0)
                                .max(100.0)
                                .value(move || value.get())
                                .marks(vec![0.0, 20.0, 60.0, 100.0])
                                .mark_labels(move || {
                                    vec![
                                        tr("Off", "关闭").into(),
                                        tr("Quiet", "轻声").into(),
                                        tr("Loud", "响亮").into(),
                                        tr("Max", "最大").into(),
                                    ]
                                })
                                .on_change(move |event: &SliderEvent| {
                                    let SliderEvent::Change { value: next, .. } = event;
                                    value.set(*next);
                                }),
                        )
                    },
                )
                .into_element(),
            )
        }
        "slider-with-steps-and-marks" => {
            let current = signal(0.4_f32);
            Some(
                preview_section(
                    "",
                    r#"hero::slider().label("Volume").min(0.0).max(1.0).step(0.1)
    .value(move || current.get()).show_steps(true).marks(vec![0.0, 0.5, 1.0])"#,
                    r#"<Slider defaultValue={0.4} maxValue={1} step={0.1}>...</Slider>"#,
                    move || {
                        view().w(px(300.0)).max_w(pct_full()).child(
                            hero::slider()
                                .label(move || tr("Volume", "音量"))
                                .min(0.0)
                                .max(1.0)
                                .step(0.1)
                                .show_steps(true)
                                .value(move || current.get())
                                .marks(vec![0.0, 0.5, 1.0])
                                .on_change(move |event: &SliderEvent| {
                                    let SliderEvent::Change { value, .. } = event;
                                    current.set(*value);
                                }),
                        )
                    },
                )
                .into_element(),
            )
        }
        "slider-vertical" => {
            let v = signal(60.0);
            Some(
                preview_section(
                    "",
                    r#"// Vertical volume bar (NSH 0.10.1 discrete clickable stops)"#,
                    r#"<Slider orientation="vertical" defaultValue={60} />"#,
                    move || {
                        let mut col = view().flex_col().items_center().gap_1();
                        for s in [100.0, 80.0, 60.0, 40.0, 20.0, 0.0] {
                            col = col.child(
                                view()
                                    .role(AccessibilityRole::Button)
                                    .w(px(28.0))
                                    .h(px(16.0))
                                    .rounded(px(6.0))
                                    .bg(move || {
                                        if v.get() >= s {
                                            active_theme().accent
                                        } else {
                                            active_theme().default
                                        }
                                    })
                                    .cursor_pointer()
                                    .on_press(move || v.set(s)),
                            );
                        }
                        view().flex_col().items_center().gap_2().child(col).child(
                            text(move || format!("{}: {}%", tr("Volume", "音量"), v.get() as i32))
                                .text_size(px(12.0))
                                .text_color(move || active_theme().muted),
                        )
                    },
                )
                .into_element(),
            )
        }
        "slider-vertical-with-steps-and-marks" => {
            let v = signal(50.0);
            Some(
                preview_section(
                    "",
                    r#"// Vertical stepped bar with tick labels"#,
                    r#"<Slider orientation="vertical" defaultValue={50} step={25} />"#,
                    move || {
                        let mut col = view().flex_col().gap_1();
                        for s in [100.0, 75.0, 50.0, 25.0, 0.0] {
                            col = col.child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        view()
                                            .role(AccessibilityRole::Button)
                                            .w(px(28.0))
                                            .h(px(18.0))
                                            .rounded(px(6.0))
                                            .bg(move || {
                                                if v.get() >= s {
                                                    active_theme().accent
                                                } else {
                                                    active_theme().default
                                                }
                                            })
                                            .cursor_pointer()
                                            .on_press(move || v.set(s)),
                                    )
                                    .child(
                                        text(format!("{}%", s as i32))
                                            .text_size(px(11.0))
                                            .text_color(move || active_theme().muted),
                                    ),
                            );
                        }
                        col
                    },
                )
                .into_element(),
            )
        }
        "slider-range" => {
            let lo = signal(100.0);
            let hi = signal(500.0);
            Some(
                preview_section(
                    "",
                    r#"hero::slider().label("Price Range").max(1000.0).step(50.0)
    .range_start(move || Some(lo.get())).range_end(move || Some(hi.get()))
    .output_format(SliderFormat::Currency)"#,
                    r#"<Slider defaultValue={[100, 500]} minValue={0} maxValue={1000} step={50}>...</Slider>"#,
                    move || {
                        hero::slider()
                            .label(move || tr("Price Range", "价格区间"))
                            .min(0.0)
                            .max(1000.0)
                            .step(50.0)
                            .range_start(move || Some(lo.get()))
                            .range_end(move || Some(hi.get()))
                            .output_format(hero::SliderFormat::Currency)
                            .currency("USD")
                            .on_change(move |ev: &SliderEvent| {
                                let SliderEvent::Change { value, thumb } = ev;
                                match thumb {
                                    Some(0) => lo.set(*value),
                                    Some(1) => hi.set(*value),
                                    _ => {}
                                }
                            })
                    },
                )
                .into_element(),
            )
        }
        "slider-range-with-steps-and-marks" => {
            let lo = signal(0.2);
            let hi = signal(0.8);
            Some(
                preview_section(
                    "",
                    r#"hero::slider().label("Range").max(1.0).step(0.1)
    .range_start(move || Some(lo.get())).range_end(move || Some(hi.get()))
    .show_steps(true).marks(vec![0.0, 0.5, 1.0])"#,
                    r#"<Slider defaultValue={[0.2, 0.8]} maxValue={1} step={0.1}>...</Slider>"#,
                    move || {
                        hero::slider()
                            .label(move || tr("Range", "范围"))
                            .min(0.0)
                            .max(1.0)
                            .step(0.1)
                            .range_start(move || Some(lo.get()))
                            .range_end(move || Some(hi.get()))
                            .show_steps(true)
                            .marks(vec![0.0, 0.5, 1.0])
                            .on_change(move |ev: &SliderEvent| {
                                let SliderEvent::Change { value, thumb } = ev;
                                match thumb {
                                    Some(0) => lo.set(*value),
                                    Some(1) => hi.set(*value),
                                    _ => {}
                                }
                            })
                    },
                )
                .into_element(),
            )
        }
        "slider-controlled" => {
            let value = signal(25.0_f32);
            Some(
                preview_section(
                    "",
                    r#"let value = signal(25.0);
hero::slider().label("Volume").value(move || value.get()).on_change(...)"#,
                    r#"<Slider value={value} onChange={setValue}><Label>Volume</Label><Slider.Output /><Slider.Track>...</Slider.Track></Slider>"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_3()
                            .w(px(320.0))
                            .max_w(pct_full())
                            .child(hero::slider().label(move || tr("Volume", "音量")).min(0.0).max(100.0).value(move || value.get()).on_change(move |ev: &SliderEvent| { let SliderEvent::Change { value: next, .. } = ev; value.set(*next); }))
                            .child(text(move || format!("{}: {}", tr("Current value", "当前值"), value.get() as i32)).text_size(px(12.0)).text_color(move || active_theme().muted))
                    },
                )
                .into_element(),
            )
        }
        "slider-custom-value-formatting" => {
            let value = signal(60.0_f32);
            Some(
                preview_section(
                    "",
                    r#"hero::slider().label("Price").output_format(SliderFormat::Currency).currency("USD")"#,
                    r#"<Slider defaultValue={60} formatOptions={{currency: "USD", style: "currency"}}><Label>Price</Label><Slider.Output /><Slider.Track>...</Slider.Track></Slider>"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_3()
                            .w(px(320.0))
                            .max_w(pct_full())
                            .child(hero::slider().label(move || tr("Price", "价格")).min(0.0).max(100.0).step(10.0).value(move || value.get()).output_format(hero::SliderFormat::Currency).currency("USD").on_change(move |ev: &SliderEvent| { let SliderEvent::Change { value: next, .. } = ev; value.set(*next); }))
                    },
                )
                .into_element(),
            )
        }
        "slider-custom-output" => {
            let start = signal(25.0_f32);
            let end = signal(75.0_f32);
            Some(
                preview_section(
                    "",
                    r#"hero::slider().label("Range").min(0.0).max(100.0).range_start(Some(25.0)).range_end(Some(75.0))"#,
                    r#"<Slider defaultValue={[25, 75]}><Label>Range</Label><Slider.Output>{({state}) => state.values.map((_, i) => state.getThumbValueLabel(i)).join(" – ")}</Slider.Output><Slider.Track>...</Slider.Track></Slider>"#,
                    move || {
                        hero::slider()
                            .label(move || tr("Range", "范围"))
                            .min(0.0)
                            .max(100.0)
                            .range_start(move || Some(start.get()))
                            .range_end(move || Some(end.get()))
                            .on_change(move |ev: &SliderEvent| {
                                let SliderEvent::Change { value, thumb } = ev;
                                match thumb {
                                    Some(0) => start.set(*value),
                                    Some(1) => end.set(*value),
                                    _ => {}
                                }
                            })
                    },
                )
                .into_element(),
            )
        }
        "slider-render-function" => {
            let value = signal(30.0_f32);
            Some(
                preview_section(
                    "",
                    r#"view().border(...).child(hero::slider().label("Volume").value(move || value.get()))"#,
                    r#"<Slider defaultValue={30} render={(props) => <div {...props} data-custom="foo" />}>...</Slider>"#,
                    move || {
                        view()
                            .border(px(1.0))
                            .border_color(move || hero::with_alpha(active_theme().accent, 0.45))
                            .rounded(px(16.0))
                            .p_4()
                            .w(px(340.0))
                            .max_w(pct_full())
                            .child(hero::slider().label(move || tr("Volume", "音量")).min(0.0).max(100.0).value(move || value.get()).on_change(move |ev: &SliderEvent| { let SliderEvent::Change { value: next, .. } = ev; value.set(*next); }))
                    },
                )
                .into_element(),
            )
        }
        "slider-custom-styles" => {
            let value = signal(40.0_f32);
            Some(
                preview_section(
                    "",
                    r#"hero::SlotStyle::new().radius(16.0).apply(view().bg(...).child(hero::slider().label("Brightness")))"#,
                    r#"<Slider className="w-full max-w-xs" defaultValue={40}>...</Slider>"#,
                    move || {
                        hero::SlotStyle::new().radius(16.0).apply(
                            view()
                                .flex_col()
                                .gap_2()
                                .p_4()
                                .bg(move || hero::with_alpha(active_theme().default, 0.35))
                                .child(
                                    hero::slider()
                                        .label(move || tr("Brightness", "亮度"))
                                        .min(0.0)
                                        .max(100.0)
                                        .step(10.0)
                                        .value(move || value.get())
                                        .on_change(move |ev: &SliderEvent| {
                                            let SliderEvent::Change { value: next, .. } = ev;
                                            value.set(*next);
                                        }),
                                )
                                .child(
                                    text(move || format!("{}%", value.get() as i32))
                                        .text_color(move || active_theme().muted)
                                        .text_size(px(12.0)),
                                ),
                        )
                    },
                )
                .into_element(),
            )
        }
        _ => None,
    }
}

fn switch_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "switch-basic" => {
            let on = signal(true);
            let sw_size = signal(HeroSize::Md);
            let sw_dis = signal(false);
            Some(
                preview_section_with_controls(
                    "",
                    move || {
                        format!(
                            "hero::switch(\"Notifications\")\n    .checked({})\n    .disabled({})\n    .size(HeroSize::{:?})",
                            on.get(),
                            sw_dis.get(),
                            sw_size.get()
                        )
                    },
                    move || {
                        format!(
                            "<Switch isSelected={{{}}} isDisabled={{{}}}>Notifications</Switch>",
                            on.get(),
                            sw_dis.get()
                        )
                    },
                    move || !on.get() || sw_dis.get() || sw_size.get() != HeroSize::Md,
                    move || {
                        on.set(true);
                        sw_dis.set(false);
                        sw_size.set(HeroSize::Md);
                    },
                    move || {
                        hero::switch(move || tr("Notifications", "接收通知"))
                            .checked(move || on.get())
                            .size(move || sw_size.get())
                            .disabled(move || sw_dis.get())
                            .on_change(move |ev: &ToggleChangeEvent| {
                                let ToggleChangeEvent::Change { checked } = ev;
                                on.set(*checked);
                            })
                    },
                    move || {
                        view()
                            .flex_col()
                            .gap_4()
                            .child(control_segmented(
                                "size",
                                sw_size,
                                &[
                                    ("sm", HeroSize::Sm),
                                    ("md", HeroSize::Md),
                                    ("lg", HeroSize::Lg),
                                ],
                            ))
                            .child(control_switch("isDisabled", sw_dis))
                    },
                )
                .into_element(),
            )
        }
        "switch-sizes" => {
            let s1 = signal(true);
            let s2 = signal(true);
            let s3 = signal(true);
            Some(
                preview_section(
                    "",
                    r#"hero::switch("Small").size(HeroSize::Sm)
hero::switch("Medium").size(HeroSize::Md)
hero::switch("Large").size(HeroSize::Lg)"#,
                    r#"<Switch size="sm" /> <Switch size="md" /> <Switch size="lg" />"#,
                    move || {
                        view()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap_4()
                            .child(
                                hero::switch("Small")
                                    .size(HeroSize::Sm)
                                    .checked(move || s1.get())
                                    .on_change(move |ev: &ToggleChangeEvent| {
                                        let ToggleChangeEvent::Change { checked } = ev;
                                        s1.set(*checked);
                                    }),
                            )
                            .child(
                                hero::switch("Medium")
                                    .size(HeroSize::Md)
                                    .checked(move || s2.get())
                                    .on_change(move |ev: &ToggleChangeEvent| {
                                        let ToggleChangeEvent::Change { checked } = ev;
                                        s2.set(*checked);
                                    }),
                            )
                            .child(
                                hero::switch("Large")
                                    .size(HeroSize::Lg)
                                    .checked(move || s3.get())
                                    .on_change(move |ev: &ToggleChangeEvent| {
                                        let ToggleChangeEvent::Change { checked } = ev;
                                        s3.set(*checked);
                                    }),
                            )
                    },
                )
                .into_element(),
            )
        }
        "switch-disabled" => Some(
            preview_section(
                "",
                r#"hero::switch("Disabled off").disabled(true)
hero::switch("Disabled on").checked(true).disabled(true)"#,
                r#"<Switch isDisabled>Disabled</Switch>"#,
                || {
                    view()
                        .flex_row()
                        .gap_4()
                        .child(hero::switch("Off").disabled(true))
                        .child(hero::switch("On").checked(true).disabled(true))
                },
            )
            .into_element(),
        ),
        "switch-with-icons" => {
            let power = signal(true);
            let dark = signal(true);
            let microphone = signal(true);
            let notification = signal(true);
            let volume = signal(true);
            Some(
                preview_section(
                    "",
                    r#"hero::switch("").aria_label("check").size(HeroSize::Lg).selected_color(Some(HeroColor::Success)).checked(move || power.get()).child(...)
hero::switch("").aria_label("darkMode").size(HeroSize::Lg).checked(move || dark.get()).child(...)
hero::switch("").aria_label("microphone").size(HeroSize::Lg).selected_color(Some(HeroColor::Danger)).checked(move || microphone.get()).child(...)
hero::switch("").aria_label("notification").size(HeroSize::Lg).selected_color(Some(HeroColor::Accent)).checked(move || notification.get()).child(...)
hero::switch("").aria_label("volume").size(HeroSize::Lg).selected_color(Some(HeroColor::Accent)).checked(move || volume.get()).child(...)"#,
                    r#"<Switch aria-label="check" defaultSelected size="lg">...</Switch>
<Switch aria-label="darkMode" defaultSelected size="lg">...</Switch>
<Switch aria-label="microphone" defaultSelected size="lg">...</Switch>
<Switch aria-label="notification" defaultSelected size="lg">...</Switch>
<Switch aria-label="volume" defaultSelected size="lg">...</Switch>"#,
                    move || {
                        view()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap_3()
                            .child(hero::switch("").aria_label("check").size(HeroSize::Lg).selected_color(Some(HeroColor::Success)).checked(move || power.get()).on_change(move |e: &ToggleChangeEvent| { let ToggleChangeEvent::Change { checked } = e; power.set(*checked); }).child(dynamic(move || hero::gravity_icon(if power.get() { hero::GravityIcon::Check } else { hero::GravityIcon::Power }, if power.get() { active_theme().accent } else { active_theme().black }, 12.0).into_element())))
                            .child(hero::switch("").aria_label("darkMode").size(HeroSize::Lg).checked(move || dark.get()).on_change(move |e: &ToggleChangeEvent| { let ToggleChangeEvent::Change { checked } = e; dark.set(*checked); }).child(dynamic(move || hero::gravity_icon(if dark.get() { hero::GravityIcon::Sun } else { hero::GravityIcon::Moon }, if dark.get() { active_theme().accent } else { active_theme().black }, 12.0).into_element())))
                            .child(hero::switch("").aria_label("microphone").size(HeroSize::Lg).selected_color(Some(HeroColor::Danger)).checked(move || microphone.get()).on_change(move |e: &ToggleChangeEvent| { let ToggleChangeEvent::Change { checked } = e; microphone.set(*checked); }).child(dynamic(move || hero::gravity_icon(if microphone.get() { hero::GravityIcon::MicrophoneSlash } else { hero::GravityIcon::Microphone }, if microphone.get() { active_theme().accent } else { active_theme().black }, 12.0).into_element())))
                            .child(hero::switch("").aria_label("notification").size(HeroSize::Lg).selected_color(Some(HeroColor::Accent)).checked(move || notification.get()).on_change(move |e: &ToggleChangeEvent| { let ToggleChangeEvent::Change { checked } = e; notification.set(*checked); }).child(dynamic(move || hero::gravity_icon(if notification.get() { hero::GravityIcon::BellFill } else { hero::GravityIcon::BellSlash }, if notification.get() { active_theme().accent } else { active_theme().black }, 12.0).into_element())))
                            .child(hero::switch("").aria_label("volume").size(HeroSize::Lg).selected_color(Some(HeroColor::Accent)).checked(move || volume.get()).on_change(move |e: &ToggleChangeEvent| { let ToggleChangeEvent::Change { checked } = e; volume.set(*checked); }).child(dynamic(move || hero::gravity_icon(if volume.get() { hero::GravityIcon::VolumeSlashFill } else { hero::GravityIcon::VolumeFill }, if volume.get() { active_theme().accent } else { active_theme().black }, 12.0).into_element())))
                    },
                )
                .into_element(),
            )
        }
        "switch-without-label" => {
            let on = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::switch("").aria_label("Enable notifications").checked(move || on.get()).on_change(...)"#,
                    r#"<Switch aria-label="Enable notifications"><Switch.Content><Switch.Control><Switch.Thumb /></Switch.Control></Switch.Content></Switch>"#,
                    move || hero::switch("").aria_label(move || tr("Enable notifications", "启用通知")).checked(move || on.get()).on_change(move |e: &ToggleChangeEvent| { let ToggleChangeEvent::Change { checked } = e; on.set(*checked); }),
                )
                .into_element(),
            )
        }
        "switch-default-selected" => {
            let on = signal(true);
            Some(
                preview_section(
                    "",
                    r#"let isSelected = signal(true);
hero::switch("Enable notifications").checked(move || isSelected.get()).on_change(...)"#,
                    r#"<Switch defaultSelected>Enable notifications</Switch>"#,
                    move || {
                        hero::switch(move || tr("Enable notifications", "启用通知"))
                            .checked(move || on.get())
                            .on_change(move |e: &ToggleChangeEvent| {
                                let ToggleChangeEvent::Change { checked } = e;
                                on.set(*checked);
                            })
                    },
                )
                .into_element(),
            )
        }
        "switch-controlled" => {
            let on = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::switch("Enable notifications").checked(move || on.get()).on_change(...)"#,
                    r#"<Switch isSelected={isSelected} onChange={setIsSelected}>Enable notifications</Switch>"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(hero::switch(move || tr("Enable notifications", "启用通知")).checked(move || on.get()).on_change(move |ev: &ToggleChangeEvent| { let ToggleChangeEvent::Change { checked } = ev; on.set(*checked); }))
                            .child(text(move || format!("{}: {}", tr("Switch is", "开关状态"), if on.get() { "on" } else { "off" })).text_size(px(12.0)).text_color(move || active_theme().muted))
                    },
                )
                .into_element(),
            )
        }
        "switch-label-position" => {
            let after = signal(false);
            let before = signal(true);
            Some(
                preview_section(
                    "",
                    r#"hero::switch("Label after").checked(move || after.get())
hero::switch("Label before").label_before(true).checked(move || before.get())"#,
                    r#"<Switch><Switch.Content><Switch.Control><Switch.Thumb /></Switch.Control>Label after</Switch>
<Switch><Switch.Content>Label before<Switch.Control><Switch.Thumb /></Switch.Control></Switch.Content></Switch>"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_3()
                            .child(hero::switch(move || tr("Label after", "标签在后")).checked(move || after.get()).on_change(move |e: &ToggleChangeEvent| { let ToggleChangeEvent::Change { checked } = e; after.set(*checked); }))
                            .child(hero::switch(move || tr("Label before", "标签在前")).label_before(true).checked(move || before.get()).on_change(move |e: &ToggleChangeEvent| { let ToggleChangeEvent::Change { checked } = e; before.set(*checked); }))
                    },
                )
                .into_element(),
            )
        }
        "switch-render-props" => {
            let on = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::switch(move || if on.get() { "Enabled" } else { "Disabled" })"#,
                    r#"<Switch>{({isSelected}) => isSelected ? "Enabled" : "Disabled"}</Switch>"#,
                    move || {
                        hero::switch(move || {
                            if on.get() {
                                tr("Enabled", "已启用")
                            } else {
                                tr("Disabled", "已禁用")
                            }
                        })
                        .checked(move || on.get())
                        .on_change(move |ev: &ToggleChangeEvent| {
                            let ToggleChangeEvent::Change { checked } = ev;
                            on.set(*checked);
                        })
                    },
                )
                .into_element(),
            )
        }
        "switch-render-function" => {
            let on = signal(false);
            Some(
                preview_section(
                    "",
                    r#"view().border(...).child(hero::switch("Enable notifications"))"#,
                    r#"<Switch render={(props) => <div {...props} data-custom="foo" />}>...</Switch>"#,
                    move || {
                        view()
                            .border(px(1.0))
                            .border_color(move || hero::with_alpha(active_theme().accent, 0.45))
                            .rounded(px(14.0))
                            .p_3()
                            .child(hero::switch(move || tr("Enable notifications", "启用通知")).checked(move || on.get()).on_change(move |ev: &ToggleChangeEvent| { let ToggleChangeEvent::Change { checked } = ev; on.set(*checked); }))
                    },
                )
                .into_element(),
            )
        }
        "switch-with-description" => {
            let on = signal(true);
            Some(
                preview_section(
                    "",
                    r#"view().flex_col().gap_1().child(hero::switch("Auto-save drafts")...).child(hero::description("..."))"#,
                    r#"<Switch>Auto-save drafts</Switch><Description>Changes are saved as you type.</Description>"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_1()
                            .child(
                                hero::switch(move || tr("Auto-save drafts", "自动保存草稿"))
                                    .checked(move || on.get())
                                    .on_change(move |e: &ToggleChangeEvent| {
                                        let ToggleChangeEvent::Change { checked } = e;
                                        on.set(*checked);
                                    }),
                            )
                            .child(hero::description(move || {
                                tr("Changes are saved as you type.", "输入内容时自动保存更改。")
                            }))
                    },
                )
                .into_element(),
            )
        }
        "switch-custom-styles" => {
            let on = signal(true);
            Some(
                preview_section(
                    "",
                    r#"hero::SlotStyle::new().bg(...).border(...).radius(14.0).apply(view().child(hero::switch("Priority alerts")))"#,
                    r#"<Switch id="autosave">...</Switch>"#,
                    move || {
                        hero::SlotStyle::new()
                            .bg(hero::with_alpha(active_theme().accent, 0.08))
                            .border(active_theme().accent, 1.0)
                            .radius(14.0)
                            .apply(
                                view().flex_col().gap_1().p_3().child(
                                    hero::switch(move || tr("Priority alerts", "高优先级提醒"))
                                        .checked(move || on.get())
                                        .on_change(move |e: &ToggleChangeEvent| {
                                            let ToggleChangeEvent::Change { checked } = e;
                                            on.set(*checked);
                                        }),
                                ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "switch-group" => {
            let s1 = signal(true);
            let s2 = signal(false);
            let s3 = signal(true);
            Some(
                preview_section(
                    "",
                    r#"view().flex_col().gap_3().child(hero::switch("Email")...)"#,
                    r#"<SwitchGroup orientation="vertical">...</SwitchGroup>"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_3()
                            .child(
                                hero::switch(move || tr("Email", "邮件"))
                                    .checked(move || s1.get())
                                    .on_change(move |e: &ToggleChangeEvent| {
                                        let ToggleChangeEvent::Change { checked } = e;
                                        s1.set(*checked);
                                    }),
                            )
                            .child(
                                hero::switch(move || tr("SMS", "短信"))
                                    .checked(move || s2.get())
                                    .on_change(move |e: &ToggleChangeEvent| {
                                        let ToggleChangeEvent::Change { checked } = e;
                                        s2.set(*checked);
                                    }),
                            )
                            .child(
                                hero::switch(move || tr("Push", "推送"))
                                    .checked(move || s3.get())
                                    .on_change(move |e: &ToggleChangeEvent| {
                                        let ToggleChangeEvent::Change { checked } = e;
                                        s3.set(*checked);
                                    }),
                            )
                    },
                )
                .into_element(),
            )
        }
        "switch-group-horizontal" => {
            let s1 = signal(true);
            let s2 = signal(false);
            let s3 = signal(true);
            Some(
                preview_section(
                    "",
                    r#"view().flex_row().flex_wrap().gap_4().child(hero::switch("Email")...)"#,
                    r#"<SwitchGroup orientation="horizontal">...</SwitchGroup>"#,
                    move || {
                        view()
                            .flex_row()
                            .flex_wrap()
                            .gap_4()
                            .child(
                                hero::switch(move || tr("Email", "邮件"))
                                    .checked(move || s1.get())
                                    .on_change(move |e: &ToggleChangeEvent| {
                                        let ToggleChangeEvent::Change { checked } = e;
                                        s1.set(*checked);
                                    }),
                            )
                            .child(
                                hero::switch(move || tr("SMS", "短信"))
                                    .checked(move || s2.get())
                                    .on_change(move |e: &ToggleChangeEvent| {
                                        let ToggleChangeEvent::Change { checked } = e;
                                        s2.set(*checked);
                                    }),
                            )
                            .child(
                                hero::switch(move || tr("Push", "推送"))
                                    .checked(move || s3.get())
                                    .on_change(move |e: &ToggleChangeEvent| {
                                        let ToggleChangeEvent::Change { checked } = e;
                                        s3.set(*checked);
                                    }),
                            )
                    },
                )
                .into_element(),
            )
        }
        "switch-form" => {
            let marketing = signal(false);
            let security = signal(true);
            let saved = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::form().child(hero::switch("Security alerts")...).child(hero::button("Save"))"#,
                    r#"<Form><Switch name="marketing" /><Button type="submit">Save</Button></Form>"#,
                    move || {
                        view()
                            .w(px(300.0))
                            .flex_col()
                            .gap_3()
                            .child(hero::switch(move || tr("Marketing emails", "营销邮件")).checked(move || marketing.get()).on_change(move |e: &ToggleChangeEvent| { let ToggleChangeEvent::Change { checked } = e; marketing.set(*checked); saved.set(false); }))
                            .child(hero::switch(move || tr("Security alerts", "安全警报")).checked(move || security.get()).on_change(move |e: &ToggleChangeEvent| { let ToggleChangeEvent::Change { checked } = e; security.set(*checked); saved.set(false); }))
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap_3()
                                    .child(hero::button(move || tr("Save preferences", "保存偏好")).size(ButtonSize::Sm).on_press(move || saved.set(true)))
                                    .child(text(move || if saved.get() { tr("Saved", "已保存") } else { "" }).text_size(px(12.0)).text_color(move || active_theme().success_soft_foreground)),
                            )
                    },
                )
                .into_element(),
            )
        }
        _ => None,
    }
}

fn skeleton_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "skeleton-basic" => {
            let anim = signal(SkeletonAnimationType::Shimmer);
            let loaded = signal(false);
            Some(
                preview_section_with_controls(
                    "",
                    move || {
                        format!(
                            "hero::skeleton()\n    .animation_type(SkeletonAnimationType::{:?})\n    .loaded({})",
                            anim.get(),
                            loaded.get()
                        )
                    },
                    move || {
                        format!(
                            "<Skeleton animationType=\"{}\" isLoaded={{{}}}>...</Skeleton>",
                            match anim.get() {
                                SkeletonAnimationType::Shimmer => "shimmer",
                                SkeletonAnimationType::Pulse => "pulse",
                                SkeletonAnimationType::None => "none",
                            },
                            loaded.get()
                        )
                    },
                    move || anim.get() != SkeletonAnimationType::Shimmer || loaded.get(),
                    move || {
                        anim.set(SkeletonAnimationType::Shimmer);
                        loaded.set(false);
                    },
                    move || {
                        view().w(px(300.0)).flex_col().gap_3().p_4().rounded(px(16.0)).bg(move || active_theme().surface).border(px(1.0)).border_color(move || active_theme().border)
                            .child(
                                view().flex_row().items_center().gap_3()
                                    .child(hero::skeleton().width(40.0).height(40.0).animation_type(move || anim.get()).loaded(move || loaded.get()))
                                    .child(
                                        view().flex_1().flex_col().gap_2()
                                            .child(hero::skeleton().width(160.0).height(14.0).animation_type(move || anim.get()).loaded(move || loaded.get()))
                                            .child(hero::skeleton().width(110.0).height(11.0).animation_type(move || anim.get()).loaded(move || loaded.get())),
                                    ),
                            )
                            .child(hero::skeleton().width(260.0).height(14.0).animation_type(move || anim.get()).loaded(move || loaded.get()))
                            .child(hero::skeleton().width(200.0).height(14.0).animation_type(move || anim.get()).loaded(move || loaded.get()))
                    },
                    move || {
                        view()
                            .flex_col()
                            .gap_4()
                            .child(control_segmented(
                                "animationType",
                                anim,
                                &[
                                    ("shimmer", SkeletonAnimationType::Shimmer),
                                    ("pulse", SkeletonAnimationType::Pulse),
                                    ("none", SkeletonAnimationType::None),
                                ],
                            ))
                            .child(control_switch("isLoaded", loaded))
                    },
                )
                .into_element(),
            )
        }
        "skeleton-single-shimmer" => Some(
            preview_section(
                "",
                r#"// Parent Skeleton drives one synchronized shimmer sweep across all children
hero::skeleton().animation_type(SkeletonAnimationType::Shimmer).loaded(false).child(...)"#,
                r#"<Skeleton animationType="shimmer" isLoaded={false}><div className="...">...</div></Skeleton>"#,
                || {
                    view().w(px(300.0)).child(
                        hero::skeleton()
                            .animation_type(SkeletonAnimationType::Shimmer)
                            .loaded(false)
                            .child(
                                view()
                                    .flex_col()
                                    .gap_3()
                                    .p_4()
                                    .rounded(px(16.0))
                                    .bg(move || active_theme().surface)
                                    .border(px(1.0))
                                    .border_color(move || active_theme().border)
                                    .child(hero::skeleton().width(260.0).height(16.0).loaded(false))
                                    .child(hero::skeleton().width(220.0).height(12.0).loaded(false))
                                    .child(hero::skeleton().width(160.0).height(12.0).loaded(false)),
                            ),
                    )
                },
            )
            .into_element(),
        ),
        "skeleton-text-content" => Some(
            preview_section(
                "",
                r#"hero::skeleton().width(280.0).height(14.0).loaded(false)
hero::skeleton().width(240.0).height(14.0).loaded(false)
hero::skeleton().width(180.0).height(14.0).loaded(false)"#,
                r#"<Skeleton className="h-3.5 w-72 rounded-sm" />
<Skeleton className="h-3.5 w-60 rounded-sm" />
<Skeleton className="h-3.5 w-44 rounded-sm" />"#,
                || {
                    view()
                        .flex_col()
                        .gap_2()
                        .w(px(300.0))
                        .child(hero::skeleton().width(280.0).height(14.0).loaded(false))
                        .child(hero::skeleton().width(240.0).height(14.0).loaded(false))
                        .child(hero::skeleton().width(180.0).height(14.0).loaded(false))
                },
            )
            .into_element(),
        ),
        "skeleton-animation-types" => Some(
            preview_section(
                "",
                r#"hero::skeleton().animation_type(SkeletonAnimationType::Shimmer).loaded(false)
hero::skeleton().animation_type(SkeletonAnimationType::Pulse).loaded(false)
hero::skeleton().animation_type(SkeletonAnimationType::None).loaded(false)"#,
                r#"<Skeleton animationType="shimmer" />
<Skeleton animationType="pulse" />
<Skeleton animationType="none" />"#,
                || {
                    let modes = [
                        ("Shimmer", "微光", SkeletonAnimationType::Shimmer),
                        ("Pulse", "脉冲", SkeletonAnimationType::Pulse),
                        ("None", "无", SkeletonAnimationType::None),
                    ];
                    let mut row = view().flex_row().flex_wrap().justify_center().gap_4();
                    for (en, cn, anim_ty) in modes {
                        row = row.child(
                            view()
                                .flex_col()
                                .gap_2()
                                .w(px(164.0))
                                .child(
                                    text(move || tr(en, cn))
                                        .text_size(px(12.0))
                                        .text_color(move || active_theme().muted),
                                )
                                .child(
                                    view()
                                        .flex_col()
                                        .gap_3()
                                        .p_4()
                                        .rounded(px(12.0))
                                        .border(px(1.0))
                                        .border_color(move || active_theme().border)
                                        .shadow_xs()
                                        .child(
                                            view().rounded(px(8.0)).overflow_hidden().child(
                                                hero::skeleton()
                                                    .animation_type(anim_ty)
                                                    .width(132.0)
                                                    .height(72.0)
                                                    .loaded(false),
                                            ),
                                        )
                                        .child(
                                            hero::skeleton()
                                                .animation_type(anim_ty)
                                                .width(84.0)
                                                .height(12.0)
                                                .loaded(false),
                                        )
                                        .child(
                                            hero::skeleton()
                                                .animation_type(anim_ty)
                                                .width(112.0)
                                                .height(12.0)
                                                .loaded(false),
                                        ),
                                ),
                        );
                    }
                    row
                },
            )
            .into_element(),
        ),
        "skeleton-user-profile" => Some(
            preview_section(
                "",
                r#"view().flex_row().items_center().gap_3()
    .child(view().rounded(px(999.0)).overflow_hidden().child(hero::skeleton().width(40.0).height(40.0).loaded(false)))
    .child(view().flex_col().gap_2()
        .child(hero::skeleton().width(144.0).height(12.0).loaded(false))
        .child(hero::skeleton().width(96.0).height(12.0).loaded(false)))"#,
                r#"<div className="flex items-center gap-3">
  <Skeleton className="h-10 w-10 shrink-0 rounded-full" />
  <div className="flex-1 space-y-2">
    <Skeleton className="h-3 w-36 rounded-lg" />
    <Skeleton className="h-3 w-24 rounded-lg" />
  </div>
</div>"#,
                || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .child(view().rounded(px(999.0)).overflow_hidden().child(hero::skeleton().width(40.0).height(40.0).loaded(false)))
                        .child(
                            view()
                                .flex_col()
                                .gap_2()
                                .child(hero::skeleton().width(144.0).height(12.0).loaded(false))
                                .child(hero::skeleton().width(96.0).height(12.0).loaded(false)),
                        )
                },
            )
            .into_element(),
        ),
        "skeleton-list" => Some(
            preview_section(
                "",
                r#"// 3-row Skeleton list placeholder with real GPU shimmer"#,
                r#"Array.from({ length: 3 }).map((_, i) => (...))"#,
                || {
                    let mut col = view().flex_col().gap_4().w(px(320.0)).max_w(pct_full());
                    for _ in 0..3 {
                        col = col.child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap_3()
                                .child(view().rounded(px(8.0)).overflow_hidden().child(hero::skeleton().width(40.0).height(40.0).loaded(false)))
                                .child(
                                    view()
                                        .flex_col()
                                        .gap_2()
                                        .flex_1()
                                        .child(hero::skeleton().width(220.0).height(12.0).loaded(false))
                                        .child(hero::skeleton().width(170.0).height(12.0).loaded(false)),
                                ),
                        );
                    }
                    col
                },
            )
            .into_element(),
        ),
        "skeleton-grid" => Some(
            preview_section(
                "",
                r#"// Responsive 3-column Skeleton card grid"#,
                r#"<div className="grid grid-cols-3 gap-4">...</div>"#,
                || {
                    let mut row = view().flex_row().flex_wrap().justify_center().gap_3();
                    for _ in 0..3 {
                        row = row.child(
                            view()
                                .flex_col()
                                .gap_2()
                                .w(px(120.0))
                                .p_2()
                                .rounded(px(12.0))
                                .bg(move || active_theme().surface)
                                .border(px(1.0))
                                .border_color(move || active_theme().border)
                                .child(view().rounded(px(8.0)).overflow_hidden().child(hero::skeleton().width(104.0).height(64.0).loaded(false)))
                                .child(hero::skeleton().width(88.0).height(10.0).loaded(false))
                                .child(hero::skeleton().width(56.0).height(10.0).loaded(false)),
                        );
                    }
                    row
                },
            )
            .into_element(),
        ),
        "skeleton-custom-styles" => Some(
            preview_section(
                "",
                r#"hero::skeleton().animation_type(SkeletonAnimationType::Pulse).width(220.0).height(18.0)"#,
                r#"<Skeleton animationType="pulse" className="rounded-full" />"#,
                || {
                    view()
                        .flex_col()
                        .gap_3()
                        .child(
                            view().rounded(px(999.0)).overflow_hidden().child(hero::skeleton().animation_type(SkeletonAnimationType::Shimmer).width(220.0).height(16.0).loaded(false)),
                        )
                        .child(
                            view().rounded(px(999.0)).overflow_hidden().child(hero::skeleton().animation_type(SkeletonAnimationType::Pulse).width(180.0).height(16.0).loaded(false)),
                        )
                        .child(
                            view().rounded(px(999.0)).overflow_hidden().child(hero::skeleton().animation_type(SkeletonAnimationType::None).width(140.0).height(16.0).loaded(false)),
                        )
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn toast_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "toast-default" => {
            let undo_count = signal(0_u32);
            Some(
                preview_section(
                    "",
                    r#"push_toast_with(
    "Changes saved",
    "Your settings are up to date.",
    HeroColor::Success,
    ToastOptions { action_label: Some("Undo".into()), timeout_ms: Some(5000), ..Default::default() },
);"#,
                    r#"toast.success("Changes saved", {
  description: "Your settings are up to date.",
  actionProps: { children: "Undo", onPress: () => {} },
});"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_3()
                            .child(
                                view()
                                    .flex_row()
                                    .flex_wrap()
                                    .gap_2()
                                    .child(
                                        hero::button(move || tr("Success + Action", "成功提示 + 操作"))
                                            .variant(ButtonVariant::Primary)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || {
                                                push_toast_with(
                                                    "Changes saved",
                                                    "Your settings are up to date.",
                                                    HeroColor::Success,
                                                    ToastOptions {
                                                        timeout_ms: Some(5000),
                                                        action_label: Some("Undo".into()),
                                                        on_action: Some(Rc::new(move || {
                                                            undo_count.update(|c| *c += 1);
                                                        })),
                                                        loading: false,
                                                    },
                                                );
                                            }),
                                    )
                                    .child(
                                        hero::button(move || tr("Dismiss Latest", "关闭最新"))
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Sm)
                                            .on_press(|| dismiss_toast(0)),
                                    ),
                            )
                            .child(
                                text(move || format!("{}: {}", tr("Undo actions clicked", "撤销点击次数"), undo_count.get()))
                                    .text_size(px(12.0))
                                    .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "toast-variants" => Some(
            preview_section(
                "",
                r#"push_toast("You have been invited to join a team", "Bob sent you an invitation to join HeroUI team", HeroColor::Default);
push_toast("You have 2 credits left", "Get a paid plan for more credits", HeroColor::Accent);
push_toast("You have upgraded your plan", "You can continue using HeroUI Chat", HeroColor::Success);
push_toast("You have no credits left", "Upgrade to a paid plan to continue", HeroColor::Warning);
push_toast("Storage is full", "Remove files to release space.", HeroColor::Danger);"#,
                r#"toast("You have been invited to join a team"); toast.info(...); toast.success(...); toast.warning(...); toast.danger(...);"#,
                || {
                    view()
                        .flex_row()
                        .flex_wrap()
                        .justify_center()
                        .gap_3()
                        .child(
                            hero::button(move || tr("Default toast", "默认 Toast"))
                                .variant(ButtonVariant::Tertiary)
                                .size(ButtonSize::Sm)
                                .on_press(|| {
                                    let _ = push_toast_with(
                                        tr("You have been invited to join a team", "您已被邀请加入团队"),
                                        tr("Bob sent you an invitation to join HeroUI team", "Bob 邀请您加入 HeroUI 团队"),
                                        HeroColor::Default,
                                        ToastOptions {
                                            timeout_ms: Some(4000),
                                            loading: false,
                                            action_label: Some(tr("Dismiss", "忽略").to_string()),
                                            on_action: None,
                                        },
                                    );
                                }),
                        )
                        .child(
                            hero::button(move || tr("Accent toast", "强调 Toast"))
                                .variant(ButtonVariant::Secondary)
                                .size(ButtonSize::Sm)
                                .on_press(|| {
                                    let _ = push_toast_with(
                                        tr("You have 2 credits left", "您还剩 2 个积分"),
                                        tr("Get a paid plan for more credits", "升级付费方案以获取更多积分"),
                                        HeroColor::Accent,
                                        ToastOptions {
                                            timeout_ms: Some(4000),
                                            loading: false,
                                            action_label: Some(tr("Upgrade", "升级").to_string()),
                                            on_action: None,
                                        },
                                    );
                                }),
                        )
                        .child(
                            hero::button(move || tr("Success toast", "成功 Toast"))
                                .variant(ButtonVariant::Tertiary)
                                .size(ButtonSize::Sm)
                                .on_press(|| {
                                    let _ = push_toast_with(
                                        tr("You have upgraded your plan", "您已升级方案"),
                                        tr("You can continue using HeroUI Chat", "您可以继续使用 HeroUI Chat"),
                                        HeroColor::Success,
                                        ToastOptions {
                                            timeout_ms: Some(4000),
                                            loading: false,
                                            action_label: Some(tr("Billing", "账单").to_string()),
                                            on_action: None,
                                        },
                                    );
                                }),
                        )
                        .child(
                            hero::button(move || tr("Warning toast", "警告 Toast"))
                                .variant(ButtonVariant::Tertiary)
                                .size(ButtonSize::Sm)
                                .on_press(|| {
                                    let _ = push_toast_with(
                                        tr("You have no credits left", "您的积分已用完"),
                                        tr("Upgrade to a paid plan to continue", "升级付费方案以继续使用"),
                                        HeroColor::Warning,
                                        ToastOptions {
                                            timeout_ms: Some(4000),
                                            loading: false,
                                            action_label: Some(tr("Upgrade", "升级").to_string()),
                                            on_action: None,
                                        },
                                    );
                                }),
                        )
                        .child(
                            hero::button(move || tr("Danger toast", "危险 Toast"))
                                .variant(ButtonVariant::DangerSoft)
                                .size(ButtonSize::Sm)
                                .on_press(|| {
                                    let _ = push_toast_with(
                                        tr("Storage is full", "存储空间已满"),
                                        tr(
                                            "Remove files to release space. Adding more text to demonstrate longer content display",
                                            "删除文件以释放空间。此处增加更多文字以演示较长内容的显示效果",
                                        ),
                                        HeroColor::Danger,
                                        ToastOptions {
                                            timeout_ms: Some(4000),
                                            loading: false,
                                            action_label: Some(tr("Remove", "删除").to_string()),
                                            on_action: None,
                                        },
                                    );
                                }),
                        )
                },
            )
            .into_element(),
        ),
        "toast-placements" => Some(
            preview_section(
                "",
                r#"set_toast_placement(ToastPlacement::TopStart);"#,
                r#"<Toast.Provider placement="top start" />"#,
                || {
                    let choices = [
                        ("Top", ToastPlacement::Top),
                        ("Top Start", ToastPlacement::TopStart),
                        ("Top End", ToastPlacement::TopEnd),
                        ("Bottom", ToastPlacement::Bottom),
                        ("Bottom Start", ToastPlacement::BottomStart),
                        ("Bottom End", ToastPlacement::BottomEnd),
                    ];
                    let mut row = view().flex_row().flex_wrap().justify_center().gap_2();
                    for (lbl, pl) in choices {
                        row = row.child(
                            hero::button(lbl)
                                .variant(move || {
                                    if toast_placement() == pl {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Outline
                                    }
                                })
                                .size(ButtonSize::Sm)
                                .on_press(move || {
                                    set_toast_placement(pl);
                                    hero::push_toast("Placement updated", lbl, HeroColor::Accent);
                                }),
                        );
                    }
                    row
                },
            )
            .into_element(),
        ),
        "toast-expanded" => Some(
            preview_section(
                "",
                r#"push_toast("Upload complete", "Hover stack to expand.", HeroColor::Success);"#,
                r#"// Trigger 3 stacked toasts and hover to expand"#,
                || {
                    hero::button(move || tr("Stack 3 Toasts", "堆叠 3 条提示"))
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm)
                        .on_press(|| {
                            hero::push_toast("Queued upload", "report-q4.pdf waiting.", HeroColor::Default);
                            hero::push_toast("Syncing files", "3 items remaining.", HeroColor::Accent);
                            hero::push_toast("Upload complete", "Hover stack to expand.", HeroColor::Success);
                        })
                },
            )
            .into_element(),
        ),
        "toast-promise" => Some(
            preview_section(
                "",
                r#"let id = push_toast_with("Saving...", "Syncing", HeroColor::Accent, ToastOptions { loading: true, .. });
update_toast(id, "Saved cleanly", "All changes synced.", HeroColor::Success, Some(4000));"#,
                r#"toast.promise(saveData(), { loading: "Saving...", success: "Saved cleanly" });"#,
                || {
                    hero::button(move || tr("Promise Toast", "异步 Promise 提示"))
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm)
                        .on_press(|| {
                            let id = push_toast_with(
                                "Saving changes...",
                                "Syncing with remote server.",
                                HeroColor::Accent,
                                ToastOptions {
                                    timeout_ms: Some(0),
                                    loading: true,
                                    action_label: None,
                                    on_action: None,
                                },
                            );
                            spawn(async move {
                                nsh_core::element::timer(Duration::from_millis(1500)).await;
                                update_toast(
                                    id,
                                    "Saved cleanly",
                                    "All changes synced.",
                                    HeroColor::Success,
                                    false,
                                    Some(4000),
                                );
                            });
                        })
                },
            )
            .into_element(),
        ),
        "toast-simple" => Some(
            preview_section(
                "",
                r#"hero::push_toast("Simple message", "Auto dismisses after 4 seconds.", HeroColor::Default);"#,
                r#"toast("Simple message", { description: "Auto dismisses after 4 seconds." });"#,
                || {
                    hero::button(move || tr("Show simple toast", "显示简单提示"))
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm)
                        .on_press(|| {
                            hero::push_toast(
                                "Simple message",
                                "Auto dismisses after 4 seconds.",
                                HeroColor::Default,
                            );
                        })
                },
            )
            .into_element(),
        ),
        "toast-custom-indicator" => Some(
            preview_section(
                "",
                r#"hero::push_toast("Starred!", "Added to favorites.", HeroColor::Warning);"#,
                r#"toast("Starred!", { indicator: <Star /> });"#,
                || {
                    hero::button(move || tr("Custom indicator toast", "自定义图标提示"))
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm)
                        .on_press(|| {
                            hero::push_toast(
                                tr("Starred!", "已收藏！"),
                                tr("Added to your favorites.", "已添加到收藏夹。"),
                                HeroColor::Warning,
                            );
                        })
                },
            )
            .into_element(),
        ),
        "toast-custom-toast" => Some(
            preview_section(
                "",
                r#"hero::push_toast_with("New update", "Version 3.2.9 is ready.", HeroColor::Accent, ToastOptions { action_label: Some("Update".into()), ..Default::default() });"#,
                r#"toast("New update", { actionProps: { children: "Update" } });"#,
                || {
                    hero::button(move || tr("Custom action toast", "自定义操作提示"))
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm)
                        .on_press(|| {
                            hero::push_toast_with(
                                tr("New update available", "有新版本可用"),
                                tr("HeroUI v3.2.9 is ready to install.", "HeroUI v3.2.9 已准备就绪。"),
                                HeroColor::Accent,
                                hero::ToastOptions {
                                    action_label: Some(tr("Update", "更新").to_string()),
                                    ..Default::default()
                                },
                            );
                        })
                },
            )
            .into_element(),
        ),
        "toast-custom-styles" => Some(
            preview_section(
                "",
                r#"hero::push_toast("Styled notification", "Rendered inside Sonner-style stack.", HeroColor::Success);"#,
                r#"toast("Styled notification", { className: "...", variant: "success" });"#,
                || {
                    hero::button(move || tr("Styled toast", "自定义样式提示"))
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .on_press(|| {
                            hero::push_toast(
                                tr("Deployment complete", "部署完成"),
                                tr("Production build is now live.", "生产环境构建已上线。"),
                                HeroColor::Success,
                            );
                        })
                },
            )
            .into_element(),
        ),
        "toast-callbacks" => {
            let log = signal(Vec::<String>::new());
            Some(
                preview_section(
                    "",
                    r#"push_toast_with("File saved", "Closes in 3s", HeroColor::Success, ToastOptions { timeout_ms: Some(3000), .. });"#,
                    r#"toast("File saved", { timeout: 3000, onClose: () => record("closed") });"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_3()
                            .child(
                                view()
                                    .flex_row()
                                    .flex_wrap()
                                    .justify_center()
                                    .gap_2()
                                    .child(
                                        hero::button(move || tr("Timeout 3s", "3秒后关闭"))
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || {
                                                push_toast_with(
                                                    "File saved",
                                                    "Closes automatically in 3 seconds.",
                                                    HeroColor::Success,
                                                    ToastOptions {
                                                        timeout_ms: Some(3000),
                                                        loading: false,
                                                        action_label: None,
                                                        on_action: None,
                                                    },
                                                );
                                                log.update(|v| {
                                                    v.insert(0, "Triggered: File saved (3s)".to_string());
                                                    v.truncate(3);
                                                });
                                            }),
                                    )
                                    .child(
                                        hero::button(move || tr("Timeout 10s", "10秒后关闭"))
                                            .variant(ButtonVariant::Outline)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || {
                                                push_toast_with(
                                                    "Changes saved",
                                                    "Hover toast to pause countdown.",
                                                    HeroColor::Accent,
                                                    ToastOptions {
                                                        timeout_ms: Some(10000),
                                                        loading: false,
                                                        action_label: None,
                                                        on_action: None,
                                                    },
                                                );
                                                log.update(|v| {
                                                    v.insert(0, "Triggered: Changes saved (10s)".to_string());
                                                    v.truncate(3);
                                                });
                                            }),
                                    ),
                            )
                            .child(
                                text(move || {
                                    let items = log.get();
                                    if items.is_empty() {
                                        tr("No toast triggered yet", "尚未触发提示").to_string()
                                    } else {
                                        items.join(" · ")
                                    }
                                })
                                .text_size(px(12.0))
                                .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "toast-custom-queue" => Some(
            preview_section(
                "",
                r#"set_toast_placement(ToastPlacement::Bottom);
hero::push_toast("New notification", "You have a new message", HeroColor::Default);"#,
                r#"const queue = new ToastQueue({ maxVisibleToasts: 3 });
<Toast.Provider placement="bottom" queue={queue} />"#,
                || {
                    view()
                        .flex_row()
                        .flex_wrap()
                        .justify_center()
                        .gap_2()
                        .child(
                            hero::button(move || tr("Add notification", "添加通知"))
                                .variant(ButtonVariant::Secondary)
                                .size(ButtonSize::Sm)
                                .on_press(|| {
                                    set_toast_placement(ToastPlacement::Bottom);
                                    hero::push_toast("New notification", "You have a new message.", HeroColor::Default);
                                }),
                        )
                        .child(
                            hero::button(move || tr("Add error", "添加错误"))
                                .variant(ButtonVariant::DangerSoft)
                                .size(ButtonSize::Sm)
                                .on_press(|| {
                                    set_toast_placement(ToastPlacement::BottomStart);
                                    hero::push_toast("Error occurred", "Failed to save changes.", HeroColor::Danger);
                                }),
                        )
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}
