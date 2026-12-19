//! Forms category demos (16 groups).

use hero::{
    ButtonSize, ButtonVariant, InputEvent, InputVariant, SearchFieldEvent, ToggleChangeEvent,
    ValueNumberEvent, ValueStringEvent, active_theme,
};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::{
    control_segmented, control_switch, preview_section, preview_section_with_controls,
};

pub fn checkbox() -> impl IntoElement {
    let basic = signal(false);
    let controlled = signal(true);
    let agreed = signal(false);
    let select_all = signal(true);
    let opt_a = signal(true);
    let opt_b = signal(false);

    let cb_invalid = signal(false);
    let cb_disabled = signal(false);
    let cb_indeterminate = signal(false);

    view()
        .flex_col()
        .gap_6()
        .child(preview_section_with_controls(
            "Default & States",
            move || {
                format!(
                    "hero::checkbox(\"Accept terms and conditions\")\n    .checked({})\n    .indeterminate({})\n    .invalid({})\n    .disabled({})",
                    basic.get(),
                    cb_indeterminate.get(),
                    cb_invalid.get(),
                    cb_disabled.get()
                )
            },
            move || {
                format!(
                    "<Checkbox isSelected={{{}}} isIndeterminate={{{}}} isInvalid={{{}}} isDisabled={{{}}}>\n  Accept terms and conditions\n</Checkbox>",
                    basic.get(),
                    cb_indeterminate.get(),
                    cb_invalid.get(),
                    cb_disabled.get()
                )
            },
            move || basic.get() || cb_indeterminate.get() || cb_invalid.get() || cb_disabled.get(),
            move || {
                basic.set(false);
                cb_indeterminate.set(false);
                cb_invalid.set(false);
                cb_disabled.set(false);
            },
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .child(
                        hero::checkbox("Accept terms and conditions")
                            .checked(move || basic.get())
                            .indeterminate(move || cb_indeterminate.get())
                            .invalid(move || cb_invalid.get())
                            .disabled(move || cb_disabled.get())
                            .on_change(move |ev: &ToggleChangeEvent| {
                                let ToggleChangeEvent::Change { checked } = ev;
                                cb_indeterminate.set(false);
                                basic.set(*checked);
                            }),
                    )
                    .child(
                        text(move || {
                            if basic.get() {
                                "Accepted"
                            } else {
                                "Not accepted"
                            }
                        })
                        .text_size(px(12.0))
                        .text_color(move || active_theme().muted),
                    )
            },
            move || {
                view()
                    .flex_col()
                    .gap_4()
                    .child(control_switch("isSelected", basic))
                    .child(control_switch("isIndeterminate", cb_indeterminate))
                    .child(control_switch("isInvalid", cb_invalid))
                    .child(control_switch("isDisabled", cb_disabled))
            },
        ))
        .child(preview_section(
            "With Description",
            r#"hero::checkbox("Subscribe to release notes")
    .description("Monthly emails covering new components and API changes.")"#,
            r#"<Checkbox>
  <Checkbox.Content>
    <Label>Subscribe to release notes</Label>
    <Description>Monthly emails covering new components and API changes.</Description>
  </Checkbox.Content>
</Checkbox>"#,
            move || {
                hero::checkbox("Subscribe to release notes")
                    .description("Monthly emails covering new components and API changes.")
                    .checked(move || agreed.get())
                    .on_change(move |ev: &ToggleChangeEvent| {
                        let ToggleChangeEvent::Change { checked } = ev;
                        agreed.set(*checked);
                    })
            },
        ))
        .child(preview_section(
            "Indeterminate",
            r#"hero::checkbox("Select all")
    .checked(move || all_selected)
    .indeterminate(move || some_selected)"#,
            r#"<Checkbox isIndeterminate={someSelected} isSelected={allSelected}>
  Select all
</Checkbox>"#,
            move || {
                view()
                    .flex_col()
                    .gap_2()
                    .child(
                        hero::checkbox("Select all items")
                            .checked(move || opt_a.get() && opt_b.get())
                            .indeterminate(move || opt_a.get() != opt_b.get())
                            .on_change(move |ev: &ToggleChangeEvent| {
                                let ToggleChangeEvent::Change { checked } = ev;
                                let next = *checked;
                                select_all.set(next);
                                opt_a.set(next);
                                opt_b.set(next);
                            }),
                    )
                    .child(
                        view()
                            .flex_col()
                            .gap_2()
                            .pl_6()
                            .child(
                                hero::checkbox("Design tokens")
                                    .checked(move || opt_a.get())
                                    .on_change(move |ev: &ToggleChangeEvent| {
                                        let ToggleChangeEvent::Change { checked } = ev;
                                        opt_a.set(*checked);
                                    }),
                            )
                            .child(
                                hero::checkbox("Component docs")
                                    .checked(move || opt_b.get())
                                    .on_change(move |ev: &ToggleChangeEvent| {
                                        let ToggleChangeEvent::Change { checked } = ev;
                                        opt_b.set(*checked);
                                    }),
                            ),
                    )
            },
        ))
        .child(preview_section(
            "Controlled",
            r#"hero::checkbox("Sync preferences").checked(move || controlled.get())"#,
            r#"<Checkbox isSelected={selected} onChange={setSelected}>Sync preferences</Checkbox>"#,
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_4()
                    .child(
                        hero::checkbox("Sync preferences")
                            .checked(move || controlled.get())
                            .on_change(move |ev: &ToggleChangeEvent| {
                                let ToggleChangeEvent::Change { checked } = ev;
                                controlled.set(*checked);
                            }),
                    )
                    .child(
                        hero::button("Toggle")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_press(move || controlled.update(|v| *v = !*v)),
                    )
            },
        ))
        .child(preview_section(
            "Validation",
            r#"hero::checkbox("I agree to the license").invalid(true)
hero::checkbox("Locked option").checked(true).disabled(true)"#,
            r#"<Checkbox isInvalid>I agree to the license</Checkbox>
<Checkbox isSelected isDisabled>Locked option</Checkbox>"#,
            || {
                view()
                    .flex_col()
                    .gap_3()
                    .child(hero::checkbox("I agree to the license").invalid(true))
                    .child(hero::checkbox("Disabled unchecked").disabled(true))
                    .child(
                        hero::checkbox("Disabled checked")
                            .checked(true)
                            .disabled(true),
                    )
            },
        ))
}

