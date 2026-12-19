//! Forms category demos (16 groups).

use hero::{
    ButtonVariant, InputEvent, InputVariant, SearchFieldEvent, ToggleChangeEvent, ValueNumberEvent,
    ValueStringEvent, active_theme,
};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::preview_section;

pub fn checkbox() -> impl IntoElement {
    let a = signal(true);
    let b = signal(false);
    preview_section(
        "Default & States",
        r#"hero::checkbox("Accept terms")
    .selected(move || checked.get())
    .on_change(move |ToggleChangeEvent::Change { selected }| checked.set(*selected))"#,
        r#"<Checkbox label="Accept terms" selected={checked()} onChange={(e) => checked.set(e.selected)} />"#,
        move || {
            view()
                .flex_col()
                .gap_3()
                .child(
                    hero::checkbox("Accept terms and conditions")
                        .checked(move || a.get())
                        .on_change(move |ev: &ToggleChangeEvent| {
                            let ToggleChangeEvent::Change { checked } = ev;
                            a.set(*checked);
                        }),
                )
                .child(
                    hero::checkbox("Subscribe to release notes")
                        .checked(move || b.get())
                        .on_change(move |ev: &ToggleChangeEvent| {
                            let ToggleChangeEvent::Change { checked } = ev;
                            b.set(*checked);
                        }),
                )
                .child(hero::checkbox("Indeterminate").indeterminate(true))
                .child(hero::checkbox("Disabled").disabled(true))
        },
    )
}

pub fn checkbox_group() -> impl IntoElement {
    let email = signal(true);
    let push = signal(false);
    preview_section(
        "Group Layout",
        r#"hero::checkbox_group()
    .label("Notifications")
    .child(hero::checkbox("Email").selected(move || email.get()))
    .child(hero::checkbox("Push").selected(move || push.get()))"#,
        r#"<CheckboxGroup label="Notifications">
  <Checkbox label="Email" selected={email()} />
  <Checkbox label="Push" selected={push()} />
</CheckboxGroup>"#,
        move || {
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
        },
    )
}

pub fn description() -> impl IntoElement {
    preview_section(
        "Usage",
        r#"hero::description("We will never share your email with anyone.")"#,
        r#"<Description text="We will never share your email with anyone." />"#,
        || hero::description("We will never share your email with anyone."),
    )
}

pub fn error_message() -> impl IntoElement {
    preview_section(
        "Validation Error",
        r#"hero::error_message("Please enter a valid email address.")"#,
        r#"<ErrorMessage text="Please enter a valid email address." />"#,
        || hero::error_message("Please enter a valid email address."),
    )
}

pub fn field_error() -> impl IntoElement {
    preview_section(
        "Field Error",
        r#"hero::field_error("Username is already taken.")"#,
        r#"<FieldError text="Username is already taken." />"#,
        || hero::field_error("Username is already taken."),
    )
}

pub fn fieldset() -> impl IntoElement {
    preview_section(
        "Grouped Fields",
        r#"hero::fieldset()
    .legend("Account")
    .description("Update your profile details.")
    .child(hero::input_field().placeholder("Display name"))"#,
        r#"<Fieldset legend="Account" description="Update your profile details.">
  <Input placeholder="Display name" />
</Fieldset>"#,
        || {
            hero::fieldset()
                .legend("Account")
                .description("Update your profile details.")
                .child(hero::input_field().placeholder("Display name"))
                .child(hero::input_field().placeholder("you@example.com"))
        },
    )
}

pub fn form() -> impl IntoElement {
    let submitted = signal(0_u32);
    preview_section(
        "Profile Form",
        r#"hero::form()
    .child(hero::text_field()...)
    .child(hero::button("Save").variant(ButtonVariant::Primary))
    .on_submit(...)"#,
        r#"<Form onSubmit={() => setSaved(n => n + 1)}>
  <TextField><Label text="Name" /><Input placeholder="Jane Doe" /></TextField>
  <Button label="Save" variant="primary" />
</Form>"#,
        move || {
            hero::form()
                .on_submit(move || submitted.update(|n| *n += 1))
                .child(
                    hero::text_field()
                        .child(hero::label("Full name").required(true))
                        .child(hero::input_field().placeholder("Jane Doe"))
                        .child(hero::description("Visible on your public profile.")),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .child(
                            hero::button("Save")
                                .variant(ButtonVariant::Primary)
                                .on_press(move || submitted.update(|n| *n += 1)),
                        )
                        .child(
                            text(move || format!("Submissions: {}", submitted.get()))
                                .text_size(px(12.5))
                                .text_color(move || active_theme().muted),
                        ),
                )
        },
    )
}

