//! Inline official MDX `<ComponentPreview name="..." />` slots for
//! Batch 2 (Forms: 16 groups) and Batch 3 (Overlays: 6 remaining groups).
//! Zero duplicate headings — each box renders directly beneath its exact official MDX heading.

use hero::{
    ButtonSize, ButtonVariant, DrawerPlacement, HeroColor, InputEvent, SearchFieldEvent,
    ToggleChangeEvent, TooltipPlacement, ValueNumberEvent, ValueStringEvent, active_theme,
};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::{
    control_segmented, control_switch, preview_section, preview_section_with_controls,
};
use crate::i18n::tr;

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

fn checkbox_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "checkbox-basic" => {
            let checked = signal(true);
            let dis = signal(false);
            let inv = signal(false);
            Some(
                preview_section_with_controls(
                    "",
                    move || {
                        format!(
                            "hero::checkbox(\"Accept terms\")\n    .checked({})\n    .disabled({})\n    .invalid({})",
                            checked.get(),
                            dis.get(),
                            inv.get()
                        )
                    },
                    move || {
                        format!(
                            "<Checkbox isSelected={{{}}} isDisabled={{{}}} isInvalid={{{}}}>Accept terms</Checkbox>",
                            checked.get(),
                            dis.get(),
                            inv.get()
                        )
                    },
                    move || !checked.get() || dis.get() || inv.get(),
                    move || {
                        checked.set(true);
                        dis.set(false);
                        inv.set(false);
                    },
                    move || {
                        hero::checkbox(move || tr("Accept terms and conditions", "同意服务条款与隐私政策"))
                            .checked(move || checked.get())
                            .disabled(move || dis.get())
                            .invalid(move || inv.get())
                            .on_change(move |ev: &ToggleChangeEvent| {
                                let ToggleChangeEvent::Change { checked: c } = ev;
                                checked.set(*c);
                            })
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
        "checkbox-disabled" => Some(
            preview_section(
                "",
                r#"hero::checkbox("Unchecked").disabled(true)
hero::checkbox("Checked").checked(true).disabled(true)"#,
                r#"<Checkbox isDisabled>Unchecked</Checkbox>
<Checkbox isSelected isDisabled>Checked</Checkbox>"#,
                || {
                    view()
                        .flex_col()
                        .gap_3()
                        .child(hero::checkbox("Unchecked").disabled(true))
                        .child(hero::checkbox("Checked").checked(true).disabled(true))
                },
            )
            .into_element(),
        ),
        "checkbox-with-description" => {
            let sub = signal(true);
            Some(
                preview_section(
                    "",
                    r#"hero::checkbox("Marketing emails").description("Receive product news and updates.")"#,
                    r#"<Checkbox><Label>Marketing emails</Label><Description>Receive updates.</Description></Checkbox>"#,
                    move || {
                        hero::checkbox(move || tr("Marketing emails", "产品更新邮件"))
                            .description(move || tr("Receive product news and updates.", "接收版本发布与功能动态通知。"))
                            .checked(move || sub.get())
                            .on_change(move |ev: &ToggleChangeEvent| {
                                let ToggleChangeEvent::Change { checked: c } = ev;
                                sub.set(*c);
                            })
                    },
                )
                .into_element(),
            )
        }
        _ => None,
    }
}

fn checkbox_group_slot(demo: &str) -> Option<AnyElement> {
    match demo {
        "checkbox-group-basic" => {
            let a = signal(true);
            let b = signal(false);
            let c = signal(true);
            Some(
                preview_section(
                    "",
                    r#"hero::checkbox_group().label("Notifications")
    .child(hero::checkbox("Email")...)
    .child(hero::checkbox("SMS")...)
    .child(hero::checkbox("Push")...)"#,
                    r#"<CheckboxGroup><Label>Notifications</Label>...</CheckboxGroup>"#,
                    move || {
                        hero::checkbox_group()
                            .label(move || tr("Notifications", "通知渠道"))
                            .child(hero::checkbox("Email").checked(move || a.get()).on_change(move |ev: &ToggleChangeEvent| { let ToggleChangeEvent::Change { checked } = ev; a.set(*checked); }))
                            .child(hero::checkbox("SMS").checked(move || b.get()).on_change(move |ev: &ToggleChangeEvent| { let ToggleChangeEvent::Change { checked } = ev; b.set(*checked); }))
                            .child(hero::checkbox("Push").checked(move || c.get()).on_change(move |ev: &ToggleChangeEvent| { let ToggleChangeEvent::Change { checked } = ev; c.set(*checked); }))
                    },
                )
                .into_element(),
            )
        }
        "checkbox-group-disabled" => Some(
            preview_section(
                "",
                r#"hero::checkbox_group().label("Channels").child(hero::checkbox("Email").disabled(true))"#,
                r#"<CheckboxGroup isDisabled>...</CheckboxGroup>"#,
                || {
                    hero::checkbox_group()
                        .label(move || tr("Channels", "通知方式"))
                        .child(hero::checkbox("Email").checked(true).disabled(true))
                        .child(hero::checkbox("SMS").disabled(true))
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
        _ => None,
    }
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
                    r#"hero::alert_dialog().open(move || open.get()).title("Delete project?")"#,
                    r#"<AlertDialog><AlertDialog.Dialog>...</AlertDialog.Dialog></AlertDialog>"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || tr("Delete Project", "删除项目"))
                                    .variant(ButtonVariant::DangerSoft)
                                    .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::alert_dialog()
                                    .open(move || open.get())
                                    .title(move || tr("Delete project?", "确认删除项目？"))
                                    .description(move || {
                                        tr("This action cannot be undone.", "此操作无法撤销。")
                                    })
                                    .status(HeroColor::Danger)
                                    .confirm_label(move || tr("Confirm Delete", "确认删除"))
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
                    r#"hero::modal().open(move || open.get()).title("Edit Profile")"#,
                    r#"<Modal><Modal.Dialog>...</Modal.Dialog></Modal>"#,
                    move || {
                        view()
                            .child(
                                hero::button(move || tr("Open Modal", "打开模态框"))
                                    .variant(ButtonVariant::Primary)
                                    .on_press(move || open.set(true)),
                            )
                            .child(
                                hero::modal()
                                    .open(move || open.get())
                                    .title(move || tr("Edit Profile", "编辑资料"))
                                    .description(move || {
                                        tr(
                                            "Update your display name and press Save.",
                                            "更新显示名称后点击保存。",
                                        )
                                    })
                                    .on_close(move || open.set(false))
                                    .child(
                                        view()
                                            .flex_col()
                                            .gap_3()
                                            .child(hero::input_field().placeholder("Ada Lovelace"))
                                            .child(
                                                view()
                                                    .flex_row()
                                                    .justify_end()
                                                    .gap_2()
                                                    .child(
                                                        hero::button(move || tr("Cancel", "取消"))
                                                            .variant(ButtonVariant::Ghost)
                                                            .size(ButtonSize::Sm)
                                                            .on_press(move || open.set(false)),
                                                    )
                                                    .child(
                                                        hero::button(move || tr("Save", "保存"))
                                                            .variant(ButtonVariant::Primary)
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
        _ => None,
    }
}
