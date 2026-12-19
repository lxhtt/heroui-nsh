//! Overlays category demos (7 groups).

use hero::{
    ButtonSize, ButtonVariant, DrawerPlacement, HeroColor, InputEvent, TooltipPlacement,
    active_theme, dismiss_toast, push_toast,
};
use heroui_nsh as hero;
use nsh_core::prelude::*;

use crate::components::{note_banner, preview_section};

pub fn alert_dialog() -> impl IntoElement {
    let open = signal(false);
    let warn_open = signal(false);
    let status = signal(HeroColor::Danger);
    let last = signal("None".to_string());
    view()
        .flex_col()
        .gap_6()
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
        .child(preview_section(
            "Statuses",
            r#"hero::alert_dialog()
    .status(HeroColor::Warning)
    .title("Archive workspace?")
    .confirm_label("Archive")"#,
            r#"<AlertDialog status="warning" title="Archive workspace?" confirmLabel="Archive" />"#,
            move || {
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        hero::button("Warning")
                            .variant(ButtonVariant::Secondary)
                            .on_press(move || {
                                status.set(HeroColor::Warning);
                                warn_open.set(true);
                            }),
                    )
                    .child(
                        hero::button("Success")
                            .variant(ButtonVariant::Secondary)
                            .on_press(move || {
                                status.set(HeroColor::Success);
                                warn_open.set(true);
                            }),
                    )
                    .child(
                        hero::button("Accent")
                            .variant(ButtonVariant::Primary)
                            .on_press(move || {
                                status.set(HeroColor::Accent);
                                warn_open.set(true);
                            }),
                    )
                    .child(
                        hero::alert_dialog()
                            .open(move || warn_open.get())
                            .title("Confirm action")
                            .description("Review the semantic status color on the confirm button.")
                            .confirm_label("Proceed")
                            .cancel_label("Back")
                            .status(move || status.get())
                            .on_confirm(move || warn_open.set(false))
                            .on_cancel(move || warn_open.set(false)),
                    )
            },
        ))
        .child(note_banner(
            "AlertDialog, Modal, Drawer, and Sheet render as full-viewport native overlay portals with backdrop click and Escape dismissal.",
        ))
}

pub fn drawer() -> impl IntoElement {
    let open = signal(false);
    let sized_open = signal(false);
    let placement = signal(DrawerPlacement::Right);
    let dsize = signal(340.0_f32);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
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
        ))
        .child(preview_section(
            "Sizes",
            r#"hero::drawer().size(480.0).placement(DrawerPlacement::Right).title("Wide Drawer")"#,
            r#"<Drawer size="lg" placement="right" title="Wide Drawer">...</Drawer>"#,
            move || {
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        hero::button("Compact (260px)")
                            .variant(ButtonVariant::Secondary)
                            .on_press(move || {
                                dsize.set(260.0);
                                sized_open.set(true);
                            }),
                    )
                    .child(
                        hero::button("Default (340px)")
                            .variant(ButtonVariant::Secondary)
                            .on_press(move || {
                                dsize.set(340.0);
                                sized_open.set(true);
                            }),
                    )
                    .child(
                        hero::button("Wide (480px)")
                            .variant(ButtonVariant::Secondary)
                            .on_press(move || {
                                dsize.set(480.0);
                                sized_open.set(true);
                            }),
                    )
                    .child(
                        hero::drawer()
                            .open(move || sized_open.get())
                            .placement(DrawerPlacement::Right)
                            .size(move || dsize.get())
                            .title("Inspector")
                            .on_close(move || sized_open.set(false))
                            .child(
                                view()
                                    .flex_col()
                                    .gap_3()
                                    .child(
                                        text("Adjust width using the size prop.")
                                            .text_size(px(13.0))
                                            .text_color(move || active_theme().muted),
                                    )
                                    .child(
                                        hero::button("Close")
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || sized_open.set(false)),
                                    ),
                            ),
                    )
            },
        ))
}

