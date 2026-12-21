//! Inline official MDX `<ComponentPreview name="..." />` slots for
//! Batch 2 (Forms: 16 groups) and Batch 3 (Overlays: 6 remaining groups).
//! Zero duplicate headings — each box renders directly beneath its exact official MDX heading.

use hero::{
    BackdropVariant, ButtonSize, ButtonVariant, DrawerPlacement, HeroColor, InputEvent,
    SearchFieldEvent, ToggleChangeEvent, TooltipPlacement, ValueNumberEvent, ValueStringEvent,
    active_theme,
};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::{
    control_segmented, control_switch, icon_check, icon_copy, icon_magnifier, icon_xmark,
    preview_section, preview_section_with_controls,
};
use crate::i18n::tr;

fn pct_full() -> Length {
    Length::Definite(DefiniteLength::Fraction(Percentage(1.0)))
}
pub fn demo_slot_b2_b3(slug: &str, demo: &str) -> Option<AnyElement> {
    match slug {
        // Batch 2: Forms (16)
        "checkbox" => checkbox_slot(demo),
        "checkbox-group" => checkbox_group_slot(demo),
        "description" => description_slot(demo),
        "error-message" => error_message_slot(demo),
        "field-error" => field_error_slot(demo),
        "fieldset" => fieldset_slot(demo),
        "form" => form_slot(demo),
        "input" => input_slot(demo),
        "input-group" => input_group_slot(demo),
        "input-otp" => input_otp_slot(demo),
        "label" => label_slot(demo),
        "number-field" => number_field_slot(demo),
        "radio-group" => radio_group_slot(demo),
        "search-field" => search_field_slot(demo),
        "textarea" => textarea_slot(demo),
        "textfield" => textfield_slot(demo),
        // Batch 3: Overlays (6 remaining; toast is in b1)
        "alert-dialog" => alert_dialog_slot(demo),
        "drawer" => drawer_slot(demo),
        "modal" => modal_slot(demo),
        "popover" => popover_slot(demo),
        "sheet" => sheet_slot(demo),
        "tooltip" => tooltip_slot(demo),
        _ => None,
    }
}

#[allow(clippy::too_many_arguments)]
fn checkbox_demo_preview(
    label: &'static str,
    label_cn: &'static str,
    initial: bool,
    description: Option<(&'static str, &'static str)>,
    indeterminate: bool,
    invalid: bool,
    variant: hero::CheckboxVariant,
    full_rounded: bool,
    show_status: bool,
) -> AnyElement {
    let checked = signal(initial);
    let mixed = signal(indeterminate);
    preview_section(
        "",
        r#"hero::checkbox("Option")
    .checked(move || checked.get())
    .on_change(move |ev| { ... })"#,
        r#"<Checkbox isSelected={selected} onChange={setSelected}>Option</Checkbox>"#,
        move || {
            let checkbox = hero::checkbox(move || tr(label, label_cn))
                .checked(move || checked.get())
                .indeterminate(move || mixed.get())
                .invalid(invalid)
                .variant(variant)
                .full_rounded(full_rounded)
                .on_change(move |ev: &ToggleChangeEvent| {
                    let ToggleChangeEvent::Change { checked: value } = ev;
                    checked.set(*value);
                    mixed.set(false);
                });
            let content = if let Some((help, help_cn)) = description {
                view().flex_col().gap_2().child(checkbox).child(
                    text(move || tr(help, help_cn))
                        .text_size(px(12.0))
                        .text_color(move || active_theme().muted),
                )
            } else {
                view().child(checkbox)
            };
            if show_status {
                content.child(
                    text(move || format!("{}: {}", tr("Selected", "选中"), checked.get()))
                        .text_size(px(12.0))
                        .text_color(move || active_theme().muted),
                )
            } else {
                content
            }
        },
    )
    .into_element()
}

fn checkbox_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "checkbox-basic" => Some(checkbox_demo_preview(
            "Accept terms and conditions", "同意服务条款与隐私政策", false, None, false, false,
            hero::CheckboxVariant::Primary, false, false,
        )),
        "checkbox-disabled" => Some(preview_section(
            "",
            r#"hero::checkbox("Unchecked").disabled(true)
hero::checkbox("Checked").checked(true).disabled(true)"#,
            r#"<Checkbox isDisabled>Unchecked</Checkbox>
<Checkbox isSelected isDisabled>Checked</Checkbox>"#,
            || view().flex_col().gap_3()
                .child(hero::checkbox("Unchecked").disabled(true))
                .child(hero::checkbox("Checked").checked(true).disabled(true)),
        ).into_element()),
        "checkbox-external-label" => Some(preview_section(
            "",
            r#"hero::checkbox().label(\"\").aria_label(\"Send me marketing emails\")"#,
            r#"<Checkbox id=\"label-marketing\" /> <Label htmlFor=\"label-marketing\">Send me marketing emails</Label>"#,
            || view().flex_row().items_center().gap_3()
                .child(hero::checkbox(move || tr("", "")).accessibility_label(move || tr("Send me marketing emails", "发送营销邮件")))
                .child(text(move || tr("Send me marketing emails", "发送营销邮件"))),
        ).into_element()),
        "checkbox-with-description" => Some(checkbox_demo_preview(
            "Marketing emails", "产品更新邮件", true,
            Some(("Receive product news and updates.", "接收版本发布与功能动态通知。")), false, false,
            hero::CheckboxVariant::Primary, false, false,
        )),
        "checkbox-default-selected" => Some(checkbox_demo_preview(
            "Enable email notifications", "启用邮件通知", true, None, false, false,
            hero::CheckboxVariant::Primary, false, false,
        )),
        "checkbox-controlled" => {
            let checked = signal(true);
            Some(preview_section(
                "",
                r#"hero::checkbox("Email notifications")
    .checked(move || checked.get())
    .on_change(move |ev| { ... })"#,
                r#"<Checkbox isSelected={isSelected} onChange={setIsSelected}>Email notifications</Checkbox>
<p>Status: {isSelected ? "Enabled" : "Disabled"}</p>"#,
                move || {
                    view().flex_col().gap_3()
                        .child(hero::checkbox(move || tr("Email notifications", "邮件通知"))
                            .checked(move || checked.get())
                            .on_change(move |ev: &ToggleChangeEvent| {
                                let ToggleChangeEvent::Change { checked: next } = ev;
                                checked.set(*next);
                            }))
                        .child(text(move || {
                            let status = if checked.get() { "Enabled" } else { "Disabled" };
                            let status_cn = if checked.get() { "已勾选" } else { "未勾选" };
                            format!("{}: {}", tr("Status", "状态"), tr(status, status_cn))
                        }).text_size(px(14.0)).text_color(move || active_theme().muted))
                },
            ).into_element())
        },
        "checkbox-indeterminate" => Some(checkbox_demo_preview(
            "Select all", "全选", false,
            Some(("Shows indeterminate state (dash icon)", "显示半选状态（短横线图标）")), true, false,
            hero::CheckboxVariant::Primary, false, true,
        )),
        "checkbox-form" => Some(preview_section(
            "",
            r#"<form><Checkbox name=\"newsletter\" defaultSelected>Subscribe to newsletter</Checkbox><Button type=\"submit\">Submit</Button></form>"#,
            r#"<form>...<Button type=\"submit\">Submit</Button></form>"#,
            || view().flex_col().gap_3()
                .child(hero::checkbox(move || tr("Enable notifications", "启用通知")).label(move || tr("Enable notifications", "启用通知")))
                .child(hero::checkbox(move || tr("Subscribe to newsletter", "订阅更新邮件")).checked(true))
                .child(hero::button(move || tr("Submit", "提交")).size(ButtonSize::Sm)),
        ).into_element()),
        "checkbox-render-props" => {
            let checked = signal(false);
            Some(preview_section(
                "",
                r#"hero::checkbox()
    .checked(move || checked.get())
    .label(move || if checked.get() { "Terms accepted" } else { "Accept terms" })
    .description(move || if checked.get() { "Thank you for accepting" } else { "Please read and accept the terms" })"#,
                r#"<Checkbox>{({isSelected}) => ...}</Checkbox>"#,
                move || hero::checkbox(move || {
                    if checked.get() { tr("Terms accepted", "已接受条款") } else { tr("Accept terms", "接受条款") }
                })
                .description(move || {
                    if checked.get() { tr("Thank you for accepting", "感谢你接受条款") }
                    else { tr("Please read and accept the terms", "请阅读并接受条款") }
                })
                .checked(move || checked.get())
                .on_change(move |ev: &ToggleChangeEvent| {
                    let ToggleChangeEvent::Change { checked: next } = ev;
                    checked.set(*next);
                }),
            ).into_element())
        }
        "checkbox-render-function" => Some(checkbox_demo_preview(
            "Accept terms and conditions", "接受服务条款与隐私政策", false, None, false, false,
            hero::CheckboxVariant::Primary, false, false,
        )),
        "checkbox-custom-indicator" => {
            let heart = signal(true);
            let plus = signal(true);
            Some(preview_section(
                "",
                r#"hero::checkbox("Heart").checked(move || heart.get()).child(...)
hero::checkbox("Plus").checked(move || plus.get()).child(...)
hero::checkbox("Indeterminate").indeterminate(true).child(...)"#,
                r#"<Checkbox defaultSelected name="heart">...</Checkbox>
<Checkbox defaultSelected name="plus">...</Checkbox>
<Checkbox isIndeterminate name="indeterminate">...</Checkbox>"#,
                move || view().flex_row().gap_4()
                    .child(hero::checkbox(move || tr("Heart", "心形"))
                        .checked(move || heart.get())
                        .on_change(move |ev: &ToggleChangeEvent| {
                            let ToggleChangeEvent::Change { checked } = ev;
                            heart.set(*checked);
                        })
                        .child(hero::gravity_icon(hero::GravityIcon::HeartFill, active_theme().accent_foreground, 11.0)))
                    .child(hero::checkbox(move || tr("Plus", "加号"))
                        .checked(move || plus.get())
                        .on_change(move |ev: &ToggleChangeEvent| {
                            let ToggleChangeEvent::Change { checked } = ev;
                            plus.set(*checked);
                        })
                        .child(hero::gravity_icon(hero::GravityIcon::Plus, active_theme().accent_foreground, 11.0)))
                    .child(hero::checkbox(move || tr("Partially selected", "部分选中"))
                        .indeterminate(true)
                        .child(hero::gravity_icon(hero::GravityIcon::Minus, active_theme().accent_foreground, 11.0))),
            ).into_element())
        }
        "checkbox-custom-styles" => {
            let selected = signal(false);
            Some(preview_section(
                "",
                r#"hero::checkbox(\"Custom styled checkbox\").checked(move || selected.get())"#,
                r#"<Checkbox className=\"bg-success-soft\">Custom styled checkbox</Checkbox>"#,
                move || view().p_3().rounded(px(12.0)).border(px(1.0))
                    .border_color(move || if selected.get() { active_theme().accent } else { active_theme().border })
                    .bg(move || active_theme().surface)
                    .child(hero::checkbox(move || tr("Custom styled checkbox", "自定义样式复选框"))
                        .checked(move || selected.get())
                        .on_change(move |ev: &ToggleChangeEvent| {
                            let ToggleChangeEvent::Change { checked } = ev;
                            selected.set(*checked);
                        })),
            ).into_element())
        }
        "checkbox-full-rounded" => Some(checkbox_demo_preview(
            "Round option", "圆角选项", false, None, false, false,
            hero::CheckboxVariant::Primary, true, false,
        )),
        "checkbox-variants" => {
            let primary = signal(false);
            let secondary = signal(false);
            Some(preview_section(
                "",
                r#"hero::checkbox(\"Primary\").variant(CheckboxVariant::Primary)
hero::checkbox(\"Secondary\").variant(CheckboxVariant::Secondary)"#,
                r#"<Checkbox variant=\"primary\">Primary checkbox</Checkbox>
<Checkbox variant=\"secondary\">Secondary checkbox</Checkbox>"#,
                move || view().flex_col().gap_4()
                    .child(view().flex_col().gap_2()
                        .child(text(move || tr("Primary variant", "主样式")).text_size(px(14.0)).text_color(move || active_theme().muted))
                        .child(hero::checkbox(move || tr("Primary checkbox", "主样式复选框"))
                            .description(move || tr("Standard styling with default background", "采用默认背景的标准样式"))
                            .variant(hero::CheckboxVariant::Primary).checked(move || primary.get())
                            .on_change(move |ev: &ToggleChangeEvent| { let ToggleChangeEvent::Change { checked } = ev; primary.set(*checked); })))
                    .child(view().flex_col().gap_2()
                        .child(text(move || tr("Secondary variant", "次样式")).text_size(px(14.0)).text_color(move || active_theme().muted))
                        .child(hero::checkbox(move || tr("Secondary checkbox", "次样式复选框"))
                            .description(move || tr("Lower emphasis variant for use in surfaces", "适用于 Surface 的低强调样式"))
                            .variant(hero::CheckboxVariant::Secondary).checked(move || secondary.get())
                            .on_change(move |ev: &ToggleChangeEvent| { let ToggleChangeEvent::Change { checked } = ev; secondary.set(*checked); }))),
            ).into_element())
        }
        "checkbox-invalid" => Some(preview_section(
            "",
            r#"hero::checkbox("Accept terms").invalid(true)"#,
            r#"<Checkbox isInvalid>Accept terms</Checkbox>"#,
            || view().flex_col().gap_1()
                .child(hero::checkbox(move || tr("Accept terms", "接受服务条款")).invalid(true))
                .child(hero::field_error(move || tr("Please accept the terms to continue.", "请先同意服务条款。"))),
        ).into_element()),
        _ => None,
    }
}