pub fn checkbox_group() -> impl IntoElement {
    let email = signal(true);
    let push = signal(false);
    let sms = signal(false);
    let err_email = signal(false);

    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Group Layout",
            r#"hero::checkbox_group()
    .label("Notifications")
    .child(hero::checkbox("Email updates").checked(move || email.get()))
    .child(hero::checkbox("Push alerts").checked(move || push.get()))
    .child(hero::checkbox("SMS alerts").checked(move || sms.get()))"#,
            r#"<CheckboxGroup label="Notifications">
  <Checkbox value="email">Email updates</Checkbox>
  <Checkbox value="push">Push alerts</Checkbox>
  <Checkbox value="sms">SMS alerts</Checkbox>
</CheckboxGroup>"#,
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .child(
                        hero::checkbox_group()
                            .label("Notifications")
                            .child(
                                hero::checkbox("Email updates")
                                    .checked(move || email.get())
                                    .on_change(move |ev: &ToggleChangeEvent| {
                                        let ToggleChangeEvent::Change { checked } = ev;
                                        email.set(*checked);
                                    }),
                            )
                            .child(
                                hero::checkbox("Push alerts")
                                    .checked(move || push.get())
                                    .on_change(move |ev: &ToggleChangeEvent| {
                                        let ToggleChangeEvent::Change { checked } = ev;
                                        push.set(*checked);
                                    }),
                            )
                            .child(
                                hero::checkbox("SMS alerts")
                                    .checked(move || sms.get())
                                    .on_change(move |ev: &ToggleChangeEvent| {
                                        let ToggleChangeEvent::Change { checked } = ev;
                                        sms.set(*checked);
                                    }),
                            ),
                    )
                    .child(
                        text(move || {
                            let mut sel = Vec::new();
                            if email.get() {
                                sel.push("Email");
                            }
                            if push.get() {
                                sel.push("Push");
                            }
                            if sms.get() {
                                sel.push("SMS");
                            }
                            format!(
                                "Selected: {}",
                                if sel.is_empty() {
                                    "None".to_string()
                                } else {
                                    sel.join(", ")
                                }
                            )
                        })
                        .text_size(px(12.0))
                        .text_color(move || active_theme().muted),
                    )
            },
        ))
        .child(preview_section(
            "Validation",
            r#"hero::checkbox_group()
    .label("Required channels")
    .child(hero::checkbox("Email").invalid(move || !err_email.get()))"#,
            r#"<CheckboxGroup isInvalid isRequired label="Required channels">
  <Checkbox value="email">Email</Checkbox>
  <FieldError>Select at least one channel.</FieldError>
</CheckboxGroup>"#,
            move || {
                view()
                    .flex_col()
                    .gap_2()
                    .child(
                        hero::checkbox_group().label("Required channels").child(
                            hero::checkbox("Email")
                                .invalid(move || !err_email.get())
                                .checked(move || err_email.get())
                                .on_change(move |ev: &ToggleChangeEvent| {
                                    let ToggleChangeEvent::Change { checked } = ev;
                                    err_email.set(*checked);
                                }),
                        ),
                    )
                    .child(dynamic(move || {
                        (!err_email.get()).then(|| {
                            hero::field_error("Select at least one channel.").into_element()
                        })
                    }))
            },
        ))
        .child(preview_section(
            "Disabled",
            r#"hero::checkbox_group().label("Locked settings")
    .child(hero::checkbox("Audit logs").checked(true).disabled(true))"#,
            r#"<CheckboxGroup isDisabled label="Locked settings">
  <Checkbox value="audit" defaultSelected>Audit logs</Checkbox>
</CheckboxGroup>"#,
            || {
                hero::checkbox_group()
                    .label("Locked settings")
                    .child(hero::checkbox("Audit logs").checked(true).disabled(true))
                    .child(hero::checkbox("SSO enforcement").disabled(true))
            },
        ))
}

