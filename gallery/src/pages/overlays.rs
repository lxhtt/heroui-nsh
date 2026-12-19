//! Overlays category demos (7 groups).

use hero::{
    ButtonSize, ButtonVariant, DrawerPlacement, HeroColor, active_theme, dismiss_toast, push_toast,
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
    preview_section(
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
    )
}

pub fn popover() -> impl IntoElement {
    let open = signal(false);
    preview_section(
        "Floating Content",
        r#"hero::popover().open(move || open.get()).title("Details")"#,
        r#"<Popover open={open()} title="Details">...</Popover>"#,
        move || {
            view()
                .flex_col()
                .items_start()
                .gap_2()
                .child(
                    hero::button("Toggle Popover")
                        .variant(ButtonVariant::Secondary)
                        .on_press(move || open.update(|o| *o = !*o)),
                )
                .child(
                    hero::popover()
                        .open(move || open.get())
                        .title("Details")
                        .child(
                            text("Contextual information anchored beside the trigger.")
                                .text_size(px(13.0)),
                        ),
                )
        },
    )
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
    let open = signal(true);
    preview_section(
        "Hint",
        r#"hero::tooltip("Copy to clipboard").open(move || open.get())"#,
        r#"<Tooltip content="Copy to clipboard" open={open()} />"#,
        move || {
            view()
                .flex_col()
                .items_start()
                .gap_2()
                .child(
                    hero::button("Toggle Tooltip")
                        .variant(ButtonVariant::Secondary)
                        .on_press(move || open.update(|o| *o = !*o)),
                )
                .child(hero::tooltip("Copy to clipboard").open(move || open.get()))
        },
    )
}