fn checkbox_group_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "checkbox-group-basic" => {
            let coding = signal(false);
            let design = signal(false);
            let writing = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::checkbox_group().label("Select your interests")
    .child(hero::checkbox("Coding").description("Love building software"))
    .child(hero::checkbox("Design").description("Enjoy creating beautiful interfaces"))
    .child(hero::checkbox("Writing").description("Passionate about content creation"))"#,
                    r#"<CheckboxGroup name="interests">...
</CheckboxGroup>"#,
                    move || {
                        hero::checkbox_group()
                            .label(move || tr("Select your interests", "选择你的兴趣"))
                            .description(move || tr("Choose all that apply", "可多选"))
                            .child(
                                hero::checkbox(move || tr("Coding", "编程"))
                                    .description(move || tr("Love building software", "热爱构建软件"))
                                    .checked(move || coding.get())
                                    .on_change(move |ev: &ToggleChangeEvent| {
                                        let ToggleChangeEvent::Change { checked } = ev;
                                        coding.set(*checked);
                                    }),
                            )
                            .child(
                                hero::checkbox(move || tr("Design", "设计"))
                                    .description(move || {
                                        tr("Enjoy creating beautiful interfaces", "喜欢打造精美界面")
                                    })
                                    .checked(move || design.get())
                                    .on_change(move |ev: &ToggleChangeEvent| {
                                        let ToggleChangeEvent::Change { checked } = ev;
                                        design.set(*checked);
                                    }),
                            )
                            .child(
                                hero::checkbox(move || tr("Writing", "写作"))
                                    .description(move || {
                                        tr("Passionate about content creation", "热衷于内容创作")
                                    })
                                    .checked(move || writing.get())
                                    .on_change(move |ev: &ToggleChangeEvent| {
                                        let ToggleChangeEvent::Change { checked } = ev;
                                        writing.set(*checked);
                                    }),
                            )
                    },
                )
                .into_element(),
            )
        }
        "checkbox-group-disabled" => Some(
            preview_section(
                "",
                r#"hero::checkbox_group().label("Features")
    .child(hero::checkbox("Feature 1").disabled(true))
    .child(hero::checkbox("Feature 2").disabled(true))"#,
                r#"<CheckboxGroup isDisabled name="disabled-features">...</CheckboxGroup>"#,
                || {
                    hero::checkbox_group()
                        .label(move || tr("Disabled features", "禁用功能"))
                        .description(move || {
                            tr(
                                "Feature selection is temporarily disabled",
                                "功能选择暂时禁用",
                            )
                        })
                        .child(
                            hero::checkbox(move || tr("Feature 1", "功能 1"))
                                .description(move || tr("This feature is coming soon", "此功能即将推出"))
                                .disabled(true),
                        )
                        .child(
                            hero::checkbox(move || tr("Feature 2", "功能 2"))
                                .description(move || tr("This feature is coming soon", "此功能即将推出"))
                                .disabled(true),
                        )
                },
            )
            .into_element(),
        ),
        "checkbox-group-on-surface" => {
            let coding = signal(false);
            let design = signal(false);
            let writing = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::surface().child(hero::checkbox_group().label("Select your interests"))"#,
                    r#"<Surface className="w-full rounded-3xl p-6">
  <CheckboxGroup variant="secondary">...</CheckboxGroup>
</Surface>"#,
                    move || {
                        hero::surface()
                            .w(pct_full())
                            .rounded(px(24.0))
                            .p_6()
                            .child(
                                hero::checkbox_group()
                                    .label(move || tr("Select your interests", "选择你的兴趣"))
                                    .description(move || tr("Choose all that apply", "可多选"))
                                    .child(
                                        hero::checkbox(move || tr("Coding", "编程"))
                                            .description(move || tr("Love building software", "热爱构建软件"))
                                            .checked(move || coding.get())
                                            .on_change(move |ev: &ToggleChangeEvent| {
                                                let ToggleChangeEvent::Change { checked } = ev;
                                                coding.set(*checked);
                                            }),
                                    )
                                    .child(
                                        hero::checkbox(move || tr("Design", "设计"))
                                            .description(move || tr("Enjoy creating beautiful interfaces", "喜欢打造精美界面"))
                                            .checked(move || design.get())
                                            .on_change(move |ev: &ToggleChangeEvent| {
                                                let ToggleChangeEvent::Change { checked } = ev;
                                                design.set(*checked);
                                            }),
                                    )
                                    .child(
                                        hero::checkbox(move || tr("Writing", "写作"))
                                            .description(move || tr("Passionate about content creation", "热衷于内容创作"))
                                            .checked(move || writing.get())
                                            .on_change(move |ev: &ToggleChangeEvent| {
                                                let ToggleChangeEvent::Change { checked } = ev;
                                                writing.set(*checked);
                                            }),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "checkbox-group-controlled" => {
            let coding = signal(true);
            let design = signal(true);
            let writing = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::checkbox_group().label("Your skills")
    .checked(["coding", "design"])
    .on_change(...)"#,
                    r#"<CheckboxGroup value={selected} onChange={setSelected}>...</CheckboxGroup>"#,
                    move || {
                        let selected = move || {
                            let mut values = Vec::new();
                            if coding.get() { values.push("coding"); }
                            if design.get() { values.push("design"); }
                            if writing.get() { values.push("writing"); }
                            if values.is_empty() { "None".to_string() } else { values.join(", ") }
                        };
                        view()
                            .flex_col()
                            .gap_3()
                            .child(
                                hero::checkbox_group()
                                    .label(move || tr("Your skills", "你的技能"))
                                    .child(hero::checkbox(move || tr("Coding", "编程")).checked(move || coding.get()).on_change(move |ev: &ToggleChangeEvent| { let ToggleChangeEvent::Change { checked } = ev; coding.set(*checked); }))
                                    .child(hero::checkbox(move || tr("Design", "设计")).checked(move || design.get()).on_change(move |ev: &ToggleChangeEvent| { let ToggleChangeEvent::Change { checked } = ev; design.set(*checked); }))
                                    .child(hero::checkbox(move || tr("Writing", "写作")).checked(move || writing.get()).on_change(move |ev: &ToggleChangeEvent| { let ToggleChangeEvent::Change { checked } = ev; writing.set(*checked); })),
                            )
                            .child(text(move || format!("{}: {}", tr("Selected", "已选择"), selected())).text_size(px(13.0)).text_color(move || active_theme().muted))
                    },
                )
                .into_element(),
            )
        }
        "checkbox-group-indeterminate" => {
            let coding = signal(true);
            let design = signal(false);
            let writing = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::checkbox("Select all")
    .indeterminate(true)
    .child(hero::checkbox_group())"#,
                    r#"<Checkbox isIndeterminate={selected.length > 0 && selected.length < allOptions.length}>Select all</Checkbox>"#,
                    move || {
                        let any = move || coding.get() || design.get() || writing.get();
                        let all = move || coding.get() && design.get() && writing.get();
                        view()
                            .flex_col()
                            .gap_2()
                            .child(
                                hero::checkbox(move || tr("Select all", "全选"))
                                    .checked(all)
                                    .indeterminate(move || any() && !all())
                                    .on_change(move |ev: &ToggleChangeEvent| {
                                        let ToggleChangeEvent::Change { checked } = ev;
                                        coding.set(*checked);
                                        design.set(*checked);
                                        writing.set(*checked);
                                    }),
                            )
                            .child(
                                view()
                                    .pl_6()
                                    .child(
                                        hero::checkbox_group()
                                            .child(hero::checkbox(move || tr("Coding", "编程")).checked(move || coding.get()).on_change(move |ev: &ToggleChangeEvent| { let ToggleChangeEvent::Change { checked } = ev; coding.set(*checked); }))
                                            .child(hero::checkbox(move || tr("Design", "设计")).checked(move || design.get()).on_change(move |ev: &ToggleChangeEvent| { let ToggleChangeEvent::Change { checked } = ev; design.set(*checked); }))
                                            .child(hero::checkbox(move || tr("Writing", "写作")).checked(move || writing.get()).on_change(move |ev: &ToggleChangeEvent| { let ToggleChangeEvent::Change { checked } = ev; writing.set(*checked); })),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "checkbox-group-validation" => {
            let email = signal(false);
            let sms = signal(false);
            let push = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::checkbox_group().label("Preferences").required(true)
    .child(hero::field_error("Please select at least one notification method."))"#,
                    r#"<CheckboxGroup isRequired name="preferences">...
  <FieldError>Please select at least one notification method.</FieldError>
</CheckboxGroup>"#,
                    move || {
                        let invalid = move || !email.get() && !sms.get() && !push.get();
                        view()
                            .flex_col()
                            .gap_2()
                            .child(
                                hero::checkbox_group()
                                    .label(move || tr("Preferences", "偏好设置"))
                                    .child(hero::checkbox(move || tr("Email notifications", "邮件通知")).checked(move || email.get()).invalid(invalid).on_change(move |ev: &ToggleChangeEvent| { let ToggleChangeEvent::Change { checked } = ev; email.set(*checked); }))
                                    .child(hero::checkbox(move || tr("SMS notifications", "短信通知")).checked(move || sms.get()).invalid(invalid).on_change(move |ev: &ToggleChangeEvent| { let ToggleChangeEvent::Change { checked } = ev; sms.set(*checked); }))
                                    .child(hero::checkbox(move || tr("Push notifications", "推送通知")).checked(move || push.get()).invalid(invalid).on_change(move |ev: &ToggleChangeEvent| { let ToggleChangeEvent::Change { checked } = ev; push.set(*checked); })),
                            )
                            .child(dynamic(move || invalid().then(|| hero::field_error(move || tr("Please select at least one notification method.", "请至少选择一种通知方式。")).into_element())))
                    },
                )
                .into_element(),
            )
        }
        "checkbox-group-features-and-addons" => {
            let email = signal(false);
            let sms = signal(false);
            let push = signal(false);
            let card = |icon: hero::GravityIcon, label: &'static str, cn: &'static str, desc: &'static str, dcn: &'static str, checked: Signal<bool>| {
                view()
                    .flex_row()
                    .items_start()
                    .gap_3()
                    .w(pct_full())
                    .p_4()
                    .rounded(px(18.0))
                    .bg(move || active_theme().surface)
                    .child(dynamic(move || hero::gravity_icon(icon, active_theme().accent_soft_foreground, 20.0).into_element()))
                    .child(hero::checkbox(move || tr(label, cn)).description(move || tr(desc, dcn)).checked(move || checked.get()).on_change(move |ev: &ToggleChangeEvent| { let ToggleChangeEvent::Change { checked: value } = ev; checked.set(*value); }))
            };
            Some(
                preview_section(
                    "",
                    r#"hero::checkbox_group().child(add_on_card("Email Notifications", "Receive updates via email"))"#,
                    r#"<Checkbox.Content className="... bg-surface px-5 py-4">...
  <Envelope /> Email Notifications
</Checkbox.Content>"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_2()
                            .w(pct_full())
                            .child(hero::checkbox_group().label(move || tr("Notification preferences", "通知偏好")).description(move || tr("Choose how you want to receive updates", "选择接收更新的方式")).child(card(hero::GravityIcon::Envelope, "Email Notifications", "邮件通知", "Receive updates via email", "通过电子邮件接收更新", email)).child(card(hero::GravityIcon::Comment, "SMS Alerts", "短信提醒", "Get instant SMS notifications", "获取即时短信通知", sms)).child(card(hero::GravityIcon::Bell, "Push Notifications", "推送通知", "Browser and mobile push alerts", "浏览器和移动推送提醒", push)))
                    },
                )
                .into_element(),
            )
        }
        "checkbox-group-with-custom-indicator" => {
            let selected = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::checkbox("Email notifications").custom_indicator(icon_xmark)"#,
                    r#"<Checkbox.Indicator>{({isSelected}) => isSelected ? <svg ... /> : null}</Checkbox.Indicator>"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_2()
                            .child(hero::checkbox_group().label(move || tr("Features", "功能")).description(move || tr("Select the features you want", "选择所需功能")).child(view().flex_row().items_center().gap_2().child(hero::checkbox(move || tr("Email notifications", "邮件通知")).description(move || tr("Receive updates via email", "接收电子邮件更新")).checked(move || selected.get()).on_change(move |ev: &ToggleChangeEvent| { let ToggleChangeEvent::Change { checked } = ev; selected.set(*checked); })).child(dynamic(move || selected.get().then(|| icon_xmark(active_theme().danger, 14.0).into_element())))))
                    },
                )
                .into_element(),
            )
        }
        "checkbox-group-render-function" => Some(
            preview_section(
                "",
                r#"hero::checkbox_group().render(|props| view().border(...).child(props))"#,
                r#"<CheckboxGroup render={(props) => <div {...props} data-custom="foo" />}>...</CheckboxGroup>"#,
                || {
                    view()
                        .border(px(1.0))
                        .border_color(move || hero::with_alpha(active_theme().accent, 0.45))
                        .rounded(px(16.0))
                        .p_4()
                        .child(
                            hero::checkbox_group()
                                .label(move || tr("Select your interests", "选择你的兴趣"))
                                .description(move || tr("Choose all that apply", "可多选"))
                                .child(hero::checkbox(move || tr("Coding", "编程")))
                                .child(hero::checkbox(move || tr("Design", "设计")))
                                .child(hero::checkbox(move || tr("Writing", "写作"))),
                        )
                },
            )
            .into_element(),
        ),
        "checkbox-group-custom-styles" => Some(
            preview_section(
                "",
                r#"hero::checkbox_group().slot_style(SlotStyle::new().gap(12.0))"#,
                r#"<CheckboxGroup className="gap-3 **:data-[slot=checkbox]:mt-0">...</CheckboxGroup>"#,
                || {
                    view()
                        .flex_col()
                        .gap_3()
                        .p_4()
                        .rounded(px(18.0))
                        .bg(move || hero::with_alpha(active_theme().success, 0.08))
                        .border(px(1.0))
                        .border_color(move || hero::with_alpha(active_theme().success, 0.3))
                        .child(
                            hero::checkbox_group()
                                .label(move || tr("Notification channels", "通知渠道"))
                                .description(move || tr("Choose how we should reach you for account updates.", "选择接收账户更新的方式。"))
                                .child(hero::checkbox(move || tr("Email", "电子邮件")).checked(true))
                                .child(hero::checkbox(move || tr("SMS", "短信")))
                                .child(hero::checkbox(move || tr("Push", "推送"))),
                        )
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn description_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "description-basic" => Some(
            preview_section(
                "",
                r#"hero::description("Use at least 8 characters including a number.")"#,
                r#"<Description>Use at least 8 characters including a number.</Description>"#,
                || {
                    hero::description(move || {
                        tr(
                            "Use at least 8 characters including a number.",
                            "至少包含 8 个字符且含有一个数字。",
                        )
                    })
                },
            )
            .into_element(),
        ),
        "description-custom-styles" => Some(
            preview_section(
                "",
                r#"hero::description("Custom muted helper note.")"#,
                r#"<Description className="text-xs italic">Custom helper note.</Description>"#,
                || {
                    view()
                        .px_3()
                        .py_2()
                        .rounded(px(10.0))
                        .bg(move || active_theme().surface)
                        .child(hero::description(move || {
                            tr(
                                "Tip: Use strong passwords with 12+ characters.",
                                "提示：建议使用 12 位以上的强密码。",
                            )
                        }))
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn error_message_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "error-message-basic" => Some(
            preview_section(
                "",
                r#"hero::error_message("This field is required.")"#,
                r#"<ErrorMessage>This field is required.</ErrorMessage>"#,
                || hero::error_message(move || tr("This field is required.", "此字段为必填项。")),
            )
            .into_element(),
        ),
        "error-message-custom-styles" => Some(
            preview_section(
                "",
                r#"hero::error_message("Invalid verification code.")"#,
                r#"<ErrorMessage className="font-medium">Invalid code.</ErrorMessage>"#,
                || {
                    view()
                        .px_3()
                        .py_2()
                        .rounded(px(10.0))
                        .bg(move || hero::with_alpha(active_theme().danger, 0.1))
                        .child(hero::error_message(move || {
                            tr("Invalid verification code.", "验证码无效。")
                        }))
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn field_error_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "field-error-basic" => Some(
            preview_section(
                "",
                r#"hero::field_error("Please enter a valid email address.")"#,
                r#"<FieldError>Please enter a valid email address.</FieldError>"#,
                || {
                    hero::field_error(move || {
                        tr(
                            "Please enter a valid email address.",
                            "请输入有效的电子邮箱地址。",
                        )
                    })
                },
            )
            .into_element(),
        ),
        "field-error-custom-styles" => Some(
            preview_section(
                "",
                r#"hero::field_error("Password must be at least 8 characters.")"#,
                r#"<FieldError className="font-medium">Password too short.</FieldError>"#,
                || {
                    view()
                        .px_3()
                        .py_2()
                        .rounded(px(10.0))
                        .border(px(1.0))
                        .border_color(move || hero::with_alpha(active_theme().danger, 0.35))
                        .child(hero::field_error(move || {
                            tr(
                                "Password must be at least 8 characters.",
                                "密码长度至少 8 位。",
                            )
                        }))
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn fieldset_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "fieldset-basic" => Some(
            preview_section(
                "",
                r#"hero::fieldset().legend("Shipping Address")
    .child(hero::input_field().placeholder("Street"))
    .child(hero::input_field().placeholder("City"))"#,
                r#"<Fieldset><Fieldset.Legend>Shipping Address</Fieldset.Legend>...</Fieldset>"#,
                || {
                    view().w(px(340.0)).child(
                        hero::fieldset()
                            .legend(move || tr("Shipping Address", "收货地址"))
                            .description(move || {
                                tr("Where should we send your order?", "请填写订单配送地址。")
                            })
                            .child(
                                hero::input_field()
                                    .placeholder(move || tr("Street address", "街道地址")),
                            )
                            .child(hero::input_field().placeholder(move || tr("City", "城市"))),
                    )
                },
            )
            .into_element(),
        ),
        "fieldset-on-surface" => Some(
            preview_section(
                "",
                r#"hero::surface().child(hero::fieldset().legend("Shipping address")...)"#,
                r#"<Surface><Fieldset>...</Fieldset></Surface>"#,
                || {
                    view()
                        .w(px(340.0))
                        .p_4()
                        .rounded(px(14.0))
                        .bg(move || active_theme().surface)
                        .border(px(1.0))
                        .border_color(move || active_theme().border)
                        .child(
                            hero::fieldset()
                                .legend(move || tr("Shipping address", "收货地址"))
                                .child(hero::input_field().placeholder(move || tr("Street", "街道地址")))
                                .child(hero::input_field().placeholder(move || tr("Postal code", "邮政编码"))),
                        )
                },
            )
            .into_element(),
        ),
        "fieldset-custom-styles" => Some(
            preview_section(
                "",
                r#"hero::SlotStyle::new().bg(...).border(...).radius(16.0).apply(...)"#,
                r#"<Fieldset className="rounded-2xl border-accent/40 bg-accent-soft/40 p-4">...</Fieldset>"#,
                || {
                    hero::SlotStyle::new()
                        .bg(hero::with_alpha(active_theme().accent, 0.08))
                        .border(hero::with_alpha(active_theme().accent, 0.4), 1.0)
                        .radius(16.0)
                        .apply(
                            view().w(px(340.0)).p_4().child(
                                hero::fieldset()
                                    .legend(move || tr("Billing details", "账单信息"))
                                    .child(hero::input_field().placeholder(move || tr("Company", "公司名称")))
                                    .child(hero::input_field().placeholder(move || tr("Tax ID", "税号"))),
                            ),
                        )
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn form_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "form-basic" => {
            let email = signal(String::new());
            let err = signal(String::new());
            let saved = signal(0_u32);
            Some(
                preview_section(
                    "",
                    r#"hero::form().on_submit(...)
    .child(hero::text_field()...)
    .child(hero::button("Submit").variant(ButtonVariant::Primary))"#,
                    r#"<Form onSubmit={handleSubmit}>
  <TextField name="email" isRequired><Label>Email</Label><Input /></TextField>
  <Button type="submit">Submit</Button>
</Form>"#,
                    move || {
                        view().w(px(340.0)).child(
                            hero::form()
                                .child(
                                    hero::text_field()
                                        .child(
                                            hero::label(move || tr("Email", "邮箱")).required(true),
                                        )
                                        .child(
                                            hero::input_field()
                                                .placeholder("you@example.com")
                                                .value(move || email.get())
                                                .on_change(move |ev: &InputEvent| {
                                                    if let InputEvent::Change { value } = ev {
                                                        email.set(value.to_string());
                                                    }
                                                }),
                                        ),
                                )
                                .child(dynamic(move || {
                                    let e = err.get();
                                    (!e.is_empty()).then(|| hero::field_error(e).into_element())
                                }))
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .gap_3()
                                        .child(
                                            hero::button(move || tr("Submit", "提交"))
                                                .variant(ButtonVariant::Primary)
                                                .size(ButtonSize::Sm)
                                                .on_press(move || {
                                                    if !email.get().contains('@') {
                                                        err.set(
                                                            tr(
                                                                "Enter a valid email.",
                                                                "请输入有效的邮箱地址。",
                                                            )
                                                            .to_string(),
                                                        );
                                                    } else {
                                                        err.set(String::new());
                                                        saved.update(|n| *n += 1);
                                                    }
                                                }),
                                        )
                                        .child(
                                            text(move || {
                                                format!(
                                                    "{}: {}",
                                                    tr("Saved", "已提交"),
                                                    saved.get()
                                                )
                                            })
                                            .text_size(px(12.0))
                                            .text_color(move || active_theme().muted),
                                        ),
                                ),
                        )
                    },
                )
                .into_element(),
            )
        }
        "form-render-function" => {
            let name = signal(String::new());
            let saved = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::form().child(hero::input_field()...).child(hero::button("Save"))"#,
                    r#"<Form>{({ validationErrors }) => ...}</Form>"#,
                    move || {
                        view()
                            .w(px(340.0))
                            .flex_col()
                            .gap_3()
                            .child(hero::label(move || tr("Display name", "显示名称")))
                            .child(
                                hero::input_field()
                                    .placeholder(move || tr("Your name", "你的名字"))
                                    .value(move || name.get())
                                    .on_change(move |ev: &InputEvent| {
                                        if let InputEvent::Change { value } = ev {
                                            name.set(value.to_string());
                                            saved.set(false);
                                        }
                                    }),
                            )
                            .child(
                                hero::button(move || tr("Save profile", "保存资料"))
                                    .variant(ButtonVariant::Primary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || saved.set(true)),
                            )
                            .child(
                                text(move || {
                                    if saved.get() {
                                        format!("{}: {}", tr("Saved", "已保存"), name.get())
                                    } else {
                                        tr("Fill and click Save", "输入后点击保存").to_string()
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
        "form-custom-styles" => {
            let email = signal(String::new());
            let sent = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::SlotStyle::new().bg(...).border(...).radius(16.0).apply(view().child(hero::form()...))"#,
                    r#"<Form className="rounded-2xl border border-border bg-surface p-4">...</Form>"#,
                    move || {
                        hero::SlotStyle::new()
                            .bg(active_theme().surface)
                            .border(active_theme().border, 1.0)
                            .radius(16.0)
                            .apply(
                                view().w(px(340.0)).p_4().flex_col().gap_3()
                                    .child(hero::label(move || tr("Newsletter email", "订阅邮箱")))
                                    .child(
                                        hero::input_field()
                                            .placeholder("hello@example.com")
                                            .value(move || email.get())
                                            .on_change(move |ev: &InputEvent| {
                                                if let InputEvent::Change { value } = ev {
                                                    email.set(value.to_string());
                                                    sent.set(false);
                                                }
                                            }),
                                    )
                                    .child(
                                        view().flex_row().items_center().gap_3()
                                            .child(hero::button(move || tr("Subscribe", "订阅")).size(ButtonSize::Sm).on_press(move || sent.set(true)))
                                            .child(text(move || if sent.get() { tr("Subscribed!", "已订阅！") } else { "" }).text_size(px(12.0)).text_color(move || active_theme().success_soft_foreground)),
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

fn input_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "input-basic" => {
            let val = signal(String::new());
            let dis = signal(false);
            let inv = signal(false);
            Some(
                preview_section_with_controls(
                    "",
                    move || {
                        format!(
                            "hero::input_field()\n    .placeholder(\"you@example.com\")\n    .disabled({})\n    .invalid({})",
                            dis.get(),
                            inv.get()
                        )
                    },
                    move || {
                        format!(
                            "<Input placeholder=\"you@example.com\" isDisabled={{{}}} isInvalid={{{}}} />",
                            dis.get(),
                            inv.get()
                        )
                    },
                    move || dis.get() || inv.get(),
                    move || {
                        dis.set(false);
                        inv.set(false);
                    },
                    move || {
                        view().w(px(300.0)).child(
                            hero::input_field()
                                .placeholder("you@example.com")
                                .value(move || val.get())
                                .disabled(move || dis.get())
                                .invalid(move || inv.get())
                                .on_change(move |ev: &InputEvent| {
                                    if let InputEvent::Change { value } = ev {
                                        val.set(value.to_string());
                                    }
                                }),
                        )
                    },
                    move || {
                        view()
                            .flex_col()
                            .gap_4()
                            .child(control_switch("isDisabled", dis))
                            .child(control_switch("isInvalid", inv))
                    },
                )
                .into_element(),
            )
        }
        "input-full-width" => Some(
            preview_section(
                "",
                r#"hero::input_field().placeholder("Full width input")"#,
                r#"<Input fullWidth placeholder="Full width input" />"#,
                || {
                    view()
                        .w(Length::Definite(DefiniteLength::Fraction(Percentage(1.0))))
                        .child(
                            hero::input_field()
                                .placeholder(move || tr("Full width input", "全宽输入框")),
                        )
                },
            )
            .into_element(),
        ),
        "input-variants" => Some(
            preview_section(
                "",
                r#"hero::input_field().variant(InputVariant::Primary).placeholder("Primary input")
hero::input_field().variant(InputVariant::Secondary).placeholder("Secondary input")"#,
                r#"<Input fullWidth variant="primary" placeholder="Primary input" />
<Input fullWidth variant="secondary" placeholder="Secondary input" />"#,
                || view().flex_col().gap_2().w(px(240.0))
                    .child(hero::input_field().full_width(true).variant(hero::InputVariant::Primary).placeholder(move || tr("Primary input", "主输入框")))
                    .child(hero::input_field().full_width(true).variant(hero::InputVariant::Secondary).placeholder(move || tr("Secondary input", "次输入框"))),
            ).into_element(),
        ),
        "input-on-surface" => Some(
            preview_section(
                "",
                r#"hero::surface().child(hero::input_field().variant(InputVariant::Secondary).placeholder("Your name"))"#,
                r#"<Surface><Input className="w-full" variant="secondary" placeholder="Your name" /></Surface>"#,
                || view().w(px(280.0)).h(px(180.0)).p_4().items_center().justify_center()
                    .rounded(px(24.0)).bg(move || active_theme().surface)
                    .child(hero::input_field().full_width(true).variant(hero::InputVariant::Secondary).placeholder(move || tr("Your name", "你的姓名"))),
            ).into_element(),
        ),
        "input-types" => Some(
            preview_section(
                "",
                r#"hero::label("Email")
hero::input_field().placeholder("jane@example.com")
hero::label("Age")
hero::input_field().placeholder("30")
hero::label("Password")
hero::input_field().masked(true)"#,
                r#"<Label>Email</Label><Input type="email" />
<Label>Age</Label><Input type="number" />
<Label>Password</Label><Input type="password" />"#,
                || view().flex_col().gap_1().w(px(320.0))
                    .child(hero::label(move || tr("Email", "邮箱")))
                    .child(hero::input_field().placeholder("jane@example.com"))
                    .child(hero::label(move || tr("Age", "年龄")))
                    .child(hero::input_field().placeholder("30"))
                    .child(hero::label(move || tr("Password", "密码")))
                    .child(hero::input_field().masked(true).placeholder("••••••••")),
            ).into_element(),
        ),
        "input-controlled" => {
            let val = signal("example.dev".to_string());
            Some(preview_section(
                "",
                r#"let value = signal("example.dev");
hero::input_field().value(move || value.get()).on_change(move |ev| { ... })"#,
                r#"<Input value={value} onChange={setValue} />
<span>https://{value || "your-domain"}</span>"#,
                move || view().flex_col().gap_2().w(px(320.0))
                    .child(hero::input_field().placeholder("domain").value(move || val.get()).on_change(move |ev: &InputEvent| {
                        if let InputEvent::Change { value } = ev { val.set(value.to_string()); }
                    }))
                    .child(text(move || format!("https://{}", if val.get().is_empty() { "your-domain".to_string() } else { val.get() })).text_size(px(14.0)).text_color(move || active_theme().muted)),
            ).into_element())
        }
        "input-custom-styles" => Some(
            preview_section(
                "",
                r#"hero::input_field().placeholder("Search projects...").variant(InputVariant::Secondary)"#,
                r#"<Input className="rounded-xl border border-border/80 bg-default" placeholder="Search projects..." />"#,
                || view().w(px(256.0)).child(hero::input_field().variant(hero::InputVariant::Secondary).placeholder(move || tr("Search projects...", "搜索项目..."))),
            ).into_element(),
        ),
        _ => None,
    }
}

fn input_group_copy_suffix(with_icon: bool) -> AnyElement {
    let copied = signal(false);
    let url = "https://github.com/lxhtt/heroui-nsh";
    preview_section(
        "",
        r#"hero::input_group().placeholder("https://github.com/lxhtt/heroui-nsh")"#,
        r#"<InputGroup><InputGroup.Input /><InputGroup.Suffix><CopyButton /></InputGroup.Suffix></InputGroup>"#,
        move || {
            view()
                .w(px(340.0))
                .h(px(36.0))
                .px_3()
                .flex_row()
                .items_center()
                .gap_2()
                .rounded(move || px(active_theme().field_radius))
                .bg(move || active_theme().field_background)
                .shadow_xs()
                .child(dynamic(move || {
                    with_icon
                        .then(|| icon_magnifier(active_theme().muted, 14.0).into_element())
                }))
                .child(
                    text(url)
                        .flex_1()
                        .text_size(px(13.0))
                        .text_color(move || active_theme().field_foreground),
                )
                .child(
                    view()
                        .role(AccessibilityRole::Button)
                        .w(px(26.0))
                        .h(px(26.0))
                        .items_center()
                        .justify_center()
                        .rounded(px(8.0))
                        .hover(|s| s.bg(move || active_theme().default))
                        .cursor_pointer()
                        .on_press(move || {
                            spawn(async move {
                                let _ = set_clipboard_text(url).await;
                            });
                            copied.set(true);
                        })
                        .child(dynamic(move || {
                            if copied.get() {
                                icon_check(active_theme().success, 14.0).into_element()
                            } else {
                                icon_copy(active_theme().muted, 14.0).into_element()
                            }
                        })),
                )
        },
    )
    .into_element()
}

fn input_group_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "input-group-default" => Some(
            preview_section(
                "",
                r#"hero::input_group().prefix("https://").suffix(".dev").placeholder("heroui")"#,
                r#"<InputGroup><InputGroup.Prefix>https://</InputGroup.Prefix><InputGroup.Input /></InputGroup>"#,
                || {
                    view().w(px(320.0)).child(
                        hero::input_group()
                            .prefix("https://")
                            .suffix(".dev")
                            .placeholder("heroui"),
                    )
                },
            )
            .into_element(),
        ),
        "input-group-with-copy-suffix" => Some(input_group_copy_suffix(false)),
        "input-group-with-icon-prefix-and-copy-suffix" => Some(input_group_copy_suffix(true)),
        "input-group-with-loading-suffix" => Some(
            preview_section(
                "",
                r#"// InputGroup with live Spinner suffix"#,
                r#"<InputGroup><InputGroup.Input placeholder="Searching..." /><InputGroup.Suffix><Spinner size="sm" /></InputGroup.Suffix></InputGroup>"#,
                || {
                    view()
                        .w(px(320.0))
                        .h(px(36.0))
                        .px_3()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .rounded(move || px(active_theme().field_radius))
                        .bg(move || active_theme().field_background)
                        .shadow_xs()
                        .child(
                            text(move || tr("Searching...", "正在搜索..."))
                                .flex_1()
                                .text_size(px(14.0))
                                .text_color(move || active_theme().muted),
                        )
                        .child(hero::spinner().size(hero::HeroSize::Sm))
                },
            )
            .into_element(),
        ),
        "input-group-password-with-toggle" => {
            let visible = signal(false);
            let pw = signal("heroui-nsh-3.2.9".to_string());
            Some(
                preview_section(
                    "",
                    r#"// Password InputGroup with Show/Hide toggle"#,
                    r#"<InputGroup><InputGroup.Input type={isVisible ? "text" : "password"} /><InputGroup.Suffix><Toggle /></InputGroup.Suffix></InputGroup>"#,
                    move || {
                        view()
                            .w(px(320.0))
                            .h(px(36.0))
                            .px_3()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .rounded(move || px(active_theme().field_radius))
                            .bg(move || active_theme().field_background)
                            .shadow_xs()
                            .child(
                                nsh_core::element::input()
                                    .flex_1()
                                    .h(px(36.0))
                                    .text_size(px(14.0))
                                    .text_color(move || active_theme().field_foreground)
                                    .masked(move || !visible.get())
                                    .value(move || pw.get())
                                    .on_change(move |v: &str| pw.set(v.to_string())),
                            )
                            .child(
                                view()
                                    .role(AccessibilityRole::Button)
                                    .px_2()
                                    .py_1()
                                    .rounded(px(8.0))
                                    .hover(|s| s.bg(move || active_theme().default))
                                    .cursor_pointer()
                                    .on_press(move || visible.update(|v| *v = !*v))
                                    .child(
                                        text(move || {
                                            if visible.get() {
                                                tr("Hide", "隐藏")
                                            } else {
                                                tr("Show", "显示")
                                            }
                                        })
                                        .text_size(px(12.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(move || active_theme().muted),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "input-group-variants" => Some(
            preview_section(
                "",
                r#"hero::text_field().child(hero::label("Primary variant")).child(hero::input_group().placeholder("name@email.com"))"#,
                r#"<InputGroup variant="primary" /> <InputGroup variant="secondary" />"#,
                || {
                    view()
                        .flex_col()
                        .gap_4()
                        .w(px(280.0))
                        .child(
                            hero::text_field()
                                .child(hero::label(move || tr("Primary variant", "主要变体")))
                                .child(
                                    hero::input_group()
                                        .prefix("@")
                                        .placeholder("name@email.com"),
                                ),
                        )
                        .child(
                            hero::text_field()
                                .child(hero::label(move || tr("Secondary variant", "次要变体")))
                                .child(
                                    view()
                                        .h(px(36.0))
                                        .px_3()
                                        .flex_row()
                                        .items_center()
                                        .gap_2()
                                        .rounded(move || px(active_theme().field_radius))
                                        .bg(move || active_theme().default)
                                        .child(
                                            text("@")
                                                .text_size(px(13.0))
                                                .text_color(move || active_theme().muted),
                                        )
                                        .child(
                                            text("name@email.com")
                                                .text_size(px(13.5))
                                                .text_color(move || active_theme().muted),
                                        ),
                                ),
                        )
                },
            )
            .into_element(),
        ),
        "input-group-on-surface" => Some(
            preview_section(
                "",
                r#"hero::surface().p_6().child(hero::text_field().child(hero::label("Email address"))...)"#,
                r#"<Surface className="rounded-2xl p-6"><TextField><Label>Email address</Label><InputGroup variant="secondary" />...</TextField></Surface>"#,
                || {
                    hero::surface()
                        .p_6()
                        .rounded(move || px(active_theme().radius_2xl()))
                        .child(
                            view().w(px(280.0)).child(
                                hero::text_field()
                                    .child(hero::label(move || tr("Email address", "邮箱地址")))
                                    .child(
                                        hero::input_group()
                                            .prefix("@")
                                            .placeholder("name@email.com"),
                                    )
                                    .child(hero::description(move || {
                                        tr(
                                            "We'll never share this with anyone else",
                                            "我们绝不会向他人泄露此信息",
                                        )
                                    })),
                            ),
                        )
                },
            )
            .into_element(),
        ),
        "input-group-required" => Some(
            preview_section(
                "",
                r#"hero::text_field().child(hero::label("Email").required(true)).child(hero::input_group().placeholder("you@example.com"))"#,
                r#"<TextField isRequired><Label>Email</Label><InputGroup /></TextField>"#,
                || {
                    view().w(px(280.0)).child(
                        hero::text_field()
                            .child(hero::label(move || tr("Email", "邮箱")).required(true))
                            .child(
                                hero::input_group()
                                    .prefix("@")
                                    .placeholder("you@example.com"),
                            ),
                    )
                },
            )
            .into_element(),
        ),
        "input-group-disabled" => Some(
            preview_section(
                "",
                r#"hero::input_group().prefix("https://").suffix(".com").disabled(true)"#,
                r#"<TextField isDisabled><InputGroup /></TextField>"#,
                || {
                    view().w(px(280.0)).child(
                        hero::text_field()
                            .child(hero::label(move || tr("Website", "网站")).disabled(true))
                            .child(
                                hero::input_group()
                                    .prefix("https://")
                                    .suffix(".com")
                                    .disabled(true)
                                    .placeholder("heroui"),
                            ),
                    )
                },
            )
            .into_element(),
        ),
        "input-group-full-width" => Some(
            preview_section(
                "",
                r#"hero::input_group().prefix("https://").suffix(".dev").placeholder("heroui")"#,
                r#"<TextField fullWidth><InputGroup fullWidth /></TextField>"#,
                || {
                    view()
                        .w(Length::Definite(DefiniteLength::Fraction(Percentage(1.0))))
                        .max_w(px(480.0))
                        .child(
                            hero::input_group()
                                .prefix("https://")
                                .suffix(".dev")
                                .placeholder("heroui"),
                        )
                },
            )
            .into_element(),
        ),
        "input-group-with-text-prefix" => Some(
            preview_section(
                "",
                r#"hero::input_group().prefix("https://").placeholder("heroui.dev")"#,
                r#"<InputGroup><InputGroup.Prefix>https://</InputGroup.Prefix><InputGroup.Input /></InputGroup>"#,
                || {
                    view().w(px(280.0)).child(
                        hero::input_group()
                            .prefix("https://")
                            .placeholder("example.com"),
                    )
                },
            )
            .into_element(),
        ),
        "input-group-with-text-suffix" => Some(
            preview_section(
                "",
                r#"hero::input_group().suffix(".com").placeholder("heroui")"#,
                r#"<InputGroup><InputGroup.Input /><InputGroup.Suffix>.com</InputGroup.Suffix></InputGroup>"#,
                || {
                    view()
                        .w(px(280.0))
                        .child(hero::input_group().suffix(".com").placeholder("heroui"))
                },
            )
            .into_element(),
        ),
        "input-group-with-icon-prefix-and-text-suffix" => Some(
            preview_section(
                "",
                r#"hero::input_group().suffix(".com").placeholder("example")"#,
                r#"<InputGroup><InputGroup.Prefix><Globe /></InputGroup.Prefix><InputGroup.Input /><InputGroup.Suffix>.com</InputGroup.Suffix></InputGroup>"#,
                || {
                    view()
                        .w(px(280.0))
                        .h(px(36.0))
                        .px_3()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .rounded(move || px(active_theme().field_radius))
                        .bg(move || active_theme().field_background)
                        .shadow_xs()
                        .child(dynamic(move || {
                            icon_magnifier(active_theme().muted, 14.0).into_element()
                        }))
                        .child(
                            text("example")
                                .flex_1()
                                .text_size(px(13.5))
                                .text_color(move || active_theme().muted),
                        )
                        .child(
                            text(".com")
                                .text_size(px(13.0))
                                .text_color(move || active_theme().muted),
                        )
                },
            )
            .into_element(),
        ),
        "input-group-with-keyboard-shortcut" => Some(
            preview_section(
                "",
                r#"// InputGroup with Kbd suffix (⌘K)"#,
                r#"<InputGroup><InputGroup.Input placeholder="Command" /><InputGroup.Suffix><Kbd>⌘K</Kbd></InputGroup.Suffix></InputGroup>"#,
                || {
                    view()
                        .w(px(280.0))
                        .h(px(36.0))
                        .pl_3()
                        .pr_2()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .rounded(move || px(active_theme().field_radius))
                        .bg(move || active_theme().field_background)
                        .shadow_xs()
                        .child(
                            text(move || tr("Command", "命令"))
                                .flex_1()
                                .text_size(px(13.5))
                                .text_color(move || active_theme().muted),
                        )
                        .child(hero::kbd("⌘K"))
                },
            )
            .into_element(),
        ),
        "input-group-with-badge-suffix" => Some(
            preview_section(
                "",
                r#"// InputGroup with soft accent Chip suffix"#,
                r#"<InputGroup><InputGroup.Input placeholder="Email address" /><InputGroup.Suffix><Chip color="accent" variant="soft">Pro</Chip></InputGroup.Suffix></InputGroup>"#,
                || {
                    view()
                        .w(px(280.0))
                        .h(px(36.0))
                        .pl_3()
                        .pr_2()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .rounded(move || px(active_theme().field_radius))
                        .bg(move || active_theme().field_background)
                        .shadow_xs()
                        .child(
                            text(move || tr("Email address", "邮箱地址"))
                                .flex_1()
                                .text_size(px(13.5))
                                .text_color(move || active_theme().muted),
                        )
                        .child(
                            hero::chip("Pro")
                                .color(hero::ChipColor::Accent)
                                .variant(hero::ChipVariant::Soft),
                        )
                },
            )
            .into_element(),
        ),
        "input-group-invalid" => Some(
            preview_section(
                "",
                r#"hero::text_field().child(hero::input_group().prefix("$").suffix("USD")).child(hero::field_error("Please enter a valid amount."))"#,
                r#"<TextField isInvalid><InputGroup /><FieldError /></TextField>"#,
                || {
                    view().w(px(280.0)).flex_col().gap_1().child(
                        hero::text_field()
                            .child(hero::label(move || tr("Price", "价格")))
                            .child(
                                hero::input_group()
                                    .prefix("$")
                                    .suffix("USD")
                                    .placeholder("0.00"),
                            )
                            .child(hero::field_error(move || {
                                tr("Please enter a valid amount.", "请输入有效金额。")
                            })),
                    )
                },
            )
            .into_element(),
        ),
        "input-group-with-prefix-icon" => Some(
            preview_section(
                "",
                r#"// InputGroup with search icon prefix"#,
                r#"<InputGroup><InputGroup.Prefix><Magnifier /></InputGroup.Prefix><InputGroup.Input /></InputGroup>"#,
                || {
                    view()
                        .w(px(280.0))
                        .h(px(36.0))
                        .px_3()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .rounded(move || px(active_theme().field_radius))
                        .bg(move || active_theme().field_background)
                        .shadow_xs()
                        .child(dynamic(move || {
                            icon_magnifier(active_theme().muted, 14.0).into_element()
                        }))
                        .child(
                            text(move || tr("Search components...", "搜索组件..."))
                                .flex_1()
                                .text_size(px(13.5))
                                .text_color(move || active_theme().muted),
                        )
                },
            )
            .into_element(),
        ),
        "input-group-with-suffix-icon" => Some(
            preview_section(
                "",
                r#"// InputGroup with check icon suffix"#,
                r#"<InputGroup><InputGroup.Input /><InputGroup.Suffix><Check /></InputGroup.Suffix></InputGroup>"#,
                || {
                    view()
                        .w(px(280.0))
                        .h(px(36.0))
                        .px_3()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .rounded(move || px(active_theme().field_radius))
                        .bg(move || active_theme().field_background)
                        .shadow_xs()
                        .child(
                            text("heroui-nsh")
                                .flex_1()
                                .text_size(px(13.5))
                                .text_color(move || active_theme().field_foreground),
                        )
                        .child(dynamic(move || {
                            icon_check(active_theme().success, 14.0).into_element()
                        }))
                },
            )
            .into_element(),
        ),
        "input-group-with-prefix-and-suffix" => Some(
            preview_section(
                "",
                r#"hero::input_group().prefix("https://").suffix(".com").placeholder("example")"#,
                r#"<InputGroup><InputGroup.Prefix>https://</InputGroup.Prefix><InputGroup.Input /><InputGroup.Suffix>.com</InputGroup.Suffix></InputGroup>"#,
                || {
                    view().w(px(320.0)).child(
                        hero::input_group()
                            .prefix("https://")
                            .suffix(".com")
                            .placeholder("example"),
                    )
                },
            )
            .into_element(),
        ),
        "input-group-with-textarea" => {
            let prompt = signal(String::new());
            let sending = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// Prompt composer InputGroup with TextArea and submit button"#,
                    r#"<InputGroup className="flex flex-col gap-2 rounded-3xl py-2">...</InputGroup>"#,
                    move || {
                        view()
                            .w(px(380.0))
                            .max_w(Length::Definite(DefiniteLength::Fraction(Percentage(1.0))))
                            .p_3()
                            .flex_col()
                            .gap_2()
                            .rounded(move || px(active_theme().radius_3xl()))
                            .bg(move || active_theme().field_background)
                            .shadow_xs()
                            .child(
                                hero::button(move || tr("Add Context", "添加上下文"))
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Outline),
                            )
                            .child(
                                hero::text_area()
                                    .value(move || prompt.get())
                                    .placeholder(move || {
                                        tr("Ask anything...", "输入任何问题...")
                                    })
                                    .on_change(move |ev: &InputEvent| {
                                        if let InputEvent::Change { value } = ev {
                                            prompt.set(value.to_string());
                                        }
                                    }),
                            )
                            .child(
                                view().flex_row().justify_end().child(
                                    hero::button(move || {
                                        if sending.get() {
                                            tr("Sending...", "发送中...")
                                        } else {
                                            tr("Send", "发送")
                                        }
                                    })
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Primary)
                                    .pending(move || sending.get())
                                    .on_press(move || {
                                        if !prompt.get_untracked().trim().is_empty() {
                                            sending.set(true);
                                            prompt.set(String::new());
                                            spawn(async move {
                                                nsh_core::element::timer(
                                                    std::time::Duration::from_millis(600),
                                                )
                                                .await;
                                                sending.set(false);
                                            });
                                        }
                                    }),
                                ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "input-group-custom-styles" => Some(
            preview_section(
                "",
                r#"// Custom rounded-xl InputGroup with border and bg-default"#,
                r#"<InputGroup className="rounded-xl border border-border/80 bg-default shadow-sm">...</InputGroup>"#,
                || {
                    view().w(px(300.0)).child(
                        hero::text_field()
                            .child(hero::label(move || tr("Work email", "工作邮箱")))
                            .child(
                                view()
                                    .h(px(36.0))
                                    .px_3()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .rounded(move || px(active_theme().radius_xl()))
                                    .bg(move || active_theme().default)
                                    .border(px(1.0))
                                    .border_color(move || active_theme().border)
                                    .shadow_xs()
                                    .child(
                                        text("@")
                                            .text_size(px(13.0))
                                            .text_color(move || active_theme().muted),
                                    )
                                    .child(
                                        text("you@company.com")
                                            .text_size(px(13.5))
                                            .text_color(move || active_theme().muted),
                                    ),
                            ),
                    )
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn input_otp_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "input-otp-basic" => {
            let code = signal("12".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::input_otp().length(6).value(move || code.get())"#,
                    r#"<InputOTP maxLength={6} value={code} onChange={setCode} />"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(
                                hero::input_otp()
                                    .length(6)
                                    .value(move || code.get())
                                    .on_change(move |ev: &ValueStringEvent| {
                                        let ValueStringEvent::Change { value } = ev;
                                        code.set(value.to_string());
                                    }),
                            )
                            .child(
                                text(move || format!("{}: {}", tr("Code", "验证码"), code.get()))
                                    .text_size(px(12.0))
                                    .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "input-otp-four-digits" => {
            let pin = signal("48".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::input_otp().length(4).value(move || pin.get())"#,
                    r#"<InputOTP maxLength={4} />"#,
                    move || {
                        hero::input_otp()
                            .length(4)
                            .value(move || pin.get())
                            .on_change(move |ev: &ValueStringEvent| {
                                let ValueStringEvent::Change { value } = ev;
                                pin.set(value.to_string());
                            })
                    },
                )
                .into_element(),
            )
        }
        "input-otp-variants" => {
            let v1 = signal(String::new());
            let v2 = signal(String::new());
            Some(
                preview_section(
                    "",
                    r#"// Primary & Secondary InputOTP variants"#,
                    r#"<InputOTP maxLength={6} variant="primary" /> <InputOTP maxLength={6} variant="secondary" />"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_5()
                            .child(
                                view()
                                    .flex_col()
                                    .gap_2()
                                    .child(hero::label(move || tr("Primary variant", "主样式")))
                                    .child(
                                        hero::input_otp()
                                            .length(6)
                                            .value(move || v1.get())
                                            .on_change(move |ev: &ValueStringEvent| {
                                                let ValueStringEvent::Change { value } = ev;
                                                v1.set(value.to_string());
                                            }),
                                    ),
                            )
                            .child(
                                view()
                                    .flex_col()
                                    .gap_2()
                                    .child(hero::label(move || tr("Secondary variant", "次样式")))
                                    .child(
                                        hero::surface()
                                            .p_3()
                                            .rounded(move || px(active_theme().radius_xl()))
                                            .child(
                                                hero::input_otp()
                                                    .length(6)
                                                    .value(move || v2.get())
                                                    .on_change(move |ev: &ValueStringEvent| {
                                                        let ValueStringEvent::Change { value } = ev;
                                                        v2.set(value.to_string());
                                                    }),
                                            ),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "input-otp-on-surface" => {
            let code = signal(String::new());
            Some(
                preview_section(
                    "",
                    r#"hero::surface().p_4().child(hero::input_otp().length(6))"#,
                    r#"<Surface><InputOTP maxLength={6} variant="secondary" /></Surface>"#,
                    move || {
                        hero::surface()
                            .p_5()
                            .rounded(move || px(active_theme().radius_2xl()))
                            .child(
                                view()
                                    .flex_col()
                                    .gap_2()
                                    .child(hero::label(move || tr("Verify account", "验证账户")))
                                    .child(
                                        hero::input_otp()
                                            .length(6)
                                            .value(move || code.get())
                                            .on_change(move |ev: &ValueStringEvent| {
                                                let ValueStringEvent::Change { value } = ev;
                                                code.set(value.to_string());
                                            }),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "input-otp-disabled" => Some(
            preview_section(
                "",
                r#"// Disabled InputOTP"#,
                r#"<InputOTP isDisabled maxLength={6} value="123456" />"#,
                move || {
                    view()
                        .flex_col()
                        .gap_2()
                        .opacity(move || active_theme().disabled_opacity)
                        .child(hero::label(move || tr("Verification code", "验证码")))
                        .child(hero::input_otp().length(6).value("123456"))
                },
            )
            .into_element(),
        ),
        "input-otp-controlled" => {
            let code = signal("24".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::input_otp().length(6).value(move || code.get())"#,
                    r#"<InputOTP maxLength={6} value={code} onChange={setCode} />"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2p5()
                            .child(
                                hero::input_otp()
                                    .length(6)
                                    .value(move || code.get())
                                    .on_change(move |ev: &ValueStringEvent| {
                                        let ValueStringEvent::Change { value } = ev;
                                        code.set(value.to_string());
                                    }),
                            )
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        text(move || {
                                            format!("{}: {}", tr("Value", "当前值"), code.get())
                                        })
                                        .text_size(px(12.5))
                                        .text_color(move || active_theme().muted),
                                    )
                                    .child(
                                        hero::button(move || tr("Fill 123456", "填入 123456"))
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || code.set("123456".to_string())),
                                    )
                                    .child(
                                        hero::button(move || tr("Clear", "清空"))
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || code.set(String::new())),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "input-otp-on-complete" => {
            let code = signal("123456".to_string());
            Some(
                preview_section(
                    "",
                    r#"// Triggers complete status when all 6 digits are entered"#,
                    r#"<InputOTP maxLength={6} onComplete={handleComplete} />"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(
                                hero::input_otp()
                                    .length(6)
                                    .value(move || code.get())
                                    .on_change(move |ev: &ValueStringEvent| {
                                        let ValueStringEvent::Change { value } = ev;
                                        code.set(value.to_string());
                                    }),
                            )
                            .child(
                                text(move || {
                                    let v = code.get();
                                    if v.len() == 6 {
                                        format!("{} ({v})", tr("Complete!", "已填完！"))
                                    } else {
                                        format!(
                                            "{} {}/6",
                                            tr("Digits entered:", "已输入位数:"),
                                            v.len()
                                        )
                                    }
                                })
                                .text_size(px(12.5))
                                .text_color(move || {
                                    if code.get().len() == 6 {
                                        active_theme().success
                                    } else {
                                        active_theme().muted
                                    }
                                }),
                            )
                    },
                )
                .into_element(),
            )
        }
        "input-otp-form-example" => {
            let code = signal(String::new());
            let status = signal(String::new());
            let is_err = signal(false);
            let busy = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// OTP verification form (try 123456)"#,
                    r#"<Form onSubmit={handleSubmit}><InputOTP maxLength={6} /><Button type="submit">Verify</Button></Form>"#,
                    move || {
                        view()
                            .flex_col()
                            .items_start()
                            .gap_3()
                            .child(hero::label(move || {
                                tr("Two-factor code (use 123456)", "双因素验证码（输入 123456）")
                            }))
                            .child(
                                hero::input_otp()
                                    .length(6)
                                    .value(move || code.get())
                                    .on_change(move |ev: &ValueStringEvent| {
                                        let ValueStringEvent::Change { value } = ev;
                                        code.set(value.to_string());
                                        status.set(String::new());
                                    }),
                            )
                            .child(dynamic(move || {
                                let msg = status.get();
                                (!msg.is_empty()).then(|| {
                                    text(msg)
                                        .text_size(px(12.5))
                                        .text_color(move || {
                                            if is_err.get() {
                                                active_theme().danger
                                            } else {
                                                active_theme().success
                                            }
                                        })
                                        .into_element()
                                })
                            }))
                            .child(
                                hero::button(move || {
                                    if busy.get() {
                                        tr("Verifying...", "验证中...")
                                    } else {
                                        tr("Verify Code", "验证代码")
                                    }
                                })
                                .variant(ButtonVariant::Primary)
                                .size(ButtonSize::Sm)
                                .on_press(move || {
                                    let v = code.get();
                                    if v.len() != 6 {
                                        is_err.set(true);
                                        status.set(
                                            tr("Please enter all 6 digits.", "请输入完整 6 位数字。")
                                                .to_string(),
                                        );
                                        return;
                                    }
                                    busy.set(true);
                                    let t = nsh_core::element::timer(
                                        std::time::Duration::from_millis(450),
                                    );
                                    spawn(async move {
                                        t.await;
                                        busy.set(false);
                                        if code.get() == "123456" {
                                            is_err.set(false);
                                            status.set(
                                                tr("Code verified!", "验证成功！").to_string(),
                                            );
                                        } else {
                                            is_err.set(true);
                                            status.set(
                                                tr("Invalid code. Try 123456.", "验证码错误，请尝试 123456。")
                                                    .to_string(),
                                            );
                                        }
                                    });
                                }),
                            )
                    },
                )
                .into_element(),
            )
        }
        "input-otp-with-pattern" => {
            let code = signal(String::new());
            Some(
                preview_section(
                    "",
                    r#"// Alphabetic-only OTP input"#,
                    r#"<InputOTP maxLength={6} pattern={REGEXP_ONLY_CHARS} />"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_1p5()
                            .child(hero::label(move || {
                                tr("Enter code (letters only)", "输入验证码（仅限字母）")
                            }))
                            .child(hero::description(move || {
                                tr(
                                    "Only alphabetic characters are allowed",
                                    "仅允许输入英文字母",
                                )
                            }))
                            .child(
                                hero::input_otp()
                                    .length(6)
                                    .value(move || code.get())
                                    .on_change(move |ev: &ValueStringEvent| {
                                        let ValueStringEvent::Change { value } = ev;
                                        let filtered: String = value
                                            .chars()
                                            .filter(|c| c.is_ascii_alphabetic())
                                            .collect();
                                        code.set(filtered);
                                    }),
                            )
                    },
                )
                .into_element(),
            )
        }
        "input-otp-with-validation" => {
            let code = signal("12".to_string());
            Some(
                preview_section(
                    "",
                    r#"// OTP validation error state"#,
                    r#"<InputOTP isInvalid maxLength={6} />"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(
                                hero::input_otp()
                                    .length(6)
                                    .value(move || code.get())
                                    .on_change(move |ev: &ValueStringEvent| {
                                        let ValueStringEvent::Change { value } = ev;
                                        code.set(value.to_string());
                                    }),
                            )
                            .child(dynamic(move || {
                                (code.get().len() < 6).then(|| {
                                    hero::field_error(move || {
                                        tr("Verification code is invalid.", "验证码无效。")
                                    })
                                    .into_element()
                                })
                            }))
                    },
                )
                .into_element(),
            )
        }
        "input-otp-custom-styles" => {
            let code = signal(String::new());
            Some(
                preview_section(
                    "",
                    r#"// Custom styled OTP container with resend link"#,
                    r#"<InputOTP maxLength={6}><InputOTP.Slot className="..." /></InputOTP><Link>Resend code</Link>"#,
                    move || {
                        view()
                            .flex_col()
                            .items_start()
                            .gap_2p5()
                            .p_4()
                            .rounded(move || px(active_theme().radius_xl()))
                            .bg(move || active_theme().default)
                            .child(hero::label(move || tr("Verify account", "验证账户")))
                            .child(
                                hero::input_otp()
                                    .length(6)
                                    .value(move || code.get())
                                    .on_change(move |ev: &ValueStringEvent| {
                                        let ValueStringEvent::Change { value } = ev;
                                        code.set(value.to_string());
                                    }),
                            )
                            .child(
                                hero::link(move || tr("Resend code", "重新发送验证码"))
                                    .on_press(move || code.set(String::new())),
                            )
                    },
                )
                .into_element(),
            )
        }
        _ => None,
    }
}

fn label_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "label-basic" => Some(
            preview_section(
                "",
                r#"hero::label("Email address").required(true)"#,
                r#"<Label isRequired>Email address</Label>"#,
                || {
                    view()
                        .flex_col()
                        .gap_2()
                        .child(hero::label(move || tr("Email address", "电子邮箱")).required(true))
                        .child(hero::label(move || tr("Disabled label", "禁用标签")).disabled(true))
                },
            )
            .into_element(),
        ),
        "label-custom-styles" => Some(
            preview_section(
                "",
                r#"hero::label("Workspace slug").required(true)"#,
                r#"<Label className="uppercase tracking-wider text-xs">Workspace slug</Label>"#,
                || hero::label(move || tr("WORKSPACE SLUG", "工作区标识")).required(true),
            )
            .into_element(),
        ),
        _ => None,
    }
}

fn number_field_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "number-field-basic" => {
            let qty = signal(2_f32);
            let step = signal(1_f32);
            Some(
                preview_section_with_controls(
                    "",
                    move || {
                        format!(
                            "hero::number_field().label(\"Quantity\").value({:.0}).step({:.0})",
                            qty.get(),
                            step.get()
                        )
                    },
                    move || {
                        format!(
                            "<NumberField value={{{:.0}}} step={{{:.0}}} />",
                            qty.get(),
                            step.get()
                        )
                    },
                    move || (step.get() - 1.0).abs() > 0.1,
                    move || {
                        step.set(1.0);
                        qty.set(2.0);
                    },
                    move || {
                        hero::number_field()
                            .label(move || tr("Quantity", "数量"))
                            .value(move || qty.get())
                            .min(0.0)
                            .max(100.0)
                            .step(move || step.get())
                            .on_change(move |ev: &ValueNumberEvent| {
                                let ValueNumberEvent::Change { value } = ev;
                                qty.set(*value);
                            })
                    },
                    move || {
                        view().flex_col().gap_4().child(control_segmented(
                            "step",
                            step,
                            &[("1", 1.0), ("5", 5.0), ("10", 10.0)],
                        ))
                    },
                )
                .into_element(),
            )
        }
        "number-field-validation" => Some(preview_section(
            "",
            r#"hero::number_field().label("Quantity").value(-5.0).min(0.0).invalid(true).required(true)"#,
            r#"<NumberField isInvalid isRequired minValue={0} value={-5}>...<FieldError>Quantity must be at least 0</FieldError></NumberField>"#,
            || view().w(px(280.0)).child(
                hero::number_field().label("Quantity").value(-5.0).min(0.0).invalid(true).required(true)
                    .description(move || tr("Quantity must be greater than or equal to 0.", "数量必须大于或等于 0。")),
            ),
        ).into_element()),
        "number-field-with-validation" => {
            let value = signal(0.0_f32);
            Some(preview_section(
                "",
                r#"hero::number_field().label("Percentage").value(move || value.get()).min(0.0).max(100.0)
    .invalid(move || value.get() > 100.0).required(true).on_change(...)"#,
                r#"<NumberField isRequired isInvalid={value > 100} value={value} onChange={setValue}>...</NumberField>"#,
                move || {
                    view().flex_col().gap_2().w(px(280.0))
                        .child(hero::number_field().label("Percentage").value(move || value.get()).min(0.0).max(200.0).step(0.1)
                            .required(true).invalid(move || value.get() > 100.0).description(move || if value.get() > 100.0 {
                                tr("Percentage must be between 0 and 100.", "百分比必须在 0 到 100 之间。")
                            } else {
                                tr("Enter a value between 0 and 100.", "请输入 0 到 100 之间的数值。")
                            })
                            .on_change(move |ev: &ValueNumberEvent| { let ValueNumberEvent::Change { value: next } = ev; value.set(*next); }))
                        .child(view().flex_row().gap_2()
                            .child(hero::button("Set 50").size(ButtonSize::Sm).on_press(move || value.set(50.0)))
                            .child(hero::button("Set 150").size(ButtonSize::Sm).on_press(move || value.set(150.0))))
                },
            ).into_element())
        }
        "number-field-custom-styles" => {
            let guests = signal(2.0_f32);
            Some(preview_section(
                "",
                r#"hero::number_field().label("Guests").value(move || guests.get()).min(1.0)"#,
                r#"<NumberField className="w-full max-w-48" defaultValue={2} minValue={1} variant="secondary">...</NumberField>"#,
                move || view().w(px(240.0)).p_3().rounded(px(12.0)).bg(move || active_theme().surface)
                    .child(hero::number_field().label("Guests").value(move || guests.get()).min(1.0).max(12.0)
                        .on_change(move |ev: &ValueNumberEvent| { let ValueNumberEvent::Change { value } = ev; guests.set(*value); })),
            ).into_element())
        }
        "number-field-variants" => {
            let v1 = signal(10_f32);
            let v2 = signal(20_f32);
            Some(
                preview_section(
                    "",
                    r#"// Primary & Secondary NumberField variants"#,
                    r#"<NumberField variant="primary" /> <NumberField variant="secondary" />"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_4()
                            .w(px(260.0))
                            .child(
                                hero::number_field()
                                    .label(move || tr("Primary", "主样式"))
                                    .value(move || v1.get())
                                    .on_change(move |ev: &ValueNumberEvent| {
                                        let ValueNumberEvent::Change { value } = ev;
                                        v1.set(*value);
                                    }),
                            )
                            .child(
                                hero::surface()
                                    .p_3()
                                    .rounded(move || px(active_theme().radius_xl()))
                                    .child(
                                        hero::number_field()
                                            .label(move || tr("Secondary", "次样式"))
                                            .value(move || v2.get())
                                            .on_change(move |ev: &ValueNumberEvent| {
                                                let ValueNumberEvent::Change { value } = ev;
                                                v2.set(*value);
                                            }),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "number-field-on-surface" => {
            let val = signal(10_f32);
            Some(
                preview_section(
                    "",
                    r#"hero::surface().p_4().child(hero::number_field().label("Quantity"))"#,
                    r#"<Surface><NumberField variant="secondary" /></Surface>"#,
                    move || {
                        hero::surface()
                            .p_4()
                            .rounded(move || px(active_theme().radius_2xl()))
                            .child(
                                view().w(px(260.0)).child(
                                    hero::number_field()
                                        .label(move || tr("Quantity", "数量"))
                                        .value(move || val.get())
                                        .min(0.0)
                                        .max(100.0)
                                        .on_change(move |ev: &ValueNumberEvent| {
                                            let ValueNumberEvent::Change { value } = ev;
                                            val.set(*value);
                                        }),
                                ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "number-field-with-description" => {
            let val = signal(10_f32);
            Some(
                preview_section(
                    "",
                    r#"view().child(hero::number_field()...).child(hero::description(...))"#,
                    r#"<NumberField><Label>Quantity</Label>...<Description /></NumberField>"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_1p5()
                            .w(px(260.0))
                            .child(
                                hero::number_field()
                                    .label(move || tr("Quantity", "数量"))
                                    .value(move || val.get())
                                    .min(0.0)
                                    .max(100.0)
                                    .on_change(move |ev: &ValueNumberEvent| {
                                        let ValueNumberEvent::Change { value } = ev;
                                        val.set(*value);
                                    }),
                            )
                            .child(hero::description(move || {
                                tr("Enter a value between 0 and 100.", "请输入 0 到 100 之间的数值。")
                            }))
                    },
                )
                .into_element(),
            )
        }
        "number-field-required" => {
            let val = signal(0_f32);
            let submitted = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// Required NumberField with minimum validation"#,
                    r#"<NumberField isRequired minValue={1} />"#,
                    move || {
                        view()
                            .flex_col()
                            .items_start()
                            .gap_2()
                            .w(px(260.0))
                            .child(
                                hero::number_field()
                                    .label(move || tr("Seats *", "席位数量 *"))
                                    .value(move || val.get())
                                    .min(0.0)
                                    .max(50.0)
                                    .on_change(move |ev: &ValueNumberEvent| {
                                        let ValueNumberEvent::Change { value } = ev;
                                        val.set(*value);
                                    }),
                            )
                            .child(dynamic(move || {
                                (submitted.get() && val.get() < 1.0).then(|| {
                                    hero::field_error(move || {
                                        tr("Please select at least 1 seat.", "请至少选择 1 个席位。")
                                    })
                                    .into_element()
                                })
                            }))
                            .child(
                                hero::button(move || tr("Submit", "提交"))
                                    .variant(ButtonVariant::Primary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || submitted.set(true)),
                            )
                    },
                )
                .into_element(),
            )
        }
        "number-field-disabled" => Some(
            preview_section(
                "",
                r#"hero::number_field().label("Quantity").disabled(true).value(42.0)"#,
                r#"<NumberField isDisabled defaultValue={42} />"#,
                move || {
                    view()
                        .w(px(260.0))
                        .opacity(move || active_theme().disabled_opacity)
                        .child(
                            hero::number_field()
                                .label(move || tr("Quantity", "数量"))
                                .value(42.0)
                                .disabled(true),
                        )
                },
            )
            .into_element(),
        ),
        "number-field-full-width" => {
            let val = signal(12_f32);
            Some(
                preview_section(
                    "",
                    r#"// Full width NumberField"#,
                    r#"<NumberField fullWidth defaultValue={12} />"#,
                    move || {
                        view().w(px(360.0)).max_w(pct_full()).child(
                            hero::number_field()
                                .label(move || tr("Budget", "预算"))
                                .value(move || val.get())
                                .min(0.0)
                                .max(1000.0)
                                .on_change(move |ev: &ValueNumberEvent| {
                                    let ValueNumberEvent::Change { value } = ev;
                                    val.set(*value);
                                }),
                        )
                    },
                )
                .into_element(),
            )
        }
        "number-field-controlled" => {
            let val = signal(10_f32);
            Some(
                preview_section(
                    "",
                    r#"hero::number_field().value(move || val.get())"#,
                    r#"<NumberField value={val} onChange={setVal} />"#,
                    move || {
                        view()
                            .flex_col()
                            .items_start()
                            .gap_2p5()
                            .w(px(260.0))
                            .child(
                                hero::number_field()
                                    .label(move || tr("Quantity", "数量"))
                                    .value(move || val.get())
                                    .min(0.0)
                                    .max(100.0)
                                    .on_change(move |ev: &ValueNumberEvent| {
                                        let ValueNumberEvent::Change { value } = ev;
                                        val.set(*value);
                                    }),
                            )
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        text(move || {
                                            format!("{}: {}", tr("Current", "当前"), val.get())
                                        })
                                        .text_size(px(12.5))
                                        .text_color(move || active_theme().muted),
                                    )
                                    .child(
                                        hero::button("50")
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || val.set(50.0)),
                                    )
                                    .child(
                                        hero::button(move || tr("Reset", "重置"))
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || val.set(10.0)),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "number-field-with-step" => {
            let val = signal(15_f32);
            Some(
                preview_section(
                    "",
                    r#"hero::number_field().step(5.0).value(move || val.get())"#,
                    r#"<NumberField step={5} defaultValue={15} />"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_1p5()
                            .w(px(260.0))
                            .child(
                                hero::number_field()
                                    .label(move || tr("Step by 5", "步长 5"))
                                    .value(move || val.get())
                                    .min(0.0)
                                    .max(100.0)
                                    .step(5.0)
                                    .on_change(move |ev: &ValueNumberEvent| {
                                        let ValueNumberEvent::Change { value } = ev;
                                        val.set(*value);
                                    }),
                            )
                            .child(hero::description(move || {
                                tr("Increments and decrements by 5.", "每次增减 5。")
                            }))
                    },
                )
                .into_element(),
            )
        }
        "number-field-with-format-options" => {
            let eur = signal(99_f32);
            let usd = signal(49_f32);
            Some(
                preview_section(
                    "",
                    r#"// Formatted currency readout (EUR / USD)"#,
                    r#"<NumberField formatOptions={{ style: "currency", currency: "EUR" }} />"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_4()
                            .w(px(260.0))
                            .child(
                                view()
                                    .flex_col()
                                    .gap_1()
                                    .child(
                                        hero::number_field()
                                            .label(move || tr("Currency (EUR)", "货币（欧元）"))
                                            .value(move || eur.get())
                                            .min(0.0)
                                            .on_change(move |ev: &ValueNumberEvent| {
                                                let ValueNumberEvent::Change { value } = ev;
                                                eur.set(*value);
                                            }),
                                    )
                                    .child(
                                        text(move || format!("€{:.2}", eur.get()))
                                            .text_size(px(12.0))
                                            .text_color(move || active_theme().muted),
                                    ),
                            )
                            .child(
                                view()
                                    .flex_col()
                                    .gap_1()
                                    .child(
                                        hero::number_field()
                                            .label(move || tr("Currency (USD)", "货币（美元）"))
                                            .value(move || usd.get())
                                            .min(0.0)
                                            .on_change(move |ev: &ValueNumberEvent| {
                                                let ValueNumberEvent::Change { value } = ev;
                                                usd.set(*value);
                                            }),
                                    )
                                    .child(
                                        text(move || format!("${:.2}", usd.get()))
                                            .text_size(px(12.0))
                                            .text_color(move || active_theme().muted),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "number-field-form-example" => {
            let qty = signal(2_f32);
            let msg = signal(String::new());
            Some(
                preview_section(
                    "",
                    r#"// Stock-checked order quantity form"#,
                    r#"<Form onSubmit={handleSubmit}><NumberField minValue={1} maxValue={10} />...</Form>"#,
                    move || {
                        view()
                            .flex_col()
                            .items_start()
                            .gap_2p5()
                            .w(px(260.0))
                            .child(
                                hero::number_field()
                                    .label(move || tr("Order quantity (1–10)", "订购数量（1–10）"))
                                    .value(move || qty.get())
                                    .min(1.0)
                                    .max(10.0)
                                    .on_change(move |ev: &ValueNumberEvent| {
                                        let ValueNumberEvent::Change { value } = ev;
                                        qty.set(*value);
                                    }),
                            )
                            .child(
                                hero::button(move || tr("Place Order", "提交订单"))
                                    .variant(ButtonVariant::Primary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || {
                                        msg.set(format!(
                                            "{} {}",
                                            tr("Order submitted for qty:", "已提交订单，数量:"),
                                            qty.get()
                                        ))
                                    }),
                            )
                            .child(dynamic(move || {
                                let m = msg.get();
                                (!m.is_empty()).then(|| {
                                    text(m)
                                        .text_size(px(12.5))
                                        .text_color(move || active_theme().success)
                                        .into_element()
                                })
                            }))
                    },
                )
                .into_element(),
            )
        }
        "number-field-custom-icons" => {
            let val = signal(1024_f32);
            Some(
                preview_section(
                    "",
                    r#"hero::number_field().label("Width (Custom Icons)").value(move || val.get()).step(64.0)"#,
                    r#"<NumberField defaultValue={1024}><NumberField.DecrementButton>...</NumberField.DecrementButton>...</NumberField>"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_1p5()
                            .w(px(260.0))
                            .child(
                                hero::number_field()
                                    .label(move || tr("Width (px)", "宽度（像素）"))
                                    .value(move || val.get())
                                    .min(128.0)
                                    .max(4096.0)
                                    .step(64.0)
                                    .on_change(move |ev: &ValueNumberEvent| {
                                        let ValueNumberEvent::Change { value } = ev;
                                        val.set(*value);
                                    }),
                            )
                            .child(hero::description(move || {
                                tr("Steps by 64px increments.", "按 64px 步长调整。")
                            }))
                    },
                )
                .into_element(),
            )
        }
        "number-field-with-chevrons" => {
            let val = signal(99_f32);
            Some(
                preview_section(
                    "",
                    r#"hero::number_field().label("Amount").value(move || val.get())"#,
                    r#"<NumberField defaultValue={99}><NumberField.DecrementButton><ChevronDown /></NumberField.DecrementButton>...</NumberField>"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_1p5()
                            .w(px(260.0))
                            .child(
                                hero::number_field()
                                    .label(move || tr("Amount (EUR)", "金额（欧元）"))
                                    .value(move || val.get())
                                    .min(0.0)
                                    .on_change(move |ev: &ValueNumberEvent| {
                                        let ValueNumberEvent::Change { value } = ev;
                                        val.set(*value);
                                    }),
                            )
                            .child(
                                text(move || format!("€{:.2}", val.get()))
                                    .text_size(px(12.0))
                                    .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "number-field-render-function" => {
            let val = signal(10_f32);
            Some(
                preview_section(
                    "",
                    r#"hero::number_field().label("Quantity").value(move || val.get())"#,
                    r#"<NumberField render={(props) => <div {...props} data-custom="foo" />}>...</NumberField>"#,
                    move || {
                        view().w(px(260.0)).child(
                            hero::number_field()
                                .label(move || tr("Quantity", "数量"))
                                .value(move || val.get())
                                .min(0.0)
                                .max(100.0)
                                .on_change(move |ev: &ValueNumberEvent| {
                                    let ValueNumberEvent::Change { value } = ev;
                                    val.set(*value);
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

fn radio_group_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "radio-group-basic" => {
            let plan = signal("pro".to_string());
            let dis = signal(false);
            Some(
                preview_section_with_controls(
                    "",
                    move || {
                        format!(
                            "hero::radio_group().label(\"Plan\").disabled({})",
                            dis.get()
                        )
                    },
                    move || {
                        format!(
                            "<RadioGroup value=\"{}\" isDisabled={{{}}}>...</RadioGroup>",
                            plan.get(),
                            dis.get()
                        )
                    },
                    move || dis.get(),
                    move || dis.set(false),
                    move || {
                        hero::radio_group()
                            .label(move || tr("Billing plan", "订阅方案"))
                            .child(
                                hero::radio("Starter")
                                    .disabled(move || dis.get())
                                    .selected(move || plan.get() == "starter")
                                    .on_select(move || plan.set("starter".to_string())),
                            )
                            .child(
                                hero::radio("Pro")
                                    .disabled(move || dis.get())
                                    .selected(move || plan.get() == "pro")
                                    .on_select(move || plan.set("pro".to_string())),
                            )
                            .child(
                                hero::radio("Enterprise")
                                    .disabled(move || dis.get())
                                    .selected(move || plan.get() == "enterprise")
                                    .on_select(move || plan.set("enterprise".to_string())),
                            )
                    },
                    move || {
                        view()
                            .flex_col()
                            .gap_4()
                            .child(control_switch("isDisabled", dis))
                    },
                )
                .into_element(),
            )
        }
        "radio-group-horizontal" => {
            let plan = signal("pro".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::radio_group().orientation("horizontal").label("Subscription plan")..."#,
                    r#"<RadioGroup orientation="horizontal" defaultValue="pro">...</RadioGroup>"#,
                    move || {
                        hero::radio_group()
                            .orientation("horizontal")
                            .label(move || tr("Subscription plan", "订阅方案"))
                            .child(
                                hero::radio(move || tr("Starter", "入门版"))
                                    .selected(move || plan.get() == "starter")
                                    .on_select(move || plan.set("starter".to_string())),
                            )
                            .child(
                                hero::radio(move || tr("Pro", "专业版"))
                                    .selected(move || plan.get() == "pro")
                                    .on_select(move || plan.set("pro".to_string())),
                            )
                            .child(
                                hero::radio(move || tr("Teams", "团队版"))
                                    .selected(move || plan.get() == "teams")
                                    .on_select(move || plan.set("teams".to_string())),
                            )
                    },
                )
                .into_element(),
            )
        }
        "radio-group-variants" => {
            let v1 = signal("a".to_string());
            let v2 = signal("a".to_string());
            Some(
                preview_section(
                    "",
                    r#"// Primary & Secondary RadioGroup variants"#,
                    r#"<RadioGroup variant="primary" /> <RadioGroup variant="secondary" />"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_5()
                            .child(
                                hero::radio_group()
                                    .label(move || tr("Primary variant", "主样式"))
                                    .child(
                                        hero::radio(move || tr("Option 1", "选项 1"))
                                            .selected(move || v1.get() == "a")
                                            .on_select(move || v1.set("a".to_string())),
                                    )
                                    .child(
                                        hero::radio(move || tr("Option 2", "选项 2"))
                                            .selected(move || v1.get() == "b")
                                            .on_select(move || v1.set("b".to_string())),
                                    ),
                            )
                            .child(
                                hero::surface()
                                    .p_4()
                                    .rounded(move || px(active_theme().radius_2xl()))
                                    .child(
                                        hero::radio_group()
                                            .label(move || tr("Secondary variant", "次样式"))
                                            .child(
                                                hero::radio(move || tr("Option A", "选项 A"))
                                                    .selected(move || v2.get() == "a")
                                                    .on_select(move || v2.set("a".to_string())),
                                            )
                                            .child(
                                                hero::radio(move || tr("Option B", "选项 B"))
                                                    .selected(move || v2.get() == "b")
                                                    .on_select(move || v2.set("b".to_string())),
                                            ),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "radio-group-on-surface" => {
            let plan = signal("pro".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::surface().p_4().child(hero::radio_group()...)"#,
                    r#"<Surface><RadioGroup variant="secondary">...</RadioGroup></Surface>"#,
                    move || {
                        hero::surface()
                            .p_4()
                            .rounded(move || px(active_theme().radius_2xl()))
                            .child(
                                hero::radio_group()
                                    .label(move || tr("Plan", "方案"))
                                    .child(
                                        hero::radio(move || tr("Starter", "入门版"))
                                            .selected(move || plan.get() == "starter")
                                            .on_select(move || plan.set("starter".to_string())),
                                    )
                                    .child(
                                        hero::radio(move || tr("Pro", "专业版"))
                                            .selected(move || plan.get() == "pro")
                                            .on_select(move || plan.set("pro".to_string())),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "radio-group-disabled" => Some(
            preview_section(
                "",
                r#"hero::radio_group().child(hero::radio("Pro").disabled(true))"#,
                r#"<RadioGroup isDisabled>...</RadioGroup>"#,
                move || {
                    view()
                        .opacity(move || active_theme().disabled_opacity)
                        .child(
                            hero::radio_group()
                                .label(move || tr("Plan", "方案"))
                                .child(hero::radio(move || tr("Starter", "入门版")).disabled(true))
                                .child(
                                    hero::radio(move || tr("Pro", "专业版"))
                                        .selected(true)
                                        .disabled(true),
                                ),
                        )
                },
            )
            .into_element(),
        ),
        "radio-group-controlled" => {
            let plan = signal("pro".to_string());
            Some(
                preview_section(
                    "",
                    r#"// Controlled RadioGroup with readout"#,
                    r#"<RadioGroup value={plan} onChange={setPlan}>...</RadioGroup>"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_2p5()
                            .child(
                                hero::radio_group()
                                    .label(move || tr("Plan", "方案"))
                                    .child(
                                        hero::radio(move || tr("Starter", "入门版"))
                                            .selected(move || plan.get() == "starter")
                                            .on_select(move || plan.set("starter".to_string())),
                                    )
                                    .child(
                                        hero::radio(move || tr("Pro", "专业版"))
                                            .selected(move || plan.get() == "pro")
                                            .on_select(move || plan.set("pro".to_string())),
                                    )
                                    .child(
                                        hero::radio(move || tr("Enterprise", "企业版"))
                                            .selected(move || plan.get() == "enterprise")
                                            .on_select(move || plan.set("enterprise".to_string())),
                                    ),
                            )
                            .child(
                                text(move || {
                                    format!("{} {}", tr("Selected:", "当前选中:"), plan.get())
                                })
                                .text_size(px(12.5))
                                .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "radio-group-uncontrolled" => {
            let plan = signal("starter".to_string());
            Some(
                preview_section(
                    "",
                    r#"// Default initial selection"#,
                    r#"<RadioGroup defaultValue="starter">...</RadioGroup>"#,
                    move || {
                        hero::radio_group()
                            .label(move || tr("Notification frequency", "通知频率"))
                            .child(
                                hero::radio(move || tr("Instant", "实时"))
                                    .selected(move || plan.get() == "starter")
                                    .on_select(move || plan.set("starter".to_string())),
                            )
                            .child(
                                hero::radio(move || tr("Daily digest", "每日摘要"))
                                    .selected(move || plan.get() == "daily")
                                    .on_select(move || plan.set("daily".to_string())),
                            )
                            .child(
                                hero::radio(move || tr("Weekly", "每周汇总"))
                                    .selected(move || plan.get() == "weekly")
                                    .on_select(move || plan.set("weekly".to_string())),
                            )
                    },
                )
                .into_element(),
            )
        }
        "radio-group-validation" => {
            let choice = signal(String::new());
            let submitted = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// Required RadioGroup validation"#,
                    r#"<RadioGroup isRequired><FieldError /></RadioGroup>"#,
                    move || {
                        view()
                            .flex_col()
                            .items_start()
                            .gap_2p5()
                            .child(
                                hero::radio_group()
                                    .label(move || tr("Select a region *", "选择区域 *"))
                                    .child(
                                        hero::radio(move || tr("US East", "美东"))
                                            .selected(move || choice.get() == "us-east")
                                            .on_select(move || choice.set("us-east".to_string())),
                                    )
                                    .child(
                                        hero::radio(move || tr("EU West", "欧西"))
                                            .selected(move || choice.get() == "eu-west")
                                            .on_select(move || choice.set("eu-west".to_string())),
                                    ),
                            )
                            .child(dynamic(move || {
                                (submitted.get() && choice.get().is_empty()).then(|| {
                                    hero::field_error(move || {
                                        tr("Please select a region.", "请选择一个区域。")
                                    })
                                    .into_element()
                                })
                            }))
                            .child(
                                hero::button(move || tr("Submit", "提交"))
                                    .variant(ButtonVariant::Primary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || submitted.set(true)),
                            )
                    },
                )
                .into_element(),
            )
        }
        "radio-group-delivery-and-payment" => {
            let delivery = signal("standard".to_string());
            let items = [
                (
                    "standard",
                    "Standard",
                    "标准配送",
                    "4–10 business days",
                    "4–10 个工作日",
                    "$5.00",
                ),
                (
                    "express",
                    "Express",
                    "加急配送",
                    "2–5 business days",
                    "2–5 个工作日",
                    "$16.00",
                ),
                (
                    "super-fast",
                    "Super Fast",
                    "次日达",
                    "1 business day",
                    "1 个工作日",
                    "$25.00",
                ),
            ];
            Some(
                preview_section(
                    "",
                    r#"// Rich card-style delivery method selector"#,
                    r#"<RadioGroup><Radio value="standard">...</Radio>...</RadioGroup>"#,
                    move || {
                        let mut col = view()
                            .flex_col()
                            .gap_2()
                            .w(px(340.0))
                            .max_w(pct_full())
                            .child(hero::label(move || tr("Delivery method", "配送方式")));
                        for (id, en, zh, d_en, d_zh, price) in items {
                            col = col.child(
                                view()
                                    .role(AccessibilityRole::Button)
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .px_3p5()
                                    .py_3()
                                    .rounded(move || px(active_theme().radius_xl()))
                                    .border(px(1.5))
                                    .border_color(move || {
                                        if delivery.get() == id {
                                            active_theme().accent
                                        } else {
                                            active_theme().border
                                        }
                                    })
                                    .bg(move || {
                                        if delivery.get() == id {
                                            heroui_nsh::theme::with_alpha(
                                                active_theme().accent_soft,
                                                0.45,
                                            )
                                        } else {
                                            active_theme().surface
                                        }
                                    })
                                    .cursor_pointer()
                                    .on_press(move || delivery.set(id.to_string()))
                                    .child(
                                        view()
                                            .flex_col()
                                            .child(
                                                text(move || tr(en, zh))
                                                    .text_size(px(13.5))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(move || active_theme().foreground),
                                            )
                                            .child(
                                                text(move || tr(d_en, d_zh))
                                                    .text_size(px(12.0))
                                                    .text_color(move || active_theme().muted),
                                            ),
                                    )
                                    .child(
                                        text(price)
                                            .text_size(px(13.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(move || active_theme().foreground),
                                    ),
                            );
                        }
                        col
                    },
                )
                .into_element(),
            )
        }
        "radio-group-custom-indicator" => {
            let plan = signal("premium".to_string());
            Some(
                preview_section(
                    "",
                    r#"// RadioGroup with checkmark indicator"#,
                    r#"<Radio><Radio.Indicator>{({isSelected}) => isSelected ? "✓" : null}</Radio.Indicator></Radio>"#,
                    move || {
                        let mut col = view().flex_col().gap_2().child(hero::label(move || {
                            tr("Plan selection", "选择方案")
                        }));
                        for (id, en, zh) in [
                            ("basic", "Basic Plan", "基础版"),
                            ("premium", "Premium Plan", "高级版"),
                        ] {
                            col = col.child(
                                view()
                                    .role(AccessibilityRole::Button)
                                    .flex_row()
                                    .items_center()
                                    .gap_2p5()
                                    .cursor_pointer()
                                    .on_press(move || plan.set(id.to_string()))
                                    .child(
                                        view()
                                            .w(px(18.0))
                                            .h(px(18.0))
                                            .rounded(px(999.0))
                                            .items_center()
                                            .justify_center()
                                            .bg(move || {
                                                if plan.get() == id {
                                                    active_theme().accent
                                                } else {
                                                    active_theme().default
                                                }
                                            })
                                            .child(dynamic(move || {
                                                (plan.get() == id).then(|| {
                                                    icon_check(
                                                        active_theme().accent_foreground,
                                                        11.0,
                                                    )
                                                    .into_element()
                                                })
                                            })),
                                    )
                                    .child(
                                        text(move || tr(en, zh))
                                            .text_size(px(14.0))
                                            .text_color(move || active_theme().foreground),
                                    ),
                            );
                        }
                        col
                    },
                )
                .into_element(),
            )
        }
        "radio-group-render-function" => {
            let plan = signal("pro".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::radio_group().label("Plan")..."#,
                    r#"<RadioGroup render={(props) => <div {...props} data-custom="foo" />}>...</RadioGroup>"#,
                    move || {
                        hero::radio_group()
                            .label(move || tr("Plan", "方案"))
                            .child(
                                hero::radio(move || tr("Starter", "入门版"))
                                    .selected(move || plan.get() == "starter")
                                    .on_select(move || plan.set("starter".to_string())),
                            )
                            .child(
                                hero::radio(move || tr("Pro", "专业版"))
                                    .selected(move || plan.get() == "pro")
                                    .on_select(move || plan.set("pro".to_string())),
                            )
                    },
                )
                .into_element(),
            )
        }
        "radio-group-custom-styles" => {
            let cycle = signal("yearly".to_string());
            Some(
                preview_section(
                    "",
                    r#"// Success-tinted billing cycle radio cards"#,
                    r#"<RadioGroup defaultValue="yearly"><Radio className="bg-success-soft/30" /></RadioGroup>"#,
                    move || {
                        let mut col = view().flex_col().gap_2p5().w(px(320.0)).max_w(pct_full()).child(
                            hero::label(move || tr("Billing cycle", "计费周期")),
                        );
                        for (id, en, zh, d_en, d_zh) in [
                            ("monthly", "Monthly", "按月", "$12 billed every month", "每月扣费 $12"),
                            ("yearly", "Yearly", "按年", "$120 billed once a year", "每年扣费 $120"),
                        ] {
                            col = col.child(
                                view()
                                    .role(AccessibilityRole::Button)
                                    .flex_col()
                                    .px_4()
                                    .py_3()
                                    .rounded(move || px(active_theme().radius_xl()))
                                    .border(px(1.5))
                                    .border_color(move || {
                                        if cycle.get() == id {
                                            active_theme().success
                                        } else {
                                            active_theme().success_soft
                                        }
                                    })
                                    .bg(move || {
                                        if cycle.get() == id {
                                            active_theme().success_soft
                                        } else {
                                            heroui_nsh::theme::with_alpha(
                                                active_theme().success_soft,
                                                0.3,
                                            )
                                        }
                                    })
                                    .cursor_pointer()
                                    .on_press(move || cycle.set(id.to_string()))
                                    .child(
                                        text(move || tr(en, zh))
                                            .text_size(px(14.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(move || active_theme().foreground),
                                    )
                                    .child(
                                        text(move || tr(d_en, d_zh))
                                            .text_size(px(12.5))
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
        _ => None,
    }
}

fn search_field_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "search-field-basic" => {
            let q = signal(String::new());
            let dis = signal(false);
            Some(
                preview_section_with_controls(
                    "",
                    move || {
                        format!(
                            "hero::search_field().placeholder(\"Search...\").disabled({})",
                            dis.get()
                        )
                    },
                    move || format!("<SearchField isDisabled={{{}}} />", dis.get()),
                    move || dis.get(),
                    move || dis.set(false),
                    move || {
                        view().w(px(300.0)).child(
                            hero::search_field()
                                .placeholder(move || tr("Search components...", "搜索组件..."))
                                .value(move || q.get())
                                .disabled(move || dis.get())
                                .on_change(move |ev: &SearchFieldEvent| {
                                    if let SearchFieldEvent::Change { value } = ev {
                                        q.set(value.to_string());
                                    }
                                }),
                        )
                    },
                    move || {
                        view()
                            .flex_col()
                            .gap_4()
                            .child(control_switch("isDisabled", dis))
                    },
                )
                .into_element(),
            )
        }
        "search-field-variants" => {
            let q1 = signal(String::new());
            let q2 = signal(String::new());
            Some(
                preview_section(
                    "",
                    r#"// Primary & Secondary SearchField variants"#,
                    r#"<SearchField variant="primary" /> <SearchField variant="secondary" />"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_4()
                            .w(px(320.0))
                            .max_w(pct_full())
                            .child(
                                hero::search_field()
                                    .placeholder(move || tr("Primary search...", "主样式搜索..."))
                                    .value(move || q1.get())
                                    .on_change(move |ev: &SearchFieldEvent| {
                                        if let SearchFieldEvent::Change { value } = ev {
                                            q1.set(value.to_string());
                                        }
                                    }),
                            )
                            .child(
                                hero::surface()
                                    .p_3()
                                    .rounded(move || px(active_theme().radius_xl()))
                                    .child(
                                        hero::search_field()
                                            .placeholder(move || {
                                                tr("Secondary search...", "次样式搜索...")
                                            })
                                            .value(move || q2.get())
                                            .on_change(move |ev: &SearchFieldEvent| {
                                                if let SearchFieldEvent::Change { value } = ev {
                                                    q2.set(value.to_string());
                                                }
                                            }),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "search-field-on-surface" => {
            let q = signal(String::new());
            Some(
                preview_section(
                    "",
                    r#"hero::surface().p_4().child(hero::search_field())"#,
                    r#"<Surface><SearchField variant="secondary" /></Surface>"#,
                    move || {
                        hero::surface()
                            .p_4()
                            .rounded(move || px(active_theme().radius_2xl()))
                            .child(
                                view().w(px(300.0)).max_w(pct_full()).child(
                                    hero::search_field()
                                        .placeholder(move || tr("Search...", "搜索..."))
                                        .value(move || q.get())
                                        .on_change(move |ev: &SearchFieldEvent| {
                                            if let SearchFieldEvent::Change { value } = ev {
                                                q.set(value.to_string());
                                            }
                                        }),
                                ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "search-field-with-description" => {
            let q = signal(String::new());
            Some(
                preview_section(
                    "",
                    r#"view().child(hero::search_field()).child(hero::description("Press Escape to clear."))"#,
                    r#"<SearchField><Description>Press Escape to clear.</Description></SearchField>"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_1p5()
                            .w(px(320.0))
                            .max_w(pct_full())
                            .child(
                                hero::search_field()
                                    .placeholder(move || tr("Search components...", "搜索组件..."))
                                    .value(move || q.get())
                                    .on_change(move |ev: &SearchFieldEvent| {
                                        if let SearchFieldEvent::Change { value } = ev {
                                            q.set(value.to_string());
                                        }
                                    }),
                            )
                            .child(hero::description(move || {
                                tr("Press Escape to clear.", "按 Escape 清空。")
                            }))
                    },
                )
                .into_element(),
            )
        }
        "search-field-required" => {
            let q = signal(String::new());
            let submitted = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// Required SearchField with submit validation"#,
                    r#"<SearchField isRequired><FieldError /></SearchField>"#,
                    move || {
                        view()
                            .flex_col()
                            .items_start()
                            .gap_2()
                            .w(px(320.0))
                            .max_w(pct_full())
                            .child(hero::label(move || tr("Search query *", "搜索关键词 *")))
                            .child(
                                hero::search_field()
                                    .placeholder(move || tr("Enter keyword...", "输入关键词..."))
                                    .value(move || q.get())
                                    .on_change(move |ev: &SearchFieldEvent| {
                                        if let SearchFieldEvent::Change { value } = ev {
                                            q.set(value.to_string());
                                        }
                                    }),
                            )
                            .child(dynamic(move || {
                                (submitted.get() && q.get().trim().is_empty()).then(|| {
                                    hero::field_error(move || {
                                        tr("Please enter a search query.", "请输入搜索关键词。")
                                    })
                                    .into_element()
                                })
                            }))
                            .child(
                                hero::button(move || tr("Search", "搜索"))
                                    .variant(ButtonVariant::Primary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || submitted.set(true)),
                            )
                    },
                )
                .into_element(),
            )
        }
        "search-field-disabled" => Some(
            preview_section(
                "",
                r#"hero::search_field().disabled(true).placeholder("Disabled search")"#,
                r#"<SearchField isDisabled placeholder="Disabled search" />"#,
                move || {
                    view()
                        .w(px(320.0))
                        .max_w(pct_full())
                        .opacity(move || active_theme().disabled_opacity)
                        .child(
                            hero::search_field()
                                .placeholder(move || tr("Disabled search...", "已禁用搜索..."))
                                .disabled(true),
                        )
                },
            )
            .into_element(),
        ),
        "search-field-full-width" => {
            let q = signal(String::new());
            Some(
                preview_section(
                    "",
                    r#"// Full width SearchField"#,
                    r#"<SearchField fullWidth placeholder="Search everything..." />"#,
                    move || {
                        view().w(px(400.0)).max_w(pct_full()).child(
                            hero::search_field()
                                .placeholder(move || tr("Search everything...", "搜索全部内容..."))
                                .value(move || q.get())
                                .on_change(move |ev: &SearchFieldEvent| {
                                    if let SearchFieldEvent::Change { value } = ev {
                                        q.set(value.to_string());
                                    }
                                }),
                        )
                    },
                )
                .into_element(),
            )
        }
        "search-field-validation" | "search-field-with-validation" => {
            let q = signal("ab".to_string());
            Some(
                preview_section(
                    "",
                    r#"// Live min-length validation"#,
                    r#"<SearchField isInvalid={q.length < 3}><FieldError /></SearchField>"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_1p5()
                            .w(px(320.0))
                            .max_w(pct_full())
                            .child(
                                hero::search_field()
                                    .placeholder(move || {
                                        tr("Min 3 characters...", "至少 3 个字符...")
                                    })
                                    .value(move || q.get())
                                    .on_change(move |ev: &SearchFieldEvent| {
                                        if let SearchFieldEvent::Change { value } = ev {
                                            q.set(value.to_string());
                                        }
                                    }),
                            )
                            .child(dynamic(move || {
                                (!q.get().is_empty() && q.get().len() < 3).then(|| {
                                    hero::field_error(move || {
                                        tr("Enter at least 3 characters.", "请至少输入 3 个字符。")
                                    })
                                    .into_element()
                                })
                            }))
                    },
                )
                .into_element(),
            )
        }
        "search-field-controlled" => {
            let q = signal("HeroUI".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::search_field().value(move || q.get())"#,
                    r#"<SearchField value={q} onChange={setQ} />"#,
                    move || {
                        view()
                            .flex_col()
                            .items_start()
                            .gap_2()
                            .w(px(320.0))
                            .max_w(pct_full())
                            .child(hero::search_field().value(move || q.get()).on_change(
                                move |ev: &SearchFieldEvent| {
                                    if let SearchFieldEvent::Change { value } = ev {
                                        q.set(value.to_string());
                                    }
                                },
                            ))
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        text(move || {
                                            format!("{}: {}", tr("Query", "查询"), q.get())
                                        })
                                        .text_size(px(12.5))
                                        .text_color(move || active_theme().muted),
                                    )
                                    .child(
                                        hero::button(move || tr("Clear", "清空"))
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || q.set(String::new())),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "search-field-form-example" => {
            let q = signal(String::new());
            let result = signal(String::new());
            Some(
                preview_section(
                    "",
                    r#"// Search form with submit readout"#,
                    r#"<Form onSubmit={handleSubmit}><SearchField /><Button type="submit">Go</Button></Form>"#,
                    move || {
                        view()
                            .flex_col()
                            .items_start()
                            .gap_2()
                            .w(px(320.0))
                            .max_w(pct_full())
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .w(pct_full())
                                    .child(
                                        view().flex_1().child(
                                            hero::search_field()
                                                .placeholder(move || {
                                                    tr("Search docs...", "搜索文档...")
                                                })
                                                .value(move || q.get())
                                                .on_change(move |ev: &SearchFieldEvent| {
                                                    if let SearchFieldEvent::Change { value } = ev {
                                                        q.set(value.to_string());
                                                    }
                                                }),
                                        ),
                                    )
                                    .child(
                                        hero::button(move || tr("Go", "前往"))
                                            .variant(ButtonVariant::Primary)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || {
                                                let v = q.get();
                                                result.set(format!(
                                                    "{} \"{}\"",
                                                    tr("Searched for", "已搜索"),
                                                    v
                                                ));
                                            }),
                                    ),
                            )
                            .child(dynamic(move || {
                                let r = result.get();
                                (!r.is_empty()).then(|| {
                                    text(r)
                                        .text_size(px(12.5))
                                        .text_color(move || active_theme().muted)
                                        .into_element()
                                })
                            }))
                    },
                )
                .into_element(),
            )
        }
        "search-field-custom-icons" => {
            let q = signal(String::new());
            Some(
                preview_section(
                    "",
                    r#"// SearchField with custom icon caption"#,
                    r#"<SearchField><SearchField.SearchIcon>...</SearchField.SearchIcon></SearchField>"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_1p5()
                            .w(px(320.0))
                            .max_w(pct_full())
                            .child(
                                hero::search_field()
                                    .placeholder(move || tr("Search files...", "搜索文件..."))
                                    .value(move || q.get())
                                    .on_change(move |ev: &SearchFieldEvent| {
                                        if let SearchFieldEvent::Change { value } = ev {
                                            q.set(value.to_string());
                                        }
                                    }),
                            )
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap_1p5()
                                    .child(dynamic(move || {
                                        Some(
                                            icon_magnifier(active_theme().muted, 13.0)
                                                .into_element(),
                                        )
                                    }))
                                    .child(
                                        text(move || {
                                            tr(
                                                "Uses Gravity Magnifier SVG glyph.",
                                                "使用 Gravity Magnifier 矢量图标。",
                                            )
                                        })
                                        .text_size(px(12.0))
                                        .text_color(move || active_theme().muted),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "search-field-with-keyboard-shortcut" => {
            let q = signal(String::new());
            Some(
                preview_section(
                    "",
                    r#"// SearchField paired with Kbd shortcut hint"#,
                    r#"<SearchField><Kbd>⌘K</Kbd></SearchField>"#,
                    move || {
                        view()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .w(px(340.0))
                            .max_w(pct_full())
                            .child(
                                view().flex_1().child(
                                    hero::search_field()
                                        .placeholder(move || tr("Quick search...", "快速搜索..."))
                                        .value(move || q.get())
                                        .on_change(move |ev: &SearchFieldEvent| {
                                            if let SearchFieldEvent::Change { value } = ev {
                                                q.set(value.to_string());
                                            }
                                        }),
                                ),
                            )
                            .child(hero::kbd("⌘K"))
                    },
                )
                .into_element(),
            )
        }
        "search-field-render-function" => {
            let q = signal(String::new());
            Some(
                preview_section(
                    "",
                    r#"hero::search_field().placeholder("Search...")"#,
                    r#"<SearchField render={(props) => <div {...props} data-custom="foo" />} />"#,
                    move || {
                        view().w(px(320.0)).max_w(pct_full()).child(
                            hero::search_field()
                                .placeholder(move || tr("Search...", "搜索..."))
                                .value(move || q.get())
                                .on_change(move |ev: &SearchFieldEvent| {
                                    if let SearchFieldEvent::Change { value } = ev {
                                        q.set(value.to_string());
                                    }
                                }),
                        )
                    },
                )
                .into_element(),
            )
        }
        "search-field-custom-styles" => {
            let q = signal(String::new());
            Some(
                preview_section(
                    "",
                    r#"// Rounded soft-styled search wrapper"#,
                    r#"<SearchField className="rounded-xl bg-default p-2" />"#,
                    move || {
                        view()
                            .w(px(320.0))
                            .max_w(pct_full())
                            .p_2()
                            .rounded(move || px(active_theme().radius_xl()))
                            .bg(move || active_theme().default)
                            .child(
                                hero::search_field()
                                    .placeholder(move || tr("Filter items...", "筛选项目..."))
                                    .value(move || q.get())
                                    .on_change(move |ev: &SearchFieldEvent| {
                                        if let SearchFieldEvent::Change { value } = ev {
                                            q.set(value.to_string());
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

fn textarea_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "textarea-basic" => {
            let bio = signal(String::new());
            let inv = signal(false);
            Some(
                preview_section_with_controls(
                    "",
                    move || {
                        format!(
                            "hero::textarea().placeholder(\"Write a bio...\").invalid({})",
                            inv.get()
                        )
                    },
                    move || format!("<TextArea isInvalid={{{}}} />", inv.get()),
                    move || inv.get(),
                    move || inv.set(false),
                    move || {
                        view().w(px(340.0)).child(
                            hero::text_area()
                                .height(128.0)
                                .full_width(true)
                                .placeholder(move || {
                                    tr("Tell us about yourself...", "介绍一下你自己...")
                                })
                                .value(move || bio.get())
                                .invalid(move || inv.get())
                                .on_change(move |ev: &InputEvent| {
                                    if let InputEvent::Change { value } = ev {
                                        bio.set(value.to_string());
                                    }
                                }),
                        )
                    },
                    move || {
                        view()
                            .flex_col()
                            .gap_4()
                            .child(control_switch("isInvalid", inv))
                    },
                )
                .into_element(),
            )
        }
        "textarea-variants" => Some(preview_section(
            "",
            r#"hero::text_area().full_width(true).variant(InputVariant::Primary).placeholder("Primary textarea")
hero::text_area().full_width(true).variant(InputVariant::Secondary).placeholder("Secondary textarea")"#,
            r#"<TextArea fullWidth placeholder="Primary textarea" variant="primary" />
<TextArea fullWidth placeholder="Secondary textarea" variant="secondary" />"#,
            || view().flex_col().gap_2().w(px(280.0))
                .child(hero::text_area().full_width(true).variant(hero::InputVariant::Primary).placeholder("Primary textarea"))
                .child(hero::text_area().full_width(true).variant(hero::InputVariant::Secondary).placeholder("Secondary textarea")),
        ).into_element()),
        "textarea-on-surface" => Some(preview_section(
            "",
            r#"hero::surface().child(hero::text_area().full_width(true).variant(InputVariant::Secondary).placeholder("Describe your product"))"#,
            r#"<Surface className="w-full rounded-3xl p-6"><TextArea className="w-full min-w-[280px]" placeholder="Describe your product" variant="secondary" /></Surface>"#,
            || hero::surface().w(pct_full()).rounded(px(24.0)).p_6()
                .child(hero::text_area().full_width(true).variant(hero::InputVariant::Secondary).placeholder("Describe your product")),
        ).into_element()),
        "textarea-full-width" => Some(preview_section(
            "",
            r#"hero::text_area().full_width(true).placeholder("Full width textarea")"#,
            r#"<div className="w-[400px]"><TextArea fullWidth placeholder="Full width textarea" /></div>"#,
            || view().w(px(400.0)).child(hero::text_area().full_width(true).placeholder("Full width textarea")),
        ).into_element()),
        "textarea-controlled" => {
            let value = signal(String::new());
            Some(preview_section(
                "",
                r#"hero::text_area().placeholder("Compose an announcement...").value(move || value.get()).on_change(...)"#,
                r#"<TextArea aria-label="Announcement" value={value} onChange={setValue} />
<Description>Characters: {value.length} / 280</Description>"#,
                move || view().flex_col().gap_2().w(px(384.0))
                    .child(hero::text_area().placeholder("Compose an announcement...").value(move || value.get()).on_change(move |ev: &InputEvent| {
                        if let InputEvent::Change { value: next } = ev { value.set(next.to_string()); }
                    }))
                    .child(text(move || format!("Characters: {} / 280", value.get().chars().count())).text_size(px(12.0)).text_color(move || active_theme().muted)),
            ).into_element())
        }
        "textarea-rows" => Some(preview_section(
            "",
            r#"hero::text_area().height(72.0).placeholder("This week's highlights...")
hero::text_area().height(138.0).placeholder("Write out the full meeting notes...")"#,
            r#"<TextArea rows={3} placeholder="This week's highlights..." />
<TextArea rows={6} placeholder="Write out the full meeting notes..." />"#,
            || view().flex_col().gap_4().w(px(384.0))
                .child(view().flex_col().gap_2()
                    .child(hero::label("Short feedback"))
                    .child(hero::text_area().height(72.0).placeholder("This week's highlights...")))
                .child(view().flex_col().gap_2()
                    .child(hero::label("Detailed notes"))
                    .child(hero::text_area().height(138.0).placeholder("Write out the full meeting notes..."))),
        ).into_element()),
        "textarea-custom-styles" | "text-area-custom-styles" => Some(preview_section(
            "",
            r#"hero::text_area().full_width(true).placeholder("Custom styled textarea")"#,
            r#"<TextArea className="..." placeholder="Custom styled textarea" />"#,
            || view().w(px(340.0)).p_3().rounded(px(12.0)).bg(move || active_theme().surface)
                .child(hero::text_area().full_width(true).placeholder("Custom styled textarea")),
        ).into_element()),
        _ => None,
    }
}

fn textfield_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "textfield-basic" => {
            let email = signal(String::new());
            let req = signal(true);
            let inv = signal(false);
            Some(
                preview_section_with_controls(
                    "",
                    move || format!("hero::text_field()\n    .child(hero::label(\"Email\").required({}))\n    .child(hero::input_field().invalid({}))", req.get(), inv.get()),
                    move || format!("<TextField isRequired={{{}}} isInvalid={{{}}}>...</TextField>", req.get(), inv.get()),
                    move || !req.get() || inv.get(),
                    move || {
                        req.set(true);
                        inv.set(false);
                    },
                    move || {
                        view().w(px(340.0)).child(
                            hero::text_field()
                                .child(hero::label(move || tr("Email", "电子邮箱")).required(move || req.get()))
                                .child(
                                    hero::input_field()
                                        .placeholder("you@example.com")
                                        .value(move || email.get())
                                        .invalid(move || inv.get())
                                        .on_change(move |ev: &InputEvent| {
                                            if let InputEvent::Change { value } = ev {
                                                email.set(value.to_string());
                                            }
                                        }),
                                )
                                .child(dynamic(move || {
                                    if inv.get() {
                                        hero::field_error(move || tr("Invalid email address.", "邮箱格式不正确。")).into_element()
                                    } else {
                                        hero::description(move || tr("Used for sign-in alerts.", "用于登录安全通知。")).into_element()
                                    }
                                })),
                        )
                    },
                    move || {
                        view()
                            .flex_col()
                            .gap_4()
                            .child(control_switch("isRequired", req))
                            .child(control_switch("isInvalid", inv))
                    },
                )
                .into_element(),
            )
        }
        "textfield-on-surface" => {
            let val = signal(String::new());
            Some(
                preview_section(
                    "",
                    r#"hero::surface().p_4().child(hero::text_field()...)"#,
                    r#"<Surface><TextField><Label>Username</Label><Input /></TextField></Surface>"#,
                    move || {
                        hero::surface()
                            .p_4()
                            .rounded(move || px(active_theme().radius_2xl()))
                            .child(
                                view().w(px(320.0)).max_w(pct_full()).child(
                                    hero::text_field()
                                        .child(hero::label(move || tr("Username", "用户名")))
                                        .child(
                                            hero::input_field()
                                                .placeholder("octocat")
                                                .value(move || val.get())
                                                .on_change(move |ev: &InputEvent| {
                                                    if let InputEvent::Change { value } = ev {
                                                        val.set(value.to_string());
                                                    }
                                                }),
                                        ),
                                ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "textfield-with-description" => {
            let val = signal(String::new());
            Some(
                preview_section(
                    "",
                    r#"hero::text_field().child(label).child(input).child(description)"#,
                    r#"<TextField><Label /><Input /><Description /></TextField>"#,
                    move || {
                        view().w(px(320.0)).max_w(pct_full()).child(
                            hero::text_field()
                                .child(hero::label(move || tr("Username", "用户名")))
                                .child(
                                    hero::input_field()
                                        .placeholder("octocat")
                                        .value(move || val.get())
                                        .on_change(move |ev: &InputEvent| {
                                            if let InputEvent::Change { value } = ev {
                                                val.set(value.to_string());
                                            }
                                        }),
                                )
                                .child(hero::description(move || {
                                    tr("Visible on your public profile.", "会显示在你的公开主页。")
                                })),
                        )
                    },
                )
                .into_element(),
            )
        }
        "textfield-required" => {
            let val = signal(String::new());
            let submitted = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::text_field().child(hero::label("Email").required(true))..."#,
                    r#"<TextField isRequired><Label>Email</Label><Input /><FieldError /></TextField>"#,
                    move || {
                        view()
                            .flex_col()
                            .items_start()
                            .gap_2()
                            .w(px(320.0))
                            .max_w(pct_full())
                            .child(
                                hero::text_field()
                                    .child(hero::label(move || tr("Email", "邮箱")).required(true))
                                    .child(
                                        hero::input_field()
                                            .placeholder("you@example.com")
                                            .value(move || val.get())
                                            .on_change(move |ev: &InputEvent| {
                                                if let InputEvent::Change { value } = ev {
                                                    val.set(value.to_string());
                                                }
                                            }),
                                    )
                                    .child(dynamic(move || {
                                        (submitted.get() && val.get().trim().is_empty()).then(
                                            || {
                                                hero::field_error(move || {
                                                    tr("Email is required.", "邮箱为必填项。")
                                                })
                                                .into_element()
                                            },
                                        )
                                    })),
                            )
                            .child(
                                hero::button(move || tr("Submit", "提交"))
                                    .variant(ButtonVariant::Primary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || submitted.set(true)),
                            )
                    },
                )
                .into_element(),
            )
        }
        "textfield-disabled" => Some(
            preview_section(
                "",
                r#"hero::text_field().child(label.disabled(true)).child(input.disabled(true))"#,
                r#"<TextField isDisabled><Label>Username</Label><Input /></TextField>"#,
                move || {
                    view()
                        .w(px(320.0))
                        .max_w(pct_full())
                        .opacity(move || active_theme().disabled_opacity)
                        .child(
                            hero::text_field()
                                .child(hero::label(move || tr("Username", "用户名")).disabled(true))
                                .child(hero::input_field().value("octocat").disabled(true)),
                        )
                },
            )
            .into_element(),
        ),
        "textfield-full-width" => {
            let val = signal(String::new());
            Some(
                preview_section(
                    "",
                    r#"// Full width TextField"#,
                    r#"<TextField fullWidth><Label>Display name</Label><Input /></TextField>"#,
                    move || {
                        view().w(px(400.0)).max_w(pct_full()).child(
                            hero::text_field()
                                .child(hero::label(move || tr("Display name", "显示名称")))
                                .child(
                                    hero::input_field()
                                        .full_width(true)
                                        .placeholder("Ada Lovelace")
                                        .value(move || val.get())
                                        .on_change(move |ev: &InputEvent| {
                                            if let InputEvent::Change { value } = ev {
                                                val.set(value.to_string());
                                            }
                                        }),
                                ),
                        )
                    },
                )
                .into_element(),
            )
        }
        "textfield-validation" | "textfield-with-error" => {
            let val = signal("octocat".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::text_field()...child(hero::field_error("This username is already taken."))"#,
                    r#"<TextField isInvalid><Label>Username</Label><Input /><FieldError /></TextField>"#,
                    move || {
                        view().w(px(320.0)).max_w(pct_full()).child(
                            hero::text_field()
                                .child(hero::label(move || tr("Username", "用户名")))
                                .child(
                                    hero::input_field()
                                        .value(move || val.get())
                                        .invalid(true)
                                        .on_change(move |ev: &InputEvent| {
                                            if let InputEvent::Change { value } = ev {
                                                val.set(value.to_string());
                                            }
                                        }),
                                )
                                .child(hero::field_error(move || {
                                    tr(
                                        "This username is already taken.",
                                        "该用户名已被占用。",
                                    )
                                })),
                        )
                    },
                )
                .into_element(),
            )
        }
        "textfield-controlled" => {
            let val = signal("Ada".to_string());
            Some(
                preview_section(
                    "",
                    r#"// Controlled TextField with live readout"#,
                    r#"<TextField value={name} onChange={setName} />"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_2()
                            .w(px(320.0))
                            .max_w(pct_full())
                            .child(
                                hero::text_field()
                                    .child(hero::label(move || tr("First name", "名字")))
                                    .child(hero::input_field().value(move || val.get()).on_change(
                                        move |ev: &InputEvent| {
                                            if let InputEvent::Change { value } = ev {
                                                val.set(value.to_string());
                                            }
                                        },
                                    )),
                            )
                            .child(
                                text(move || format!("{}: {}", tr("Value", "当前值"), val.get()))
                                    .text_size(px(12.5))
                                    .text_color(move || active_theme().muted),
                            )
                    },
                )
                .into_element(),
            )
        }
        "textfield-textarea" => {
            let bio = signal(String::new());
            Some(
                preview_section(
                    "",
                    r#"hero::text_field().child(label).child(hero::text_area())"#,
                    r#"<TextField><Label>Bio</Label><TextArea /></TextField>"#,
                    move || {
                        view().w(px(340.0)).max_w(pct_full()).child(
                            hero::text_field()
                                .child(hero::label(move || tr("Bio", "个人简介")))
                                .child(
                                    hero::text_area()
                                        .height(100.0)
                                        .placeholder(move || {
                                            tr("Tell us about yourself...", "介绍一下你自己...")
                                        })
                                        .value(move || bio.get())
                                        .on_change(move |ev: &InputEvent| {
                                            if let InputEvent::Change { value } = ev {
                                                bio.set(value.to_string());
                                            }
                                        }),
                                ),
                        )
                    },
                )
                .into_element(),
            )
        }
        "textfield-input-types" => {
            let email = signal(String::new());
            let pwd = signal(String::new());
            Some(
                preview_section(
                    "",
                    r#"// Email and password TextFields"#,
                    r#"<TextField type="email" /> <TextField type="password" />"#,
                    move || {
                        view()
                            .flex_col()
                            .gap_3()
                            .w(px(320.0))
                            .max_w(pct_full())
                            .child(
                                hero::text_field()
                                    .child(hero::label(move || tr("Email", "邮箱")))
                                    .child(
                                        hero::input_field()
                                            .placeholder("name@example.com")
                                            .value(move || email.get())
                                            .on_change(move |ev: &InputEvent| {
                                                if let InputEvent::Change { value } = ev {
                                                    email.set(value.to_string());
                                                }
                                            }),
                                    ),
                            )
                            .child(
                                hero::text_field()
                                    .child(hero::label(move || tr("Password", "密码")))
                                    .child(
                                        hero::input_field()
                                            .placeholder("••••••••")
                                            .value(move || pwd.get())
                                            .on_change(move |ev: &InputEvent| {
                                                if let InputEvent::Change { value } = ev {
                                                    pwd.set(value.to_string());
                                                }
                                            }),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "textfield-render-function" => {
            let val = signal(String::new());
            Some(
                preview_section(
                    "",
                    r#"hero::text_field().child(label).child(input)"#,
                    r#"<TextField render={(props) => <div {...props} data-custom="foo" />} />"#,
                    move || {
                        view().w(px(320.0)).max_w(pct_full()).child(
                            hero::text_field()
                                .child(hero::label(move || tr("Name", "姓名")))
                                .child(
                                    hero::input_field()
                                        .placeholder("Grace Hopper")
                                        .value(move || val.get())
                                        .on_change(move |ev: &InputEvent| {
                                            if let InputEvent::Change { value } = ev {
                                                val.set(value.to_string());
                                            }
                                        }),
                                ),
                        )
                    },
                )
                .into_element(),
            )
        }
        "textfield-custom-styles" | "text-field-custom-styles" => {
            let val = signal(String::new());
            Some(
                preview_section(
                    "",
                    r#"// Custom tinted TextField wrapper"#,
                    r#"<TextField className="rounded-xl bg-default p-3" />"#,
                    move || {
                        view()
                            .w(px(320.0))
                            .max_w(pct_full())
                            .p_3()
                            .rounded(move || px(active_theme().radius_xl()))
                            .bg(move || active_theme().default)
                            .child(
                                hero::text_field()
                                    .child(hero::label(move || tr("Project name", "项目名称")))
                                    .child(
                                        hero::input_field()
                                            .placeholder("heroui-nsh")
                                            .value(move || val.get())
                                            .on_change(move |ev: &InputEvent| {
                                                if let InputEvent::Change { value } = ev {
                                                    val.set(value.to_string());
                                                }
                                            }),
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

fn alert_dialog_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "alert-dialog-default" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::alert_dialog()
    .open(move || open.get())
    .title("Delete project permanently?")
    .status(HeroColor::Danger)"#,
                    r#"<AlertDialog>
  <Button variant="danger">Delete Project</Button>
  <AlertDialog.Backdrop><AlertDialog.Container>
    <AlertDialog.Dialog className="sm:max-w-[400px]">
      <AlertDialog.Icon status="danger" />
      <AlertDialog.Heading>Delete project permanently?</AlertDialog.Heading>
      ...
    </AlertDialog.Dialog>
  </AlertDialog.Container></AlertDialog.Backdrop>
</AlertDialog>"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || tr("Delete Project", "删除项目"))
                                    .variant(ButtonVariant::Danger)
                                    .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::alert_dialog()
                                    .open(move || open.get())
                                    .title(move || tr("Delete project permanently?", "永久删除项目？"))
                                    .description(move || {
                                        tr(
                                            "This will permanently delete My Awesome Project and all of its data. This action cannot be undone.",
                                            "这将永久删除“我的项目”及其所有数据。此操作无法撤销。",
                                        )
                                    })
                                    .status(HeroColor::Danger)
                                    .confirm_label(move || tr("Delete Project", "删除项目"))
                                    .cancel_label(move || tr("Cancel", "取消"))
                                    .on_cancel(move || open.set(false))
                                    .on_confirm(move || open.set(false)),
                            )
                    },
                )
                .into_element(),
            )
        }
        "alert-dialog-statuses" => {
            let idx = signal(0usize);
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::alert_dialog().status(HeroColor::Accent | Success | Warning | Danger)..."#,
                    r#"<AlertDialog.Icon status="accent|success|warning|danger" />"#,
                    move || {
                        let examples = [
                            (
                                ("Sign Out", "退出登录"),
                                ("Sign out of your account?", "退出当前账户？"),
                                (
                                    "You'll need to sign in again to access your account. Any unsaved changes will be lost.",
                                    "重新登录后才能访问账户，未保存的更改将会丢失。",
                                ),
                                ("Stay Signed In", "保持登录"),
                                ("Sign Out", "退出登录"),
                                HeroColor::Accent,
                                ButtonVariant::Secondary,
                            ),
                            (
                                ("Complete Task", "完成任务"),
                                ("Complete this task?", "确认完成此任务？"),
                                (
                                    "This will mark the task as complete and notify all team members. The task will be moved to your completed list.",
                                    "这会将任务标记为已完成并通知所有团队成员，任务将移至已完成列表。",
                                ),
                                ("Not Yet", "暂不"),
                                ("Mark Complete", "标记完成"),
                                HeroColor::Success,
                                ButtonVariant::Secondary,
                            ),
                            (
                                ("Discard Changes", "放弃更改"),
                                ("Discard unsaved changes?", "放弃未保存的更改？"),
                                (
                                    "You have unsaved changes that will be permanently lost. Are you sure you want to discard them?",
                                    "你有未保存的更改，放弃后将永久丢失。确定继续吗？",
                                ),
                                ("Keep Editing", "继续编辑"),
                                ("Discard", "放弃"),
                                HeroColor::Warning,
                                ButtonVariant::Secondary,
                            ),
                            (
                                ("Delete Account", "删除账户"),
                                ("Delete your account?", "删除你的账户？"),
                                (
                                    "This will permanently delete your account and remove all your data from our servers. This action is irreversible.",
                                    "这将永久删除你的账户并移除服务器上的所有数据，此操作不可逆。",
                                ),
                                ("Cancel", "取消"),
                                ("Delete Account", "删除账户"),
                                HeroColor::Danger,
                                ButtonVariant::Danger,
                            ),
                        ];
                        let mut row = view().flex_row().flex_wrap().justify_center().gap_3();
                        for (i, ex) in examples.iter().enumerate() {
                            let trig = ex.0;
                            row = row.child(
                                hero::button(move || tr(trig.0, trig.1))
                                    .variant(ex.6)
                                    .on_press(move || {
                                        idx.set(i);
                                        open.set(true);
                                    }),
                            );
                        }
                        view()
                            .child(row)
                            .child(
                                hero::alert_dialog()
                                    .open(move || open.get())
                                    .title(move || {
                                        let ex = examples[idx.get() % 4];
                                        tr(ex.1.0, ex.1.1)
                                    })
                                    .description(move || {
                                        let ex = examples[idx.get() % 4];
                                        tr(ex.2.0, ex.2.1)
                                    })
                                    .status(move || examples[idx.get() % 4].5)
                                    .cancel_label(move || {
                                        let ex = examples[idx.get() % 4];
                                        tr(ex.3.0, ex.3.1)
                                    })
                                    .confirm_label(move || {
                                        let ex = examples[idx.get() % 4];
                                        tr(ex.4.0, ex.4.1)
                                    })
                                    .on_cancel(move || open.set(false))
                                    .on_confirm(move || open.set(false)),
                            )
                    },
                )
                .into_element(),
            )
        }
        "alert-dialog-backdrop-variants" => {
            let open = signal(false);
            let bd = signal(BackdropVariant::Opaque);
            Some(
                preview_section(
                    "",
                    r#"hero::alert_dialog().backdrop(BackdropVariant::Opaque | Blur | Transparent)"#,
                    r#"<AlertDialog.Backdrop variant="opaque|blur|transparent" />"#,
                    move || {
                        view()
                            .flex_row()
                            .flex_wrap()
                            .justify_center()
                            .gap_2()
                            .child(hero::button("Opaque").size(ButtonSize::Sm).variant(ButtonVariant::Secondary).on_press(move || { bd.set(BackdropVariant::Opaque); open.set(true); }))
                            .child(hero::button("Blur").size(ButtonSize::Sm).variant(ButtonVariant::Secondary).on_press(move || { bd.set(BackdropVariant::Blur); open.set(true); }))
                            .child(hero::button("Transparent").size(ButtonSize::Sm).variant(ButtonVariant::Secondary).on_press(move || { bd.set(BackdropVariant::Transparent); open.set(true); }))
                            .child(
                                hero::alert_dialog()
                                    .open(move || open.get())
                                    .backdrop(move || bd.get())
                                    .title(move || match bd.get() {
                                        BackdropVariant::Opaque => tr("Opaque Backdrop (default)", "不透明遮罩（默认，无模糊）"),
                                        BackdropVariant::Blur => tr("Blur Backdrop", "模糊遮罩（blur-md）"),
                                        BackdropVariant::Transparent => tr("Transparent Backdrop", "透明遮罩（无变暗无模糊）"),
                                    })
                                    .description(move || tr("Exact match to HeroUI alert-dialog.css modifiers.", "严格对照 HeroUI alert-dialog.css 修饰符。"))
                                    .status(HeroColor::Warning)
                                    .confirm_label(move || tr("Confirm", "确认"))
                                    .cancel_label(move || tr("Cancel", "取消"))
                                    .on_cancel(move || open.set(false))
                                    .on_confirm(move || open.set(false)),
                            )
                    },
                )
                .into_element(),
            )
        }
        "alert-dialog-placements" => {
            let open = signal(false);
            let place = signal("center");
            Some(preview_section("", r#"hero::alert_dialog().open(move || open.get()).title("Placement")"#, r#"<AlertDialog.Container placement="auto|top|center|bottom">...</AlertDialog.Container>"#, move || {
                view().flex_row().flex_wrap().gap_2()
                    .child(hero::button("Top").size(ButtonSize::Sm).variant(ButtonVariant::Secondary).on_press(move || { place.set("top"); open.set(true); }))
                    .child(hero::button("Center").size(ButtonSize::Sm).variant(ButtonVariant::Secondary).on_press(move || { place.set("center"); open.set(true); }))
                    .child(hero::button("Bottom").size(ButtonSize::Sm).variant(ButtonVariant::Secondary).on_press(move || { place.set("bottom"); open.set(true); }))
                    .child(hero::alert_dialog().open(move || open.get()).title(move || format!("{} ({})", tr("AlertDialog placement", "对话框位置"), place.get())).description(move || tr("Demonstrates dialog placement confirmation.", "展示警告对话框位置确认交互。")).status(HeroColor::Accent).confirm_label(move || tr("OK", "确定")).cancel_label(move || tr("Cancel", "取消")).on_cancel(move || open.set(false)).on_confirm(move || open.set(false)))
            }).into_element())
        }
        "alert-dialog-sizes" => {
            let open = signal(false);
            Some(preview_section("", r#"hero::alert_dialog().title("Confirm workspace upgrade").status(HeroColor::Accent)"#, r#"<AlertDialog.Container size="lg">...</AlertDialog.Container>"#, move || {
                view()
                    .child(hero::button(move || tr("Open sized dialog", "打开尺寸对话框")).size(ButtonSize::Sm).variant(ButtonVariant::Secondary).on_press(move || open.set(true)))
                    .child(hero::alert_dialog().open(move || open.get()).title(move || tr("Confirm workspace upgrade", "确认升级工作区")).description(move || tr("Upgrading unlocks unlimited seats and priority support.", "升级后将解锁无限席位与优先技术支持。")).status(HeroColor::Accent).confirm_label(move || tr("Upgrade", "立即升级")).cancel_label(move || tr("Cancel", "取消")).on_cancel(move || open.set(false)).on_confirm(move || open.set(false)))
            }).into_element())
        }
        "alert-dialog-controlled" => {
            let open = signal(false);
            let result = signal("None");
            Some(
                preview_section(
                    "",
                    r#"hero::alert_dialog().open(move || open.get()).on_confirm(...)"#,
                    r#"<AlertDialog isOpen={open} onOpenChange={setOpen}>...</AlertDialog>"#,
                    move || {
                        view()
                            .flex_row()
                            .items_center()
                            .gap_3()
                            .child(
                                hero::button(move || tr("Open Controlled", "打开受控对话框"))
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || open.set(true)),
                            )
                            .child(
                                text(move || {
                                    format!("{} {}", tr("Last action:", "上次操作:"), result.get())
                                })
                                .text_size(px(12.5))
                                .text_color(move || active_theme().muted),
                            )
                            .child(
                                hero::alert_dialog()
                                    .open(move || open.get())
                                    .title(move || tr("Controlled AlertDialog", "受控警告对话框"))
                                    .description(move || {
                                        tr(
                                            "Action state is tracked in a reactive signal.",
                                            "操作结果通过响应式信号实时追踪。",
                                        )
                                    })
                                    .status(HeroColor::Warning)
                                    .confirm_label(move || tr("Approve", "批准"))
                                    .cancel_label(move || tr("Cancel", "取消"))
                                    .on_cancel(move || {
                                        result.set("Cancelled");
                                        open.set(false);
                                    })
                                    .on_confirm(move || {
                                        result.set("Approved");
                                        open.set(false);
                                    }),
                            )
                    },
                )
                .into_element(),
            )
        }
        "alert-dialog-custom-icon" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::alert_dialog().status(HeroColor::Success).title("Backup complete")"#,
                    r#"<AlertDialog.Icon className="bg-success-soft text-success" />"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || tr("Open custom icon", "打开自定义图标"))
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::alert_dialog()
                                    .open(move || open.get())
                                    .title(move || tr("Backup complete", "备份已完成"))
                                    .description(move || {
                                        tr(
                                            "All workspace assets were archived safely.",
                                            "工作区全部资产已安全归档。",
                                        )
                                    })
                                    .status(HeroColor::Success)
                                    .confirm_label(move || tr("Done", "完成"))
                                    .cancel_label(move || tr("Close", "关闭"))
                                    .on_cancel(move || open.set(false))
                                    .on_confirm(move || open.set(false)),
                            )
                    },
                )
                .into_element(),
            )
        }
        "alert-dialog-custom-trigger" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// Chip trigger opening AlertDialog"#,
                    r#"<AlertDialog.Trigger><Chip>Delete key</Chip></AlertDialog.Trigger>"#,
                    move || {
                        view()
                            .child(
                                view()
                                    .role(AccessibilityRole::Button)
                                    .cursor_pointer()
                                    .on_press(move || open.set(true))
                                    .child(
                                        hero::chip(move || tr("Revoke API key", "吊销 API 密钥"))
                                            .color(hero::ChipColor::Danger)
                                            .variant(hero::ChipVariant::Soft),
                                    ),
                            )
                            .child(
                                hero::alert_dialog()
                                    .open(move || open.get())
                                    .title(move || tr("Revoke API key?", "确认吊销 API 密钥？"))
                                    .description(move || {
                                        tr(
                                            "Active requests using this key will fail immediately.",
                                            "使用此密钥的请求将立即失效。",
                                        )
                                    })
                                    .status(HeroColor::Danger)
                                    .confirm_label(move || tr("Revoke", "吊销"))
                                    .cancel_label(move || tr("Cancel", "取消"))
                                    .on_cancel(move || open.set(false))
                                    .on_confirm(move || open.set(false)),
                            )
                    },
                )
                .into_element(),
            )
        }
        "alert-dialog-custom-backdrop" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::alert_dialog().backdrop(BackdropVariant::Blur)"#,
                    r#"<AlertDialog.Backdrop variant="blur" />"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || tr("Open blur backdrop", "打开模糊遮罩"))
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::alert_dialog()
                                    .open(move || open.get())
                                    .backdrop(BackdropVariant::Blur)
                                    .title(move || tr("Blur Backdrop", "模糊背景遮罩"))
                                    .description(move || {
                                        tr(
                                            "Uses frosted blur-md backdrop over page content.",
                                            "在页面内容上叠加 blur-md 毛玻璃遮罩。",
                                        )
                                    })
                                    .status(HeroColor::Warning)
                                    .confirm_label(move || tr("Confirm", "确认"))
                                    .cancel_label(move || tr("Cancel", "取消"))
                                    .on_cancel(move || open.set(false))
                                    .on_confirm(move || open.set(false)),
                            )
                    },
                )
                .into_element(),
            )
        }
        "alert-dialog-dismiss-behavior" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// Non-dismissable AlertDialog (requires explicit button click)"#,
                    r#"<AlertDialog.Backdrop isDismissable={false} />"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || {
                                    tr("Open non-dismissable", "打开禁用外部关闭")
                                })
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Secondary)
                                .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::alert_dialog()
                                    .open(move || open.get())
                                    .title(move || tr("Terms updated", "服务条款已更新"))
                                    .description(move || {
                                        tr(
                                            "Please confirm or cancel explicitly to close.",
                                            "请点击确认或取消按钮以关闭对话框。",
                                        )
                                    })
                                    .status(HeroColor::Warning)
                                    .confirm_label(move || tr("Accept", "接受"))
                                    .cancel_label(move || tr("Decline", "拒绝"))
                                    .on_cancel(move || open.set(false))
                                    .on_confirm(move || open.set(false)),
                            )
                    },
                )
                .into_element(),
            )
        }
        "alert-dialog-close-methods" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// Close via Cancel, Confirm, or Escape"#,
                    r#"<AlertDialog.CloseTrigger />"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || tr("Open close methods", "打开多种关闭方式"))
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::alert_dialog()
                                    .open(move || open.get())
                                    .title(move || tr("Delete draft?", "删除草稿？"))
                                    .description(move || {
                                        tr(
                                            "Press Escape, click outside, or use footer buttons.",
                                            "支持按 Escape、点击遮罩或底部按钮关闭。",
                                        )
                                    })
                                    .status(HeroColor::Danger)
                                    .confirm_label(move || tr("Delete", "删除"))
                                    .cancel_label(move || tr("Keep", "保留"))
                                    .on_cancel(move || open.set(false))
                                    .on_confirm(move || open.set(false)),
                            )
                    },
                )
                .into_element(),
            )
        }
        "alert-dialog-custom-animations" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// Smooth reactive enter/exit animations"#,
                    r#"<AlertDialog.Dialog className="data-[entering]:scale-95" />"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || tr("Open animated dialog", "打开动画对话框"))
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::alert_dialog()
                                    .open(move || open.get())
                                    .backdrop(BackdropVariant::Blur)
                                    .title(move || tr("Smooth enter & exit", "平滑进出场动画"))
                                    .description(move || {
                                        tr(
                                            "Respects system reduce-motion preferences.",
                                            "自动遵循系统减弱动态效果偏好。",
                                        )
                                    })
                                    .status(HeroColor::Accent)
                                    .confirm_label(move || tr("Got it", "知道了"))
                                    .cancel_label(move || tr("Close", "关闭"))
                                    .on_cancel(move || open.set(false))
                                    .on_confirm(move || open.set(false)),
                            )
                    },
                )
                .into_element(),
            )
        }
        "alert-dialog-custom-portal" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// Native overlay() portal mounting"#,
                    r#"<AlertDialog.Backdrop UNSTABLE_portalContainer={ref.current} />"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || tr("Open portal dialog", "打开传送门对话框"))
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::alert_dialog()
                                    .open(move || open.get())
                                    .title(move || tr("Portal-mounted dialog", "传送门挂载对话框"))
                                    .description(move || {
                                        tr(
                                            "Rendered via NSH native overlay() above page flow.",
                                            "通过 NSH 原生 overlay() 渲染于页面流之上。",
                                        )
                                    })
                                    .status(HeroColor::Accent)
                                    .confirm_label(move || tr("OK", "确定"))
                                    .cancel_label(move || tr("Cancel", "取消"))
                                    .on_cancel(move || open.set(false))
                                    .on_confirm(move || open.set(false)),
                            )
                    },
                )
                .into_element(),
            )
        }
        "alert-dialog-custom-styles" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::alert_dialog().status(HeroColor::Danger).title("Styled AlertDialog")"#,
                    r#"<AlertDialog.Dialog className="rounded-3xl" />"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || {
                                    tr("Open styled dialog", "打开自定义样式对话框")
                                })
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::DangerSoft)
                                .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::alert_dialog()
                                    .open(move || open.get())
                                    .backdrop(BackdropVariant::Blur)
                                    .title(move || tr("Reset workspace?", "重置工作区？"))
                                    .description(move || {
                                        tr(
                                            "This clears cached state and local drafts.",
                                            "这将清除缓存状态与本地草稿。",
                                        )
                                    })
                                    .status(HeroColor::Danger)
                                    .confirm_label(move || tr("Reset", "重置"))
                                    .cancel_label(move || tr("Cancel", "取消"))
                                    .on_cancel(move || open.set(false))
                                    .on_confirm(move || open.set(false)),
                            )
                    },
                )
                .into_element(),
            )
        }
        _ => None,
    }
}

fn drawer_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "drawer-basic" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::drawer().open(move || open.get()).placement(DrawerPlacement::Right).title("Details")"#,
                    r#"<Drawer><Drawer.Content>...</Drawer.Content></Drawer>"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || tr("Open Drawer", "打开抽屉"))
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::drawer()
                                    .open(move || open.get())
                                    .placement(DrawerPlacement::Right)
                                    .size(340.0)
                                    .title(move || tr("Details", "详情面板"))
                                    .on_close(move || open.set(false))
                                    .child(text(move || tr("Drawer content slides smoothly in and out.", "抽屉内容支持平滑滑入与滑出动画。")).text_size(px(13.5))),
                            )
                    },
                )
                .into_element(),
            )
        }
        "drawer-placements" => {
            let pl = signal(DrawerPlacement::Right);
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::drawer().placement(DrawerPlacement::Left | Right | Top | Bottom)..."#,
                    r#"<Drawer placement="left|right|top|bottom">...</Drawer>"#,
                    move || {
                        let choices = [
                            ("Left", DrawerPlacement::Left),
                            ("Right", DrawerPlacement::Right),
                            ("Top", DrawerPlacement::Top),
                            ("Bottom", DrawerPlacement::Bottom),
                        ];
                        let mut row = view().flex_row().flex_wrap().justify_center().gap_2();
                        for (lbl, p) in choices {
                            row = row.child(
                                hero::button(lbl)
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || {
                                        pl.set(p);
                                        open.set(true);
                                    }),
                            );
                        }
                        view()
                            .child(row)
                            .child(
                                hero::drawer()
                                    .open(move || open.get())
                                    .placement(move || pl.get())
                                    .size(320.0)
                                    .title(move || tr("Drawer Placement", "抽屉弹出方向"))
                                    .on_close(move || open.set(false))
                                    .child(text(move || tr("Supports all 4 directions with slide enter/exit animation.", "支持上下左右四个方向滑入与滑出动画。")).text_size(px(13.5))),
                            )
                    },
                )
                .into_element(),
            )
        }
        "drawer-backdrop-variants" => {
            let open = signal(false);
            let bd = signal(BackdropVariant::Opaque);
            Some(
                preview_section(
                    "",
                    r#"hero::drawer().backdrop(BackdropVariant::Opaque | Blur | Transparent)"#,
                    r#"<Drawer.Backdrop variant="opaque|blur|transparent" />"#,
                    move || {
                        view()
                            .flex_row()
                            .flex_wrap()
                            .justify_center()
                            .gap_2()
                            .child(
                                hero::button("Opaque")
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || {
                                        bd.set(BackdropVariant::Opaque);
                                        open.set(true);
                                    }),
                            )
                            .child(
                                hero::button("Blur")
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || {
                                        bd.set(BackdropVariant::Blur);
                                        open.set(true);
                                    }),
                            )
                            .child(
                                hero::button("Transparent")
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || {
                                        bd.set(BackdropVariant::Transparent);
                                        open.set(true);
                                    }),
                            )
                            .child(
                                hero::drawer()
                                    .open(move || open.get())
                                    .backdrop(move || bd.get())
                                    .placement(DrawerPlacement::Right)
                                    .size(320.0)
                                    .title(move || match bd.get() {
                                        BackdropVariant::Opaque => {
                                            tr("Opaque Backdrop", "不透明遮罩（无模糊）")
                                        }
                                        BackdropVariant::Blur => {
                                            tr("Blur Backdrop", "模糊遮罩（blur-md）")
                                        }
                                        BackdropVariant::Transparent => {
                                            tr("Transparent Backdrop", "透明遮罩")
                                        }
                                    })
                                    .on_close(move || open.set(false))
                                    .child(
                                        text(move || {
                                            tr(
                                                "Exact match to HeroUI drawer.css modifiers.",
                                                "严格对照 HeroUI drawer.css 修饰符。",
                                            )
                                        })
                                        .text_size(px(13.5)),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "drawer-non-dismissable" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::drawer().open(move || open.get()).title("Required review")"#,
                    r#"<Drawer isDismissable={false}>...</Drawer>"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || {
                                    tr("Open Non-dismissable", "打开禁用遮罩关闭抽屉")
                                })
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Secondary)
                                .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::drawer()
                                    .open(move || open.get())
                                    .placement(DrawerPlacement::Right)
                                    .size(340.0)
                                    .title(move || tr("Required review", "必须确认"))
                                    .on_close(move || open.set(false))
                                    .child(
                                        view()
                                            .flex_col()
                                            .gap_3()
                                            .child(
                                                text(move || {
                                                    tr(
                                                        "Click Acknowledge to complete this step.",
                                                        "点击确认按钮完成此步骤。",
                                                    )
                                                })
                                                .text_size(px(13.5)),
                                            )
                                            .child(
                                                hero::button(move || tr("Acknowledge", "确认"))
                                                    .size(ButtonSize::Sm)
                                                    .on_press(move || open.set(false)),
                                            ),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "drawer-scrollable-content" => {
            let open = signal(false);
            Some(preview_section("", r#"hero::drawer().title("Release notes").child(scroll_list)"#, r#"<Drawer><Drawer.Body className="overflow-y-auto">...</Drawer.Body></Drawer>"#, move || {
                view()
                    .child(hero::button(move || tr("Open Scrollable Drawer", "打开可滚动抽屉")).size(ButtonSize::Sm).variant(ButtonVariant::Secondary).on_press(move || open.set(true)))
                    .child(hero::drawer().open(move || open.get()).placement(DrawerPlacement::Right).size(340.0).title(move || tr("Release notes", "更新日志")).on_close(move || open.set(false)).child({
                        let mut col = view().flex_col().gap_2();
                        for i in 1..=14 {
                            col = col.child(text(format!("v3.2.{i} — Component polish and motion updates")).text_size(px(13.0)).text_color(move || active_theme().muted));
                        }
                        col
                    }))
            }).into_element())
        }
        "drawer-controlled" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::drawer().open(move || open.get())"#,
                    r#"<Drawer isOpen={open} onOpenChange={setOpen}>...</Drawer>"#,
                    move || {
                        view()
                            .flex_row()
                            .items_center()
                            .gap_3()
                            .child(
                                hero::button(move || {
                                    if open.get() {
                                        tr("Close Drawer", "关闭抽屉")
                                    } else {
                                        tr("Open Drawer", "打开抽屉")
                                    }
                                })
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Secondary)
                                .on_press(move || open.update(|v| *v = !*v)),
                            )
                            .child(
                                text(move || {
                                    if open.get() {
                                        tr("State: open", "状态：已打开")
                                    } else {
                                        tr("State: closed", "状态：已关闭")
                                    }
                                })
                                .text_size(px(12.5))
                                .text_color(move || active_theme().muted),
                            )
                            .child(
                                hero::drawer()
                                    .open(move || open.get())
                                    .placement(DrawerPlacement::Right)
                                    .size(320.0)
                                    .title(move || tr("Controlled Drawer", "受控抽屉"))
                                    .on_close(move || open.set(false))
                                    .child(
                                        text(move || {
                                            tr(
                                                "Controlled via external signal.",
                                                "通过外部响应式信号控制。",
                                            )
                                        })
                                        .text_size(px(13.5)),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "drawer-with-form" => {
            let open = signal(false);
            let name = signal("heroui-nsh".to_string());
            Some(
                preview_section(
                    "",
                    r#"hero::drawer().title("Edit settings").child(form)"#,
                    r#"<Drawer><Drawer.Body><TextField /></Drawer.Body></Drawer>"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || tr("Edit Settings", "编辑设置"))
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::drawer()
                                    .open(move || open.get())
                                    .placement(DrawerPlacement::Right)
                                    .size(360.0)
                                    .title(move || tr("Edit settings", "编辑设置"))
                                    .on_close(move || open.set(false))
                                    .child(
                                        view()
                                            .flex_col()
                                            .gap_3()
                                            .child(hero::label(move || {
                                                tr("Project name", "项目名称")
                                            }))
                                            .child(
                                                hero::input_field()
                                                    .value(move || name.get())
                                                    .on_change(move |ev: &InputEvent| {
                                                        if let InputEvent::Change { value } = ev {
                                                            name.set(value.to_string());
                                                        }
                                                    }),
                                            )
                                            .child(
                                                hero::button(move || tr("Save", "保存"))
                                                    .size(ButtonSize::Sm)
                                                    .on_press(move || open.set(false)),
                                            ),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "drawer-navigation" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::drawer().placement(DrawerPlacement::Left).title("Navigation")"#,
                    r#"<Drawer placement="left">...</Drawer>"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || tr("Open Navigation", "打开导航抽屉"))
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::drawer()
                                    .open(move || open.get())
                                    .placement(DrawerPlacement::Left)
                                    .size(280.0)
                                    .title(move || tr("Navigation", "导航菜单"))
                                    .on_close(move || open.set(false))
                                    .child(
                                        view()
                                            .flex_col()
                                            .gap_2()
                                            .child(
                                                hero::button(move || tr("Overview", "概览"))
                                                    .variant(ButtonVariant::Ghost)
                                                    .size(ButtonSize::Sm)
                                                    .on_press(move || open.set(false)),
                                            )
                                            .child(
                                                hero::button(move || tr("Components", "组件"))
                                                    .variant(ButtonVariant::Ghost)
                                                    .size(ButtonSize::Sm)
                                                    .on_press(move || open.set(false)),
                                            )
                                            .child(
                                                hero::button(move || tr("Handbook", "手册"))
                                                    .variant(ButtonVariant::Ghost)
                                                    .size(ButtonSize::Sm)
                                                    .on_press(move || open.set(false)),
                                            ),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "drawer-custom-styles" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::drawer().backdrop(BackdropVariant::Blur).title("Styled Drawer")"#,
                    r#"<Drawer.Dialog className="rounded-l-3xl" />"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || {
                                    tr("Open Styled Drawer", "打开自定义样式抽屉")
                                })
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Secondary)
                                .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::drawer()
                                    .open(move || open.get())
                                    .backdrop(BackdropVariant::Blur)
                                    .placement(DrawerPlacement::Right)
                                    .size(340.0)
                                    .title(move || tr("Styled Drawer", "自定义样式抽屉"))
                                    .on_close(move || open.set(false))
                                    .child(
                                        text(move || {
                                            tr(
                                                "Uses frosted blur backdrop and slide transition.",
                                                "启用毛玻璃模糊遮罩与平滑滑出过渡。",
                                            )
                                        })
                                        .text_size(px(13.5)),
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

fn modal_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "modal-default" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::modal()
    .open(move || open.get())
    .max_width(360.0)
    .title("Welcome to HeroUI")"#,
                    r#"<Modal>
  <Button variant="secondary">Open Modal</Button>
  <Modal.Backdrop><Modal.Container>
    <Modal.Dialog className="sm:max-w-[360px]">
      <Modal.Heading>Welcome to HeroUI</Modal.Heading>
      ...
    </Modal.Dialog>
  </Modal.Container></Modal.Backdrop>
</Modal>"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || tr("Open Modal", "打开模态框"))
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::modal()
                                    .open(move || open.get())
                                    .max_width(360.0)
                                    .title(move || tr("Welcome to HeroUI", "欢迎使用 HeroUI"))
                                    .description(move || {
                                        tr(
                                            "A beautiful, fast, and modern UI library for building accessible and customizable applications with ease.",
                                            "美观、快速且现代的 UI 组件库，让你轻松构建无障碍且高度可定制的应用。",
                                        )
                                    })
                                    .on_close(move || open.set(false))
                                    .child(
                                        hero::button(move || tr("Continue", "继续"))
                                            .full_width(true)
                                            .on_press(move || open.set(false)),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "modal-sizes" => {
            let open = signal(false);
            let mw = signal(440.0_f32);
            let label = signal("Md");
            Some(
                preview_section(
                    "",
                    r#"hero::modal().max_width(360.0 | 440.0 | 560.0 | 720.0 | 960.0)"#,
                    r#"<Modal.Container size="xs|sm|md|lg|cover|full">...</Modal.Container>"#,
                    move || {
                        let sizes = [
                            ("Xs", 320.0_f32),
                            ("Sm", 384.0_f32),
                            ("Md", 448.0_f32),
                            ("Lg", 560.0_f32),
                            ("Cover", 760.0_f32),
                            ("Full", 960.0_f32),
                        ];
                        let mut row = view().flex_row().flex_wrap().justify_center().gap_3();
                        for (lbl, w) in sizes {
                            row = row.child(
                                hero::button(lbl)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || {
                                        label.set(lbl);
                                        mw.set(w);
                                        open.set(true);
                                    }),
                            );
                        }
                        view().child(row).child(
                            hero::modal()
                                .open(move || open.get())
                                .max_width(move || mw.get())
                                .title(move || format!("Size: {}", label.get()))
                                .description(move || {
                                    tr(
                                        "Adapts cleanly across mobile and desktop viewports.",
                                        "在移动端和桌面端视口下自动适配尺寸。",
                                    )
                                })
                                .on_close(move || open.set(false))
                                .child(
                                    hero::button(move || tr("Continue", "继续"))
                                        .full_width(true)
                                        .on_press(move || open.set(false)),
                                ),
                        )
                    },
                )
                .into_element(),
            )
        }
        "modal-backdrop-variants" => {
            let open = signal(false);
            let bd = signal(BackdropVariant::Opaque);
            Some(
                preview_section(
                    "",
                    r#"hero::modal().backdrop(BackdropVariant::Opaque | Blur | Transparent)"#,
                    r#"<Modal.Backdrop variant="opaque|blur|transparent" />"#,
                    move || {
                        view()
                            .flex_row()
                            .flex_wrap()
                            .justify_center()
                            .gap_2()
                            .child(
                                hero::button("Opaque")
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || {
                                        bd.set(BackdropVariant::Opaque);
                                        open.set(true);
                                    }),
                            )
                            .child(
                                hero::button("Blur")
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || {
                                        bd.set(BackdropVariant::Blur);
                                        open.set(true);
                                    }),
                            )
                            .child(
                                hero::button("Transparent")
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || {
                                        bd.set(BackdropVariant::Transparent);
                                        open.set(true);
                                    }),
                            )
                            .child(
                                hero::modal()
                                    .open(move || open.get())
                                    .backdrop(move || bd.get())
                                    .title(move || match bd.get() {
                                        BackdropVariant::Opaque => tr(
                                            "Opaque Backdrop (default)",
                                            "不透明遮罩（默认，无模糊）",
                                        ),
                                        BackdropVariant::Blur => {
                                            tr("Blur Backdrop", "模糊遮罩（blur-md）")
                                        }
                                        BackdropVariant::Transparent => {
                                            tr("Transparent Backdrop", "透明遮罩（无变暗无模糊）")
                                        }
                                    })
                                    .description(move || {
                                        tr(
                                            "Exact match to HeroUI modal.css modifiers.",
                                            "严格对照 HeroUI modal.css 修饰符。",
                                        )
                                    })
                                    .on_close(move || open.set(false))
                                    .child(
                                        view().flex_row().justify_end().child(
                                            hero::button(move || tr("Close", "关闭"))
                                                .size(ButtonSize::Sm)
                                                .variant(ButtonVariant::Secondary)
                                                .on_press(move || open.set(false)),
                                        ),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "modal-placements" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::modal().open(move || open.get()).title("Placement")"#,
                    r#"<Modal.Container placement="auto|top|center|bottom" />"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || tr("Open placement Modal", "打开位置模态框"))
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::modal()
                                    .open(move || open.get())
                                    .title(move || tr("Modal placement", "模态框位置"))
                                    .description(move || {
                                        tr(
                                            "Centered native overlay portal with backdrop dim.",
                                            "居中原生 overlay 传送门与遮罩变暗。",
                                        )
                                    })
                                    .on_close(move || open.set(false))
                                    .child(
                                        hero::button(move || tr("Close", "关闭"))
                                            .size(ButtonSize::Sm)
                                            .on_press(move || open.set(false)),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "modal-scroll-comparison" => {
            let open = signal(false);
            Some(preview_section("", r#"hero::modal().title("Terms").child(scroll_content)"#, r#"<Modal.Container scroll="inside|outside" />"#, move || {
                view().child(hero::button(move || tr("Open scrollable Modal", "打开滚动模态框")).size(ButtonSize::Sm).variant(ButtonVariant::Secondary).on_press(move || open.set(true))).child(hero::modal().open(move || open.get()).title(move || tr("Scrollable content", "可滚动内容")).description(move || tr("Inside scroll comparison.", "内部滚动展示。")).on_close(move || open.set(false)).child({
                    let mut col = view().flex_col().gap_2();
                    for i in 1..=8 {
                        col = col.child(text(format!("Section {i}: Accessible modal dialogs trap focus and close on Escape.")).text_size(px(13.0)).text_color(move || active_theme().muted));
                    }
                    col.child(hero::button(move || tr("Close", "关闭")).size(ButtonSize::Sm).on_press(move || open.set(false)))
                }))
            }).into_element())
        }
        "modal-controlled" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::modal().open(move || open.get())"#,
                    r#"<Modal isOpen={open} onOpenChange={setOpen}>...</Modal>"#,
                    move || {
                        view()
                            .flex_row()
                            .items_center()
                            .gap_3()
                            .child(
                                hero::button(move || tr("Toggle Modal", "切换模态框"))
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || open.update(|v| *v = !*v)),
                            )
                            .child(
                                text(move || {
                                    if open.get() {
                                        tr("Open", "已打开")
                                    } else {
                                        tr("Closed", "已关闭")
                                    }
                                })
                                .text_size(px(12.5))
                                .text_color(move || active_theme().muted),
                            )
                            .child(
                                hero::modal()
                                    .open(move || open.get())
                                    .title(move || tr("Controlled Modal", "受控模态框"))
                                    .description(move || {
                                        tr(
                                            "State synced via reactive signal.",
                                            "状态通过响应式信号同步。",
                                        )
                                    })
                                    .on_close(move || open.set(false))
                                    .child(
                                        hero::button(move || tr("Done", "完成"))
                                            .size(ButtonSize::Sm)
                                            .on_press(move || open.set(false)),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "modal-with-form" => {
            let open = signal(false);
            let email = signal(String::new());
            Some(
                preview_section(
                    "",
                    r#"hero::modal().title("Subscribe").child(form)"#,
                    r#"<Modal><Modal.Body><Form>...</Form></Modal.Body></Modal>"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || tr("Open form Modal", "打开表单模态框"))
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::modal()
                                    .open(move || open.get())
                                    .title(move || tr("Invite teammate", "邀请成员"))
                                    .description(move || {
                                        tr(
                                            "Send an invitation link via email.",
                                            "通过邮箱发送邀请链接。",
                                        )
                                    })
                                    .on_close(move || open.set(false))
                                    .child(
                                        view()
                                            .flex_col()
                                            .gap_3()
                                            .child(hero::label(move || tr("Email", "邮箱")))
                                            .child(
                                                hero::input_field()
                                                    .placeholder("user@example.com")
                                                    .value(move || email.get())
                                                    .on_change(move |ev: &InputEvent| {
                                                        if let InputEvent::Change { value } = ev {
                                                            email.set(value.to_string());
                                                        }
                                                    }),
                                            )
                                            .child(
                                                hero::button(move || tr("Send Invite", "发送邀请"))
                                                    .size(ButtonSize::Sm)
                                                    .on_press(move || open.set(false)),
                                            ),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "modal-custom-trigger" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// Chip trigger opening Modal"#,
                    r#"<Modal.Trigger><Chip>View details</Chip></Modal.Trigger>"#,
                    move || {
                        view()
                            .child(
                                view()
                                    .role(AccessibilityRole::Button)
                                    .cursor_pointer()
                                    .on_press(move || open.set(true))
                                    .child(
                                        hero::chip(move || tr("View details", "查看详情"))
                                            .color(hero::ChipColor::Accent)
                                            .variant(hero::ChipVariant::Soft),
                                    ),
                            )
                            .child(
                                hero::modal()
                                    .open(move || open.get())
                                    .title(move || tr("Custom trigger", "自定义触发器"))
                                    .description(move || {
                                        tr(
                                            "Opened by pressing a Chip element.",
                                            "通过点击 Chip 组件打开。",
                                        )
                                    })
                                    .on_close(move || open.set(false))
                                    .child(
                                        hero::button(move || tr("Close", "关闭"))
                                            .size(ButtonSize::Sm)
                                            .on_press(move || open.set(false)),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "modal-custom-backdrop" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::modal().backdrop(BackdropVariant::Blur)"#,
                    r#"<Modal.Backdrop variant="blur" />"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || tr("Open blur Modal", "打开模糊背景模态框"))
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::modal()
                                    .open(move || open.get())
                                    .backdrop(BackdropVariant::Blur)
                                    .title(move || tr("Frosted backdrop", "毛玻璃模糊遮罩"))
                                    .description(move || {
                                        tr(
                                            "backdrop_blur(12px) over page background.",
                                            "在背景上叠加 12px 模糊遮罩。",
                                        )
                                    })
                                    .on_close(move || open.set(false))
                                    .child(
                                        hero::button(move || tr("Close", "关闭"))
                                            .size(ButtonSize::Sm)
                                            .on_press(move || open.set(false)),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "modal-dismiss-behavior" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// Explicit dismiss behavior"#,
                    r#"<Modal.Backdrop isDismissable={false} />"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || {
                                    tr("Open dismiss behavior", "打开关闭行为示例")
                                })
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Secondary)
                                .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::modal()
                                    .open(move || open.get())
                                    .title(move || tr("Unsaved changes", "未保存的更改"))
                                    .description(move || {
                                        tr(
                                            "Confirm before leaving this view.",
                                            "离开当前视图前请确认操作。",
                                        )
                                    })
                                    .on_close(move || open.set(false))
                                    .child(
                                        view()
                                            .flex_row()
                                            .gap_2()
                                            .justify_end()
                                            .child(
                                                hero::button(move || tr("Stay", "留在此页"))
                                                    .size(ButtonSize::Sm)
                                                    .variant(ButtonVariant::Secondary)
                                                    .on_press(move || open.set(false)),
                                            )
                                            .child(
                                                hero::button(move || tr("Discard", "放弃更改"))
                                                    .size(ButtonSize::Sm)
                                                    .variant(ButtonVariant::DangerSoft)
                                                    .on_press(move || open.set(false)),
                                            ),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "modal-close-methods" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// Escape, backdrop click, or button close"#,
                    r#"<Modal.CloseTrigger />"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || tr("Open close methods", "打开多种关闭方式"))
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::modal()
                                    .open(move || open.get())
                                    .title(move || tr("Close methods", "关闭方式"))
                                    .description(move || {
                                        tr(
                                            "Supports Escape, backdrop click, and footer button.",
                                            "支持 Escape、遮罩点击与底部按钮关闭。",
                                        )
                                    })
                                    .on_close(move || open.set(false))
                                    .child(
                                        hero::button(move || tr("Close", "关闭"))
                                            .size(ButtonSize::Sm)
                                            .on_press(move || open.set(false)),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "modal-custom-animations" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// Animated enter/exit modal"#,
                    r#"<Modal.Dialog className="data-[entering]:scale-95" />"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || tr("Open animated Modal", "打开动画模态框"))
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::modal()
                                    .open(move || open.get())
                                    .backdrop(BackdropVariant::Blur)
                                    .title(move || tr("Animated Modal", "动画模态框"))
                                    .description(move || {
                                        tr(
                                            "Uses reactive pop/fade enter and exit transitions.",
                                            "使用响应式缩放与淡入淡出进出场过渡。",
                                        )
                                    })
                                    .on_close(move || open.set(false))
                                    .child(
                                        hero::button(move || tr("Close", "关闭"))
                                            .size(ButtonSize::Sm)
                                            .on_press(move || open.set(false)),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "modal-custom-portal" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// Native overlay() portal"#,
                    r#"<Modal.Backdrop UNSTABLE_portalContainer={ref.current} />"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || tr("Open portal Modal", "打开传送门模态框"))
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::modal()
                                    .open(move || open.get())
                                    .title(move || tr("Portal Modal", "传送门模态框"))
                                    .description(move || {
                                        tr(
                                            "Mounted outside scrolling ancestors via overlay().",
                                            "通过 overlay() 挂载在滚动祖先容器之外。",
                                        )
                                    })
                                    .on_close(move || open.set(false))
                                    .child(
                                        hero::button(move || tr("Close", "关闭"))
                                            .size(ButtonSize::Sm)
                                            .on_press(move || open.set(false)),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "modal-custom-styles" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::modal().backdrop(BackdropVariant::Blur).title("Styled Modal")"#,
                    r#"<Modal.Dialog className="rounded-3xl" />"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || {
                                    tr("Open styled Modal", "打开自定义样式模态框")
                                })
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Primary)
                                .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::modal()
                                    .open(move || open.get())
                                    .backdrop(BackdropVariant::Blur)
                                    .title(move || tr("Styled Modal", "自定义样式模态框"))
                                    .description(move || {
                                        tr(
                                            "Matches overlay radius and shadow tokens.",
                                            "严格匹配 overlay 圆角与阴影令牌。",
                                        )
                                    })
                                    .on_close(move || open.set(false))
                                    .child(
                                        hero::button(move || tr("Awesome", "太棒了"))
                                            .size(ButtonSize::Sm)
                                            .on_press(move || open.set(false)),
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

fn popover_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "popover-basic" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::popover().open(move || open.get()).title("Quick Info")"#,
                    r#"<Popover><Popover.Trigger>Info</Popover.Trigger><Popover.Content>...</Popover.Content></Popover>"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(
                                hero::button(move || tr("Toggle Popover", "切换弹出框"))
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || open.update(|v| *v = !*v)),
                            )
                            .child(
                                hero::popover()
                                    .open(move || open.get())
                                    .title(move || tr("Quick Info", "快捷说明"))
                                    .child(text(move || tr("Contextual panel with smooth enter/exit animation.", "支持平滑进出动画的上下文弹出面板。")).text_size(px(13.0))),
                            )
                    },
                )
                .into_element(),
            )
        }
        "popover-with-arrow" => {
            let open = signal(false);
            Some(preview_section("", r#"hero::popover().open(move || open.get()).title("With Arrow")"#, r#"<Popover><Popover.Content><Popover.Arrow />...</Popover.Content></Popover>"#, move || {
                view().flex_col().items_center().gap_2()
                    .child(hero::button(move || tr("Toggle Arrow Popover", "切换带箭头弹出框")).size(ButtonSize::Sm).variant(ButtonVariant::Secondary).on_press(move || open.update(|v| *v = !*v)))
                    .child(hero::popover().open(move || open.get()).title(move || tr("With Arrow", "带箭头提示")).child(text(move || tr("Contextual popover anchored cleanly to its trigger.", "清晰锚定于触发按钮的上下文弹出框。")).text_size(px(13.0))))
            }).into_element())
        }
        "popover-interactive" => {
            let open = signal(false);
            let note = signal(String::new());
            Some(preview_section("", r#"hero::popover().open(move || open.get()).child(form)"#, r#"<Popover><Popover.Dialog><Input /><Button>Save</Button></Popover.Dialog></Popover>"#, move || {
                view().flex_col().items_center().gap_2()
                    .child(hero::button(move || tr("Add Note", "添加备注")).size(ButtonSize::Sm).variant(ButtonVariant::Secondary).on_press(move || open.update(|v| *v = !*v)))
                    .child(hero::popover().open(move || open.get()).title(move || tr("Quick Note", "快速备注")).child(view().flex_col().gap_2().child(hero::input_field().placeholder(move || tr("Quick note...", "快速备注...")).value(move || note.get()).on_change(move |ev: &InputEvent| { if let InputEvent::Change { value } = ev { note.set(value.to_string()); } })).child(hero::button(move || tr("Save", "保存")).size(ButtonSize::Sm).on_press(move || open.set(false)))))
            }).into_element())
        }
        "popover-placement" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::popover().open(move || open.get()).title("Placement")"#,
                    r#"<Popover.Content placement="top|bottom|left|right" />"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(
                                hero::button(move || tr("Show Placement", "显示定位弹出框"))
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || open.update(|v| *v = !*v)),
                            )
                            .child(
                                hero::popover()
                                    .open(move || open.get())
                                    .title(move || tr("Anchored Bottom", "底部锚定"))
                                    .child(
                                        text(move || {
                                            tr(
                                                "Positioned relative to the trigger button.",
                                                "相对于触发按钮自动定位。",
                                            )
                                        })
                                        .text_size(px(13.0)),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "popover-render-function" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::popover().open(move || open.get()).title("Custom")"#,
                    r#"<Popover render={(props) => <div {...props} />} />"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(
                                hero::button(move || tr("Open Popover", "打开弹出框"))
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || open.update(|v| *v = !*v)),
                            )
                            .child(
                                hero::popover()
                                    .open(move || open.get())
                                    .title(move || tr("Render Function", "渲染函数"))
                                    .child(
                                        text(move || {
                                            tr(
                                                "Composable contextual overlay panel.",
                                                "可组合的上下文浮层面板。",
                                            )
                                        })
                                        .text_size(px(13.0)),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "popover-custom-styles" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::popover().open(move || open.get()).title("Styled Popover")"#,
                    r#"<Popover.Dialog className="rounded-2xl shadow-lg" />"#,
                    move || {
                        view()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(
                                hero::button(move || tr("Open Styled", "打开自定义样式"))
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || open.update(|v| *v = !*v)),
                            )
                            .child(
                                hero::popover()
                                    .open(move || open.get())
                                    .title(move || tr("Styled Popover", "自定义样式弹出框"))
                                    .child(
                                        text(move || {
                                            tr(
                                                "Matches overlay tokens and shadow elevation.",
                                                "匹配浮层圆角与阴影令牌。",
                                            )
                                        })
                                        .text_size(px(13.0)),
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

fn sheet_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "sheet-basic" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::sheet().open(move || open.get()).title("Share Document")"#,
                    r#"<Sheet><Sheet.Content>...</Sheet.Content></Sheet>"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || tr("Open Sheet", "打开底部表单"))
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::sheet()
                                    .open(move || open.get())
                                    .title(move || tr("Share Document", "分享文档"))
                                    .on_close(move || open.set(false))
                                    .child(
                                        view()
                                            .flex_row()
                                            .gap_2()
                                            .child(
                                                hero::button(move || tr("Copy Link", "复制链接"))
                                                    .size(ButtonSize::Sm)
                                                    .on_press(move || open.set(false)),
                                            )
                                            .child(
                                                hero::button(move || tr("Close", "关闭"))
                                                    .variant(ButtonVariant::Ghost)
                                                    .size(ButtonSize::Sm)
                                                    .on_press(move || open.set(false)),
                                            ),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "sheet-backdrop-variants" => {
            let open = signal(false);
            let bd = signal(BackdropVariant::Opaque);
            Some(
                preview_section(
                    "",
                    r#"hero::sheet().backdrop(BackdropVariant::Opaque | Blur | Transparent)"#,
                    r#"<Sheet.Backdrop variant="opaque|blur|transparent" />"#,
                    move || {
                        view()
                            .flex_row()
                            .flex_wrap()
                            .justify_center()
                            .gap_2()
                            .child(
                                hero::button("Opaque")
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || {
                                        bd.set(BackdropVariant::Opaque);
                                        open.set(true);
                                    }),
                            )
                            .child(
                                hero::button("Blur")
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || {
                                        bd.set(BackdropVariant::Blur);
                                        open.set(true);
                                    }),
                            )
                            .child(
                                hero::button("Transparent")
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || {
                                        bd.set(BackdropVariant::Transparent);
                                        open.set(true);
                                    }),
                            )
                            .child(
                                hero::sheet()
                                    .open(move || open.get())
                                    .backdrop(move || bd.get())
                                    .title(move || match bd.get() {
                                        BackdropVariant::Opaque => tr(
                                            "Opaque Backdrop (default)",
                                            "不透明遮罩（默认，无模糊）",
                                        ),
                                        BackdropVariant::Blur => tr(
                                            "Blur Backdrop (sheet blur-sm, no dim)",
                                            "模糊遮罩（sheet blur-sm，无变暗）",
                                        ),
                                        BackdropVariant::Transparent => {
                                            tr("Transparent Backdrop", "透明遮罩")
                                        }
                                    })
                                    .on_close(move || open.set(false))
                                    .child(
                                        hero::button(move || tr("Done", "完成"))
                                            .size(ButtonSize::Sm)
                                            .on_press(move || open.set(false)),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "sheet-placements" => {
            let active = signal(None::<hero::DrawerPlacement>);
            Some(
                preview_section(
                    "",
                    r#"hero::sheet()
    .open(move || active.get().is_some())
    .placement(move || active.get().unwrap_or(DrawerPlacement::Bottom))
    .title("Sheet Placement")"#,
                    r#"<Sheet placement="top|bottom|left|right">...</Sheet>"#,
                    move || {
                        let btn = |pl: hero::DrawerPlacement, en: &'static str, zh: &'static str| {
                            hero::button(move || tr(en, zh))
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Secondary)
                                .on_press(move || active.set(Some(pl)))
                        };
                        view()
                            .flex_row()
                            .flex_wrap()
                            .gap_2()
                            .child(btn(hero::DrawerPlacement::Top, "Top", "顶部"))
                            .child(btn(hero::DrawerPlacement::Bottom, "Bottom", "底部"))
                            .child(btn(hero::DrawerPlacement::Left, "Left", "左侧"))
                            .child(btn(hero::DrawerPlacement::Right, "Right", "右侧"))
                            .child(
                                hero::sheet()
                                    .open(move || active.get().is_some())
                                    .placement(move || active.get().unwrap_or(hero::DrawerPlacement::Bottom))
                                    .title(move || match active.get().unwrap_or(hero::DrawerPlacement::Bottom) {
                                        hero::DrawerPlacement::Top => tr("Top Sheet", "顶部面板"),
                                        hero::DrawerPlacement::Bottom => tr("Bottom Sheet", "底部面板"),
                                        hero::DrawerPlacement::Left => tr("Left Sheet", "左侧面板"),
                                        hero::DrawerPlacement::Right => tr("Right Sheet", "右侧面板"),
                                    })
                                    .on_close(move || active.set(None))
                                    .child(
                                        view()
                                            .flex_col()
                                            .gap_3()
                                            .child(text(move || tr("Slides in from the chosen edge with smooth easing.", "从所选边缘平滑滑入。")).text_size(px(13.5)).text_color(move || active_theme().muted))
                                            .child(hero::button(move || tr("Close", "关闭")).size(ButtonSize::Sm).on_press(move || active.set(None))),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "sheet-detached" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::sheet().detached(true).open(move || open.get()).title("Detached Sheet")"#,
                    r#"<Sheet isDetached>...</Sheet>"#,
                    move || {
                        view()
                            .child(hero::button(move || tr("Open Detached Sheet", "打开悬浮面板")).size(ButtonSize::Sm).variant(ButtonVariant::Secondary).on_press(move || open.set(true)))
                            .child(
                                hero::sheet()
                                    .detached(true)
                                    .open(move || open.get())
                                    .title(move || tr("Detached Sheet", "悬浮面板"))
                                    .on_close(move || open.set(false))
                                    .child(
                                        view()
                                            .flex_col()
                                            .gap_3()
                                            .child(text(move || tr("Detached sheets float 8px from the viewport edges with rounded corners on all sides.", "悬浮面板四周保留 8px 间距并拥有完整圆角。")).text_size(px(13.5)).text_color(move || active_theme().muted))
                                            .child(hero::button(move || tr("Done", "完成")).size(ButtonSize::Sm).on_press(move || open.set(false))),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "sheet-with-form" => {
            let open = signal(false);
            let title_val = signal(String::new());
            let note_val = signal(String::new());
            Some(
                preview_section(
                    "",
                    r#"hero::sheet().open(move || open.get()).title("Create note")
    .child(hero::input_field().placeholder("Title"))"#,
                    r#"<Sheet><form>...</form></Sheet>"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || tr("Create note", "新建笔记"))
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::sheet()
                                    .open(move || open.get())
                                    .title(move || tr("Create note", "新建笔记"))
                                    .on_close(move || open.set(false))
                                    .child(
                                        view()
                                            .flex_col()
                                            .gap_3()
                                            .child(
                                                hero::input_field()
                                                    .value(move || title_val.get())
                                                    .placeholder(move || {
                                                        tr("Note title", "笔记标题")
                                                    })
                                                    .on_change(move |ev: &hero::InputEvent| {
                                                        if let hero::InputEvent::Change { value } =
                                                            ev
                                                        {
                                                            title_val.set(value.clone());
                                                        }
                                                    }),
                                            )
                                            .child(
                                                hero::text_area()
                                                    .value(move || note_val.get())
                                                    .placeholder(move || {
                                                        tr("Write details...", "输入详情...")
                                                    })
                                                    .on_change(move |ev: &hero::InputEvent| {
                                                        if let hero::InputEvent::Change { value } =
                                                            ev
                                                        {
                                                            note_val.set(value.clone());
                                                        }
                                                    }),
                                            )
                                            .child(
                                                view()
                                                    .flex_row()
                                                    .justify_end()
                                                    .gap_2()
                                                    .child(
                                                        hero::button(move || tr("Cancel", "取消"))
                                                            .size(ButtonSize::Sm)
                                                            .variant(ButtonVariant::Tertiary)
                                                            .on_press(move || open.set(false)),
                                                    )
                                                    .child(
                                                        hero::button(move || tr("Save", "保存"))
                                                            .size(ButtonSize::Sm)
                                                            .on_press(move || open.set(false)),
                                                    ),
                                            ),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "sheet-snap-points" => {
            let open = signal(false);
            let snap = signal("50%");
            Some(
                preview_section(
                    "",
                    r#"hero::sheet().open(move || open.get()).title("Snap points")"#,
                    r#"<Sheet snapPoints={[0.3, 0.5, 0.9]}>...</Sheet>"#,
                    move || {
                        view()
                            .flex_row()
                            .flex_wrap()
                            .gap_2()
                            .child(
                                hero::button("30%")
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || {
                                        snap.set("30%");
                                        open.set(true);
                                    }),
                            )
                            .child(
                                hero::button("50%")
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || {
                                        snap.set("50%");
                                        open.set(true);
                                    }),
                            )
                            .child(
                                hero::button("90%")
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || {
                                        snap.set("90%");
                                        open.set(true);
                                    }),
                            )
                            .child(
                                hero::sheet()
                                    .open(move || open.get())
                                    .title(move || {
                                        format!("{} ({})", tr("Snap point", "吸附档位"), snap.get())
                                    })
                                    .on_close(move || open.set(false))
                                    .child(
                                        hero::button(move || tr("Done", "完成"))
                                            .size(ButtonSize::Sm)
                                            .on_press(move || open.set(false)),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "sheet-snap-points-sequential" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::sheet().title("Sequential snap points")"#,
                    r#"<Sheet snapPoints={[0.25, 0.5, 0.85]} sequential>...</Sheet>"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || {
                                    tr("Open sequential Sheet", "打开顺序吸附面板")
                                })
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Secondary)
                                .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::sheet()
                                    .open(move || open.get())
                                    .title(move || tr("Sequential snap", "顺序吸附档位"))
                                    .on_close(move || open.set(false))
                                    .child(
                                        text(move || {
                                            tr(
                                                "Steps smoothly across snap points.",
                                                "在多个吸附高度之间平滑切换。",
                                            )
                                        })
                                        .text_size(px(13.5))
                                        .text_color(move || active_theme().muted),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "sheet-snap-points-custom-fade" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::sheet().backdrop(BackdropVariant::Blur).title("Custom fade")"#,
                    r#"<Sheet fadeFromIndex={1}>...</Sheet>"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || {
                                    tr("Open custom fade Sheet", "打开自定义渐隐面板")
                                })
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Secondary)
                                .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::sheet()
                                    .open(move || open.get())
                                    .backdrop(BackdropVariant::Blur)
                                    .title(move || tr("Custom backdrop fade", "自定义遮罩渐隐"))
                                    .on_close(move || open.set(false))
                                    .child(
                                        hero::button(move || tr("Close", "关闭"))
                                            .size(ButtonSize::Sm)
                                            .on_press(move || open.set(false)),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "sheet-non-dismissable" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::sheet().title("Required action")"#,
                    r#"<Sheet isDismissable={false}>...</Sheet>"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || tr("Open required Sheet", "打开必选面板"))
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::sheet()
                                    .open(move || open.get())
                                    .title(move || tr("Required action", "必须确认"))
                                    .on_close(move || open.set(false))
                                    .child(
                                        view()
                                            .flex_col()
                                            .gap_3()
                                            .child(
                                                text(move || {
                                                    tr(
                                                        "Confirm explicitly to dismiss.",
                                                        "请点击按钮显式确认关闭。",
                                                    )
                                                })
                                                .text_size(px(13.5)),
                                            )
                                            .child(
                                                hero::button(move || tr("Confirm", "确认"))
                                                    .size(ButtonSize::Sm)
                                                    .on_press(move || open.set(false)),
                                            ),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "sheet-scrollable-content" => {
            let open = signal(false);
            Some(preview_section("", r#"hero::sheet().title("Scrollable sheet").child(list)"#, r#"<Sheet><Sheet.Content className="overflow-y-auto">...</Sheet.Content></Sheet>"#, move || {
                view().child(hero::button(move || tr("Open scrollable Sheet", "打开可滚动面板")).size(ButtonSize::Sm).variant(ButtonVariant::Secondary).on_press(move || open.set(true))).child(hero::sheet().open(move || open.get()).title(move || tr("Scrollable sheet", "可滚动面板")).on_close(move || open.set(false)).child({
                    let mut col = view().flex_col().gap_2();
                    for i in 1..=10 {
                        col = col.child(text(format!("Item #{i} — Swipe or press Done to dismiss")).text_size(px(13.0)).text_color(move || active_theme().muted));
                    }
                    col.child(hero::button(move || tr("Done", "完成")).size(ButtonSize::Sm).on_press(move || open.set(false)))
                }))
            }).into_element())
        }
        "sheet-controlled" => {
            let open = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::sheet().open(move || open.get())"#,
                    r#"<Sheet isOpen={open} onOpenChange={setOpen}>...</Sheet>"#,
                    move || {
                        view()
                            .flex_row()
                            .items_center()
                            .gap_3()
                            .child(
                                hero::button(move || {
                                    if open.get() {
                                        tr("Close Sheet", "关闭面板")
                                    } else {
                                        tr("Open Sheet", "打开面板")
                                    }
                                })
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Secondary)
                                .on_press(move || open.update(|v| *v = !*v)),
                            )
                            .child(
                                text(move || {
                                    if open.get() {
                                        tr("Open", "已打开")
                                    } else {
                                        tr("Closed", "已关闭")
                                    }
                                })
                                .text_size(px(12.5))
                                .text_color(move || active_theme().muted),
                            )
                            .child(
                                hero::sheet()
                                    .open(move || open.get())
                                    .title(move || tr("Controlled sheet", "受控面板"))
                                    .on_close(move || open.set(false))
                                    .child(
                                        hero::button(move || tr("Done", "完成"))
                                            .size(ButtonSize::Sm)
                                            .on_press(move || open.set(false)),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "sheet-handle-only" => {
            let open = signal(false);
            Some(preview_section("", r#"hero::sheet().title("Handle-only drag")"#, r#"<Sheet handleOnly>...</Sheet>"#, move || {
                view().child(hero::button(move || tr("Open handle-only Sheet", "打开仅手柄拖拽面板")).size(ButtonSize::Sm).variant(ButtonVariant::Secondary).on_press(move || open.set(true))).child(hero::sheet().open(move || open.get()).title(move || tr("Handle-only sheet", "仅手柄拖拽面板")).on_close(move || open.set(false)).child(text(move || tr("Includes grabber handle and clean bottom-sheet presentation.", "包含底部抓手指示条与流畅弹出效果。")).text_size(px(13.5)).text_color(move || active_theme().muted)))
            }).into_element())
        }
        "sheet-nested" => {
            let open = signal(false);
            let inner = signal(false);
            Some(
                preview_section(
                    "",
                    r#"// Nested parent + child sheets"#,
                    r#"<Sheet><Sheet>...</Sheet></Sheet>"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || tr("Open nested Sheet", "打开嵌套面板"))
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::sheet()
                                    .open(move || open.get())
                                    .title(move || tr("Primary sheet", "主面板"))
                                    .on_close(move || open.set(false))
                                    .child(
                                        hero::button(move || tr("Open Inner Sheet", "打开子面板"))
                                            .size(ButtonSize::Sm)
                                            .on_press(move || inner.set(true)),
                                    ),
                            )
                            .child(
                                hero::sheet()
                                    .open(move || inner.get())
                                    .title(move || tr("Secondary sheet", "子面板"))
                                    .on_close(move || inner.set(false))
                                    .child(
                                        hero::button(move || tr("Close Inner", "关闭子面板"))
                                            .size(ButtonSize::Sm)
                                            .on_press(move || inner.set(false)),
                                    ),
                            )
                    },
                )
                .into_element(),
            )
        }
        "sheet-professions-picker" => {
            let open = signal(false);
            let picked = signal("Designer");
            Some(
                preview_section(
                    "",
                    r#"// Bottom sheet profession picker"#,
                    r#"<Sheet><ListBox>...</ListBox></Sheet>"#,
                    move || {
                        view()
                            .flex_row()
                            .items_center()
                            .gap_3()
                            .child(
                                hero::button(move || tr("Choose profession", "选择职业"))
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || open.set(true)),
                            )
                            .child(
                                text(move || {
                                    format!("{} {}", tr("Selected:", "当前选中:"), picked.get())
                                })
                                .text_size(px(12.5))
                                .text_color(move || active_theme().muted),
                            )
                            .child(
                                hero::sheet()
                                    .open(move || open.get())
                                    .title(move || tr("Choose profession", "选择职业"))
                                    .on_close(move || open.set(false))
                                    .child({
                                        let mut col = view().flex_col().gap_1p5();
                                        for role in [
                                            "Designer",
                                            "Engineer",
                                            "Product Manager",
                                            "Researcher",
                                            "Writer",
                                        ] {
                                            col = col.child(
                                                hero::button(role)
                                                    .size(ButtonSize::Sm)
                                                    .variant(ButtonVariant::Ghost)
                                                    .on_press(move || {
                                                        picked.set(role);
                                                        open.set(false);
                                                    }),
                                            );
                                        }
                                        col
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

fn tooltip_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "tooltip-basic" => Some(
            preview_section(
                "",
                r#"hero::tooltip("Save changes").placement(TooltipPlacement::Top).child(hero::button("Hover me"))"#,
                r#"<Tooltip><Button>Hover me</Button><Tooltip.Content>Save changes</Tooltip.Content></Tooltip>"#,
                || {
                    hero::tooltip(move || tr("Save changes", "保存更改"))
                        .placement(TooltipPlacement::Top)
                        .child(hero::button(move || tr("Hover me", "悬停查看提示")).variant(ButtonVariant::Secondary))
                },
            )
            .into_element(),
        ),
        "tooltip-placement" => Some(
            preview_section(
                "",
                r#"hero::tooltip("Top").placement(TooltipPlacement::Top)...
hero::tooltip("Bottom").placement(TooltipPlacement::Bottom)..."#,
                r#"<Tooltip placement="top|bottom|left|right">...</Tooltip>"#,
                || {
                    view()
                        .flex_row()
                        .flex_wrap()
                        .gap_3()
                        .child(hero::tooltip("Top").placement(TooltipPlacement::Top).child(hero::button("Top").size(ButtonSize::Sm).variant(ButtonVariant::Secondary)))
                        .child(hero::tooltip("Bottom").placement(TooltipPlacement::Bottom).child(hero::button("Bottom").size(ButtonSize::Sm).variant(ButtonVariant::Secondary)))
                        .child(hero::tooltip("Left").placement(TooltipPlacement::Left).child(hero::button("Left").size(ButtonSize::Sm).variant(ButtonVariant::Secondary)))
                        .child(hero::tooltip("Right").placement(TooltipPlacement::Right).child(hero::button("Right").size(ButtonSize::Sm).variant(ButtonVariant::Secondary)))
                },
            )
            .into_element(),
        ),
        "tooltip-with-arrow" => Some(
            preview_section(
                "",
                r#"hero::tooltip("Tooltip with arrow")
    .show_arrow(true)
    .placement(TooltipPlacement::Top)
    .child(hero::button("Hover me"))"#,
                r#"<Tooltip><Tooltip.Content showArrow><Tooltip.Arrow />Tooltip with arrow</Tooltip.Content></Tooltip>"#,
                || {
                    hero::tooltip(move || tr("Tooltip with arrow", "带箭头的工具提示"))
                        .show_arrow(true)
                        .placement(TooltipPlacement::Top)
                        .child(hero::button(move || tr("Hover for arrow", "悬停查看箭头")).size(ButtonSize::Sm).variant(ButtonVariant::Secondary))
                },
            )
            .into_element(),
        ),
        "tooltip-custom-trigger" => Some(
            preview_section(
                "",
                r#"hero::tooltip("Verified status").show_arrow(true).child(hero::chip("Verified"))"#,
                r#"<Tooltip><Tooltip.Trigger>...</Tooltip.Trigger><Tooltip.Content>...</Tooltip.Content></Tooltip>"#,
                || {
                    hero::tooltip(move || tr("Verified workspace member", "已认证工作区成员"))
                        .show_arrow(true)
                        .child(hero::chip(move || tr("Verified", "已认证")).color(hero::ChipColor::Success).variant(hero::ChipVariant::Soft))
                },
            )
            .into_element(),
        ),
        "tooltip-render-function" => {
            let forced = signal(false);
            Some(
                preview_section(
                    "",
                    r#"hero::tooltip("Controlled hint").open(move || forced.get()).show_arrow(true).child(...)"#,
                    r#"<Tooltip isOpen={open}>...</Tooltip>"#,
                    move || {
                        view()
                            .flex_row()
                            .items_center()
                            .gap_3()
                            .child(hero::switch(move || tr("Force open", "强制显示")).checked(move || forced.get()).on_change(move |ev: &hero::ToggleChangeEvent| { let hero::ToggleChangeEvent::Change { checked } = *ev; forced.set(checked); }))
                            .child(
                                hero::tooltip(move || tr("Controlled overlay tooltip", "受控浮层工具提示"))
                                    .open(move || forced.get())
                                    .show_arrow(true)
                                    .placement(TooltipPlacement::Right)
                                    .child(hero::button(move || tr("Target", "目标元素")).size(ButtonSize::Sm).variant(ButtonVariant::Outline)),
                            )
                    },
                )
                .into_element(),
            )
        }
        "tooltip-custom-styles" => Some(
            preview_section(
                "",
                r#"hero::tooltip("Helpful keyboard hint (⌘K)").delay(250.0).show_arrow(true).child(...)"#,
                r#"<Tooltip delay={250}><Tooltip.Content className="...">...</Tooltip.Content></Tooltip>"#,
                || {
                    hero::tooltip(move || tr("Helpful keyboard hint (⌘K)", "快捷键提示 (⌘K)"))
                        .delay(250.0)
                        .show_arrow(true)
                        .placement(TooltipPlacement::Bottom)
                        .child(hero::button(move || tr("Hover (250ms delay)", "悬停 (250ms 延迟)")).size(ButtonSize::Sm).variant(ButtonVariant::Tertiary))
                },
            )
            .into_element(),
        ),
        _ => None,
    }
}
