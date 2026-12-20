//! Batch 4: 1:1 ports of interaction, collection, and navigation components from `@heroui/styles` 3.2.9:
//! `button-group`, `toggle-button`, `toggle-button-group`, `toolbar`, `tabs`, `breadcrumbs`,
//! `pagination`, `accordion`, `disclosure`, `disclosure-group`, `tag-group` (+ `tag`),
//! `scroll-shadow`, `list-box` (+ `list-box-item`, `list-box-section`), `table`.

use nsh_core::prelude::*;

use crate::motion::{DUR_PANEL, overlay_pop_in};
use crate::theme::active_theme;
use crate::ui::helpers::{HeroSize, clear, icon_chevron_down, icon_chevron_right, icon_x, pct};

// ---------------------------------------------------------------------------
// ButtonGroup, ToggleButton, ToggleButtonGroup, Toolbar
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Props)]
pub struct GroupChildrenProps {
    #[prop(default)]
    pub vertical: Prop<bool>,
    pub children: Prop<Children>,
}

#[component]
pub fn ButtonGroup(props: GroupChildrenProps) -> impl IntoElement {
    let vertical = props.vertical;
    view()
        .gap(px(1.0))
        .rounded(move || px(active_theme().radius_3xl()))
        .overflow_hidden()
        .flex_row()
        .when(vertical.get(), |v| v.flex_col())
        .child(props.children)
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToggleButtonProps {
    #[prop(default)]
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub selected: Prop<bool>,
    #[prop(default)]
    pub disabled: Prop<bool>,
    #[prop(default)]
    pub size: Prop<HeroSize>,
    #[prop(default)]
    pub icon_only: Prop<bool>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToggleButtonEvent {
    Change { selected: bool },
}

#[component]
pub fn ToggleButton(props: ToggleButtonProps, cx: Scope<ToggleButtonEvent>) -> impl IntoElement {
    let label = props.label;
    let selected = props.selected;
    let disabled = props.disabled;
    let size = props.size;
    let icon_only = props.icon_only;

    let metrics = move || match size.get() {
        HeroSize::Sm => (28.0, 10.0, 12.0),
        HeroSize::Md => (34.0, 12.0, 13.0),
        HeroSize::Lg => (40.0, 16.0, 14.0),
    };

    crate::styles::apply_focus_ring(
        view()
            .role(AccessibilityRole::Button)
            .disabled(move || disabled.get())
            .accessibility_state(move || AccessibilityState {
                selected: selected.get(),
                ..AccessibilityState::default()
            })
            .h(move || px(metrics().0))
            .when(icon_only.get_untracked(), |v| v.w(move || px(metrics().0)))
            .when(!icon_only.get_untracked(), |v| {
                v.px(move || px(metrics().1))
            })
            .items_center()
            .justify_center()
            .rounded(move || px(active_theme().radius_xl()))
            .bg(move || {
                let t = active_theme();
                if selected.get() { t.accent } else { t.default }
            })
            .hover(|s| {
                s.bg(move || {
                    let t = active_theme();
                    if selected.get() {
                        t.accent_hover
                    } else {
                        t.default_hover
                    }
                })
            })
            .opacity(move || {
                if disabled.get() {
                    active_theme().disabled_opacity
                } else {
                    1.0
                }
            })
            .transition_colors()
            .duration(150.0)
            .cursor_pointer()
            .active(|s| s.scale(0.97))
            .on_press(move || {
                if !disabled.get() {
                    cx.emit(ToggleButtonEvent::Change {
                        selected: !selected.get(),
                    });
                }
            })
            .child(
                text(move || label.get())
                    .text_size(move || px(metrics().2))
                    .text_color(move || {
                        let t = active_theme();
                        if selected.get() {
                            t.accent_foreground
                        } else {
                            t.default_foreground
                        }
                    }),
            ),
    )
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToggleButtonGroupProps {
    #[prop(default)]
    pub vertical: Prop<bool>,
    #[prop(default)]
    pub detached: Prop<bool>,
    pub children: Prop<Children>,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContainerProps {
    pub children: Prop<Children>,
}

#[component]
pub fn ToggleButtonGroup(props: ToggleButtonGroupProps) -> impl IntoElement {
    let vertical = props.vertical.get_untracked();
    let detached = props.detached.get_untracked();
    view()
        .when(!vertical, |v| v.flex_row().items_center())
        .when(vertical, |v| v.flex_col().items_stretch())
        .gap(px(if detached { 6.0 } else { 2.0 }))
        .when(!detached, |v| {
            v.p(px(2.0))
                .rounded(move || px(active_theme().radius_2xl()))
                .bg(move || active_theme().fill)
        })
        .child(props.children)
}

#[component]
pub fn Toolbar(props: ContainerProps) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .gap_2()
        .p(px(6.0))
        .rounded(move || px(active_theme().radius_2xl()))
        .bg(move || active_theme().surface)
        .border(px(1.0))
        .border_color(move || active_theme().border)
        .child(props.children)
}

// ---------------------------------------------------------------------------
// Tabs (tabs.css)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsProps {
    pub children: Prop<Children>,
}

#[component]
pub fn Tabs(props: TabsProps) -> impl IntoElement {
    view().flex_col().gap_3().w(pct(1.0)).child(props.children)
}

#[component]
pub fn TabList(props: ContainerProps) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .p(px(4.0))
        .rounded(move || px(active_theme().radius * 2.5))
        .bg(move || active_theme().fill)
        .child(props.children)
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabProps {
    #[prop(default)]
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub selected: Prop<bool>,
    #[prop(default)]
    pub disabled: Prop<bool>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum PressEvent {
    Press,
}

#[component]
pub fn Tab(props: TabProps, cx: Scope<PressEvent>) -> impl IntoElement {
    let label = props.label;
    let selected = props.selected;
    let disabled = props.disabled;
    crate::styles::apply_focus_ring(
        view()
            .role(AccessibilityRole::Tab)
            .disabled(move || disabled.get())
            .accessibility_state(move || AccessibilityState {
                selected: selected.get(),
                ..AccessibilityState::default()
            })
            .h(px(32.0))
            .px_4()
            .items_center()
            .justify_center()
            .rounded(move || px(active_theme().radius_3xl()))
            .bg(move || {
                let t = active_theme();
                if selected.get() { t.segment } else { clear() }
            })
            .when(selected.get(), |v| v.shadow_xs())
            .transition_all()
            .duration(150.0)
            .ease_bezier(0.25, 0.1, 0.25, 1.0)
            .hover(move |s| {
                s.opacity(if selected.get() || disabled.get() {
                    1.0
                } else {
                    0.7
                })
            })
            .cursor_pointer()
            .opacity(move || {
                if disabled.get() {
                    active_theme().disabled_opacity
                } else {
                    1.0
                }
            })
            .on_press(move || {
                if !disabled.get() {
                    cx.emit(PressEvent::Press);
                }
            })
            .child(
                text(move || label.get())
                    .text_size(px(14.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(move || {
                        let t = active_theme();
                        if selected.get() {
                            t.segment_foreground
                        } else {
                            t.muted
                        }
                    }),
            ),
    )
}

#[component]
pub fn TabPanel(props: ContainerProps) -> impl IntoElement {
    view().w(pct(1.0)).child(props.children)
}

// ---------------------------------------------------------------------------
// Breadcrumbs & Pagination
// ---------------------------------------------------------------------------

#[component]
pub fn Breadcrumbs(props: ContainerProps) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .gap_1()
        .child(props.children)
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbItemProps {
    #[prop(default)]
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub current: Prop<bool>,
    #[prop(default)]
    pub show_separator: Prop<bool>,
}

#[component]
pub fn BreadcrumbItem(props: BreadcrumbItemProps, cx: Scope<PressEvent>) -> impl IntoElement {
    let label = props.label;
    let current = props.current;
    let sep = props.show_separator;

    view()
        .flex_row()
        .items_center()
        .gap_1()
        .child(crate::styles::apply_focus_ring(
            view()
                .rounded(px(4.0))
                .cursor_pointer()
                .transition_colors()
                .duration(150.0)
                .hover(move |s| s.opacity(if current.get() { 1.0 } else { 0.8 }))
                .on_press(move || {
                    if !current.get() {
                        cx.emit(PressEvent::Press);
                    }
                })
                .child(
                    text(move || label.get())
                        .text_size(px(14.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || {
                            let t = active_theme();
                            if current.get() { t.foreground } else { t.muted }
                        }),
                ),
        ))
        .child(dynamic(move || {
            sep.get()
                .then(|| icon_chevron_right(active_theme().muted, 13.0).into_element())
        }))
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct PaginationProps {
    #[prop(default = 1)]
    pub page: Prop<u32>,
    #[prop(default = 1)]
    pub total: Prop<u32>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum PageChangeEvent {
    Change { page: u32 },
}

#[component]
pub fn Pagination(props: PaginationProps, cx: Scope<PageChangeEvent>) -> impl IntoElement {
    let page = props.page;
    let total = props.total;

    view()
        .flex_row()
        .items_center()
        .gap_1()
        .child(crate::styles::apply_focus_ring(
            view()
                .role(AccessibilityRole::Button)
                .h(px(32.0))
                .px_3()
                .items_center()
                .justify_center()
                .rounded(move || px(active_theme().radius_xl()))
                .bg(move || active_theme().default)
                .hover(|s| s.bg(move || active_theme().default_hover))
                .transition_colors()
                .duration(150.0)
                .cursor_pointer()
                .opacity(move || {
                    if page.get() <= 1 {
                        active_theme().disabled_opacity
                    } else {
                        1.0
                    }
                })
                .on_press(move || {
                    let cur = page.get();
                    if cur > 1 {
                        cx.emit(PageChangeEvent::Change { page: cur - 1 });
                    }
                })
                .child(
                    text("Prev")
                        .text_size(px(13.0))
                        .text_color(move || active_theme().default_foreground),
                ),
        ))
        .child(dynamic(move || {
            let cur = page.get();
            let tot = total.get().max(1);
            let mut row = view().flex_row().items_center().gap_1();
            for p in 1..=tot.min(7) {
                let active = p == cur;
                row = row.child(
                    view()
                        .role(AccessibilityRole::Button)
                        .w(px(32.0))
                        .h(px(32.0))
                        .items_center()
                        .justify_center()
                        .rounded(move || px(active_theme().radius_3xl()))
                        .bg(move || {
                            let t = active_theme();
                            if active { t.default } else { clear() }
                        })
                        .hover(move |s| s.bg(move || active_theme().default_hover))
                        .active(|s| s.scale(0.97))
                        .focus_visible(|s| {
                            s.outline(px(2.0))
                                .outline_offset(px(2.0))
                                .outline_color(move || active_theme().focus)
                        })
                        .transition_all()
                        .duration(100.0)
                        .cursor_pointer()
                        .on_press(move || cx.emit(PageChangeEvent::Change { page: p }))
                        .child(
                            text(p.to_string())
                                .text_size(px(14.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(move || active_theme().default_foreground),
                        ),
                );
            }
            Some(row.into_element())
        }))
        .child(crate::styles::apply_focus_ring(
            view()
                .role(AccessibilityRole::Button)
                .h(px(32.0))
                .px_3()
                .items_center()
                .justify_center()
                .rounded(move || px(active_theme().radius_xl()))
                .bg(move || active_theme().default)
                .hover(|s| s.bg(move || active_theme().default_hover))
                .transition_colors()
                .duration(150.0)
                .cursor_pointer()
                .opacity(move || {
                    if page.get() >= total.get().max(1) {
                        active_theme().disabled_opacity
                    } else {
                        1.0
                    }
                })
                .on_press(move || {
                    let cur = page.get();
                    let tot = total.get().max(1);
                    if cur < tot {
                        cx.emit(PageChangeEvent::Change { page: cur + 1 });
                    }
                })
                .child(
                    text("Next")
                        .text_size(px(13.0))
                        .text_color(move || active_theme().default_foreground),
                ),
        ))
}

// ---------------------------------------------------------------------------
// Accordion, Disclosure, DisclosureGroup
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Props)]
pub struct DisclosureProps {
    #[prop(default)]
    pub title: Prop<SharedString>,
    #[prop(default)]
    pub expanded: Prop<bool>,
    pub children: Prop<Children>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum ExpandedEvent {
    Change { expanded: bool },
}

#[component]
pub fn Disclosure(props: DisclosureProps, cx: Scope<ExpandedEvent>) -> impl IntoElement {
    let title = props.title;
    let expanded = props.expanded;
    view()
        .flex_col()
        .w(pct(1.0))
        .rounded(move || px(active_theme().radius_2xl()))
        .bg(move || active_theme().surface)
        .border(px(1.0))
        .border_color(move || active_theme().border)
        .child(crate::styles::apply_focus_ring(
            view()
                .role(AccessibilityRole::Button)
                .flex_row()
                .items_center()
                .justify_between()
                .px_4()
                .py_3()
                .rounded(move || px(active_theme().radius_2xl()))
                .hover(|s| s.bg(move || active_theme().surface_hover))
                .transition_colors()
                .duration(150.0)
                .cursor_pointer()
                .on_press(move || {
                    cx.emit(ExpandedEvent::Change {
                        expanded: !expanded.get(),
                    })
                })
                .child(
                    text(move || title.get())
                        .text_size(px(14.0))
                        .text_color(move || active_theme().foreground),
                )
                .child(dynamic(move || {
                    let t = active_theme();
                    Some(if expanded.get() {
                        icon_chevron_down(t.muted, 16.0).into_element()
                    } else {
                        icon_chevron_right(t.muted, 16.0).into_element()
                    })
                })),
        ))
        .child(dynamic(move || {
            if expanded.get() {
                Some(
                    overlay_pop_in(
                        view().px_4().pb_4().child(props.children),
                        1.0,
                        0.0,
                        -6.0,
                        DUR_PANEL,
                    )
                    .into_element(),
                )
            } else {
                None
            }
        }))
}

#[component]
pub fn DisclosureGroup(props: ContainerProps) -> impl IntoElement {
    view().flex_col().gap_2().w(pct(1.0)).child(props.children)
}

#[component]
pub fn Accordion(props: ContainerProps) -> impl IntoElement {
    // Official accordion.css: clean frameless list with hairline item separators (no heavy outer box).
    view().flex_col().w(pct(1.0)).child(props.children)
}

#[component]
pub fn AccordionItem(props: DisclosureProps, cx: Scope<ExpandedEvent>) -> impl IntoElement {
    let title = props.title;
    let expanded = props.expanded;
    view()
        .flex_col()
        .w(pct(1.0))
        .border_b(px(1.0))
        .border_color(move || active_theme().separator)
        .child(crate::styles::apply_focus_ring(
            view()
                .role(AccessibilityRole::Button)
                .flex_row()
                .items_center()
                .justify_between()
                .px_4()
                .py_4()
                .hover(move |s| {
                    s.bg(move || {
                        let t = active_theme();
                        if expanded.get() {
                            clear()
                        } else {
                            crate::theme::with_alpha(t.foreground, 0.03)
                        }
                    })
                })
                .transition_colors()
                .duration(150.0)
                .cursor_pointer()
                .on_press(move || {
                    cx.emit(ExpandedEvent::Change {
                        expanded: !expanded.get(),
                    })
                })
                .child(
                    text(move || title.get())
                        .text_size(px(14.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || active_theme().foreground),
                )
                .child(dynamic(move || {
                    let t = active_theme();
                    Some(if expanded.get() {
                        icon_chevron_down(t.muted, 16.0).into_element()
                    } else {
                        icon_chevron_right(t.muted, 16.0).into_element()
                    })
                })),
        ))
        .child(dynamic(move || {
            if expanded.get() {
                Some(
                    overlay_pop_in(
                        view().px_4().pb_4().child(props.children),
                        1.0,
                        0.0,
                        -6.0,
                        DUR_PANEL,
                    )
                    .into_element(),
                )
            } else {
                None
            }
        }))
}

// ---------------------------------------------------------------------------
// Tag & TagGroup
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Props)]
pub struct TagProps {
    #[prop(default)]
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub selected: Prop<bool>,
    #[prop(default)]
    pub removable: Prop<bool>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum TagEvent {
    Press,
    Remove,
}

#[component]
pub fn Tag(props: TagProps, cx: Scope<TagEvent>) -> impl IntoElement {
    let label = props.label;
    let selected = props.selected;
    let removable = props.removable;

    crate::styles::apply_focus_ring(
        view()
            .flex_row()
            .items_center()
            .gap_1()
            .px_2()
            .py_1()
            .rounded(move || px(active_theme().radius_xl()))
            .bg(move || {
                let t = active_theme();
                if selected.get() {
                    t.accent_soft
                } else {
                    t.default
                }
            })
            .hover(|s| {
                s.bg(move || {
                    let t = active_theme();
                    if selected.get() {
                        t.accent_soft_hover
                    } else {
                        t.default_hover
                    }
                })
            })
            .transition_colors()
            .duration(100.0)
            .cursor_pointer()
            .on_press(move || cx.emit(TagEvent::Press))
            .child(
                text(move || label.get())
                    .text_size(px(12.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(move || {
                        let t = active_theme();
                        if selected.get() {
                            t.accent_soft_foreground
                        } else {
                            t.default_foreground
                        }
                    }),
            )
            .child(dynamic(move || {
                removable.get().then(|| {
                    view()
                        .role(AccessibilityRole::Button)
                        .rounded(px(999.0))
                        .cursor_pointer()
                        .on_press(move || cx.emit(TagEvent::Remove))
                        .child(icon_x(
                            if selected.get() {
                                active_theme().accent_foreground
                            } else {
                                active_theme().muted
                            },
                            11.0,
                        ))
                        .into_element()
                })
            })),
    )
}

#[component]
pub fn TagGroup(props: ContainerProps) -> impl IntoElement {
    view().flex_row().flex_wrap().gap_2().child(props.children)
}

// ---------------------------------------------------------------------------
// ScrollShadow, ListBox (+ Item, Section), Table (+ Row, Cell)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ScrollShadowProps {
    #[prop(default = 240.0)]
    pub max_height: Prop<f32>,
    #[prop(default)]
    pub horizontal: Prop<bool>,
    pub children: Prop<Children>,
}

#[component]
pub fn ScrollShadow(props: ScrollShadowProps) -> impl IntoElement {
    let max_h = props.max_height;
    let horizontal = props.horizontal;
    let angle = if horizontal.get() {
        deg(90.0)
    } else {
        deg(180.0)
    };
    let fade_stops = vec![
        (transparent_black(), percentage(0.0)),
        (black(), percentage(0.1)),
        (black(), percentage(0.9)),
        (transparent_black(), percentage(1.0)),
    ];
    view()
        .relative()
        .w(pct(1.0))
        .h(move || px(max_h.get()))
        .overflow_hidden()
        .mask_linear(angle, fade_stops)
        .child(
            scroll()
                .w(pct(1.0))
                .h(pct(1.0))
                .when(horizontal.get(), |s| s.horizontal())
                .child(props.children),
        )
}

#[component]
pub fn ListBox(props: ContainerProps) -> impl IntoElement {
    view()
        .flex_col()
        .gap(px(2.0))
        .p(px(6.0))
        .rounded(move || px(active_theme().radius_2xl()))
        .bg(move || active_theme().overlay)
        .border(px(1.0))
        .border_color(move || active_theme().border)
        .child(props.children)
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ListBoxSectionProps {
    #[prop(default)]
    pub title: Prop<SharedString>,
    pub children: Prop<Children>,
}

#[component]
pub fn ListBoxSection(props: ListBoxSectionProps) -> impl IntoElement {
    let title = props.title;
    view()
        .flex_col()
        .gap(px(2.0))
        .child(dynamic(move || {
            let s = title.get();
            (!s.is_empty()).then(|| {
                view()
                    .px_2()
                    .py_1()
                    .child(
                        text(s)
                            .text_size(px(11.0))
                            .text_color(move || active_theme().muted),
                    )
                    .into_element()
            })
        }))
        .child(props.children)
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ListBoxItemProps {
    #[prop(default)]
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub description: Prop<SharedString>,
    #[prop(default)]
    pub selected: Prop<bool>,
    #[prop(default)]
    pub disabled: Prop<bool>,
}

#[component]
pub fn ListBoxItem(props: ListBoxItemProps, cx: Scope<PressEvent>) -> impl IntoElement {
    let label = props.label;
    let desc = props.description;
    let selected = props.selected;
    let disabled = props.disabled;

    crate::styles::apply_focus_ring(
        view()
            .role(AccessibilityRole::Button)
            .disabled(move || disabled.get())
            .flex_col()
            .gap(px(2.0))
            .px_3()
            .py_2()
            .rounded(move || px(active_theme().radius_xl()))
            .bg(move || {
                let t = active_theme();
                if selected.get() {
                    t.accent_soft
                } else {
                    clear()
                }
            })
            .hover(|s| {
                s.bg(move || {
                    let t = active_theme();
                    if selected.get() {
                        t.accent_soft_hover
                    } else {
                        t.default_soft
                    }
                })
            })
            .transition_colors()
            .duration(150.0)
            .cursor_pointer()
            .opacity(move || {
                if disabled.get() {
                    active_theme().disabled_opacity
                } else {
                    1.0
                }
            })
            .on_press(move || {
                if !disabled.get() {
                    cx.emit(PressEvent::Press);
                }
            })
            .child(
                text(move || label.get())
                    .text_size(px(14.0))
                    .text_color(move || {
                        let t = active_theme();
                        if selected.get() {
                            t.accent_soft_foreground
                        } else {
                            t.foreground
                        }
                    }),
            )
            .child(dynamic(move || {
                let d = desc.get();
                (!d.is_empty()).then(|| {
                    text(d)
                        .text_size(px(12.0))
                        .text_color(move || active_theme().muted)
                        .into_element()
                })
            })),
    )
}

#[component]
pub fn Table(props: ContainerProps) -> impl IntoElement {
    view()
        .flex_col()
        .w(pct(1.0))
        .overflow_hidden()
        .px_1()
        .pb_1()
        .rounded(move || px((active_theme().radius * 2.5).min(32.0)))
        .bg(move || active_theme().surface_secondary)
        .child(
            view()
                .flex_col()
                .w(pct(1.0))
                .overflow_hidden()
                .rounded(move || px(active_theme().radius_2xl().min(28.0)))
                .bg(move || active_theme().surface)
                .child(props.children),
        )
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableRowProps {
    #[prop(default)]
    pub header: Prop<bool>,
    pub children: Prop<Children>,
}

#[component]
pub fn TableRow(props: TableRowProps) -> impl IntoElement {
    let is_header = props.header;
    view()
        .flex_row()
        .items_center()
        .w(pct(1.0))
        .px_4()
        .py_3()
        .bg(move || {
            let t = active_theme();
            if is_header.get() {
                t.surface_secondary
            } else {
                clear()
            }
        })
        .hover(|s| {
            s.bg(move || {
                let t = active_theme();
                if is_header.get() {
                    t.surface_secondary
                } else {
                    crate::theme::with_alpha(t.default, 0.50)
                }
            })
        })
        .transition_colors()
        .duration(120.0)
        .border_b(px(1.0))
        .border_color(move || active_theme().separator)
        .child(props.children)
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableCellProps {
    #[prop(default)]
    pub text: Prop<SharedString>,
    #[prop(default)]
    pub muted: Prop<bool>,
    pub children: Prop<Children>,
}

#[component]
pub fn TableCell(props: TableCellProps) -> impl IntoElement {
    let label = props.text;
    let muted = props.muted;
    view()
        .flex_1()
        .min_w(px(0.0))
        .child(
            text(move || label.get())
                .text_size(px(13.0))
                .text_color(move || {
                    let t = active_theme();
                    if muted.get() { t.muted } else { t.foreground }
                }),
        )
        .child(props.children)
}
