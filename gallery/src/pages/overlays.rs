//! Overlays category demos (7 groups).

use hero::{
    ButtonSize, ButtonVariant, DrawerPlacement, HeroColor, TooltipPlacement, active_theme,
    dismiss_toast, push_toast,
};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::{note_banner, preview_section};

pub fn alert_dialog() -> impl IntoElement {
    let open = signal(false);
    let last = signal("None".to_string());
    view()
        .flex_col()
        .gap_4()
        .child(preview_section(
            "Confirmation",
            r#"hero::alert_dialog()
    .open(move || open.get())
    .title("Delete project?")
    .description("This action cannot be undone.")
    .confirm_label("Delete")
    .on_confirm(...)
    .on_cancel(...)"#,
            r#"<AlertDialog open={open()} title="Delete project?" confirmLabel="Delete" />"#,
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(
                        hero::button("Delete Project")
                            .variant(ButtonVariant::Danger)
                            .on_press(move || open.set(true)),
                    )
                    .child(
                        text(move || format!("Last action: {}", last.get()))
                            .text_size(px(12.5))
                            .text_color(move || active_theme().muted),
                    )
                    .child(
                        hero::alert_dialog()
                            .open(move || open.get())
                            .title("Delete project?")
                            .description("This action cannot be undone.")
                            .confirm_label("Delete")
                            .cancel_label("Cancel")
                            .status(HeroColor::Danger)
                            .on_confirm(move || {
                                last.set("Confirmed".to_string());
                                open.set(false);
                            })
                            .on_cancel(move || {
                                last.set("Cancelled".to_string());
                                open.set(false);
                            }),
                    )
            },
        ))
        .child(note_banner(
            "AlertDialog, Modal, Drawer, and Sheet render as full-viewport native overlay portals with backdrop click and Escape dismissal.",
        ))
}

pub fn drawer() -> impl IntoElement {
    let open = signal(false);
    let placement = signal(DrawerPlacement::Right);
    preview_section(
        "Placements",
        r#"hero::drawer().open(move || open.get()).placement(DrawerPlacement::Right).title("Details")"#,
        r#"<Drawer open={open()} placement="right" title="Details">...</Drawer>"#,
        move || {
            view()
                .flex_row()
                .flex_wrap()
                .gap_2()
                .child(
                    hero::button("Left")
                        .variant(ButtonVariant::Secondary)
                        .on_press(move || {
                            placement.set(DrawerPlacement::Left);
                            open.set(true);
                        }),
                )
                .child(
                    hero::button("Right")
                        .variant(ButtonVariant::Secondary)
                        .on_press(move || {
                            placement.set(DrawerPlacement::Right);
                            open.set(true);
                        }),
                )
                .child(
                    hero::button("Top")
                        .variant(ButtonVariant::Secondary)
                        .on_press(move || {
                            placement.set(DrawerPlacement::Top);
                            open.set(true);
                        }),
                )
                .child(
                    hero::button("Bottom")
                        .variant(ButtonVariant::Secondary)
                        .on_press(move || {
                            placement.set(DrawerPlacement::Bottom);
                            open.set(true);
                        }),
                )
                .child(
                    hero::drawer()
                        .open(move || open.get())
                        .placement(move || placement.get())
                        .title("Drawer Panel")
                        .on_close(move || open.set(false))
                        .child(
                            text("Drawer content slides in along the selected edge.")
                                .text_size(px(13.5)),
                        ),
                )
        },
    )
}

