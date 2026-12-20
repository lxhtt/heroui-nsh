//! Buttons category demos: Button, ButtonGroup, CloseButton, ToggleButton, ToggleButtonGroup.

use std::time::Duration;

use hero::{ButtonSize, ButtonVariant, HeroSize, ToggleButtonEvent, active_theme};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::{
    control_segmented, control_switch, icon_chevron_left, icon_ellipsis, icon_gear,
    icon_gravity_chevron_right, icon_magnifier, icon_star, icon_star_fill, icon_xmark,
    preview_section, preview_section_with_controls,
};
use crate::i18n::tr;

/// Renders each official `button.mdx` `<ComponentPreview name="..." />` inline in its exact
/// official MDX slot with zero duplicate headings.
pub fn button_demo_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "button-basic" => {
            let clicks = signal(0_u32);
            let demo_variant = signal(ButtonVariant::Primary);
            let demo_size = signal(ButtonSize::Md);
            let demo_disabled = signal(false);
            let demo_pending = signal(false);
            let demo_full = signal(false);
            let variant_name = |v: ButtonVariant| match v {
                ButtonVariant::Primary => ("ButtonVariant::Primary", "primary"),
                ButtonVariant::Secondary => ("ButtonVariant::Secondary", "secondary"),
                ButtonVariant::Tertiary => ("ButtonVariant::Tertiary", "tertiary"),
                ButtonVariant::Outline => ("ButtonVariant::Outline", "outline"),
                ButtonVariant::Ghost => ("ButtonVariant::Ghost", "ghost"),
                ButtonVariant::Danger => ("ButtonVariant::Danger", "danger"),
                ButtonVariant::DangerSoft => ("ButtonVariant::DangerSoft", "danger-soft"),
            };
            let size_name = |s: ButtonSize| match s {
                ButtonSize::Sm => ("ButtonSize::Sm", "sm"),
                ButtonSize::Md => ("ButtonSize::Md", "md"),
                ButtonSize::Lg => ("ButtonSize::Lg", "lg"),
            };
            Some(
                preview_section_with_controls(
                    "",
                    move || {
                        let (rv, _) = variant_name(demo_variant.get());
                        let (rs, _) = size_name(demo_size.get());
                        let mut code = format!(
                            "hero::button(\"Button\")\n    .variant({rv})\n    .size({rs})"
                        );
                        if demo_full.get() {
                            code.push_str("\n    .full_width(true)");
                        }
                        if demo_disabled.get() {
                            code.push_str("\n    .disabled(true)");
                        }
                        if demo_pending.get() {
                            code.push_str("\n    .pending(true)");
                        }
                        code
                    },
                    move || {
                        let (_, tv) = variant_name(demo_variant.get());
                        let (_, ts) = size_name(demo_size.get());
                        let mut attrs = format!("variant=\"{tv}\" size=\"{ts}\"");
                        if demo_full.get() {
                            attrs.push_str(" fullWidth");
                        }
                        if demo_disabled.get() {
                            attrs.push_str(" isDisabled");
                        }
                        if demo_pending.get() {
                            attrs.push_str(" isPending");
                        }
                        format!("<Button {attrs}>Button</Button>")
                    },
                    move || {
                        demo_variant.get() != ButtonVariant::Primary
                            || demo_size.get() != ButtonSize::Md
                            || demo_disabled.get()
                            || demo_pending.get()
                            || demo_full.get()
                    },
                    move || {
                        demo_variant.set(ButtonVariant::Primary);
                        demo_size.set(ButtonSize::Md);
                        demo_disabled.set(false);
                        demo_pending.set(false);
                        demo_full.set(false);
                    },
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_3()
                            .child(
                                hero::button(move || tr("Button", "按钮"))
                                    .variant(move || demo_variant.get())
                                    .size(move || demo_size.get())
                                    .full_width(move || demo_full.get())
                                    .disabled(move || demo_disabled.get())
                                    .pending(move || demo_pending.get())
                                    .on_press(move || clicks.update(|c| *c += 1)),
                            )
                            .child(
                                text(move || {
                                    format!("{}: {}", tr("Clicks", "点击次数"), clicks.get())
                                })
                                .text_size(px(12.0))
                                .text_color(move || active_theme().muted),
                            )
                    },
                    move || {
                        view()
                            .flex_col()
                            .gap_4()
                            .child(control_segmented(
                                "variant",
                                demo_variant,
                                &[
                                    ("primary", ButtonVariant::Primary),
                                    ("secondary", ButtonVariant::Secondary),
                                    ("tertiary", ButtonVariant::Tertiary),
                                    ("outline", ButtonVariant::Outline),
                                    ("ghost", ButtonVariant::Ghost),
                                    ("danger", ButtonVariant::Danger),
                                    ("soft", ButtonVariant::DangerSoft),
                                ],
                            ))
                            .child(control_segmented(
                                "size",
                                demo_size,
                                &[
                                    ("sm", ButtonSize::Sm),
                                    ("md", ButtonSize::Md),
                                    ("lg", ButtonSize::Lg),
                                ],
                            ))
                            .child(control_switch("fullWidth", demo_full))
                            .child(control_switch("isDisabled", demo_disabled))
                            .child(control_switch("isPending", demo_pending))
                    },
                )
                .into_element(),
            )
        }
        "button-variants" => Some(
            preview_section(
                "",
                r#"hero::button("Primary").variant(ButtonVariant::Primary)
hero::button("Secondary").variant(ButtonVariant::Secondary)
hero::button("Tertiary").variant(ButtonVariant::Tertiary)
hero::button("Outline").variant(ButtonVariant::Outline)
hero::button("Ghost").variant(ButtonVariant::Ghost)
hero::button("Danger").variant(ButtonVariant::Danger)
hero::button("Danger Soft").variant(ButtonVariant::DangerSoft)"#,
                r#"import {Button} from "@heroui/react";

export function Variants() {
  return (
    <div className="flex flex-wrap gap-3">
      <Button>Primary</Button>
      <Button variant="secondary">Secondary</Button>
      <Button variant="tertiary">Tertiary</Button>
      <Button variant="outline">Outline</Button>
      <Button variant="ghost">Ghost</Button>
      <Button variant="danger">Danger</Button>
      <Button variant="danger-soft">Danger Soft</Button>
    </div>
  );
}"#,
                || {
                    view()
                        .flex_row()
                        .flex_wrap()
                        .justify_center()
                        .gap_3()
                        .child(hero::button(move || tr("Primary", "主要")).variant(ButtonVariant::Primary))
                        .child(hero::button(move || tr("Secondary", "次要")).variant(ButtonVariant::Secondary))
                        .child(hero::button(move || tr("Tertiary", "第三")).variant(ButtonVariant::Tertiary))
                        .child(hero::button(move || tr("Outline", "线框")).variant(ButtonVariant::Outline))
                        .child(hero::button(move || tr("Ghost", "幽灵")).variant(ButtonVariant::Ghost))
                        .child(hero::button(move || tr("Danger", "危险")).variant(ButtonVariant::Danger))
                        .child(hero::button(move || tr("Danger Soft", "柔和危险")).variant(ButtonVariant::DangerSoft))
                },
            )
            .into_element(),
        ),
        "button-sizes" => Some(
            preview_section(
                "",
                r#"hero::button("Small").size(ButtonSize::Sm)
hero::button("Medium").size(ButtonSize::Md)
hero::button("Large").size(ButtonSize::Lg)"#,
                r#"import {Button} from "@heroui/react";

export function Sizes() {
  return (
    <div className="flex items-center gap-3">
      <Button size="sm">Small</Button>
      <Button size="md">Medium</Button>
      <Button size="lg">Large</Button>
    </div>
  );
}"#,
                || {
                    view()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap_3()
                        .child(hero::button(move || tr("Small", "小")).size(ButtonSize::Sm))
                        .child(hero::button(move || tr("Medium", "中")).size(ButtonSize::Md))
                        .child(hero::button(move || tr("Large", "大")).size(ButtonSize::Lg))
                },
            )
            .into_element(),
        ),
        "button-with-icons" => Some(
            preview_section(
                "",
                r#"hero::button("Search").variant(ButtonVariant::Primary)
hero::button("Add Member").variant(ButtonVariant::Secondary)
hero::button("Email").variant(ButtonVariant::Tertiary)
hero::button("Delete").variant(ButtonVariant::Danger)"#,
                r#"import {Envelope, Globe, Plus, TrashBin} from "@gravity-ui/icons";
import {Button} from "@heroui/react";

export function WithIcons() {
  return (
    <div className="flex flex-wrap gap-3">
      <Button><Globe /> Search</Button>
      <Button variant="secondary"><Plus /> Add Member</Button>
      <Button variant="tertiary"><Envelope /> Email</Button>
      <Button variant="danger"><TrashBin /> Delete</Button>
    </div>
  );
}"#,
                || {
                    view()
                        .flex_row()
                        .flex_wrap()
                        .gap_3()
                        .child(
                            hero::button(move || tr("Search", "搜索"))
                                .variant(ButtonVariant::Primary)
                                .child(dynamic(move || {
                                    icon_magnifier(active_theme().accent_foreground, 15.0)
                                        .into_element()
                                })),
                        )
                        .child(
                            hero::button(move || tr("Add Member", "添加成员"))
                                .variant(ButtonVariant::Secondary)
                                .child(dynamic(move || hero::gravity_icon(hero::GravityIcon::Plus, active_theme().accent_foreground, 15.0).into_element())),
                        )
                        .child(
                            hero::button(move || tr("Email", "邮件"))
                                .variant(ButtonVariant::Tertiary)
                                .child(dynamic(move || hero::gravity_icon(hero::GravityIcon::Envelope, active_theme().foreground, 15.0).into_element())),
                        )
                        .child(
                            hero::button(move || tr("Delete", "删除"))
                                .variant(ButtonVariant::Danger)
                                .child(dynamic(move || {
                                    icon_xmark(active_theme().danger_foreground, 15.0)
                                        .into_element()
                                })),
                        )
                },
            )
            .into_element(),
        ),
        "button-icon-only" => Some(
            preview_section(
                "",
                r#"hero::button("⋯").icon_only(true).variant(ButtonVariant::Tertiary)
hero::button("⚙").icon_only(true).variant(ButtonVariant::Secondary)
hero::button("✕").icon_only(true).variant(ButtonVariant::Danger)"#,
                r#"import {Ellipsis, Gear, TrashBin} from "@gravity-ui/icons";
import {Button} from "@heroui/react";

export function IconOnly() {
  return (
    <div className="flex gap-3">
      <Button isIconOnly aria-label="More options" variant="tertiary"><Ellipsis /></Button>
      <Button isIconOnly aria-label="Settings" variant="secondary"><Gear /></Button>
      <Button isIconOnly aria-label="Delete" variant="danger"><TrashBin /></Button>
    </div>
  );
}"#,
                || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .child(
                            hero::button("")
                                .icon_only(true)
                                .variant(ButtonVariant::Tertiary)
                                .child(dynamic(move || {
                                    icon_ellipsis(active_theme().default_foreground, 16.0)
                                        .into_element()
                                })),
                        )
                        .child(
                            hero::button("")
                                .icon_only(true)
                                .variant(ButtonVariant::Secondary)
                                .child(dynamic(move || {
                                    icon_gear(active_theme().accent_soft_foreground, 16.0)
                                        .into_element()
                                })),
                        )
                        .child(
                            hero::button("")
                                .icon_only(true)
                                .variant(ButtonVariant::Danger)
                                .child(dynamic(move || {
                                    icon_xmark(active_theme().danger_foreground, 16.0)
                                        .into_element()
                                })),
                        )
                },
            )
            .into_element(),
        ),
        "button-loading" => Some(
            preview_section(
                "",
                r#"hero::button("Uploading...").pending(true)"#,
                r#""use client";

import {Button, Spinner} from "@heroui/react";

export function Loading() {
  return (
    <Button isPending>
      {({isPending}) => (
        <>
          {isPending ? <Spinner color="current" size="sm" /> : null}
          Uploading...
        </>
      )}
    </Button>
  );
}"#,
                || hero::button(move || tr("Uploading...", "上传中…")).pending(true),
            )
            .into_element(),
        ),
        "button-loading-state" => {
            let loading = signal(false);
            Some(
                preview_section(
                    "",
                    r#"let loading = signal(false);
hero::button(move || if loading.get() { "Uploading..." } else { "Upload File" })
    .pending(move || loading.get())
    .on_press(move || { loading.set(true); ... })"#,
                    r#""use client";

import {Paperclip} from "@gravity-ui/icons";
import {Button, Spinner} from "@heroui/react";
import React, {useState} from "react";

export function LoadingState() {
  const [isLoading, setLoading] = useState(false);
  const handlePress = () => {
    setLoading(true);
    setTimeout(() => setLoading(false), 2000);
  };
  return (
    <Button isPending={isLoading} onPress={handlePress}>
      {({isPending}) => (
        <>
          {isPending ? <Spinner color="current" size="sm" /> : <Paperclip />}
          {isPending ? "Uploading..." : "Upload File"}
        </>
      )}
    </Button>
  );
}"#,
                    move || {
                        hero::button(move || {
                            if loading.get() {
                                tr("Uploading...", "上传中…")
                            } else {
                                tr("Upload File", "上传文件")
                            }
                        })
                        .variant(ButtonVariant::Primary)
                        .pending(move || loading.get())
                        .on_press(move || {
                            loading.set(true);
                            spawn(async move {
                                timer(Duration::from_millis(2000)).await;
                                loading.set(false);
                            });
                        })
                    },
                )
                .into_element(),
            )
        }
        "button-full-width" => Some(
            preview_section(
                "",
                r#"hero::button("Primary Button").full_width(true)
hero::button("+ With Icon").full_width(true)"#,
                r#"import {Plus} from "@gravity-ui/icons";
import {Button} from "@heroui/react";

export function FullWidth() {
  return (
    <div className="w-[400px] space-y-3">
      <Button fullWidth>Primary Button</Button>
      <Button fullWidth><Plus /> With Icon</Button>
    </div>
  );
}"#,
                || {
                    view()
                        .flex_col()
                        .gap_3()
                        .w(px(400.0))
                        .child(hero::button(move || tr("Primary Button", "主要按钮")).full_width(true))
                        .child(hero::button(move || tr("+  With Icon", "+  带图标")).full_width(true))
                },
            )
            .into_element(),
        ),
        "button-disabled" => Some(
            preview_section(
                "",
                r#"hero::button("Primary").disabled(true)
hero::button("Secondary").variant(ButtonVariant::Secondary).disabled(true)
hero::button("Tertiary").variant(ButtonVariant::Tertiary).disabled(true)
hero::button("Outline").variant(ButtonVariant::Outline).disabled(true)
hero::button("Ghost").variant(ButtonVariant::Ghost).disabled(true)
hero::button("Danger").variant(ButtonVariant::Danger).disabled(true)"#,
                r#"import {Button} from "@heroui/react";

export function Disabled() {
  return (
    <div className="flex flex-wrap gap-3">
      <Button isDisabled>Primary</Button>
      <Button isDisabled variant="secondary">Secondary</Button>
      <Button isDisabled variant="tertiary">Tertiary</Button>
      <Button isDisabled variant="outline">Outline</Button>
      <Button isDisabled variant="ghost">Ghost</Button>
      <Button isDisabled variant="danger">Danger</Button>
    </div>
  );
}"#,
                || {
                    view()
                        .flex_row()
                        .flex_wrap()
                        .justify_center()
                        .gap_3()
                        .child(hero::button(move || tr("Primary", "主要")).disabled(true))
                        .child(hero::button(move || tr("Secondary", "次要")).variant(ButtonVariant::Secondary).disabled(true))
                        .child(hero::button(move || tr("Tertiary", "第三")).variant(ButtonVariant::Tertiary).disabled(true))
                        .child(hero::button(move || tr("Outline", "线框")).variant(ButtonVariant::Outline).disabled(true))
                        .child(hero::button(move || tr("Ghost", "幽灵")).variant(ButtonVariant::Ghost).disabled(true))
                        .child(hero::button(move || tr("Danger", "危险")).variant(ButtonVariant::Danger).disabled(true))
                },
            )
            .into_element(),
        ),
        "button-social" => Some(
            preview_section(
                "",
                r#"hero::button("Sign in with Google").variant(ButtonVariant::Tertiary).full_width(true)
hero::button("Sign in with GitHub").variant(ButtonVariant::Tertiary).full_width(true)
hero::button("Sign in with Apple").variant(ButtonVariant::Tertiary).full_width(true)"#,
                r#"import {Button} from "@heroui/react";
import {Icon} from "@iconify/react";

export function Social() {
  return (
    <div className="flex w-full max-w-xs flex-col gap-3">
      <Button className="w-full" variant="tertiary"><Icon icon="devicon:google" /> Sign in with Google</Button>
      <Button className="w-full" variant="tertiary"><Icon icon="mdi:github" /> Sign in with GitHub</Button>
      <Button className="w-full" variant="tertiary"><Icon icon="ion:logo-apple" /> Sign in with Apple</Button>
    </div>
  );
}"#,
                || {
                    view()
                        .flex_col()
                        .items_center()
                        .gap_3()
                        .w(px(320.0))
                        .child(
                            hero::button(move || tr("G  Sign in with Google", "G  使用 Google 登录"))
                                .variant(ButtonVariant::Tertiary)
                                .full_width(true),
                        )
                        .child(
                            hero::button(move || tr("⌘  Sign in with GitHub", "⌘  使用 GitHub 登录"))
                                .variant(ButtonVariant::Tertiary)
                                .full_width(true),
                        )
                        .child(
                            hero::button(move || tr("  Sign in with Apple", "  使用 Apple 登录"))
                                .variant(ButtonVariant::Tertiary)
                                .full_width(true),
                        )
                },
            )
            .into_element(),
        ),
        "button-render-function" => {
            let pressed = signal(false);
            let count = signal(0usize);
            Some(
                preview_section(
                    "",
                    r#"hero::button("Press me").on_press(move || count.update(|c| *c += 1))
// Custom wrapper around Button with reactive pressed/count state"#,
                    r#"<Button
  render={(props, {isPressed}) => (
    <button {...props} data-custom={isPressed ? "pressed" : "bar"} />
  )}
>
  Press me
</Button>"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(hero::button(move || tr("Press me", "按下我")).on_press(
                                move || {
                                    pressed.set(true);
                                    count.update(|c| *c += 1);
                                    spawn(async move {
                                        nsh_core::element::timer(std::time::Duration::from_millis(
                                            220,
                                        ))
                                        .await;
                                        pressed.set(false);
                                    });
                                },
                            ))
                            .child(
                                text(move || {
                                    let st = if pressed.get() { "pressed" } else { "bar" };
                                    format!(
                                        "data-custom=\"{st}\" · {} {}",
                                        tr("clicks", "次点击"),
                                        count.get()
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
        "button-custom-variants" => Some(
            preview_section(
                "",
                r#"// Extended Button styling with custom radius, elevation & weight
view()
    .px_8()
    .h(px(44.0))
    .rounded(px(999.0))
    .bg(move || active_theme().accent)
    .shadow_md()
    .child(text("Custom Button").text_color(move || active_theme().accent_foreground))"#,
                r#"const myButtonVariants = tv({
  extend: buttonVariants,
  base: "text-md font-semibold shadow-md",
  defaultVariants: { radius: "full", variant: "primary" },
});
<CustomButton>Custom Button</CustomButton>"#,
                || {
                    let clicks = signal(0usize);
                    view()
                        .flex_col()
                        .items_center()
                        .gap_2()
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .h(px(44.0))
                                .px_8()
                                .flex_row()
                                .items_center()
                                .justify_center()
                                .rounded(px(999.0))
                                .bg(move || active_theme().accent)
                                .hover(move |s| s.opacity(0.92))
                                .active(move |s| s.scale(0.96))
                                .transition_all()
                                .duration(150.0)
                                .shadow_md()
                                .cursor_pointer()
                                .on_press(move || clicks.update(|c| *c += 1))
                                .child(
                                    text(move || tr("Custom Button", "自定义按钮"))
                                        .text_size(px(15.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(move || active_theme().accent_foreground),
                                ),
                        )
                        .child(
                            text(move || {
                                format!("{}: {}", tr("Pressed", "点击次数"), clicks.get())
                            })
                            .text_size(px(12.0))
                            .text_color(move || active_theme().muted),
                        )
                },
            )
            .into_element(),
        ),
        "button-ripple-effect" => {
            let ripple = signal(false);
            let count = signal(0usize);
            Some(
                preview_section(
                    "",
                    r#"// Secondary Button with animated expanding ripple wave on press"#,
                    r#"<Button variant="secondary">
  <Ripple />
  Click me
</Button>"#,
                    move || {
                        view()
                            .relative()
                            .overflow_hidden()
                            .role(AccessibilityRole::Button)
                            .h(px(40.0))
                            .px_5()
                            .flex_row()
                            .items_center()
                            .justify_center()
                            .rounded(px(999.0))
                            .bg(move || active_theme().default)
                            .hover(move |s| s.bg(active_theme().default_hover))
                            .active(move |s| s.scale(0.97))
                            .transition_colors()
                            .duration(150.0)
                            .cursor_pointer()
                            .on_press(move || {
                                count.update(|c| *c += 1);
                                ripple.set(true);
                                spawn(async move {
                                    timer(Duration::from_millis(280)).await;
                                    ripple.set(false);
                                });
                            })
                            .child(
                                view()
                                    .absolute()
                                    .left(px(0.0))
                                    .right(px(0.0))
                                    .top(px(0.0))
                                    .bottom(px(0.0))
                                    .rounded(px(999.0))
                                    .bg(move || hero::with_alpha(active_theme().accent, 0.28))
                                    .scale(move || if ripple.get() { 1.25_f32 } else { 0.3_f32 })
                                    .opacity(move || if ripple.get() { 0.9_f32 } else { 0.0_f32 })
                                    .transition_all()
                                    .duration(280.0)
                                    .ease_out(),
                            )
                            .child(
                                text(move || {
                                    let n = count.get();
                                    if n == 0 {
                                        tr("Click me", "点击水波纹").to_string()
                                    } else {
                                        format!("{} ({n})", tr("Click me", "点击水波纹"))
                                    }
                                })
                                .text_size(px(14.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(move || active_theme().foreground),
                            )
                    },
                )
                .into_element(),
            )
        }
        "button-custom-styles" => Some(
            preview_section(
                "",
                r#"// Soft elevated gradient-bordered pill button
view()
    .h(px(44.0))
    .px_10()
    .rounded(px(999.0))
    .border(px(1.5))
    .shadow_md()"#,
                r#"<Button
  variant="ghost"
  className="gradient-border rounded-full px-10 py-3 font-[450] ..."
>
  Gradient Border
</Button>"#,
                || {
                    view()
                        .role(AccessibilityRole::Button)
                        .h(px(44.0))
                        .px_10()
                        .flex_row()
                        .items_center()
                        .justify_center()
                        .rounded(px(999.0))
                        .border(px(1.5))
                        .border_color(move || hero::with_alpha(active_theme().foreground, 0.16))
                        .bg_linear_to_b()
                        .gradient_from(AdaptiveColor::from(active_theme().surface))
                        .gradient_to(AdaptiveColor::from(active_theme().default))
                        .hover(move |s| s.opacity(0.92))
                        .active(move |s| s.scale(0.95))
                        .transition_all()
                        .duration(250.0)
                        .ease_bezier(0.34, 1.56, 0.64, 1.0)
                        .shadow_md()
                        .cursor_pointer()
                        .child(
                            text(move || tr("Gradient Border", "渐变描边按钮"))
                                .text_size(px(14.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(move || active_theme().foreground),
                        )
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

pub fn button() -> impl IntoElement {
    let clicks = signal(0_u32);
    let loading = signal(false);
    let icon_liked = signal(false);
    let social_clicks = signal("None".to_string());
    // Interactive DemoControls state for the hero Button playground
    let demo_variant = signal(ButtonVariant::Primary);
    let demo_size = signal(ButtonSize::Md);
    let demo_disabled = signal(false);
    let demo_pending = signal(false);
    let demo_full = signal(false);
    let variant_name = |v: ButtonVariant| match v {
        ButtonVariant::Primary => ("ButtonVariant::Primary", "primary"),
        ButtonVariant::Secondary => ("ButtonVariant::Secondary", "secondary"),
        ButtonVariant::Tertiary => ("ButtonVariant::Tertiary", "tertiary"),
        ButtonVariant::Outline => ("ButtonVariant::Outline", "outline"),
        ButtonVariant::Ghost => ("ButtonVariant::Ghost", "ghost"),
        ButtonVariant::Danger => ("ButtonVariant::Danger", "danger"),
        ButtonVariant::DangerSoft => ("ButtonVariant::DangerSoft", "danger-soft"),
    };
    let size_name = |s: ButtonSize| match s {
        ButtonSize::Sm => ("ButtonSize::Sm", "sm"),
        ButtonSize::Md => ("ButtonSize::Md", "md"),
        ButtonSize::Lg => ("ButtonSize::Lg", "lg"),
    };
    view()
        .flex_col()
        .gap_6()
        .child(preview_section_with_controls(
            "Variants",
            move || {
                let (rv, _) = variant_name(demo_variant.get());
                let (rs, _) = size_name(demo_size.get());
                let mut code = format!(
                    "hero::button(\"Button\")\n    .variant({rv})\n    .size({rs})"
                );
                if demo_full.get() {
                    code.push_str("\n    .full_width(true)");
                }
                if demo_disabled.get() {
                    code.push_str("\n    .disabled(true)");
                }
                if demo_pending.get() {
                    code.push_str("\n    .pending(true)");
                }
                code.push_str("\n\n// All 7 official variants:\nhero::button(\"Primary\").variant(ButtonVariant::Primary)\nhero::button(\"Secondary\").variant(ButtonVariant::Secondary)\nhero::button(\"Tertiary\").variant(ButtonVariant::Tertiary)\nhero::button(\"Outline\").variant(ButtonVariant::Outline)\nhero::button(\"Ghost\").variant(ButtonVariant::Ghost)\nhero::button(\"Danger\").variant(ButtonVariant::Danger)\nhero::button(\"Danger Soft\").variant(ButtonVariant::DangerSoft)");
                code
            },
            move || {
                let (_, tv) = variant_name(demo_variant.get());
                let (_, ts) = size_name(demo_size.get());
                let mut attrs = format!("variant=\"{tv}\" size=\"{ts}\"");
                if demo_full.get() {
                    attrs.push_str(" fullWidth");
                }
                if demo_disabled.get() {
                    attrs.push_str(" isDisabled");
                }
                if demo_pending.get() {
                    attrs.push_str(" isPending");
                }
                format!(
                    "<Button {attrs}>\n  Button\n</Button>\n\n<Button variant=\"secondary\">Secondary</Button>\n<Button variant=\"tertiary\">Tertiary</Button>\n<Button variant=\"outline\">Outline</Button>\n<Button variant=\"ghost\">Ghost</Button>\n<Button variant=\"danger\">Danger</Button>\n<Button variant=\"danger-soft\">Danger Soft</Button>"
                )
            },
            move || {
                demo_variant.get() != ButtonVariant::Primary
                    || demo_size.get() != ButtonSize::Md
                    || demo_disabled.get()
                    || demo_pending.get()
                    || demo_full.get()
            },
            move || {
                demo_variant.set(ButtonVariant::Primary);
                demo_size.set(ButtonSize::Md);
                demo_disabled.set(false);
                demo_pending.set(false);
                demo_full.set(false);
            },
            move || {
                view()
                    .flex_col()
                    .items_center()
                    .gap_4()
                    .w(Length::Definite(DefiniteLength::Fraction(Percentage(1.0))))
                    .child(
                        hero::button("Button")
                            .variant(move || demo_variant.get())
                            .size(move || demo_size.get())
                            .full_width(move || demo_full.get())
                            .disabled(move || demo_disabled.get())
                            .pending(move || demo_pending.get())
                            .on_press(move || clicks.update(|c| *c += 1)),
                    )
                    .child(
                        view()
                            .flex_row()
                            .flex_wrap()
                            .justify_center()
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
                    )
            },
            move || {
                view()
                    .flex_col()
                    .gap_4()
                    .child(control_segmented(
                        "variant",
                        demo_variant,
                        &[
                            ("primary", ButtonVariant::Primary),
                            ("secondary", ButtonVariant::Secondary),
                            ("tertiary", ButtonVariant::Tertiary),
                            ("outline", ButtonVariant::Outline),
                            ("ghost", ButtonVariant::Ghost),
                            ("danger", ButtonVariant::Danger),
                            ("soft", ButtonVariant::DangerSoft),
                        ],
                    ))
                    .child(control_segmented(
                        "size",
                        demo_size,
                        &[
                            ("sm", ButtonSize::Sm),
                            ("md", ButtonSize::Md),
                            ("lg", ButtonSize::Lg),
                        ],
                    ))
                    .child(control_switch("fullWidth", demo_full))
                    .child(control_switch("isDisabled", demo_disabled))
                    .child(control_switch("isPending", demo_pending))
            },
        ))
        .child(preview_section(
            "Sizes",
            r#"hero::button("Small").size(ButtonSize::Sm)
hero::button("Medium").size(ButtonSize::Md)
hero::button("Large").size(ButtonSize::Lg)"#,
            r#"<Button label="Small" size="sm" />
<Button label="Medium" size="md" />
<Button label="Large" size="lg" />"#,
            || {
                view()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    .child(hero::button("Small").size(ButtonSize::Sm))
                    .child(hero::button("Medium").size(ButtonSize::Md))
                    .child(hero::button("Large").size(ButtonSize::Lg))
            },
        ))
        .child(preview_section(
            "With Icons",
            r#"hero::button("").variant(ButtonVariant::Primary).child(hero::gravity_icon(HeroIcon::Globe, ...))
hero::button("").variant(ButtonVariant::Secondary).child(hero::gravity_icon(HeroIcon::Plus, ...))
hero::button("").variant(ButtonVariant::Tertiary).child(hero::gravity_icon(HeroIcon::Envelope, ...))
hero::button("").variant(ButtonVariant::Danger).child(hero::gravity_icon(HeroIcon::TrashBin, ...))"#,
            r#"<Button><Globe /> Search</Button>
<Button variant="secondary"><Plus /> Add Member</Button>
<Button variant="tertiary"><Envelope /> Open Docs</Button>
<Button variant="danger"><TrashBin /> Delete</Button>"#,
            || {
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap_3()
                    .child(
                        hero::button(move || tr("Search", "搜索"))
                            .variant(ButtonVariant::Primary)
                            .child(dynamic(move || hero::gravity_icon(hero::GravityIcon::Globe, active_theme().accent_foreground, 15.0).into_element())),
                    )
                    .child(
                        hero::button(move || tr("Add Member", "添加成员"))
                            .variant(ButtonVariant::Secondary)
                            .child(dynamic(move || hero::gravity_icon(hero::GravityIcon::Plus, active_theme().accent_foreground, 15.0).into_element())),
                    )
                    .child(
                        hero::button(move || tr("Open Docs", "打开文档"))
                            .variant(ButtonVariant::Tertiary)
                            .child(dynamic(move || hero::gravity_icon(hero::GravityIcon::Envelope, active_theme().foreground, 15.0).into_element())),
                    )
                    .child(
                        hero::button(move || tr("Delete", "删除"))
                            .variant(ButtonVariant::Danger)
                            .child(dynamic(move || hero::gravity_icon(hero::GravityIcon::TrashBin, active_theme().danger_foreground, 15.0).into_element())),
                    )
            },
        ))
        .child(preview_section(
            "Icon Only",
            r#"hero::button("").icon_only(true).child(hero::gravity_icon(HeroIcon::Heart, ...))
hero::button("").icon_only(true).child(hero::gravity_icon(HeroIcon::Pencil, ...))"#,
            r#"<Button isIconOnly variant="secondary" aria-label="Like"><Heart /></Button>"#,
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(
                        hero::button("")
                            .icon_only(true)
                            .variant(ButtonVariant::Primary)
                            .child(dynamic(move || hero::gravity_icon(hero::GravityIcon::Plus, active_theme().accent_foreground, 16.0).into_element())),
                    )
                    .child(
                        hero::button("")
                            .icon_only(true)
                            .variant(ButtonVariant::Secondary)
                            .on_press(move || icon_liked.update(|v| *v = !*v))
                            .child(dynamic(move || {
                                let icon = if icon_liked.get() { hero::GravityIcon::HeartFill } else { hero::GravityIcon::Heart };
                                hero::gravity_icon(icon, active_theme().danger_foreground, 16.0).into_element()
                            })),
                    )
                    .child(
                        hero::button("")
                            .icon_only(true)
                            .variant(ButtonVariant::Tertiary)
                            .child(dynamic(move || hero::gravity_icon(hero::GravityIcon::Pencil, active_theme().foreground, 16.0).into_element())),
                    )
                    .child(
                        hero::button("")
                            .icon_only(true)
                            .variant(ButtonVariant::DangerSoft)
                            .child(dynamic(move || hero::gravity_icon(hero::GravityIcon::Xmark, active_theme().danger, 16.0).into_element())),
                    )
            },
        ))
        .child(preview_section(
            "Loading State",
            r#"let loading = signal(false);
hero::button(move || if loading.get() { "Uploading..." } else { "Upload File" })
    .pending(move || loading.get())
    .on_press(move || loading.set(true))"#,
            r#"<Button isPending={isLoading} onPress={handlePress}>
  {isLoading ? "Uploading..." : "Upload File"}
</Button>"#,
            move || {
                view()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    .child(
                        hero::button(move || {
                            if loading.get() {
                                "Uploading..."
                            } else {
                                "Upload File"
                            }
                        })
                        .variant(ButtonVariant::Primary)
                        .pending(move || loading.get())
                        .on_press(move || loading.set(true)),
                    )
                    .child(
                        hero::button(move || {
                            if loading.get() {
                                "Reset"
                            } else {
                                "Toggle Loading"
                            }
                        })
                        .variant(ButtonVariant::Secondary)
                        .on_press(move || loading.update(|v| *v = !*v)),
                    )
            },
        ))
        .child(preview_section(
            "Full Width",
            r#"hero::button("Continue").full_width(true)"#,
            r#"<Button label="Continue" fullWidth />"#,
            || {
                view()
                    .flex_col()
                    .gap_2()
                    .w(px(360.0))
                    .child(hero::button("Continue").full_width(true))
                    .child(
                        hero::button("Cancel")
                            .variant(ButtonVariant::Secondary)
                            .full_width(true),
                    )
            },
        ))
        .child(preview_section(
            "Disabled State",
            r#"hero::button("Primary").variant(ButtonVariant::Primary).disabled(true)
hero::button("Secondary").variant(ButtonVariant::Secondary).disabled(true)
hero::button("Outline").variant(ButtonVariant::Outline).disabled(true)
hero::button("Danger").variant(ButtonVariant::Danger).disabled(true)"#,
            r#"<Button isDisabled>Primary</Button>
<Button variant="secondary" isDisabled>Secondary</Button>
<Button variant="outline" isDisabled>Outline</Button>
<Button variant="danger" isDisabled>Danger</Button>"#,
            || {
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap_2()
                    .child(hero::button("Primary").disabled(true))
                    .child(
                        hero::button("Secondary")
                            .variant(ButtonVariant::Secondary)
                            .disabled(true),
                    )
                    .child(
                        hero::button("Outline")
                            .variant(ButtonVariant::Outline)
                            .disabled(true),
                    )
                    .child(
                        hero::button("Danger")
                            .variant(ButtonVariant::Danger)
                            .disabled(true),
                    )
            },
        ))
        .child(preview_section(
            "Social Buttons",
            r#"hero::button("Continue with Google").variant(ButtonVariant::Outline)
hero::button("Continue with GitHub").variant(ButtonVariant::Secondary)
hero::button("Continue with Apple").variant(ButtonVariant::Tertiary)"#,
            r#"<Button variant="outline"><Google /> Continue with Google</Button>
<Button variant="secondary"><GitHub /> Continue with GitHub</Button>
<Button variant="tertiary"><Apple /> Continue with Apple</Button>"#,
            move || {
                view()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .w(px(280.0))
                    .child(
                        hero::button("G  Continue with Google")
                            .variant(ButtonVariant::Outline)
                            .full_width(true)
                            .on_press(move || social_clicks.set("Google".to_string())),
                    )
                    .child(
                        hero::button("⌘  Continue with GitHub")
                            .variant(ButtonVariant::Secondary)
                            .full_width(true)
                            .on_press(move || social_clicks.set("GitHub".to_string())),
                    )
                    .child(
                        hero::button("  Continue with Apple")
                            .variant(ButtonVariant::Tertiary)
                            .full_width(true)
                            .on_press(move || social_clicks.set("Apple".to_string())),
                    )
                    .child(
                        text(move || format!("Last provider: {}", social_clicks.get()))
                            .text_size(px(12.0))
                            .text_color(move || active_theme().muted),
                    )
            },
        ))
}

pub fn button_group() -> impl IntoElement {
    let last = signal("Center".to_string());
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Horizontal Group",
            r#"hero::button_group()
    .child(hero::button("Left").variant(ButtonVariant::Secondary))
    .child(hero::button("Center").variant(ButtonVariant::Secondary))
    .child(hero::button("Right").variant(ButtonVariant::Secondary))"#,
            r#"<ButtonGroup>
  <Button variant="secondary">Left</Button>
  <Button variant="secondary">Center</Button>
  <Button variant="secondary">Right</Button>
</ButtonGroup>"#,
            move || {
                view()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .child(
                        hero::button_group()
                            .child(
                                hero::button("Left")
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || last.set("Left".to_string())),
                            )
                            .child(
                                hero::button("Center")
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || last.set("Center".to_string())),
                            )
                            .child(
                                hero::button("Right")
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || last.set("Right".to_string())),
                            ),
                    )
                    .child(
                        text(move || format!("Selected: {}", last.get()))
                            .text_size(px(12.0))
                            .text_color(move || active_theme().muted),
                    )
            },
        ))
        .child(preview_section(
            "Variants",
            r#"hero::button_group().child(hero::button("One").variant(ButtonVariant::Primary))..."#,
            r#"<ButtonGroup variant="primary">...</ButtonGroup>
<ButtonGroup variant="tertiary">...</ButtonGroup>"#,
            || {
                view()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .child(
                        hero::button_group()
                            .child(hero::button("One").variant(ButtonVariant::Primary))
                            .child(hero::button("Two").variant(ButtonVariant::Primary))
                            .child(hero::button("Three").variant(ButtonVariant::Primary)),
                    )
                    .child(
                        hero::button_group()
                            .child(hero::button("One").variant(ButtonVariant::Tertiary))
                            .child(hero::button("Two").variant(ButtonVariant::Tertiary))
                            .child(hero::button("Three").variant(ButtonVariant::Tertiary)),
                    )
            },
        ))
        .child(preview_section(
            "Sizes",
            r#"hero::button_group().child(hero::button("Sm").size(ButtonSize::Sm))..."#,
            r#"<ButtonGroup size="sm">...</ButtonGroup>
<ButtonGroup size="md">...</ButtonGroup>
<ButtonGroup size="lg">...</ButtonGroup>"#,
            || {
                view()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .child(
                        hero::button_group()
                            .child(
                                hero::button("Small")
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary),
                            )
                            .child(
                                hero::button("Group")
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary),
                            ),
                    )
                    .child(
                        hero::button_group()
                            .child(
                                hero::button("Large")
                                    .size(ButtonSize::Lg)
                                    .variant(ButtonVariant::Secondary),
                            )
                            .child(
                                hero::button("Group")
                                    .size(ButtonSize::Lg)
                                    .variant(ButtonVariant::Secondary),
                            ),
                    )
            },
        ))
        .child(preview_section(
            "Orientation",
            r#"hero::button_group().vertical(true)
    .child(hero::button("Top").variant(ButtonVariant::Secondary))
    .child(hero::button("Middle").variant(ButtonVariant::Secondary))
    .child(hero::button("Bottom").variant(ButtonVariant::Secondary))"#,
            r#"<ButtonGroup orientation="vertical">
  <Button variant="secondary">Top</Button>
  <Button variant="secondary">Middle</Button>
  <Button variant="secondary">Bottom</Button>
</ButtonGroup>"#,
            || {
                hero::button_group()
                    .vertical(true)
                    .child(hero::button("Top").variant(ButtonVariant::Secondary))
                    .child(hero::button("Middle").variant(ButtonVariant::Secondary))
                    .child(hero::button("Bottom").variant(ButtonVariant::Secondary))
            },
        ))
        .child(preview_section(
            "With Icons",
            r#"hero::button_group()
    .child(hero::button("◀").icon_only(true).variant(ButtonVariant::Secondary))
    .child(hero::button("▶").icon_only(true).variant(ButtonVariant::Secondary))
    .child(hero::button("↻").icon_only(true).variant(ButtonVariant::Secondary))"#,
            r#"<ButtonGroup>
  <Button isIconOnly variant="secondary"><Bold /></Button>
  <Button isIconOnly variant="secondary"><Italic /></Button>
  <Button isIconOnly variant="secondary"><Underline /></Button>
</ButtonGroup>"#,
            || {
                hero::button_group()
                    .child(
                        hero::button("")
                            .icon_only(true)
                            .variant(ButtonVariant::Secondary)
                            .child(dynamic(move || {
                                icon_chevron_left(active_theme().accent_soft_foreground, 16.0)
                                    .into_element()
                            })),
                    )
                    .child(
                        hero::button("")
                            .icon_only(true)
                            .variant(ButtonVariant::Secondary)
                            .child(dynamic(move || {
                                icon_gravity_chevron_right(
                                    active_theme().accent_soft_foreground,
                                    16.0,
                                )
                                .into_element()
                            })),
                    )
                    .child(
                        hero::button("↻")
                            .icon_only(true)
                            .variant(ButtonVariant::Secondary),
                    )
            },
        ))
        .child(preview_section(
            "Disabled State",
            r#"hero::button_group()
    .child(hero::button("Save").variant(ButtonVariant::Secondary).disabled(true))
    .child(hero::button("Revert").variant(ButtonVariant::Secondary).disabled(true))"#,
            r#"<ButtonGroup isDisabled>
  <Button variant="secondary">Save</Button>
  <Button variant="secondary">Revert</Button>
</ButtonGroup>"#,
            || {
                hero::button_group()
                    .child(
                        hero::button("Save")
                            .variant(ButtonVariant::Secondary)
                            .disabled(true),
                    )
                    .child(
                        hero::button("Revert")
                            .variant(ButtonVariant::Secondary)
                            .disabled(true),
                    )
            },
        ))
}

pub fn close_button() -> impl IntoElement {
    let dismissed = signal(0_u32);
    let banner_open = signal(true);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Default",
            r#"hero::close_button().on_press(move || dismissed.update(|n| *n += 1))"#,
            r#"<CloseButton onPress={() => setDismissed(n => n + 1)} />"#,
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(hero::close_button().on_press(move || dismissed.update(|n| *n += 1)))
                    .child(
                        text(move || format!("Pressed: {}", dismissed.get()))
                            .text_size(px(13.0))
                            .text_color(move || active_theme().muted),
                    )
            },
        ))
        .child(preview_section(
            "Interactive",
            r#"if banner_open.get() {
    view().child(text("Dismissible notice"))
        .child(hero::close_button().on_press(move || banner_open.set(false)))
}"#,
            r#"<CloseButton aria-label="Dismiss alert" onPress={() => setOpen(false)} />"#,
            move || {
                view().child(dynamic(move || {
                    if banner_open.get() {
                        view()
                            .flex_row()
                            .items_center()
                            .gap_4()
                            .px_4()
                            .py_3()
                            .rounded(px(14.0))
                            .bg(move || active_theme().surface_secondary)
                            .border(px(1.0))
                            .border_color(move || active_theme().border)
                            .child(
                                text("New HeroUI v3.2.9 tokens are ready.")
                                    .text_size(px(13.0))
                                    .text_color(move || active_theme().foreground),
                            )
                            .child(
                                hero::close_button()
                                    .label("Dismiss notice")
                                    .on_press(move || banner_open.set(false)),
                            )
                            .into_element()
                    } else {
                        hero::button("Restore Notice")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_press(move || banner_open.set(true))
                            .into_element()
                    }
                }))
            },
        ))
        .child(preview_section(
            "Disabled",
            r#"hero::close_button().disabled(true)"#,
            r#"<CloseButton isDisabled />"#,
            || hero::close_button().disabled(true),
        ))
}