pub fn description() -> impl IntoElement {
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Usage",
            r#"hero::description("We will never share your email with anyone.")"#,
            r#"<Description>We will never share your email with anyone.</Description>"#,
            || hero::description("We will never share your email with anyone."),
        ))
        .child(preview_section(
            "Complete Field",
            r#"hero::text_field()
    .child(hero::label("Username"))
    .child(hero::input_field().placeholder("lxhtt"))
    .child(hero::description("Lowercase letters, numbers, and hyphens only."))"#,
            r#"<TextField>
  <Label>Username</Label>
  <Input placeholder="lxhtt" />
  <Description>Lowercase letters, numbers, and hyphens only.</Description>
</TextField>"#,
            || {
                view().w(px(320.0)).child(
                    hero::text_field()
                        .child(hero::label("Username"))
                        .child(hero::input_field().placeholder("lxhtt"))
                        .child(hero::description(
                            "Lowercase letters, numbers, and hyphens only.",
                        )),
                )
            },
        ))
}

pub fn error_message() -> impl IntoElement {
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Validation Error",
            r#"hero::error_message("Please enter a valid email address.")"#,
            r#"<ErrorMessage>Please enter a valid email address.</ErrorMessage>"#,
            || hero::error_message("Please enter a valid email address."),
        ))
        .child(preview_section(
            "Complete Field",
            r#"hero::text_field()
    .child(hero::label("Email").required(true))
    .child(hero::input_field().value("invalid-email").invalid(true))
    .child(hero::error_message("Must include an @ domain."))"#,
            r#"<TextField isInvalid>
  <Label>Email</Label>
  <Input value="invalid-email" />
  <ErrorMessage>Must include an @ domain.</ErrorMessage>
</TextField>"#,
            || {
                view().w(px(320.0)).child(
                    hero::text_field()
                        .child(hero::label("Email").required(true))
                        .child(hero::input_field().value("invalid-email").invalid(true))
                        .child(hero::error_message("Must include an @ domain.")),
                )
            },
        ))
}

pub fn field_error() -> impl IntoElement {
    let email = signal(String::new());
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Field Error",
            r#"hero::field_error("Username is already taken.")"#,
            r#"<FieldError>Username is already taken.</FieldError>"#,
            || hero::field_error("Username is already taken."),
        ))
        .child(preview_section(
            "Validation",
            r#"// Live email validation showing FieldError
let invalid = !email.get().is_empty() && !email.get().contains('@');"#,
            r#"<TextField isInvalid={invalid}>
  <Label>Work email</Label>
  <Input value={email} onChange={setEmail} />
  {invalid && <FieldError>Enter a valid email containing @.</FieldError>}
</TextField>"#,
            move || {
                view().w(px(320.0)).child(
                    hero::text_field()
                        .child(hero::label("Work email").required(true))
                        .child(
                            hero::input_field()
                                .placeholder("name@company.com")
                                .value(move || email.get())
                                .invalid(move || {
                                    let v = email.get();
                                    !v.is_empty() && !v.contains('@')
                                })
                                .on_change(move |ev: &InputEvent| {
                                    if let InputEvent::Change { value } = ev {
                                        email.set(value.to_string());
                                    }
                                }),
                        )
                        .child(dynamic(move || {
                            let v = email.get();
                            (!v.is_empty() && !v.contains('@')).then(|| {
                                hero::field_error("Enter a valid email containing @.")
                                    .into_element()
                            })
                        })),
                )
            },
        ))
}

pub fn fieldset() -> impl IntoElement {
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Grouped Fields",
            r#"hero::fieldset()
    .legend("Account")
    .description("Update your profile details.")
    .child(hero::input_field().placeholder("Display name"))
    .child(hero::input_field().placeholder("you@example.com"))"#,
            r#"<Fieldset>
  <Fieldset.Legend>Account</Fieldset.Legend>
  <Description>Update your profile details.</Description>
  <Input placeholder="Display name" />
  <Input placeholder="you@example.com" />
</Fieldset>"#,
            || {
                view().w(px(360.0)).child(
                    hero::fieldset()
                        .legend("Account")
                        .description("Update your profile details.")
                        .child(hero::input_field().placeholder("Display name"))
                        .child(hero::input_field().placeholder("you@example.com")),
                )
            },
        ))
        .child(preview_section(
            "Disabled",
            r#"hero::fieldset()
    .legend("Billing (Read Only)")
    .description("Contact your organization admin to change billing.")
    .child(hero::input_field().value("Enterprise Plan").disabled(true))"#,
            r#"<Fieldset isDisabled>
  <Fieldset.Legend>Billing (Read Only)</Fieldset.Legend>
  <Input value="Enterprise Plan" />
</Fieldset>"#,
            || {
                view().w(px(360.0)).child(
                    hero::fieldset()
                        .legend("Billing (Read Only)")
                        .description("Contact your organization admin to change billing.")
                        .child(hero::input_field().value("Enterprise Plan").disabled(true))
                        .child(hero::input_field().value("billing@acme.dev").disabled(true)),
                )
            },
        ))
}