pub fn modal() -> impl IntoElement {
    let open = signal(false);
    let size_open = signal(false);
    let max_w = signal(460.0_f32);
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
            "Sizes",
            r#"hero::modal().max_width(340.0) // Sm
hero::modal().max_width(460.0) // Md
hero::modal().max_width(640.0) // Lg"#,
            r#"<Modal size="sm" /> <Modal size="md" /> <Modal size="lg" />"#,
            move || {
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        hero::button("Small (340px)")
                            .variant(ButtonVariant::Secondary)
                            .on_press(move || {
                                max_w.set(340.0);
                                size_open.set(true);
                            }),
                    )
                    .child(
                        hero::button("Medium (460px)")
                            .variant(ButtonVariant::Secondary)
                            .on_press(move || {
                                max_w.set(460.0);
                                size_open.set(true);
                            }),
                    )
                    .child(
                        hero::button("Large (640px)")
                            .variant(ButtonVariant::Secondary)
                            .on_press(move || {
                                max_w.set(640.0);
                                size_open.set(true);
                            }),
                    )
                    .child(
                        hero::modal()
                            .open(move || size_open.get())
                            .max_width(move || max_w.get())
                            .title("Responsive Modal")
                            .description("Width adapts via the max_width prop.")
                            .on_close(move || size_open.set(false))
                            .child(
                                hero::button("Done")
                                    .variant(ButtonVariant::Primary)
                                    .size(ButtonSize::Sm)
                                    .on_press(move || size_open.set(false)),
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
    .child(hero::input_field().placeholder("Acme Corp"))"#,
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
                                            .on_change(move |ev: &InputEvent| {
                                                if let InputEvent::Change { value } = ev {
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
    let place_open = signal(false);
    let placement = signal(Placement::Top);
    let note = signal("HeroUI v3 Popover".to_string());
    let trigger_ref = element_ref();
    let inter_ref = element_ref();
    let place_ref = element_ref();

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
            "Placements",
            r#"overlay().anchor(&trigger_ref).placement(Placement::Right).child(hero::popover()...)"#,
            r#"<Popover><Popover.Content placement="top|bottom|left|right" /></Popover>"#,
            move || {
                view()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .element_ref(&place_ref)
                    .child(
                        hero::button("Top")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_press(move || {
                                placement.set(Placement::Top);
                                place_open.set(true);
                            }),
                    )
                    .child(
                        hero::button("Bottom")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_press(move || {
                                placement.set(Placement::Bottom);
                                place_open.set(true);
                            }),
                    )
                    .child(
                        hero::button("Left")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_press(move || {
                                placement.set(Placement::Left);
                                place_open.set(true);
                            }),
                    )
                    .child(
                        hero::button("Right")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_press(move || {
                                placement.set(Placement::Right);
                                place_open.set(true);
                            }),
                    )
                    .child(dynamic(move || {
                        place_open.get().then(|| {
                            overlay()
                                .anchor(&place_ref)
                                .placement(placement.get())
                                .align(Align::Center)
                                .offset(px(10.0))
                                .on_press_outside(move |_: &Point<Points>| place_open.set(false))
                                .on_cancel(move || place_open.set(false))
                                .child(
                                    view().w(px(190.0)).shadow_xl().rounded(px(16.0)).child(
                                        hero::popover()
                                            .open(true)
                                            .title("Placement")
                                            .child(
                                                text("Press Escape or click outside to close.")
                                                    .text_size(px(12.0))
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
    .child(hero::popover().open(true).title("Edit Label").child(hero::input_field()))"#,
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
                                                    .on_change(move |ev: &InputEvent| {
                                                        if let InputEvent::Change { value } = ev {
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
    let actions_open = signal(false);
    let chosen = signal("None".to_string());
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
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
                                text("Share, duplicate, or archive this document.")
                                    .text_size(px(13.5)),
                            ),
                    )
            },
        ))
        .child(preview_section(
            "Interactive",
            r#"hero::sheet().open(move || actions_open.get()).title("Share Document")
    .child(hero::button("Copy Link").on_press(...))"#,
            r#"<Sheet open={open()} title="Share Document">...</Sheet>"#,
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(
                        hero::button("Share Sheet")
                            .variant(ButtonVariant::Primary)
                            .on_press(move || actions_open.set(true)),
                    )
                    .child(
                        text(move || format!("Last action: {}", chosen.get()))
                            .text_size(px(12.5))
                            .text_color(move || active_theme().muted),
                    )
                    .child(
                        hero::sheet()
                            .open(move || actions_open.get())
                            .title("Share Document")
                            .on_close(move || actions_open.set(false))
                            .child(
                                view()
                                    .flex_row()
                                    .flex_wrap()
                                    .gap_2()
                                    .child(
                                        hero::button("Copy Link")
                                            .variant(ButtonVariant::Primary)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || {
                                                chosen.set("Copied link".to_string());
                                                actions_open.set(false);
                                            }),
                                    )
                                    .child(
                                        hero::button("Duplicate")
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || {
                                                chosen.set("Duplicated".to_string());
                                                actions_open.set(false);
                                            }),
                                    )
                                    .child(
                                        hero::button("Archive")
                                            .variant(ButtonVariant::DangerSoft)
                                            .size(ButtonSize::Sm)
                                            .on_press(move || {
                                                chosen.set("Archived".to_string());
                                                actions_open.set(false);
                                            }),
                                    ),
                            ),
                    )
            },
        ))
}

pub fn toast() -> impl IntoElement {
    let last_id = signal(0_u64);
    let placement = signal(hero::ToastPlacement::BottomEnd);
    let action_clicks = signal(0_u32);
    view()
        .flex_col()
        .gap_6()
        .child(preview_section(
            "Trigger Toasts",
            r#"push_toast_with(
    "Event created",
    "Monday, January 3rd at 6:00pm",
    HeroColor::Success,
    ToastOptions {
        action_label: Some("Undo".into()),
        timeout_ms: Some(4000),
        ..Default::default()
    },
);"#,
            r#"toast.success("Event created", {
  description: "Monday, January 3rd at 6:00pm",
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
                            .justify_center()
                            .gap_2()
                            .child(
                                hero::button("Success + Action")
                                    .variant(ButtonVariant::Primary)
                                    .on_press(move || {
                                        let id = hero::push_toast_with(
                                            "Changes saved",
                                            "Your settings are up to date.",
                                            HeroColor::Success,
                                            hero::ToastOptions {
                                                timeout_ms: Some(5000),
                                                action_label: Some("Undo".into()),
                                                on_action: Some(std::rc::Rc::new(move || {
                                                    action_clicks.update(|c| *c += 1);
                                                })),
                                                loading: false,
                                            },
                                        );
                                        last_id.set(id);
                                    }),
                            )
                            .child(
                                hero::button("Stack 3 Toasts")
                                    .variant(ButtonVariant::Secondary)
                                    .on_press(move || {
                                        push_toast(
                                            "Queued upload",
                                            "report-q4.pdf waiting in queue.",
                                            HeroColor::Default,
                                        );
                                        push_toast(
                                            "Syncing files",
                                            "3 items remaining.",
                                            HeroColor::Accent,
                                        );
                                        let id = push_toast(
                                            "Upload complete",
                                            "Hover stack to expand.",
                                            HeroColor::Success,
                                        );
                                        last_id.set(id);
                                    }),
                            )
                            .child(
                                hero::button("Promise Toast")
                                    .variant(ButtonVariant::Tertiary)
                                    .on_press(move || {
                                        let id = hero::push_toast_with(
                                            "Saving changes...",
                                            "Syncing with remote server.",
                                            HeroColor::Accent,
                                            hero::ToastOptions {
                                                loading: true,
                                                ..Default::default()
                                            },
                                        );
                                        last_id.set(id);
                                        spawn(async move {
                                            nsh_core::element::timer(
                                                std::time::Duration::from_millis(1600),
                                            )
                                            .await;
                                            hero::update_toast(
                                                id,
                                                "Saved cleanly",
                                                "All changes synced.",
                                                HeroColor::Success,
                                                false,
                                                Some(4000),
                                            );
                                        });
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
                            ),
                    )
                    .child(
                        view()
                            .flex_row()
                            .flex_wrap()
                            .justify_center()
                            .gap_2()
                            .child(
                                hero::button("Top")
                                    .size(hero::ButtonSize::Sm)
                                    .variant(move || {
                                        if placement.get() == hero::ToastPlacement::Top {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Outline
                                        }
                                    })
                                    .on_press(move || {
                                        placement.set(hero::ToastPlacement::Top);
                                        hero::set_toast_placement(hero::ToastPlacement::Top);
                                    }),
                            )
                            .child(
                                hero::button("Top Start")
                                    .size(hero::ButtonSize::Sm)
                                    .variant(move || {
                                        if placement.get() == hero::ToastPlacement::TopStart {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Outline
                                        }
                                    })
                                    .on_press(move || {
                                        placement.set(hero::ToastPlacement::TopStart);
                                        hero::set_toast_placement(hero::ToastPlacement::TopStart);
                                    }),
                            )
                            .child(
                                hero::button("Top End")
                                    .size(hero::ButtonSize::Sm)
                                    .variant(move || {
                                        if placement.get() == hero::ToastPlacement::TopEnd {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Outline
                                        }
                                    })
                                    .on_press(move || {
                                        placement.set(hero::ToastPlacement::TopEnd);
                                        hero::set_toast_placement(hero::ToastPlacement::TopEnd);
                                    }),
                            )
                            .child(
                                hero::button("Bottom")
                                    .size(hero::ButtonSize::Sm)
                                    .variant(move || {
                                        if placement.get() == hero::ToastPlacement::Bottom {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Outline
                                        }
                                    })
                                    .on_press(move || {
                                        placement.set(hero::ToastPlacement::Bottom);
                                        hero::set_toast_placement(hero::ToastPlacement::Bottom);
                                    }),
                            )
                            .child(
                                hero::button("Bottom Start")
                                    .size(hero::ButtonSize::Sm)
                                    .variant(move || {
                                        if placement.get() == hero::ToastPlacement::BottomStart {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Outline
                                        }
                                    })
                                    .on_press(move || {
                                        placement.set(hero::ToastPlacement::BottomStart);
                                        hero::set_toast_placement(
                                            hero::ToastPlacement::BottomStart,
                                        );
                                    }),
                            )
                            .child(
                                hero::button("Bottom End")
                                    .size(hero::ButtonSize::Sm)
                                    .variant(move || {
                                        if placement.get() == hero::ToastPlacement::BottomEnd {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Outline
                                        }
                                    })
                                    .on_press(move || {
                                        placement.set(hero::ToastPlacement::BottomEnd);
                                        hero::set_toast_placement(hero::ToastPlacement::BottomEnd);
                                    }),
                            ),
                    )
                    .child(
                        text(move || format!("Undo actions clicked: {}", action_clicks.get()))
                            .text_size(px(12.0))
                            .text_color(move || active_theme().muted),
                    )
            },
        ))
        .child(preview_section(
            "Statuses",
            r#"push_toast("Info", "New version available.", HeroColor::Accent);
push_toast("Warning", "Storage is 90% full.", HeroColor::Warning);
push_toast("Default", "Draft saved locally.", HeroColor::Default);"#,
            r#"toast.info("New version available.");
toast.warning("Storage is 90% full.");"#,
            move || {
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        hero::button("Default")
                            .variant(ButtonVariant::Secondary)
                            .on_press(move || {
                                last_id.set(push_toast(
                                    "Draft saved",
                                    "Stored locally for recovery.",
                                    HeroColor::Default,
                                ));
                            }),
                    )
                    .child(
                        hero::button("Accent")
                            .variant(ButtonVariant::Secondary)
                            .on_press(move || {
                                last_id.set(push_toast(
                                    "Update available",
                                    "HeroUI NSH v3.2.9 is ready.",
                                    HeroColor::Accent,
                                ));
                            }),
                    )
                    .child(
                        hero::button("Warning")
                            .variant(ButtonVariant::Secondary)
                            .on_press(move || {
                                last_id.set(push_toast(
                                    "Low storage",
                                    "90% of your quota is used.",
                                    HeroColor::Warning,
                                ));
                            }),
                    )
            },
        ))
}

pub fn tooltip() -> impl IntoElement {
    let forced = signal(false);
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
        .child(preview_section(
            "Controlled",
            r#"hero::tooltip("Controlled hint").open(move || forced.get()).child(...)"#,
            r#"<Tooltip isOpen={open} content="Controlled hint">
  <Button>Target</Button>
</Tooltip>"#,
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_4()
                    .child(
                        hero::tooltip("Controlled hint")
                            .open(move || forced.get())
                            .placement(TooltipPlacement::Top)
                            .child(hero::button("Target").variant(ButtonVariant::Secondary)),
                    )
                    .child(
                        hero::button(move || {
                            if forced.get() {
                                "Hide Tooltip"
                            } else {
                                "Show Tooltip"
                            }
                        })
                        .variant(ButtonVariant::Primary)
                        .size(ButtonSize::Sm)
                        .on_press(move || forced.update(|v| *v = !*v)),
                    )
            },
        ))
}