pub fn toggle_button() -> impl IntoElement {
    let basic = signal(false);
    let bold = signal(true);
    let italic = signal(false);
    let star = signal(true);
    let tb_size = signal(HeroSize::Md);
    let tb_disabled = signal(false);
    let size_name = |s: HeroSize| match s {
        HeroSize::Sm => ("HeroSize::Sm", "sm"),
        HeroSize::Md => ("HeroSize::Md", "md"),
        HeroSize::Lg => ("HeroSize::Lg", "lg"),
    };
    view()
        .flex_col()
        .gap_6()
        .child(preview_section_with_controls(
            "Default",
            move || {
                let (rs, _) = size_name(tb_size.get());
                format!(
                    "hero::toggle_button(\"Pin\")\n    .size({rs})\n    .selected({})\n    .disabled({})",
                    basic.get(),
                    tb_disabled.get()
                )
            },
            move || {
                let (_, ts) = size_name(tb_size.get());
                format!(
                    "<ToggleButton size=\"{ts}\" isSelected={{{}}} isDisabled={{{}}}>\n  Pin\n</ToggleButton>",
                    basic.get(),
                    tb_disabled.get()
                )
            },
            move || tb_size.get() != HeroSize::Md || tb_disabled.get() || basic.get(),
            move || {
                tb_size.set(HeroSize::Md);
                tb_disabled.set(false);
                basic.set(false);
            },
            move || {
                hero::toggle_button(move || if basic.get() { "Pinned" } else { "Pin" })
                    .size(move || tb_size.get())
                    .selected(move || basic.get())
                    .disabled(move || tb_disabled.get())
                    .on_change(move |ev: &ToggleButtonEvent| {
                        let ToggleButtonEvent::Change { selected } = ev;
                        basic.set(*selected);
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
                    .child(control_switch("isSelected", basic))
                    .child(control_switch("isDisabled", tb_disabled))
            },
        ))
        .child(preview_section(
            "Sizes",
            r#"hero::toggle_button("Small").size(HeroSize::Sm)
hero::toggle_button("Medium").size(HeroSize::Md)
hero::toggle_button("Large").size(HeroSize::Lg)"#,
            r#"<ToggleButton size="sm">Small</ToggleButton>
<ToggleButton size="md">Medium</ToggleButton>
<ToggleButton size="lg">Large</ToggleButton>"#,
            || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(hero::toggle_button("Small").size(HeroSize::Sm))
                    .child(
                        hero::toggle_button("Medium")
                            .size(HeroSize::Md)
                            .selected(true),
                    )
                    .child(hero::toggle_button("Large").size(HeroSize::Lg))
            },
        ))
        .child(preview_section(
            "Icon Only",
            r#"hero::toggle_button(move || if star.get() { "★" } else { "☆" })
    .icon_only(true)
    .selected(move || star.get())"#,
            r#"<ToggleButton isIconOnly aria-label="Favorite"><Star /></ToggleButton>"#,
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(
                        hero::toggle_button("")
                            .icon_only(true)
                            .selected(move || star.get())
                            .on_change(move |ev: &ToggleButtonEvent| {
                                let ToggleButtonEvent::Change { selected } = ev;
                                star.set(*selected);
                            })
                            .child(dynamic(move || {
                                if star.get() {
                                    icon_star_fill(active_theme().accent_soft_foreground, 16.0)
                                        .into_element()
                                } else {
                                    icon_star(active_theme().default_foreground, 16.0).into_element()
                                }
                            })),
                    )
                    .child(
                        hero::toggle_button("I")
                            .icon_only(true)
                            .selected(move || italic.get())
                            .on_change(move |ev: &ToggleButtonEvent| {
                                let ToggleButtonEvent::Change { selected } = ev;
                                italic.set(*selected);
                            }),
                    )
            },
        ))
        .child(preview_section(
            "Disabled",
            r#"hero::toggle_button("Disabled").disabled(true)
hero::toggle_button("Selected").selected(true).disabled(true)"#,
            r#"<ToggleButton isDisabled>Disabled</ToggleButton>
<ToggleButton isSelected isDisabled>Selected</ToggleButton>"#,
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
        ))
        .child(preview_section(
            "Controlled Toggle",
            r#"hero::toggle_button("Bold")
    .selected(move || bold.get())
    .on_change(move |ToggleButtonEvent::Change { selected }| bold.set(*selected))"#,
            r#"<ToggleButton isSelected={bold} onChange={setBold}>Bold</ToggleButton>"#,
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(
                        hero::toggle_button("Bold")
                            .selected(move || bold.get())
                            .on_change(move |ev: &ToggleButtonEvent| {
                                let ToggleButtonEvent::Change { selected } = ev;
                                bold.set(*selected);
                            }),
                    )
                    .child(
                        hero::button("Flip")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_press(move || bold.update(|b| *b = !*b)),
                    )
                    .child(
                        text(move || if bold.get() { "Selected" } else { "Unselected" })
                            .text_size(px(13.0))
                            .text_color(move || active_theme().muted),
                    )
            },
        ))
}