pub fn form() -> impl IntoElement {
    let name = signal(String::new());
    let email = signal(String::new());
    let submitted = signal(0_u32);
    let err = signal(String::new());
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Profile Form",
            r#"hero::form()
    .child(hero::text_field()...)
    .child(hero::button("Save").variant(ButtonVariant::Primary))
    .on_submit(...)"#,
            r#"<Form onSubmit={handleSubmit}>
  <TextField name="name" isRequired><Label>Full name</Label><Input /></TextField>
  <TextField name="email" isRequired><Label>Email</Label><Input type="email" /></TextField>
  <Button type="submit">Save</Button>
</Form>"#,
            move || {
                view().w(px(360.0)).child(
                    hero::form()
                        .on_submit(move || {
                            if name.get().trim().is_empty() || !email.get().contains('@') {
                                err.set("Enter a name and valid email.".to_string());
                            } else {
                                err.set(String::new());
                                submitted.update(|n| *n += 1);
                            }
                        })
                        .child(
                            hero::text_field()
                                .child(hero::label("Full name").required(true))
                                .child(
                                    hero::input_field()
                                        .placeholder("Jane Doe")
                                        .value(move || name.get())
                                        .on_change(move |ev: &InputEvent| {
                                            if let InputEvent::Change { value } = ev {
                                                name.set(value.to_string());
                                            }
                                        }),
                                ),
                        )
                        .child(
                            hero::text_field()
                                .child(hero::label("Email").required(true))
                                .child(
                                    hero::input_field()
                                        .placeholder("jane@example.com")
                                        .value(move || email.get())
                                        .on_change(move |ev: &InputEvent| {
                                            if let InputEvent::Change { value } = ev {
                                                email.set(value.to_string());
                                            }
                                        }),
                                )
                                .child(hero::description("Visible on your public profile.")),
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
                                    hero::button("Save")
                                        .variant(ButtonVariant::Primary)
                                        .on_press(move || {
                                            if name.get().trim().is_empty()
                                                || !email.get().contains('@')
                                            {
                                                err.set(
                                                    "Enter a name and valid email.".to_string(),
                                                );
                                            } else {
                                                err.set(String::new());
                                                submitted.update(|n| *n += 1);
                                            }
                                        }),
                                )
                                .child(
                                    hero::button("Reset")
                                        .variant(ButtonVariant::Ghost)
                                        .on_press(move || {
                                            name.set(String::new());
                                            email.set(String::new());
                                            err.set(String::new());
                                        }),
                                )
                                .child(
                                    text(move || format!("Saved: {}", submitted.get()))
                                        .text_size(px(12.5))
                                        .text_color(move || active_theme().muted),
                                ),
                        ),
                )
            },
        ))
        .child(preview_section(
            "Validation",
            r#"hero::form()
    .child(hero::text_field()...)
    .child(hero::field_error("Password must be at least 8 characters."))"#,
            r#"<Form validationErrors={errors}>
  <TextField name="password" isRequired isInvalid>
    <Label>Password</Label>
    <Input type="password" />
    <FieldError />
  </TextField>
</Form>"#,
            || {
                let pw = signal("short".to_string());
                let too_short = move || pw.get().len() < 8;
                view().w(px(360.0)).child(
                    hero::form().child(
                        hero::text_field()
                            .child(
                                hero::label(move || crate::i18n::tr("Password", "密码"))
                                    .required(true),
                            )
                            .child(
                                hero::input_field()
                                    .value(move || pw.get())
                                    .invalid(too_short)
                                    .on_change(move |ev: &InputEvent| {
                                        if let InputEvent::Change { value } = ev {
                                            pw.set(value.to_string());
                                        }
                                    }),
                            )
                            .child(dynamic(move || {
                                if too_short() {
                                    hero::field_error(move || {
                                        crate::i18n::tr(
                                            "Password must be at least 8 characters.",
                                            "密码长度至少需要 8 位字符。",
                                        )
                                    })
                                    .into_element()
                                } else {
                                    hero::description(move || {
                                        crate::i18n::tr("Looks good!", "密码强度符合要求！")
                                    })
                                    .into_element()
                                }
                            })),
                    ),
                )
            },
        ))
}