pub fn input() -> impl IntoElement {
    let val = signal(String::new());
    preview_section(
        "Variants",
        r#"hero::input_field().placeholder("Primary input")
hero::input_field().variant(InputVariant::Secondary).placeholder("Secondary")
hero::input_field().invalid(true).placeholder("Invalid")"#,
        r#"<Input placeholder="Primary input" />
<Input variant="secondary" placeholder="Secondary" />
<Input invalid placeholder="Invalid" />"#,
        move || {
            view()
                .flex_col()
                .gap_3()
                .w(px(320.0))
                .child(
                    hero::input_field()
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
                .child(
                    hero::input_field()
                        .invalid(true)
                        .placeholder("Invalid state"),
                )
        },
    )
}

pub fn input_group() -> impl IntoElement {
    preview_section(
        "Prefix & Suffix",
        r#"hero::input_group()
    .prefix("https://")
    .suffix(".dev")
    .placeholder("heroui")"#,
        r#"<InputGroup prefix="https://" suffix=".dev" placeholder="heroui" />"#,
        || {
            view().w(px(340.0)).child(
                hero::input_group()
                    .prefix("https://")
                    .suffix(".dev")
                    .placeholder("heroui"),
            )
        },
    )
}

pub fn input_otp() -> impl IntoElement {
    let code = signal("1234".to_string());
    preview_section(
        "Verification Code",
        r#"hero::input_otp()
    .length(6)
    .value(move || code.get())
    .on_change(...)"#,
        r#"<InputOtp length={6} value={code()} onChange={(e) => code.set(e.value)} />"#,
        move || {
            view()
                .flex_col()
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
                    text(move || format!("Code: {}", code.get()))
                        .text_size(px(12.5))
                        .text_color(move || active_theme().muted),
                )
        },
    )
}

pub fn label() -> impl IntoElement {
    preview_section(
        "Required & Optional",
        r#"hero::label("Email address").required(true)
hero::label("Nickname")"#,
        r#"<Label text="Email address" required />
<Label text="Nickname" />"#,
        || {
            view()
                .flex_col()
                .gap_2()
                .child(hero::label("Email address").required(true))
                .child(hero::label("Nickname"))
        },
    )
}

pub fn number_field() -> impl IntoElement {
    let qty = signal(2_f32);
    preview_section(
        "Stepper",
        r#"hero::number_field()
    .label("Quantity")
    .value(move || qty.get())
    .min(0.0).max(10.0).step(1.0)
    .on_change(...)"#,
        r#"<NumberField label="Quantity" value={qty()} min={0} max={10} step={1} />"#,
        move || {
            hero::number_field()
                .label("Quantity")
                .value(move || qty.get())
                .min(0.0)
                .max(10.0)
                .step(1.0)
                .on_change(move |ev: &ValueNumberEvent| {
                    let ValueNumberEvent::Change { value } = ev;
                    qty.set(*value);
                })
        },
    )
}

pub fn radio_group() -> impl IntoElement {
    let plan = signal("pro".to_string());
    preview_section(
        "Plans",
        r#"hero::radio_group()
    .label("Billing plan")
    .child(hero::radio("Starter").selected(move || plan.get() == "starter"))
    .child(hero::radio("Pro").selected(move || plan.get() == "pro"))"#,
        r#"<RadioGroup label="Billing plan">
  <Radio label="Starter" value="starter" />
  <Radio label="Pro" value="pro" />
</RadioGroup>"#,
        move || {
            hero::radio_group()
                .label("Billing plan")
                .child(
                    hero::radio("Starter")
                        .selected(move || plan.get() == "starter")
                        .on_select(move || plan.set("starter".to_string())),
                )
                .child(
                    hero::radio("Pro")
                        .selected(move || plan.get() == "pro")
                        .on_select(move || plan.set("pro".to_string())),
                )
                .child(
                    hero::radio("Enterprise")
                        .selected(move || plan.get() == "enterprise")
                        .on_select(move || plan.set("enterprise".to_string())),
                )
        },
    )
}

pub fn search_field() -> impl IntoElement {
    let q = signal(String::new());
    preview_section(
        "Interactive Search",
        r#"hero::search_field()
    .placeholder("Search components...")
    .value(move || q.get())
    .on_change(...)"#,
        r#"<SearchField placeholder="Search components..." value={q()} />"#,
        move || {
            view()
                .flex_col()
                .gap_2()
                .w(px(320.0))
                .child(
                    hero::search_field()
                        .placeholder("Search components...")
                        .value(move || q.get())
                        .on_change(move |ev: &SearchFieldEvent| match ev {
                            SearchFieldEvent::Change { value } => q.set(value.to_string()),
                            SearchFieldEvent::Clear => q.set(String::new()),
                            SearchFieldEvent::Submit { value } => q.set(value.to_string()),
                        }),
                )
                .child(
                    text(move || format!("Query: \"{}\"", q.get()))
                        .text_size(px(12.0))
                        .text_color(move || active_theme().muted),
                )
        },
    )
}

pub fn textarea() -> impl IntoElement {
    preview_section(
        "Variants",
        r#"hero::text_area().placeholder("Write a description...")"#,
        r#"<TextArea placeholder="Write a description..." />"#,
        || {
            view()
                .w(px(340.0))
                .child(hero::text_area().placeholder("Write a description..."))
        },
    )
}

pub fn textfield() -> impl IntoElement {
    preview_section(
        "Complete Field",
        r#"hero::text_field()
    .child(hero::label("Email").required(true))
    .child(hero::input_field().placeholder("you@example.com"))
    .child(hero::description("Used for sign-in notifications."))"#,
        r#"<TextField>
  <Label text="Email" required />
  <Input placeholder="you@example.com" />
  <Description text="Used for sign-in notifications." />
</TextField>"#,
        || {
            view().w(px(340.0)).child(
                hero::text_field()
                    .child(hero::label("Email").required(true))
                    .child(hero::input_field().placeholder("you@example.com"))
                    .child(hero::description("Used for sign-in notifications.")),
            )
        },
    )
}