pub fn toggle_button_group() -> impl IntoElement {
    let align = signal(0_usize);
    let multi = signal(0b01_u8);
    let vert = signal(0_usize);
    let tbg_vertical = signal(false);
    let tbg_detached = signal(false);
    let tbg_size = signal(HeroSize::Md);
    let size_name = |s: HeroSize| match s {
        HeroSize::Sm => ("HeroSize::Sm", "sm"),
        HeroSize::Md => ("HeroSize::Md", "md"),
        HeroSize::Lg => ("HeroSize::Lg", "lg"),
    };
    view()
        .flex_col()
        .gap_6()
        .child(preview_section_with_controls(
            "Segmented Selection",
            move || {
                let (rs, _) = size_name(tbg_size.get());
                format!(
                    "hero::toggle_button_group()\n    .vertical({})\n    .detached({})\n    .child(hero::toggle_button(\"Left\").size({rs}).selected(move || align.get() == 0))\n    .child(hero::toggle_button(\"Center\").size({rs}).selected(move || align.get() == 1))\n    .child(hero::toggle_button(\"Right\").size({rs}).selected(move || align.get() == 2))",
                    tbg_vertical.get(),
                    tbg_detached.get()
                )
            },
            move || {
                let (_, ts) = size_name(tbg_size.get());
                let ori = if tbg_vertical.get() {
                    "vertical"
                } else {
                    "horizontal"
                };
                format!(
                    "<ToggleButtonGroup size=\"{ts}\" orientation=\"{ori}\" isDetached={{{}}}>\n  <ToggleButton id=\"left\">Left</ToggleButton>\n  <ToggleButton id=\"center\">Center</ToggleButton>\n  <ToggleButton id=\"right\">Right</ToggleButton>\n</ToggleButtonGroup>",
                    tbg_detached.get()
                )
            },
            move || tbg_vertical.get() || tbg_detached.get() || tbg_size.get() != HeroSize::Md,
            move || {
                tbg_vertical.set(false);
                tbg_detached.set(false);
                tbg_size.set(HeroSize::Md);
            },
            move || {
                hero::toggle_button_group()
                    .vertical(move || tbg_vertical.get())
                    .detached(move || tbg_detached.get())
                    .child(
                        hero::toggle_button("Left")
                            .size(move || tbg_size.get())
                            .selected(move || align.get() == 0)
                            .on_change(move |_: &ToggleButtonEvent| align.set(0)),
                    )
                    .child(
                        hero::toggle_button("Center")
                            .size(move || tbg_size.get())
                            .selected(move || align.get() == 1)
                            .on_change(move |_: &ToggleButtonEvent| align.set(1)),
                    )
                    .child(
                        hero::toggle_button("Right")
                            .size(move || tbg_size.get())
                            .selected(move || align.get() == 2)
                            .on_change(move |_: &ToggleButtonEvent| align.set(2)),
                    )
            },
            move || {
                view()
                    .flex_col()
                    .gap_4()
                    .child(control_segmented(
                        "size",
                        tbg_size,
                        &[
                            ("sm", HeroSize::Sm),
                            ("md", HeroSize::Md),
                            ("lg", HeroSize::Lg),
                        ],
                    ))
                    .child(control_switch("vertical", tbg_vertical))
                    .child(control_switch("isDetached", tbg_detached))
            },
        ))
        .child(preview_section(
            "Sizes",
            r#"hero::toggle_button_group().child(hero::toggle_button("Day").size(HeroSize::Sm))..."#,
            r#"<ToggleButtonGroup size="sm">...</ToggleButtonGroup>
<ToggleButtonGroup size="lg">...</ToggleButtonGroup>"#,
            || {
                view()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .child(
                        hero::toggle_button_group()
                            .child(hero::toggle_button("Day").size(HeroSize::Sm).selected(true))
                            .child(hero::toggle_button("Week").size(HeroSize::Sm))
                            .child(hero::toggle_button("Month").size(HeroSize::Sm)),
                    )
                    .child(
                        hero::toggle_button_group()
                            .child(hero::toggle_button("Day").size(HeroSize::Lg).selected(true))
                            .child(hero::toggle_button("Week").size(HeroSize::Lg))
                            .child(hero::toggle_button("Month").size(HeroSize::Lg)),
                    )
            },
        ))
        .child(preview_section(
            "Orientation",
            r#"hero::toggle_button_group().vertical(true).child(...)"#,
            r#"<ToggleButtonGroup orientation="vertical">
  <ToggleButton id="list">List</ToggleButton>
  <ToggleButton id="grid">Grid</ToggleButton>
  <ToggleButton id="board">Board</ToggleButton>
</ToggleButtonGroup>"#,
            move || {
                hero::toggle_button_group()
                    .vertical(true)
                    .child(
                        hero::toggle_button("List")
                            .selected(move || vert.get() == 0)
                            .on_change(move |_: &ToggleButtonEvent| vert.set(0)),
                    )
                    .child(
                        hero::toggle_button("Grid")
                            .selected(move || vert.get() == 1)
                            .on_change(move |_: &ToggleButtonEvent| vert.set(1)),
                    )
                    .child(
                        hero::toggle_button("Board")
                            .selected(move || vert.get() == 2)
                            .on_change(move |_: &ToggleButtonEvent| vert.set(2)),
                    )
            },
        ))
        .child(preview_section(
            "Selection Mode",
            r#"// Detached multiple-selection group (bitmask state)
hero::toggle_button_group().detached(true).child(...)"#,
            r#"<ToggleButtonGroup selectionMode="multiple" defaultSelectedKeys={["bold"]}>
  <ToggleButton id="bold">B</ToggleButton>
  <ToggleButton id="italic">I</ToggleButton>
  <ToggleButton id="underline">U</ToggleButton>
</ToggleButtonGroup>"#,
            move || {
                hero::toggle_button_group()
                    .detached(true)
                    .child(
                        hero::toggle_button("Bold")
                            .selected(move || multi.get() & 1 != 0)
                            .on_change(move |_: &ToggleButtonEvent| multi.update(|m| *m ^= 1)),
                    )
                    .child(
                        hero::toggle_button("Italic")
                            .selected(move || multi.get() & 2 != 0)
                            .on_change(move |_: &ToggleButtonEvent| multi.update(|m| *m ^= 2)),
                    )
                    .child(
                        hero::toggle_button("Underline")
                            .selected(move || multi.get() & 4 != 0)
                            .on_change(move |_: &ToggleButtonEvent| multi.update(|m| *m ^= 4)),
                    )
            },
        ))
        .child(preview_section(
            "Disabled",
            r#"hero::toggle_button_group()
    .child(hero::toggle_button("Read").selected(true).disabled(true))
    .child(hero::toggle_button("Write").disabled(true))"#,
            r#"<ToggleButtonGroup isDisabled>
  <ToggleButton id="read">Read</ToggleButton>
  <ToggleButton id="write">Write</ToggleButton>
</ToggleButtonGroup>"#,
            || {
                hero::toggle_button_group()
                    .child(hero::toggle_button("Read").selected(true).disabled(true))
                    .child(hero::toggle_button("Write").disabled(true))
            },
        ))
}