pub fn input() -> impl IntoElement {
    let val = signal(String::new());
    let pwd = signal("secret-token".to_string());
    let inp_var = signal(InputVariant::Primary);
    let inp_inv = signal(false);
    let inp_dis = signal(false);
    let var_name = |v: InputVariant| match v {
        InputVariant::Primary => ("InputVariant::Primary", "primary"),
        InputVariant::Secondary => ("InputVariant::Secondary", "secondary"),
    };
    view()
        .flex_col()
        .gap_6()
        .child(preview_section_with_controls(
            "Variants",
            move || {
                let (rv, _) = var_name(inp_var.get());
                format!(
                    "hero::input_field()\n    .variant({rv})\n    .invalid({})\n    .disabled({})\n    .placeholder(\"Enter your email\")",
                    inp_inv.get(),
                    inp_dis.get()
                )
            },
            move || {
                let (_, tv) = var_name(inp_var.get());
                format!(
                    "<Input variant=\"{tv}\" isInvalid={{{}}} isDisabled={{{}}} placeholder=\"Enter your email\" />",
                    inp_inv.get(),
                    inp_dis.get()
                )
            },
            move || inp_var.get() != InputVariant::Primary || inp_inv.get() || inp_dis.get(),
            move || {
                inp_var.set(InputVariant::Primary);
                inp_inv.set(false);
                inp_dis.set(false);
            },
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .w(px(300.0))
                    .child(
                        hero::input_field()
                            .variant(move || inp_var.get())
                            .invalid(move || inp_inv.get())
                            .disabled(move || inp_dis.get())
                            .placeholder("Enter your email")
                            .value(move || val.get())
                            .on_change(move |ev: &InputEvent| {
                                if let InputEvent::Change { value } = ev {
                                    val.set(value.to_string());
                                }
                            }),
                    )
                    .child(
                        hero::input_field()
                            .variant(InputVariant::Secondary)
                            .placeholder("Secondary surface input"),
                    )
            },
            move || {
                view()
                    .flex_col()
                    .gap_4()
                    .child(control_segmented(
                        "variant",
                        inp_var,
                        &[
                            ("primary", InputVariant::Primary),
                            ("secondary", InputVariant::Secondary),
                        ],
                    ))
                    .child(control_switch("isInvalid", inp_inv))
                    .child(control_switch("isDisabled", inp_dis))
            },
        ))
        .child(preview_section(
            "Controlled",
            r#"hero::input_field().masked(true).value(move || pwd.get())"#,
            r#"<Input type="password" value={password} onChange={setPassword} />"#,
            move || {
                view()
                    .flex_col()
                    .gap_2()
                    .w(px(320.0))
                    .child(
                        hero::input_field()
                            .masked(true)
                            .value(move || pwd.get())
                            .on_change(move |ev: &InputEvent| {
                                if let InputEvent::Change { value } = ev {
                                    pwd.set(value.to_string());
                                }
                            }),
                    )
                    .child(
                        text(move || format!("Length: {} chars", pwd.get().chars().count()))
                            .text_size(px(12.0))
                            .text_color(move || active_theme().muted),
                    )
            },
        ))
        .child(preview_section(
            "Disabled",
            r#"hero::input_field().value("Read-only value").readonly(true)
hero::input_field().placeholder("Disabled input").disabled(true)"#,
            r#"<Input isReadOnly value="Read-only value" />
<Input isDisabled placeholder="Disabled input" />"#,
            || {
                view()
                    .flex_col()
                    .gap_3()
                    .w(px(320.0))
                    .child(hero::input_field().value("Read-only value").readonly(true))
                    .child(
                        hero::input_field()
                            .placeholder("Disabled input")
                            .disabled(true),
                    )
            },
        ))
}

pub fn input_group() -> impl IntoElement {
    let domain = signal("heroui".to_string());
    let amount = signal("42.00".to_string());
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Prefix & Suffix",
            r#"hero::input_group()
    .prefix("https://")
    .suffix(".dev")
    .value(move || domain.get())"#,
            r#"<InputGroup>
  <InputGroup.Prefix>https://</InputGroup.Prefix>
  <InputGroup.Input placeholder="heroui" />
  <InputGroup.Suffix>.dev</InputGroup.Suffix>
</InputGroup>"#,
            move || {
                view()
                    .flex_col()
                    .gap_2()
                    .w(px(340.0))
                    .child(
                        hero::input_group()
                            .prefix("https://")
                            .suffix(".dev")
                            .value(move || domain.get())
                            .on_change(move |ev: &InputEvent| {
                                if let InputEvent::Change { value } = ev {
                                    domain.set(value.to_string());
                                }
                            }),
                    )
                    .child(
                        text(move || format!("URL: https://{}.dev", domain.get()))
                            .text_size(px(12.0))
                            .text_color(move || active_theme().muted),
                    )
            },
        ))
        .child(preview_section(
            "Custom Format",
            r#"hero::input_group().prefix("$").suffix("USD").value(move || amount.get())"#,
            r#"<InputGroup>
  <InputGroup.Prefix>$</InputGroup.Prefix>
  <InputGroup.Input placeholder="0.00" />
  <InputGroup.Suffix>USD</InputGroup.Suffix>
</InputGroup>"#,
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .w(px(340.0))
                    .child(
                        hero::input_group()
                            .prefix("$")
                            .suffix("USD")
                            .value(move || amount.get())
                            .on_change(move |ev: &InputEvent| {
                                if let InputEvent::Change { value } = ev {
                                    amount.set(value.to_string());
                                }
                            }),
                    )
                    .child(
                        hero::input_group()
                            .prefix("@")
                            .placeholder("Disabled handle")
                            .disabled(true),
                    )
            },
        ))
}

pub fn input_otp() -> impl IntoElement {
    let code = signal("1234".to_string());
    let pin = signal(String::new());
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Verification Code",
            r#"hero::input_otp()
    .length(6)
    .value(move || code.get())
    .on_change(...)"#,
            r#"<InputOTP maxLength={6} value={code} onChange={setCode} />"#,
            move || {
                view()
                    .flex_col()
                    .gap_2()
                    .items_center()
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
                        text(move || format!("Code: {}", code.get()))
                            .text_size(px(12.5))
                            .text_color(move || active_theme().muted),
                    )
            },
        ))
        .child(preview_section(
            "Controlled",
            r#"hero::input_otp().length(4).value(move || pin.get())"#,
            r#"<InputOTP maxLength={4} value={pin} onChange={setPin} />"#,
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .items_center()
                    .child(
                        hero::input_otp()
                            .length(4)
                            .value(move || pin.get())
                            .on_change(move |ev: &ValueStringEvent| {
                                let ValueStringEvent::Change { value } = ev;
                                pin.set(value.to_string());
                            }),
                    )
                    .child(
                        view()
                            .flex_row()
                            .gap_2()
                            .child(
                                hero::button("Fill 9042")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || pin.set("9042".to_string())),
                            )
                            .child(
                                hero::button("Clear")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || pin.set(String::new())),
                            ),
                    )
            },
        ))
}