pub fn modal() -> impl IntoElement {
    let open = signal(false);
    let form_open = signal(false);
    let name = signal(String::new());
    let saved = signal("None".to_string());
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Dialog",
            r#"hero::modal()
    .open(move || open.get())
    .title("Welcome to HeroUI v3")
    .description("Native modal rendered with semantic overlay tokens.")"#,
            r#"<Modal open={open()} title="Welcome to HeroUI v3">...</Modal>"#,
            move || {
                view()
                    .child(
                        hero::button("Open Modal")
                            .variant(ButtonVariant::Primary)
                            .on_press(move || open.set(true)),
                    )
                    .child(
                        hero::modal()
                            .open(move || open.get())
                            .title("Welcome to HeroUI v3")
                            .description("Built once in Rust for both Rust and TSX apps.")
                            .on_close(move || open.set(false))
                            .child(
                                hero::button("Close")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || open.set(false)),
                            ),
                    )
            },
        ))
        .child(preview_section(
            "With Form",
            r#"hero::modal()
    .open(move || form_open.get())
    .title("Create Workspace")
    .description("Name your workspace to get started.")
    .child(hero::input().placeholder("Acme Corp"))"#,
            r#"<Modal open={open()} title="Create Workspace">
  <Input placeholder="Acme Corp" />
  <Button onPress={onSave}>Create</Button>
</Modal>"#,
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(
                        hero::button("Open Form Modal")
                            .variant(ButtonVariant::Secondary)
                            .on_press(move || form_open.set(true)),
                    )
                    .child(
                        text(move || format!("Saved: {}", saved.get()))
                            .text_size(px(12.5))
                            .text_color(move || active_theme().muted),
                    )
                    .child(
                        hero::modal()
                            .open(move || form_open.get())
                            .title("Create Workspace")
                            .description("Enter a workspace name and press Create.")
                            .on_close(move || form_open.set(false))
                            .child(
                                view()
                                    .flex_col()
                                    .gap_3()
                                    .child(
                                        hero::input_field()
                                            .placeholder("Acme Corp")
                                            .value(move || name.get())
                                            .on_change(move |ev: &hero::InputEvent| {
                                                if let hero::InputEvent::Change { value } = ev {
                                                    name.set(value.to_string());
                                                }
                                            }),
                                    )
                                    .child(
                                        view()
                                            .flex_row()
                                            .justify_end()
                                            .gap_2()
                                            .child(
                                                hero::button("Cancel")
                                                    .variant(ButtonVariant::Ghost)
                                                    .size(ButtonSize::Sm)
                                                    .on_press(move || form_open.set(false)),
                                            )
                                            .child(
                                                hero::button("Create")
                                                    .variant(ButtonVariant::Primary)
                                                    .size(ButtonSize::Sm)
                                                    .on_press(move || {
                                                        let n = name.get();
                                                        saved.set(if n.is_empty() {
                                                            "Untitled".to_string()
                                                        } else {
                                                            n
                                                        });
                                                        form_open.set(false);
                                                    }),
                                            ),
                                    ),
                            ),
                    )
            },
        ))
}

pub fn popover() -> impl IntoElement {
    let open = signal(false);
    let interactive_open = signal(false);
    let note = signal("HeroUI v3 Popover".to_string());
    let trigger_ref = element_ref();
    let inter_ref = element_ref();

    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Floating Content",
            r#"overlay()
    .anchor(&trigger_ref)
    .placement(Placement::Bottom)
    .offset(px(8.0))
    .on_press_outside(move |_| open.set(false))
    .child(hero::popover().open(true).title("Details"))"#,
            r#"<Popover>
  <Button>Open Popover</Button>
  <Popover.Content>Contextual floating card.</Popover.Content>
</Popover>"#,
            move || {
                view()
                    .child(
                        view().element_ref(&trigger_ref).child(
                            hero::button("Open Popover")
                                .variant(ButtonVariant::Secondary)
                                .on_press(move || open.update(|o| *o = !*o)),
                        ),
                    )
                    .child(dynamic(move || {
                        open.get().then(|| {
                            overlay()
                                .anchor(&trigger_ref)
                                .placement(Placement::Bottom)
                                .align(Align::Center)
                                .offset(px(8.0))
                                .on_press_outside(move |_: &Point<Points>| open.set(false))
                                .on_cancel(move || open.set(false))
                                .child(
                                    view().w(px(240.0)).shadow_xl().rounded(px(18.0)).child(
                                        hero::popover()
                                            .open(true)
                                            .title("Details")
                                            .child(
                                                text("Anchored portal with outside click & Escape dismissal.")
                                                    .text_size(px(12.5))
                                                    .text_color(move || active_theme().muted),
                                            ),
                                    ),
                                )
                                .into_element()
                        })
                    }))
            },
        ))
        .child(preview_section(
            "Interactive",
            r#"overlay()
    .anchor(&inter_ref)
    .placement(Placement::Top)
    .child(hero::popover().open(true).title("Edit Label").child(hero::input()))"#,
            r#"<Popover>
  <Button>Edit Label</Button>
  <Popover.Content>
    <Input value={note} onChange={setNote} />
  </Popover.Content>
</Popover>"#,
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(
                        view().element_ref(&inter_ref).child(
                            hero::button("Edit Label")
                                .variant(ButtonVariant::Primary)
                                .on_press(move || interactive_open.update(|o| *o = !*o)),
                        ),
                    )
                    .child(
                        text(move || note.get())
                            .text_size(px(13.0))
                            .text_color(move || active_theme().muted),
                    )
                    .child(dynamic(move || {
                        interactive_open.get().then(|| {
                            overlay()
                                .anchor(&inter_ref)
                                .placement(Placement::Top)
                                .align(Align::Start)
                                .offset(px(8.0))
                                .on_press_outside(move |_: &Point<Points>| {
                                    interactive_open.set(false)
                                })
                                .on_cancel(move || interactive_open.set(false))
                                .child(
                                    view().w(px(260.0)).shadow_xl().rounded(px(18.0)).child(
                                        hero::popover()
                                            .open(true)
                                            .title("Edit Label")
                                            .child(
                                                hero::input_field()
                                                    .value(move || note.get())
                                                    .on_change(move |ev: &hero::InputEvent| {
                                                        if let hero::InputEvent::Change { value } =
                                                            ev
                                                        {
                                                            note.set(value.to_string());
                                                        }
                                                    }),
                                            ),
                                    ),
                                )
                                .into_element()
                        })
                    }))
            },
        ))
}

