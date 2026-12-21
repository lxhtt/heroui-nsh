//! Batch 3: 1:1 ports of form & choice components from `@heroui/styles` 3.2.9:
//! `label`, `description`, `error-message`, `field-error`, `fieldset`, `input`, `textarea`,
//! `textfield`, `input-group`, `search-field`, `checkbox`, `checkbox-group`, `radio-group` (+ `radio`),
//! `switch`, `form`.

use nsh_core::{Checked, prelude::*};

use crate::motion::{DUR_CONTROL, DUR_FIELD_ERROR, overlay_pop_in, style_smooth};
use crate::theme::active_theme;
use crate::ui::composition::{FieldContext, in_surface, use_field_context};
use crate::ui::helpers::{
    HeroColor, HeroSize, clear, icon_check, icon_search, icon_x, pct, solid_colors,
};

// ---------------------------------------------------------------------------
// Label, Description, ErrorMessage, FieldError, Fieldset, Form
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Props)]
pub struct LabelProps {
    #[prop(default)]
    pub text: Prop<SharedString>,
    #[prop(default)]
    pub required: Prop<bool>,
    #[prop(default)]
    pub disabled: Prop<bool>,
}

#[component]
pub fn Label(props: LabelProps) -> impl IntoElement {
    let label = props.text;
    let required = props.required;
    let disabled = props.disabled;
    let ctx = use_field_context();
    view()
        .flex_row()
        .items_center()
        .gap(px(2.0))
        .opacity(move || {
            let dis = disabled.get() || ctx.is_some_and(|c| c.disabled.get());
            if dis {
                active_theme().disabled_opacity
            } else {
                1.0
            }
        })
        .child(
            text(move || label.get())
                .text_size(px(14.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || active_theme().foreground),
        )
        .child(dynamic(move || {
            let req = required.get() || ctx.is_some_and(|c| c.required.get());
            if req {
                Some(
                    text("*")
                        .text_size(px(14.0))
                        .text_color(move || active_theme().danger)
                        .into_element(),
                )
            } else {
                None
            }
        }))
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextMetaProps {
    #[prop(default)]
    pub text: Prop<SharedString>,
}

#[component]
pub fn Description(props: TextMetaProps) -> impl IntoElement {
    let label = props.text;
    text(move || label.get())
        .text_size(px(12.0))
        .text_color(move || active_theme().muted)
}

#[component]
pub fn ErrorMessage(props: TextMetaProps) -> impl IntoElement {
    let label = props.text;
    text(move || label.get())
        .text_size(px(12.0))
        .text_color(move || active_theme().danger)
}

#[component]
pub fn FieldError(props: TextMetaProps) -> impl IntoElement {
    let label = props.text;
    dynamic(move || {
        let s = label.get();
        if s.is_empty() {
            None
        } else {
            Some(
                overlay_pop_in(
                    text(s)
                        .text_size(px(12.0))
                        .text_color(move || active_theme().danger),
                    1.0,
                    0.0,
                    -4.0,
                    DUR_FIELD_ERROR,
                )
                .into_element(),
            )
        }
    })
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldsetProps {
    #[prop(default)]
    pub legend: Prop<SharedString>,
    #[prop(default)]
    pub description: Prop<SharedString>,
    pub children: Prop<Children>,
}

#[component]
pub fn Fieldset(props: FieldsetProps) -> impl IntoElement {
    let legend = props.legend;
    let desc = props.description;
    view()
        .flex_col()
        .gap_3()
        .p_4()
        .rounded(move || px(active_theme().radius_2xl()))
        .bg(move || active_theme().surface)
        .border(px(1.0))
        .border_color(move || active_theme().border)
        .child(dynamic(move || {
            let l = legend.get();
            if l.is_empty() {
                None
            } else {
                Some(
                    text(l)
                        .text_size(px(15.0))
                        .text_color(move || active_theme().foreground)
                        .into_element(),
                )
            }
        }))
        .child(dynamic(move || {
            let d = desc.get();
            if d.is_empty() {
                None
            } else {
                Some(
                    text(d)
                        .text_size(px(13.0))
                        .text_color(move || active_theme().muted)
                        .into_element(),
                )
            }
        }))
        .child(props.children)
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct FormProps {
    pub children: Prop<Children>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum FormEvent {
    Submit,
}

#[component]
pub fn Form(props: FormProps, _cx: Scope<FormEvent>) -> impl IntoElement {
    view().flex_col().gap_4().w(pct(1.0)).child(props.children)
}

// ---------------------------------------------------------------------------
// Input, TextArea, TextField, InputGroup, SearchField
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum InputVariant {
    #[default]
    Primary,
    Secondary,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputProps {
    #[prop(default)]
    pub value: Prop<SharedString>,
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    #[prop(default)]
    pub variant: Prop<InputVariant>,
    #[prop(default)]
    pub masked: Prop<bool>,
    #[prop(default)]
    pub disabled: Prop<bool>,
    #[prop(default)]
    pub readonly: Prop<bool>,
    #[prop(default)]
    pub invalid: Prop<bool>,
    #[prop(default)]
    pub full_width: Prop<bool>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum InputEvent {
    Change { value: String },
    Submit { value: String },
}

#[component]
pub fn Input(props: InputProps, cx: Scope<InputEvent>) -> impl IntoElement {
    let value = props.value;
    let placeholder = props.placeholder;
    let variant = props.variant;
    let masked = props.masked;
    let disabled = props.disabled;
    let readonly = props.readonly;
    let invalid = props.invalid;
    let full_width = props.full_width;
    let ctx = use_field_context();
    let on_surf = in_surface();

    style_smooth(
        view()
            .h(px(36.0))
            .px_3()
            .flex_row()
            .items_center()
            .w(move || {
                if full_width.get() {
                    pct(1.0)
                } else {
                    Length::from(px(220.0))
                }
            })
            .rounded(move || px(active_theme().field_radius))
            .bg(move || {
                let t = active_theme();
                match variant.get() {
                    InputVariant::Secondary => t.fill,
                    InputVariant::Primary if on_surf => t.fill,
                    InputVariant::Primary => t.field_background,
                }
            })
            .hover(|s| {
                s.bg(move || {
                    let t = active_theme();
                    match variant.get() {
                        InputVariant::Secondary => t.fill_hover,
                        InputVariant::Primary if on_surf => t.fill_hover,
                        InputVariant::Primary => t.field_hover,
                    }
                })
            })
            // Official input.css: border-width defaults to --field-border-width (0px), edge drawn by --field-shadow.
            .border(move || {
                let t = active_theme();
                let inv = invalid.get() || ctx.is_some_and(|c| c.invalid.get());
                px(if inv { 1.0 } else { t.field_border_width })
            })
            .border_color(move || {
                let t = active_theme();
                let inv = invalid.get() || ctx.is_some_and(|c| c.invalid.get());
                if inv { t.danger } else { t.field_border }
            })
            .when(
                variant.get_untracked() == InputVariant::Primary && !on_surf,
                |v| {
                    crate::styles::apply_shadow(
                        v,
                        crate::styles::ShadowTier::Field,
                        active_theme().mode,
                    )
                },
            )
            .focus_visible(|s| {
                s.outline(px(2.0))
                    .outline_offset(px(0.0))
                    .outline_color(move || {
                        let t = active_theme();
                        let inv = invalid.get() || ctx.is_some_and(|c| c.invalid.get());
                        if inv { t.danger } else { t.focus }
                    })
            })
            .transition_colors(),
        DUR_CONTROL,
    )
    .opacity(move || {
        let dis = disabled.get() || ctx.is_some_and(|c| c.disabled.get());
        if dis {
            active_theme().disabled_opacity
        } else {
            1.0
        }
    })
    .child(
        nsh_core::element::input()
            .flex_1()
            .h(pct(1.0))
            .value(move || value.get().to_string())
            .placeholder(move || placeholder.get().to_string())
            .masked(move || masked.get())
            .readonly(move || {
                readonly.get()
                    || disabled.get()
                    || ctx.is_some_and(|c| c.disabled.get() || c.read_only.get())
            })
            .text_size(px(14.0))
            .text_color(move || active_theme().field_foreground)
            .on_change(move |v: &str| {
                cx.emit(InputEvent::Change {
                    value: v.to_owned(),
                })
            })
            .on_submit(move |v: &str| {
                cx.emit(InputEvent::Submit {
                    value: v.to_owned(),
                })
            }),
    )
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextAreaProps {
    #[prop(default)]
    pub value: Prop<SharedString>,
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    #[prop(default = 56.0)]
    pub height: Prop<f32>,
    #[prop(default)]
    pub variant: Prop<InputVariant>,
    #[prop(default)]
    pub full_width: Prop<bool>,
    #[prop(default)]
    pub disabled: Prop<bool>,
    #[prop(default)]
    pub readonly: Prop<bool>,
    #[prop(default)]
    pub invalid: Prop<bool>,
}

#[component]
pub fn TextArea(props: TextAreaProps, cx: Scope<InputEvent>) -> impl IntoElement {
    let value = props.value;
    let placeholder = props.placeholder;
    let height = props.height;
    let variant = props.variant;
    let full_width = props.full_width;
    let disabled = props.disabled;
    let readonly = props.readonly;
    let invalid = props.invalid;

    let on_surf = in_surface();
    view()
        .w(move || {
            if full_width.get() {
                pct(1.0)
            } else {
                Length::from(px(220.0))
            }
        })
        .h(move || px(height.get()))
        .p_3()
        .rounded(move || px(active_theme().field_radius))
        .bg(move || {
            let t = active_theme();
            match variant.get() {
                InputVariant::Primary if on_surf => t.fill,
                InputVariant::Secondary => t.fill,
                InputVariant::Primary => t.field_background,
            }
        })
        .hover(|s| {
            s.bg(move || {
                let t = active_theme();
                match variant.get() {
                    InputVariant::Primary if on_surf => t.fill_hover,
                    InputVariant::Secondary => t.fill_hover,
                    InputVariant::Primary => t.field_hover,
                }
            })
        })
        .border(move || {
            let t = active_theme();
            px(if invalid.get() {
                1.0
            } else {
                t.field_border_width
            })
        })
        .border_color(move || {
            let t = active_theme();
            if invalid.get() {
                t.danger
            } else {
                t.field_border
            }
        })
        .when(variant.get_untracked() == InputVariant::Primary, |v| {
            crate::styles::apply_shadow(v, crate::styles::ShadowTier::Field, active_theme().mode)
        })
        .focus_visible(|s| {
            s.outline(px(2.0))
                .outline_offset(px(0.0))
                .outline_color(move || {
                    let t = active_theme();
                    if invalid.get() { t.danger } else { t.focus }
                })
        })
        .transition_colors()
        .duration(150.0)
        .opacity(move || {
            if disabled.get() {
                active_theme().disabled_opacity
            } else {
                1.0
            }
        })
        .child(
            nsh_core::element::input()
                .flex_1()
                .h(pct(1.0))
                .multiline(true)
                .value(move || value.get().to_string())
                .placeholder(move || placeholder.get().to_string())
                .readonly(move || readonly.get() || disabled.get())
                .text_size(px(14.0))
                .text_color(move || active_theme().field_foreground)
                .on_change(move |v: &str| {
                    cx.emit(InputEvent::Change {
                        value: v.to_owned(),
                    })
                }),
        )
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextFieldProps {
    #[prop(default)]
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub description: Prop<SharedString>,
    #[prop(default)]
    pub error: Prop<SharedString>,
    #[prop(default)]
    pub value: Prop<SharedString>,
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    #[prop(default)]
    pub required: Prop<bool>,
    #[prop(default)]
    pub disabled: Prop<bool>,
    #[prop(default)]
    pub masked: Prop<bool>,
    pub children: Prop<Children>,
}

#[component]
pub fn TextField(props: TextFieldProps, cx: Scope<InputEvent>) -> impl IntoElement {
    let label = props.label;
    let desc = props.description;
    let err = props.error;
    let value = props.value;
    let placeholder = props.placeholder;
    let required = props.required;
    let disabled = props.disabled;
    let masked = props.masked;

    let has_children = !props.children.get_untracked().is_empty();
    let ctx_disabled = signal(disabled.get_untracked());
    let ctx_invalid = signal(!err.get_untracked().is_empty());
    let ctx_required = signal(required.get_untracked());
    let ctx_readonly = signal(false);
    effect(move || {
        ctx_disabled.set(disabled.get());
        ctx_invalid.set(!err.get().is_empty());
        ctx_required.set(required.get());
    });
    let on_surf = in_surface();
    provide_context(FieldContext {
        disabled: ctx_disabled,
        invalid: ctx_invalid,
        required: ctx_required,
        read_only: ctx_readonly,
        on_surface: on_surf,
    });

    view()
        .flex_col()
        .gap(px(6.0))
        .w(pct(1.0))
        .child(dynamic(move || {
            let l = label.get();
            if l.is_empty() {
                None
            } else {
                Some(
                    crate::ui::forms::label()
                        .text(l)
                        .required(move || required.get())
                        .disabled(move || disabled.get())
                        .into_element(),
                )
            }
        }))
        .when(!has_children, |v| {
            v.child(
                nsh_core::element::input()
                    .h(px(40.0))
                    .px_3()
                    .w(pct(1.0))
                    .rounded(move || px(active_theme().field_radius))
                    .bg(move || active_theme().field_background)
                    .border(px(1.0))
                    .border_color(move || {
                        let t = active_theme();
                        if err.get().is_empty() {
                            t.border
                        } else {
                            t.danger
                        }
                    })
                    .value(move || value.get().to_string())
                    .placeholder(move || placeholder.get().to_string())
                    .masked(move || masked.get())
                    .readonly(move || disabled.get())
                    .text_size(px(14.0))
                    .text_color(move || active_theme().field_foreground)
                    .on_change(move |v: &str| {
                        cx.emit(InputEvent::Change {
                            value: v.to_owned(),
                        })
                    })
                    .on_submit(move |v: &str| {
                        cx.emit(InputEvent::Submit {
                            value: v.to_owned(),
                        })
                    }),
            )
        })
        .child(props.children)
        .child(dynamic(move || {
            let e = err.get();
            if !e.is_empty() {
                Some(
                    text(e)
                        .text_size(px(12.0))
                        .text_color(move || active_theme().danger)
                        .into_element(),
                )
            } else {
                let d = desc.get();
                if d.is_empty() {
                    None
                } else {
                    Some(
                        text(d)
                            .text_size(px(12.0))
                            .text_color(move || active_theme().muted)
                            .into_element(),
                    )
                }
            }
        }))
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputGroupProps {
    #[prop(default)]
    pub prefix: Prop<SharedString>,
    #[prop(default)]
    pub suffix: Prop<SharedString>,
    #[prop(default)]
    pub value: Prop<SharedString>,
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    #[prop(default)]
    pub disabled: Prop<bool>,
}

#[component]
pub fn InputGroup(props: InputGroupProps, cx: Scope<InputEvent>) -> impl IntoElement {
    let prefix = props.prefix;
    let suffix = props.suffix;
    let value = props.value;
    let placeholder = props.placeholder;
    let disabled = props.disabled;

    view()
        .h(px(40.0))
        .px_3()
        .flex_row()
        .items_center()
        .gap_2()
        .w(pct(1.0))
        .rounded(move || px(active_theme().field_radius))
        .bg(move || active_theme().field_background)
        .border(px(1.0))
        .border_color(move || active_theme().border)
        .child(dynamic(move || {
            let p = prefix.get();
            if p.is_empty() {
                None
            } else {
                Some(
                    text(p)
                        .text_size(px(13.0))
                        .text_color(move || active_theme().muted)
                        .into_element(),
                )
            }
        }))
        .child(
            nsh_core::element::input()
                .flex_1()
                .h(pct(1.0))
                .value(move || value.get().to_string())
                .placeholder(move || placeholder.get().to_string())
                .readonly(move || disabled.get())
                .text_size(px(14.0))
                .text_color(move || active_theme().field_foreground)
                .on_change(move |v: &str| {
                    cx.emit(InputEvent::Change {
                        value: v.to_owned(),
                    })
                }),
        )
        .child(dynamic(move || {
            let s = suffix.get();
            if s.is_empty() {
                None
            } else {
                Some(
                    text(s)
                        .text_size(px(13.0))
                        .text_color(move || active_theme().muted)
                        .into_element(),
                )
            }
        }))
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct SearchFieldProps {
    #[prop(default)]
    pub value: Prop<SharedString>,
    #[prop(default = SharedString::from("Search..."))]
    pub placeholder: Prop<SharedString>,
    #[prop(default)]
    pub disabled: Prop<bool>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum SearchFieldEvent {
    Change { value: String },
    Submit { value: String },
    Clear,
}

#[component]
pub fn SearchField(props: SearchFieldProps, cx: Scope<SearchFieldEvent>) -> impl IntoElement {
    let value = props.value;
    let placeholder = props.placeholder;
    let disabled = props.disabled;

    crate::styles::apply_shadow(
        view()
            .h(px(36.0))
            .px_3()
            .flex_row()
            .items_center()
            .gap_2()
            .w(pct(1.0))
            .rounded(move || px(active_theme().field_radius))
            .bg(move || active_theme().field_background)
            .hover(|s| s.bg(move || active_theme().field_hover))
            .transition_colors()
            .duration(150.0)
            .border(move || px(active_theme().field_border_width))
            .border_color(move || active_theme().field_border),
        crate::styles::ShadowTier::Field,
        active_theme().mode,
    )
    .child(dynamic(move || {
        Some(icon_search(active_theme().muted, 15.0).into_element())
    }))
    .child(
        nsh_core::element::input()
            .flex_1()
            .h(pct(1.0))
            .value(move || value.get().to_string())
            .placeholder(move || placeholder.get().to_string())
            .readonly(move || disabled.get())
            .text_size(px(14.0))
            .text_color(move || active_theme().field_foreground)
            .on_change(move |v: &str| {
                cx.emit(SearchFieldEvent::Change {
                    value: v.to_owned(),
                })
            })
            .on_submit(move |v: &str| {
                cx.emit(SearchFieldEvent::Submit {
                    value: v.to_owned(),
                })
            }),
    )
    .child(dynamic(move || {
        if value.get().is_empty() {
            None
        } else {
            Some(
                view()
                    .role(AccessibilityRole::Button)
                    .p(px(2.0))
                    .rounded(px(999.0))
                    .hover(|s| s.bg(move || active_theme().default))
                    .on_press(move || cx.emit(SearchFieldEvent::Clear))
                    .child(icon_x(active_theme().muted, 13.0))
                    .into_element(),
            )
        }
    }))
}

// ---------------------------------------------------------------------------
// Checkbox, CheckboxGroup, Radio, RadioGroup, Switch
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
#[prop(rename_all = "kebab-case")]
pub enum CheckboxVariant {
    #[default]
    Primary,
    Secondary,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckboxProps {
    #[prop(default)]
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub description: Prop<SharedString>,
    #[prop(default)]
    pub checked: Prop<bool>,
    #[prop(default)]
    pub indeterminate: Prop<bool>,
    #[prop(default)]
    pub disabled: Prop<bool>,
    #[prop(default)]
    pub invalid: Prop<bool>,
    #[prop(default)]
    pub variant: Prop<CheckboxVariant>,
    #[prop(default)]
    pub full_rounded: Prop<bool>,
    pub children: Prop<Children>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToggleChangeEvent {
    Change { checked: bool },
}

#[component]
pub fn Checkbox(props: CheckboxProps, cx: Scope<ToggleChangeEvent>) -> impl IntoElement {
    let label = props.label;
    let desc = props.description;
    let checked = props.checked;
    let indeterminate = props.indeterminate;
    let disabled = props.disabled;
    let invalid = props.invalid;
    let variant = props.variant;
    let full_rounded = props.full_rounded;
    let children = props.children;

    let selected = move || checked.get() || indeterminate.get();

    view()
        .role(AccessibilityRole::Checkbox)
        .disabled(move || disabled.get())
        .accessibility_state(move || AccessibilityState {
            checked: Some(if indeterminate.get() {
                Checked::Mixed
            } else if checked.get() {
                Checked::True
            } else {
                Checked::False
            }),
            ..AccessibilityState::default()
        })
        .flex_col()
        .gap(px(4.0))
        .cursor_pointer()
        .focus_visible(|s| {
            s.outline(px(2.0))
                .outline_offset(px(2.0))
                .outline_color(move || active_theme().focus)
        })
        .opacity(move || {
            if disabled.get() {
                active_theme().disabled_opacity
            } else {
                1.0
            }
        })
        .on_press(move || {
            if !disabled.get() {
                cx.emit(ToggleChangeEvent::Change {
                    checked: !checked.get(),
                });
            }
        })
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(12.0))
                .child(
                    view()
                        .w(px(16.0))
                        .h(px(16.0))
                        .items_center()
                        .justify_center()
                        .rounded(move || {
                            if full_rounded.get() {
                                px(active_theme().radius_2xl())
                            } else {
                                px(active_theme().radius_md())
                            }
                        })
                        .transition_all()
                        .duration(150.0)
                        .ease_bezier(0.23, 1.0, 0.32, 1.0)
                        .bg(move || {
                            let t = active_theme();
                            if selected() {
                                if invalid.get() { t.danger } else { t.accent }
                            } else if variant.get() == CheckboxVariant::Secondary {
                                t.default
                            } else {
                                t.field_background
                            }
                        })
                        .hover(|s| {
                            s.bg(move || {
                                let t = active_theme();
                                if selected() {
                                    if invalid.get() {
                                        t.danger_hover
                                    } else {
                                        t.accent_hover
                                    }
                                } else if variant.get() == CheckboxVariant::Secondary {
                                    t.default
                                } else {
                                    t.field_hover
                                }
                            })
                        })
                        .border(move || {
                            let t = active_theme();
                            px(if invalid.get() {
                                1.0
                            } else if selected() {
                                0.0
                            } else {
                                t.field_border_width
                            })
                        })
                        .border_color(move || {
                            let t = active_theme();
                            if selected() {
                                clear()
                            } else if invalid.get() {
                                t.danger
                            } else {
                                t.field_border
                            }
                        })
                        .when(variant.get_untracked() == CheckboxVariant::Primary, |v| {
                            crate::styles::apply_shadow(
                                v,
                                crate::styles::ShadowTier::Field,
                                active_theme().mode,
                            )
                        })
                        .child(dynamic(move || {
                            if indeterminate.get() {
                                Some(
                                    view()
                                        .w(px(8.0))
                                        .h(px(2.0))
                                        .rounded(px(1.0))
                                        .bg(move || active_theme().accent_foreground)
                                        .into_element(),
                                )
                            } else if checked.get() {
                                if children.get().is_empty() {
                                    Some(
                                        icon_check(active_theme().accent_foreground, 11.0)
                                            .into_element(),
                                    )
                                } else {
                                    Some(children.get().into_element())
                                }
                            } else {
                                None
                            }
                        })),
                )
                .child(
                    text(move || label.get())
                        .text_size(px(14.0))
                        .text_color(move || active_theme().foreground),
                ),
        )
        .child(dynamic(move || {
            let d = desc.get();
            if d.is_empty() {
                None
            } else {
                Some(
                    view()
                        .pl(px(28.0))
                        .child(
                            text(d)
                                .text_size(px(12.0))
                                .text_color(move || active_theme().muted),
                        )
                        .into_element(),
                )
            }
        }))
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct GroupFieldProps {
    #[prop(default)]
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub description: Prop<SharedString>,
    #[prop(default)]
    pub error: Prop<SharedString>,
    #[prop(default)]
    pub orientation: Prop<SharedString>,
    pub children: Prop<Children>,
}

#[component]
pub fn CheckboxGroup(props: GroupFieldProps) -> impl IntoElement {
    let label = props.label;
    let desc = props.description;
    let err = props.error;
    let orientation = props.orientation;
    view()
        .flex_col()
        .gap_2()
        .child(dynamic(move || {
            let l = label.get();
            (!l.is_empty()).then(|| {
                text(l)
                    .text_size(px(14.0))
                    .text_color(move || active_theme().foreground)
                    .into_element()
            })
        }))
        .child(
            view()
                .when(orientation.get_untracked().as_str() == "horizontal", |v| {
                    v.flex_row().flex_wrap().gap_4()
                })
                .when(orientation.get_untracked().as_str() != "horizontal", |v| {
                    v.flex_col().gap_2()
                })
                .child(props.children),
        )
        .child(dynamic(move || {
            let e = err.get();
            if !e.is_empty() {
                Some(
                    text(e)
                        .text_size(px(12.0))
                        .text_color(move || active_theme().danger)
                        .into_element(),
                )
            } else {
                let d = desc.get();
                (!d.is_empty()).then(|| {
                    text(d)
                        .text_size(px(12.0))
                        .text_color(move || active_theme().muted)
                        .into_element()
                })
            }
        }))
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct RadioProps {
    #[prop(default)]
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub description: Prop<SharedString>,
    #[prop(default)]
    pub selected: Prop<bool>,
    #[prop(default)]
    pub disabled: Prop<bool>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum SelectEvent {
    Select,
}

#[component]
pub fn Radio(props: RadioProps, cx: Scope<SelectEvent>) -> impl IntoElement {
    let label = props.label;
    let desc = props.description;
    let selected = props.selected;
    let disabled = props.disabled;

    view()
        .role(AccessibilityRole::Radio)
        .disabled(move || disabled.get())
        .accessibility_state(move || AccessibilityState {
            selected: selected.get(),
            ..AccessibilityState::default()
        })
        .flex_col()
        .gap(px(2.0))
        .cursor_pointer()
        .focus_visible(|s| {
            s.outline(px(2.0))
                .outline_offset(px(2.0))
                .outline_color(move || active_theme().focus)
        })
        .opacity(move || {
            if disabled.get() {
                active_theme().disabled_opacity
            } else {
                1.0
            }
        })
        .on_press(move || {
            if !disabled.get() {
                cx.emit(SelectEvent::Select);
            }
        })
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .child(crate::styles::apply_shadow(
                    view()
                        .w(px(16.0))
                        .h(px(16.0))
                        .items_center()
                        .justify_center()
                        .rounded(px(999.0))
                        .transition_all()
                        .duration(150.0)
                        .ease_out()
                        .bg(move || active_theme().field_background)
                        .hover(|s| s.bg(move || active_theme().field_hover))
                        .border(move || {
                            if selected.get() {
                                px(5.0)
                            } else {
                                px(active_theme().field_border_width)
                            }
                        })
                        .border_color(move || {
                            let t = active_theme();
                            if selected.get() {
                                t.accent
                            } else {
                                t.field_border
                            }
                        }),
                    crate::styles::ShadowTier::Field,
                    active_theme().mode,
                ))
                .child(
                    text(move || label.get())
                        .text_size(px(14.0))
                        .text_color(move || active_theme().foreground),
                ),
        )
        .child(dynamic(move || {
            let d = desc.get();
            (!d.is_empty()).then(|| {
                view()
                    .pl(px(26.0))
                    .child(
                        text(d)
                            .text_size(px(12.0))
                            .text_color(move || active_theme().muted),
                    )
                    .into_element()
            })
        }))
}

#[component]
pub fn RadioGroup(props: GroupFieldProps) -> impl IntoElement {
    let label = props.label;
    let desc = props.description;
    let err = props.error;
    let orientation = props.orientation;
    view()
        .flex_col()
        .gap_2()
        .child(dynamic(move || {
            let l = label.get();
            (!l.is_empty()).then(|| {
                text(l)
                    .text_size(px(14.0))
                    .text_color(move || active_theme().foreground)
                    .into_element()
            })
        }))
        .child(
            view()
                .when(orientation.get_untracked().as_str() == "horizontal", |v| {
                    v.flex_row().flex_wrap().gap_4()
                })
                .when(orientation.get_untracked().as_str() != "horizontal", |v| {
                    v.flex_col().gap_2()
                })
                .child(props.children),
        )
        .child(dynamic(move || {
            let e = err.get();
            if !e.is_empty() {
                Some(
                    text(e)
                        .text_size(px(12.0))
                        .text_color(move || active_theme().danger)
                        .into_element(),
                )
            } else {
                let d = desc.get();
                (!d.is_empty()).then(|| {
                    text(d)
                        .text_size(px(12.0))
                        .text_color(move || active_theme().muted)
                        .into_element()
                })
            }
        }))
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct SwitchProps {
    #[prop(default)]
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub checked: Prop<bool>,
    #[prop(default)]
    pub size: Prop<HeroSize>,
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Accessible name when no visible label is rendered.
    #[prop(default)]
    pub aria_label: Prop<SharedString>,
    /// Place the visible label before the track, within the same clickable control.
    #[prop(default)]
    pub label_before: Prop<bool>,
    /// Optional selected track color (the unselected track retains theme defaults).
    #[prop(default)]
    pub selected_color: Prop<Option<HeroColor>>,
    /// Content centered inside the thumb, for example a reactive SVG icon.
    pub children: Prop<Children>,
}

#[component]
pub fn Switch(props: SwitchProps, cx: Scope<ToggleChangeEvent>) -> impl IntoElement {
    let label = props.label;
    let checked = props.checked;
    let size = props.size;
    let disabled = props.disabled;
    let aria_label = props.aria_label;
    let label_before = props.label_before;
    let selected_color = props.selected_color;
    let label_node = move || {
        let l = label.get();
        (!l.is_empty()).then(|| {
            text(l)
                .text_size(px(14.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || active_theme().foreground)
                .into_element()
        })
    };

    let metrics = move || match size.get() {
        HeroSize::Sm => (32.0, 16.0, 16.5, 12.0),
        HeroSize::Md => (40.0, 20.0, 22.0, 16.0),
        HeroSize::Lg => (48.0, 24.0, 27.5, 20.0),
    };

    view()
        .role(AccessibilityRole::Switch)
        .label(move || {
            let name = aria_label.get();
            if name.is_empty() { label.get() } else { name }
        })
        .disabled(move || disabled.get())
        .accessibility_state(move || AccessibilityState {
            checked: Some(if checked.get() {
                Checked::True
            } else {
                Checked::False
            }),
            ..AccessibilityState::default()
        })
        .flex_row()
        .items_center()
        .gap_3()
        .opacity(move || {
            if disabled.get() {
                active_theme().disabled_opacity
            } else {
                1.0
            }
        })
        .on_press(move || {
            if !disabled.get() {
                cx.emit(ToggleChangeEvent::Change {
                    checked: !checked.get(),
                });
            }
        })
        .cursor_pointer()
        .focus_visible(|s| {
            s.outline(px(2.0))
                .outline_offset(px(2.0))
                .outline_color(move || active_theme().focus)
        })
        .child(dynamic(move || {
            label_before.get().then(label_node).flatten()
        }))
        .child(crate::motion::style_smooth(
            view()
                .w(move || px(metrics().0))
                .h(move || px(metrics().1))
                .p(px(2.0))
                .flex_row()
                .items_center()
                .rounded(move || {
                    let t = active_theme();
                    px(if size.get() == HeroSize::Sm {
                        t.radius_lg()
                    } else {
                        t.radius_xl()
                    })
                })
                .bg(move || {
                    let t = active_theme();
                    if checked.get() {
                        solid_colors(t, selected_color.get().unwrap_or(HeroColor::Accent)).0
                    } else {
                        t.default
                    }
                })
                .hover(|s| {
                    s.bg(move || {
                        let t = active_theme();
                        if checked.get() {
                            match selected_color.get().unwrap_or(HeroColor::Accent) {
                                HeroColor::Default => t.default_hover,
                                HeroColor::Accent => t.accent_hover,
                                HeroColor::Success => t.success_hover,
                                HeroColor::Warning => t.warning_hover,
                                HeroColor::Danger => t.danger_hover,
                            }
                        } else {
                            crate::theme::mix_oklab_css(t.default, 0.80, clear(), 0.20)
                        }
                    })
                })
                .transition_colors()
                .child(crate::motion::style_fluid(
                    view()
                        .ml(move || {
                            px(if checked.get() {
                                (metrics().0 - metrics().2 - 4.0).max(0.0)
                            } else {
                                0.0
                            })
                        })
                        .w(move || px(metrics().2))
                        .h(move || px(metrics().3))
                        .rounded(move || {
                            let t = active_theme();
                            px(match size.get() {
                                HeroSize::Sm => t.radius_md(),
                                HeroSize::Md => t.radius_lg(),
                                HeroSize::Lg => t.radius_xl(),
                            })
                        })
                        .flex_row()
                        .items_center()
                        .justify_center()
                        .shadow_xs()
                        .transition_all()
                        .bg(move || {
                            let t = active_theme();
                            if disabled.get() {
                                crate::theme::with_alpha(t.default_foreground, 0.2)
                            } else if checked.get() {
                                t.accent_foreground
                            } else {
                                t.white
                            }
                        })
                        .child(props.children),
                    300.0,
                )),
            250.0,
        ))
        .child(dynamic(move || {
            (!label_before.get()).then(label_node).flatten()
        }))
}