pub fn label() -> impl IntoElement {
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Required & Optional",
            r#"hero::label("Email address").required(true)
hero::label("Nickname")"#,
            r#"<Label isRequired>Email address</Label>
<Label>Nickname</Label>"#,
            || {
                view()
                    .flex_col()
                    .gap_2()
                    .child(hero::label("Email address").required(true))
                    .child(hero::label("Nickname"))
            },
        ))
        .child(preview_section(
            "Complete Field",
            r#"hero::text_field()
    .child(hero::label("Display Name").required(true))
    .child(hero::input_field().placeholder("Alex Rivera"))"#,
            r#"<TextField isRequired>
  <Label>Display Name</Label>
  <Input placeholder="Alex Rivera" />
</TextField>"#,
            || {
                view().w(px(320.0)).child(
                    hero::text_field()
                        .child(hero::label("Display Name").required(true))
                        .child(hero::input_field().placeholder("Alex Rivera")),
                )
            },
        ))
}

pub fn number_field() -> impl IntoElement {
    let qty = signal(2_f32);
    let step_val = signal(10_f32);
    let nf_step = signal(1_f32);
    let nf_max = signal(10_f32);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section_with_controls(
            "Stepper",
            move || {
                format!(
                    "hero::number_field()\n    .label(\"Quantity\")\n    .value(move || qty.get())\n    .min(0.0).max({:.0}).step({:.0})\n    .on_change(...)",
                    nf_max.get(),
                    nf_step.get(),
                )
            },
            move || {
                format!(
                    "<NumberField value={{{:.0}}} minValue={{0}} maxValue={{{:.0}}} step={{{:.0}}}>\n  <Label>Quantity</Label>\n  <NumberField.Group />\n</NumberField>",
                    qty.get(),
                    nf_max.get(),
                    nf_step.get(),
                )
            },
            move || (nf_step.get() - 1.0).abs() > 0.1 || (nf_max.get() - 10.0).abs() > 0.1,
            move || {
                nf_step.set(1.0);
                nf_max.set(10.0);
                qty.set(2.0);
            },
            move || {
                hero::number_field()
                    .label("Quantity")
                    .value(move || qty.get())
                    .min(0.0)
                    .max(move || nf_max.get())
                    .step(move || nf_step.get())
                    .on_change(move |ev: &ValueNumberEvent| {
                        let ValueNumberEvent::Change { value } = ev;
                        qty.set(*value);
                    })
            },
            move || {
                view()
                    .flex_col()
                    .gap_4()
                    .child(control_segmented(
                        "step",
                        nf_step,
                        &[("1", 1.0), ("5", 5.0), ("10", 10.0)],
                    ))
                    .child(control_segmented(
                        "maxValue",
                        nf_max,
                        &[("10", 10.0), ("50", 50.0), ("100", 100.0)],
                    ))
            },
        ))
        .child(preview_section(
            "With Steps",
            r#"hero::number_field().label("Timeout (ms)").value(move || step_val.get()).step(5.0)"#,
            r#"<NumberField step={5} minValue={0} maxValue={100} />"#,
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .items_center()
                    .child(
                        hero::number_field()
                            .label("Timeout (s)")
                            .value(move || step_val.get())
                            .min(0.0)
                            .max(100.0)
                            .step(5.0)
                            .on_change(move |ev: &ValueNumberEvent| {
                                let ValueNumberEvent::Change { value } = ev;
                                step_val.set(*value);
                            }),
                    )
                    .child(
                        view()
                            .flex_row()
                            .gap_2()
                            .child(
                                hero::button("Reset to 10")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || step_val.set(10.0)),
                            )
                            .child(
                                hero::button("Max (100)")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || step_val.set(100.0)),
                            ),
                    )
            },
        ))
}