pub fn sheet() -> impl IntoElement {
    let open = signal(false);
    preview_section(
        "Bottom Sheet",
        r#"hero::sheet().open(move || open.get()).title("Quick Actions")"#,
        r#"<Sheet open={open()} title="Quick Actions">...</Sheet>"#,
        move || {
            view()
                .child(
                    hero::button("Open Sheet")
                        .variant(ButtonVariant::Secondary)
                        .on_press(move || open.set(true)),
                )
                .child(
                    hero::sheet()
                        .open(move || open.get())
                        .title("Quick Actions")
                        .on_close(move || open.set(false))
                        .child(
                            text("Share, duplicate, or archive this document.").text_size(px(13.5)),
                        ),
                )
        },
    )
}

pub fn toast() -> impl IntoElement {
    let last_id = signal(0_u64);
    preview_section(
        "Trigger Toasts",
        r#"push_toast("Changes saved", "Your settings are up to date.", HeroColor::Success);"#,
        r#"<Toaster />"#,
        move || {
            view()
                .flex_row()
                .flex_wrap()
                .gap_2()
                .child(
                    hero::button("Success Toast")
                        .variant(ButtonVariant::Primary)
                        .on_press(move || {
                            let id = push_toast(
                                "Changes saved",
                                "Your settings are up to date.",
                                HeroColor::Success,
                            );
                            last_id.set(id);
                        }),
                )
                .child(
                    hero::button("Danger Toast")
                        .variant(ButtonVariant::DangerSoft)
                        .on_press(move || {
                            let id = push_toast(
                                "Action failed",
                                "Please retry in a moment.",
                                HeroColor::Danger,
                            );
                            last_id.set(id);
                        }),
                )
                .child(
                    hero::button("Dismiss Latest")
                        .variant(ButtonVariant::Ghost)
                        .on_press(move || {
                            let id = last_id.get();
                            if id > 0 {
                                dismiss_toast(id);
                            }
                        }),
                )
        },
    )
}

pub fn tooltip() -> impl IntoElement {
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Hint",
            r#"hero::tooltip("Copy to clipboard")
    .placement(TooltipPlacement::Top)
    .child(hero::button("Hover me").variant(ButtonVariant::Secondary))"#,
            r#"<Tooltip content="Copy to clipboard" placement="top">
  <Button variant="secondary">Hover me</Button>
</Tooltip>"#,
            || {
                hero::tooltip("Copy to clipboard")
                    .placement(TooltipPlacement::Top)
                    .child(hero::button("Hover me").variant(ButtonVariant::Secondary))
            },
        ))
        .child(preview_section(
            "Placements",
            r#"hero::tooltip("Top placement").placement(TooltipPlacement::Top).child(...)
hero::tooltip("Left placement").placement(TooltipPlacement::Left).child(...)
hero::tooltip("Right placement").placement(TooltipPlacement::Right).child(...)
hero::tooltip("Bottom placement").placement(TooltipPlacement::Bottom).child(...)"#,
            r#"<Tooltip content="Top placement" placement="top"><Button>Top</Button></Tooltip>
<Tooltip content="Left placement" placement="left"><Button>Left</Button></Tooltip>
<Tooltip content="Right placement" placement="right"><Button>Right</Button></Tooltip>
<Tooltip content="Bottom placement" placement="bottom"><Button>Bottom</Button></Tooltip>"#,
            || {
                view()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .child(
                        hero::tooltip("Top placement")
                            .placement(TooltipPlacement::Top)
                            .child(hero::button("Top").variant(ButtonVariant::Tertiary)),
                    )
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap_6()
                            .child(
                                hero::tooltip("Left placement")
                                    .placement(TooltipPlacement::Left)
                                    .child(hero::button("Left").variant(ButtonVariant::Tertiary)),
                            )
                            .child(
                                text("Hover buttons")
                                    .text_size(px(12.5))
                                    .text_color(move || active_theme().muted),
                            )
                            .child(
                                hero::tooltip("Right placement")
                                    .placement(TooltipPlacement::Right)
                                    .child(hero::button("Right").variant(ButtonVariant::Tertiary)),
                            ),
                    )
                    .child(
                        hero::tooltip("Bottom placement")
                            .placement(TooltipPlacement::Bottom)
                            .child(hero::button("Bottom").variant(ButtonVariant::Tertiary)),
                    )
            },
        ))
}