pub fn radio_group() -> impl IntoElement {
    let plan = signal("pro".to_string());
    let shipping = signal("standard".to_string());
    let rg_disabled = signal(false);
    let rg_desc = signal(false);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section_with_controls(
            "Plans",
            move || {
                let mut code = format!(
                    "hero::radio_group()\n    .label(\"Billing plan\")\n    .child(hero::radio(\"Starter\"){} .selected(move || plan.get() == \"starter\"))",
                    if rg_disabled.get() {
                        ".disabled(true)"
                    } else {
                        ""
                    },
                );
                if rg_desc.get() {
                    code.push_str("\n    // descriptions enabled");
                }
                code
            },
            move || {
                format!(
                    "<RadioGroup value=\"{}\"{}>\n  <Label>Billing plan</Label>\n  <Radio value=\"starter\">Starter</Radio>\n  <Radio value=\"pro\">Pro</Radio>\n  <Radio value=\"enterprise\">Enterprise</Radio>\n</RadioGroup>",
                    plan.get(),
                    if rg_disabled.get() { " isDisabled" } else { "" },
                )
            },
            move || rg_disabled.get() || rg_desc.get(),
            move || {
                rg_disabled.set(false);
                rg_desc.set(false);
            },
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .child(
                        hero::radio_group()
                            .label("Billing plan")
                            .child(
                                hero::radio("Starter")
                                    .description(move || {
                                        if rg_desc.get() {
                                            "For personal projects."
                                        } else {
                                            ""
                                        }
                                    })
                                    .disabled(move || rg_disabled.get())
                                    .selected(move || plan.get() == "starter")
                                    .on_select(move || plan.set("starter".to_string())),
                            )
                            .child(
                                hero::radio("Pro")
                                    .description(move || {
                                        if rg_desc.get() {
                                            "For growing teams."
                                        } else {
                                            ""
                                        }
                                    })
                                    .disabled(move || rg_disabled.get())
                                    .selected(move || plan.get() == "pro")
                                    .on_select(move || plan.set("pro".to_string())),
                            )
                            .child(
                                hero::radio("Enterprise")
                                    .description(move || {
                                        if rg_desc.get() {
                                            "Custom SLAs and support."
                                        } else {
                                            ""
                                        }
                                    })
                                    .disabled(move || rg_disabled.get())
                                    .selected(move || plan.get() == "enterprise")
                                    .on_select(move || plan.set("enterprise".to_string())),
                            ),
                    )
                    .child(
                        text(move || format!("Selected plan: {}", plan.get()))
                            .text_size(px(12.0))
                            .text_color(move || active_theme().muted),
                    )
            },
            move || {
                view()
                    .flex_col()
                    .gap_4()
                    .child(control_switch("isDisabled", rg_disabled))
                    .child(control_switch("showDescription", rg_desc))
            },
        ))
        .child(preview_section(
            "With Description",
            r#"hero::radio("Standard")
    .description("Delivered in 5-7 business days.")
    .selected(move || shipping.get() == "standard")"#,
            r#"<Radio value="standard">
  <Radio.Content>
    <Label>Standard</Label>
    <Description>Delivered in 5-7 business days.</Description>
  </Radio.Content>
</Radio>"#,
            move || {
                hero::radio_group()
                    .label("Delivery method")
                    .child(
                        hero::radio("Standard")
                            .description("Delivered in 5-7 business days.")
                            .selected(move || shipping.get() == "standard")
                            .on_select(move || shipping.set("standard".to_string())),
                    )
                    .child(
                        hero::radio("Express")
                            .description("Delivered in 1-2 business days.")
                            .selected(move || shipping.get() == "express")
                            .on_select(move || shipping.set("express".to_string())),
                    )
                    .child(
                        hero::radio("Same day")
                            .description("Unavailable in your region.")
                            .disabled(true),
                    )
            },
        ))
}

pub fn search_field() -> impl IntoElement {
    let q = signal(String::new());
    let submitted = signal("None".to_string());
    let sf_dis = signal(false);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section_with_controls(
            "Interactive Search",
            move || {
                format!(
                    "hero::search_field()\n    .placeholder(\"Search components...\")\n    .disabled({})\n    .value(move || q.get())",
                    sf_dis.get()
                )
            },
            move || {
                format!(
                    "<SearchField isDisabled={{{}}} value={{q}} onChange={{setQ}}>\n  <SearchField.Group><SearchField.Input placeholder=\"Search components...\" /></SearchField.Group>\n</SearchField>",
                    sf_dis.get()
                )
            },
            move || sf_dis.get(),
            move || sf_dis.set(false),
            move || {
                view()
                    .flex_col()
                    .gap_2()
                    .w(px(300.0))
                    .child(
                        hero::search_field()
                            .placeholder("Search components...")
                            .disabled(move || sf_dis.get())
                            .value(move || q.get())
                            .on_change(move |ev: &SearchFieldEvent| match ev {
                                SearchFieldEvent::Change { value } => q.set(value.to_string()),
                                SearchFieldEvent::Clear => q.set(String::new()),
                                SearchFieldEvent::Submit { value } => {
                                    submitted.set(value.to_string())
                                }
                            }),
                    )
                    .child(
                        text(move || {
                            format!("Query: \"{}\" · Submitted: {}", q.get(), submitted.get())
                        })
                        .text_size(px(12.0))
                        .text_color(move || active_theme().muted),
                    )
            },
            move || view().flex_col().gap_4().child(control_switch("isDisabled", sf_dis)),
        ))
        .child(preview_section(
            "Disabled",
            r#"hero::search_field().placeholder("Search disabled").disabled(true)"#,
            r#"<SearchField isDisabled><SearchField.Input /></SearchField>"#,
            || {
                view().w(px(320.0)).child(
                    hero::search_field()
                        .placeholder("Search disabled")
                        .disabled(true),
                )
            },
        ))
}

pub fn textarea() -> impl IntoElement {
    let bio = signal(String::new());
    let ta_inv = signal(false);
    let ta_dis = signal(false);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section_with_controls(
            "Variants",
            move || {
                format!(
                    "hero::text_area()\n    .placeholder(\"Write a short bio...\")\n    .invalid({})\n    .disabled({})",
                    ta_inv.get(),
                    ta_dis.get()
                )
            },
            move || {
                format!(
                    "<TextArea isInvalid={{{}}} isDisabled={{{}}} placeholder=\"Write a short bio...\" />",
                    ta_inv.get(),
                    ta_dis.get()
                )
            },
            move || ta_inv.get() || ta_dis.get(),
            move || {
                ta_inv.set(false);
                ta_dis.set(false);
            },
            move || {
                view()
                    .flex_col()
                    .gap_3()
                    .w(px(320.0))
                    .child(
                        hero::text_area()
                            .placeholder("Write a short bio...")
                            .invalid(move || ta_inv.get())
                            .disabled(move || ta_dis.get())
                            .value(move || bio.get())
                            .on_change(move |ev: &InputEvent| {
                                if let InputEvent::Change { value } = ev {
                                    bio.set(value.to_string());
                                }
                            }),
                    )
                    .child(
                        text(move || format!("{} characters", bio.get().chars().count()))
                            .text_size(px(12.0))
                            .text_color(move || active_theme().muted),
                    )
            },
            move || {
                view()
                    .flex_col()
                    .gap_4()
                    .child(control_switch("isInvalid", ta_inv))
                    .child(control_switch("isDisabled", ta_dis))
            },
        ))
        .child(preview_section(
            "Validation",
            r#"hero::text_area().height(84.0).invalid(true).value("Too short")
hero::text_area().height(84.0).placeholder("Disabled").disabled(true)"#,
            r#"<TextArea isInvalid value="Too short" />
<TextArea isDisabled placeholder="Disabled" />"#,
            || {
                view()
                    .flex_col()
                    .gap_3()
                    .w(px(340.0))
                    .child(
                        hero::text_area()
                            .height(84.0)
                            .invalid(true)
                            .value("Too short"),
                    )
                    .child(
                        hero::text_area()
                            .height(84.0)
                            .placeholder("Disabled")
                            .disabled(true),
                    )
            },
        ))
}

pub fn textfield() -> impl IntoElement {
    let email = signal(String::new());
    let tf_req = signal(true);
    let tf_inv = signal(false);
    let tf_dis = signal(false);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section_with_controls(
            "Complete Field",
            move || {
                let mut code = format!(
                    "hero::text_field()\n    .child(hero::label(\"Email\").required({}))\n    .child(hero::input_field().placeholder(\"you@example.com\").invalid({}).disabled({}))",
                    tf_req.get(),
                    tf_inv.get(),
                    tf_dis.get(),
                );
                if tf_inv.get() {
                    code.push_str("\n    .child(hero::field_error(\"Enter a valid email address.\"))");
                } else {
                    code.push_str("\n    .child(hero::description(\"Used for sign-in notifications.\"))");
                }
                code
            },
            move || {
                format!(
                    "<TextField{}{}{}>\n  <Label>Email</Label>\n  <Input placeholder=\"you@example.com\" />\n  {}\n</TextField>",
                    if tf_req.get() { " isRequired" } else { "" },
                    if tf_inv.get() { " isInvalid" } else { "" },
                    if tf_dis.get() { " isDisabled" } else { "" },
                    if tf_inv.get() {
                        "<FieldError>Enter a valid email address.</FieldError>"
                    } else {
                        "<Description>Used for sign-in notifications.</Description>"
                    },
                )
            },
            move || !tf_req.get() || tf_inv.get() || tf_dis.get(),
            move || {
                tf_req.set(true);
                tf_inv.set(false);
                tf_dis.set(false);
            },
            move || {
                view().w(px(340.0)).child(
                    hero::text_field()
                        .child(hero::label("Email").required(move || tf_req.get()))
                        .child(
                            hero::input_field()
                                .placeholder("you@example.com")
                                .value(move || email.get())
                                .invalid(move || tf_inv.get())
                                .disabled(move || tf_dis.get())
                                .on_change(move |ev: &InputEvent| {
                                    if let InputEvent::Change { value } = ev {
                                        email.set(value.to_string());
                                    }
                                }),
                        )
                        .child(dynamic(move || {
                            if tf_inv.get() {
                                hero::field_error("Enter a valid email address.").into_element()
                            } else {
                                hero::description("Used for sign-in notifications.").into_element()
                            }
                        })),
                )
            },
            move || {
                view()
                    .flex_col()
                    .gap_4()
                    .child(control_switch("isRequired", tf_req))
                    .child(control_switch("isInvalid", tf_inv))
                    .child(control_switch("isDisabled", tf_dis))
            },
        ))
        .child(preview_section(
            "Validation",
            r#"hero::text_field()
    .child(hero::label("API Key").required(true))
    .child(hero::input_field().value("bad_key").invalid(true))
    .child(hero::field_error("Key must start with sk_live_."))"#,
            r#"<TextField isInvalid isRequired>
  <Label>API Key</Label>
  <Input value="bad_key" />
  <FieldError>Key must start with sk_live_.</FieldError>
</TextField>"#,
            || {
                view().w(px(340.0)).child(
                    hero::text_field()
                        .child(hero::label("API Key").required(true))
                        .child(hero::input_field().value("bad_key").invalid(true))
                        .child(hero::field_error("Key must start with sk_live_.")),
                )
            },
        ))
}
