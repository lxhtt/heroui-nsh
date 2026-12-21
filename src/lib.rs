//! Dual Rust + TSX 1:1 port of HeroUI v3 (`@heroui/styles` 3.2.9) for Native Shell (NSH).
//!
//! - **From Rust**: `use heroui_nsh as hero;` and call `hero::button("Save")`, `hero::card()`, etc.
//! - **From TSX**: `nsh add` this crate and `import { Button, Card, Chip, Surface, Separator, HeroUI } from "heroui-nsh";`

pub mod motion;
pub mod styles;
pub mod theme;
mod ui;

use nsh_core::element::IntoProp;
use nsh_core::prelude::*;

#[cfg(feature = "gravity-icons")]
pub use gravity_icons_nsh::GravityIcon;

/// Render a bundled Gravity UI SVG when the optional icon feature is enabled.
#[cfg(feature = "gravity-icons")]
pub fn gravity_icon(kind: GravityIcon, color: Rgba, size: f32) -> Svg {
    gravity_icons_nsh::render_icon(kind, size, color)
}

pub use motion::{
    MotionPreference, MotionProvider, MotionProviderElement, MotionProviderProps,
    effective_reduce_motion, motion_preference, set_motion_preference,
};
pub use styles::{
    ShadowTier, SlotStyle, apply_disabled, apply_focus_field_ring, apply_focus_ring,
    apply_invalid_field_ring, apply_shadow, surface_tier_bg,
};
pub use theme::{
    HERO_DEFAULT_ACCENT, HERO_DEFAULT_ACCENT_FG, HeroSkeletonAnimation, HeroTheme, HeroThemeMode,
    HeroThemeOverrides, HeroThemePreference, Oklab, ThemeProvider, ThemeProviderElement,
    ThemeProviderProps, active_theme, auto_foreground, composite_over, contrast_ratio,
    contrast_ratio_on, cycle_theme_preference, hex_rgba, mix_oklab, mix_oklab_css, mix_rgba,
    oklab_to_rgba, oklch_to_rgba, parse_hex_color, register_theme, registered_theme,
    relative_luminance, reset_theme_overrides, rgba_to_oklab, set_accent, set_radius,
    set_skeleton_animation, set_theme_mode, set_theme_name, set_theme_overrides,
    set_theme_preference, set_vibrant_palette, theme_name, theme_overrides, theme_preference,
    theme_scope, toggle_theme_mode, with_alpha,
};
pub use ui::button::{Button, ButtonElement, ButtonEvent, ButtonSize, ButtonVariant};
pub use ui::card::{
    Card, CardContent, CardContentElement, CardDescription, CardDescriptionElement, CardElement,
    CardFooter, CardFooterElement, CardHeader, CardHeaderElement, CardTitle, CardTitleElement,
    CardVariant,
};
pub use ui::chip::{Chip, ChipColor, ChipElement, ChipSize, ChipVariant};
pub use ui::collections::{
    Accordion, AccordionElement, AccordionItem, AccordionItemElement, BreadcrumbItem,
    BreadcrumbItemElement, Breadcrumbs, BreadcrumbsElement, ButtonGroup, ButtonGroupElement,
    Disclosure, DisclosureElement, DisclosureGroup, DisclosureGroupElement, ExpandedEvent, ListBox,
    ListBoxElement, ListBoxItem, ListBoxItemElement, ListBoxSection, ListBoxSectionElement,
    PageChangeEvent, Pagination, PaginationElement, PressEvent, ScrollShadow, ScrollShadowElement,
    Tab, TabElement, TabList, TabListElement, TabPanel, TabPanelElement, Table, TableCell,
    TableCellElement, TableCellEvent, TableElement, TableRow, TableRowElement, Tabs, TabsAlign,
    TabsElement, TabsOrientation, TabsVariant, Tag, TagElement, TagEvent, TagGroup,
    TagGroupElement, ToggleButton, ToggleButtonElement, ToggleButtonEvent, ToggleButtonGroup,
    ToggleButtonGroupElement, Toolbar, ToolbarElement,
};
pub use ui::composition::{
    BreadcrumbsContext, ButtonGroupContext, DisclosureContext, FieldContext, SurfaceContext,
    TabsContext, ToggleGroupContext, in_surface, use_field_context, use_surface_context,
};
pub use ui::datetime_color::{
    Calendar, CalendarElement, ColorArea, ColorAreaElement, ColorField, ColorFieldElement,
    ColorPicker, ColorPickerElement, ColorSlider, ColorSliderElement, ColorSwatch,
    ColorSwatchElement, ColorSwatchPicker, ColorSwatchPickerElement, DateEvent, DateField,
    DateFieldElement, DatePicker, DatePickerElement, DateRangePicker, DateRangePickerElement,
    HueChangeEvent, PickerToggleEvent, RangeCalendar, RangeCalendarElement, RangeDateEvent,
    RangePickerEvent, StringChangeEvent, TimeField, TimeFieldElement, days_in_month, format_ymd,
    hsv_to_rgba, is_leap_year, month_name, rgba_to_hsv, step_month, weekday_of_ymd,
};
pub use ui::display::{
    Alert, AlertElement, AlertStatus, Avatar, AvatarElement, AvatarGroup, AvatarGroupElement,
    AvatarVariant, Badge, BadgeAnchor, BadgeAnchorElement, BadgeElement, BadgeLabel,
    BadgeLabelElement, BadgePlacement, BadgeVariant, CloseButton, CloseButtonElement,
    CloseButtonEvent, EmptyState, EmptyStateElement, Header, HeaderElement, Kbd, KbdElement, Link,
    LinkElement, LinkEvent, LinkUnderline, Meter, MeterElement, ProgressBar, ProgressBarElement,
    ProgressCircle, ProgressCircleElement, Skeleton, SkeletonAnimationType, SkeletonElement,
    Spinner, SpinnerElement, TextVariant, Typography, TypographyElement,
};
pub use ui::forms::{
    Checkbox, CheckboxElement, CheckboxGroup, CheckboxGroupElement, CheckboxVariant, Description,
    DescriptionElement, ErrorMessage, ErrorMessageElement, FieldError, FieldErrorElement, Fieldset,
    FieldsetElement, Form, FormElement, FormEvent, Input, InputElement, InputEvent, InputGroup,
    InputGroupElement, InputVariant, Label, LabelElement, Radio, RadioElement, RadioGroup,
    RadioGroupElement, SearchField, SearchFieldElement, SearchFieldEvent, SelectEvent, Switch,
    SwitchElement, TextArea, TextAreaElement, TextField, TextFieldElement, ToggleChangeEvent,
};
pub use ui::helpers::{HeroColor, HeroSize};
pub use ui::overlays::{
    AlertDialog, AlertDialogElement, AlertDialogEvent, Autocomplete, AutocompleteElement,
    BackdropVariant, ComboBox, ComboBoxElement, Drawer, DrawerElement, DrawerPlacement, Dropdown,
    DropdownElement, DropdownEvent, DropdownItem, DropdownItemElement, DropdownItemEvent,
    DropdownSubmenu, DropdownSubmenuElement, DropdownSubmenuEvent, FilterPickerEvent, InputOtp,
    InputOtpElement, Modal, ModalElement, NumberField, NumberFieldElement, OpenChangeEvent,
    PickerEvent, Popover, PopoverElement, Select, SelectElement, SelectVariant, Sheet,
    SheetElement, Slider, SliderElement, SliderEvent, SliderFormat, ToastItem, ToastOptions,
    ToastPlacement, Toaster, ToasterElement, Tooltip, TooltipElement, TooltipPlacement,
    ValueNumberEvent, ValueStringEvent, dismiss_toast, push_toast, push_toast_with,
    set_toast_placement, toast_placement, update_toast,
};
pub use ui::surface::{
    Separator, SeparatorElement, SeparatorOrientation, SeparatorVariant, Surface, SurfaceElement,
    SurfaceVariant,
};

pub fn theme_provider() -> ThemeProviderElement {
    theme::theme_provider()
}

pub fn motion_provider() -> MotionProviderElement {
    motion::motion_provider()
}

pub fn button<M>(label: impl IntoProp<SharedString, M>) -> ButtonElement {
    ui::button::button().label(label)
}

pub fn card() -> CardElement {
    ui::card::card()
}

pub fn card_header() -> CardHeaderElement {
    ui::card::card_header()
}

pub fn card_title<M>(label: impl IntoProp<SharedString, M>) -> CardTitleElement {
    ui::card::card_title().text(label)
}

pub fn card_description<M>(label: impl IntoProp<SharedString, M>) -> CardDescriptionElement {
    ui::card::card_description().text(label)
}

pub fn card_content() -> CardContentElement {
    ui::card::card_content()
}

pub fn card_footer() -> CardFooterElement {
    ui::card::card_footer()
}

pub fn chip<M>(label: impl IntoProp<SharedString, M>) -> ChipElement {
    ui::chip::chip().label(label)
}

pub fn surface() -> SurfaceElement {
    ui::surface::surface()
}

pub fn separator() -> SeparatorElement {
    ui::surface::separator()
}

// Batch 2 constructors
pub fn badge<M>(label: impl IntoProp<SharedString, M>) -> BadgeElement {
    ui::display::badge().label(label)
}
pub fn badge_anchor() -> BadgeAnchorElement {
    ui::display::badge_anchor()
}
pub fn badge_label<M>(label: impl IntoProp<SharedString, M>) -> BadgeLabelElement {
    ui::display::badge_label().text(label)
}
pub fn avatar<M>(name: impl IntoProp<SharedString, M>) -> AvatarElement {
    ui::display::avatar().name(name)
}
pub fn avatar_group() -> AvatarGroupElement {
    ui::display::avatar_group()
}
pub fn alert<M>(title: impl IntoProp<SharedString, M>) -> AlertElement {
    ui::display::alert().title(title)
}
pub fn close_button() -> CloseButtonElement {
    ui::display::close_button()
}
pub fn link<M>(label: impl IntoProp<SharedString, M>) -> LinkElement {
    ui::display::link().label(label)
}
pub fn kbd<M>(keys: impl IntoProp<SharedString, M>) -> KbdElement {
    ui::display::kbd().keys(keys)
}
pub fn skeleton() -> SkeletonElement {
    ui::display::skeleton()
}
pub fn spinner() -> SpinnerElement {
    ui::display::spinner()
}
pub fn empty_state<M>(title: impl IntoProp<SharedString, M>) -> EmptyStateElement {
    ui::display::empty_state().title(title)
}
pub fn typography<M>(content: impl IntoProp<SharedString, M>) -> TypographyElement {
    ui::display::typography().content(content)
}
pub fn header<M>(title: impl IntoProp<SharedString, M>) -> HeaderElement {
    ui::display::header().title(title)
}
pub fn progress_bar() -> ProgressBarElement {
    ui::display::progress_bar()
}
pub fn progress_circle() -> ProgressCircleElement {
    ui::display::progress_circle()
}
pub fn meter() -> MeterElement {
    ui::display::meter()
}

// Batch 3 constructors
pub fn label<M>(text: impl IntoProp<SharedString, M>) -> LabelElement {
    ui::forms::label().text(text)
}
pub fn description<M>(text: impl IntoProp<SharedString, M>) -> DescriptionElement {
    ui::forms::description().text(text)
}
pub fn error_message<M>(text: impl IntoProp<SharedString, M>) -> ErrorMessageElement {
    ui::forms::error_message().text(text)
}
pub fn field_error<M>(text: impl IntoProp<SharedString, M>) -> FieldErrorElement {
    ui::forms::field_error().text(text)
}
pub fn fieldset() -> FieldsetElement {
    ui::forms::fieldset()
}
pub fn form() -> FormElement {
    ui::forms::form()
}
pub fn input_field() -> InputElement {
    ui::forms::input()
}
pub fn text_area() -> TextAreaElement {
    ui::forms::text_area()
}
pub fn text_field() -> TextFieldElement {
    ui::forms::text_field()
}
pub fn input_group() -> InputGroupElement {
    ui::forms::input_group()
}
pub fn search_field() -> SearchFieldElement {
    ui::forms::search_field()
}
pub fn checkbox<M>(label: impl IntoProp<SharedString, M>) -> CheckboxElement {
    ui::forms::checkbox().label(label)
}
pub fn checkbox_group() -> CheckboxGroupElement {
    ui::forms::checkbox_group()
}
pub fn radio<M>(label: impl IntoProp<SharedString, M>) -> RadioElement {
    ui::forms::radio().label(label)
}
pub fn radio_group() -> RadioGroupElement {
    ui::forms::radio_group()
}
pub fn switch<M>(label: impl IntoProp<SharedString, M>) -> SwitchElement {
    ui::forms::switch().label(label)
}

// Batch 4 constructors
pub fn button_group() -> ButtonGroupElement {
    ui::collections::button_group()
}
pub fn toggle_button<M>(label: impl IntoProp<SharedString, M>) -> ToggleButtonElement {
    ui::collections::toggle_button().label(label)
}
pub fn toggle_button_group() -> ToggleButtonGroupElement {
    ui::collections::toggle_button_group()
}
pub fn toolbar() -> ToolbarElement {
    ui::collections::toolbar()
}
pub fn tabs() -> TabsElement {
    ui::collections::tabs()
}
pub fn tab_list() -> TabListElement {
    ui::collections::tab_list()
}
pub fn tab<M>(label: impl IntoProp<SharedString, M>) -> TabElement {
    ui::collections::tab().label(label)
}
pub fn tab_panel() -> TabPanelElement {
    ui::collections::tab_panel()
}
pub fn breadcrumbs() -> BreadcrumbsElement {
    ui::collections::breadcrumbs()
}
pub fn breadcrumb_item<M>(label: impl IntoProp<SharedString, M>) -> BreadcrumbItemElement {
    ui::collections::breadcrumb_item().label(label)
}
pub fn pagination() -> PaginationElement {
    ui::collections::pagination()
}
pub fn disclosure<M>(title: impl IntoProp<SharedString, M>) -> DisclosureElement {
    ui::collections::disclosure().title(title)
}
pub fn disclosure_group() -> DisclosureGroupElement {
    ui::collections::disclosure_group()
}
pub fn accordion() -> AccordionElement {
    ui::collections::accordion()
}
pub fn accordion_item<M>(title: impl IntoProp<SharedString, M>) -> AccordionItemElement {
    ui::collections::accordion_item().title(title)
}
pub fn tag<M>(label: impl IntoProp<SharedString, M>) -> TagElement {
    ui::collections::tag().label(label)
}
pub fn tag_group() -> TagGroupElement {
    ui::collections::tag_group()
}
pub fn scroll_shadow() -> ScrollShadowElement {
    ui::collections::scroll_shadow()
}
pub fn list_box() -> ListBoxElement {
    ui::collections::list_box()
}
pub fn list_box_section<M>(title: impl IntoProp<SharedString, M>) -> ListBoxSectionElement {
    ui::collections::list_box_section().title(title)
}
pub fn list_box_item<M>(label: impl IntoProp<SharedString, M>) -> ListBoxItemElement {
    ui::collections::list_box_item().label(label)
}
pub fn table() -> TableElement {
    ui::collections::table()
}
pub fn table_row() -> TableRowElement {
    ui::collections::table_row()
}
pub fn table_cell<M>(text: impl IntoProp<SharedString, M>) -> TableCellElement {
    ui::collections::table_cell().text(text)
}

// Batch 5 constructors
pub fn modal() -> ModalElement {
    ui::overlays::modal()
}
pub fn alert_dialog() -> AlertDialogElement {
    ui::overlays::alert_dialog()
}
pub fn drawer() -> DrawerElement {
    ui::overlays::drawer()
}
pub fn sheet() -> SheetElement {
    ui::overlays::sheet()
}
pub fn popover() -> PopoverElement {
    ui::overlays::popover()
}
pub fn tooltip<M>(content: impl IntoProp<SharedString, M>) -> TooltipElement {
    ui::overlays::tooltip().content(content)
}
pub fn dropdown() -> DropdownElement {
    ui::overlays::dropdown()
}
pub fn dropdown_submenu() -> DropdownSubmenuElement {
    ui::overlays::dropdown_submenu()
}
pub fn dropdown_item<M>(label: impl IntoProp<SharedString, M>) -> DropdownItemElement {
    ui::overlays::dropdown_item().label(label)
}
pub fn select() -> SelectElement {
    ui::overlays::select()
}
pub fn combo_box() -> ComboBoxElement {
    ui::overlays::combo_box()
}
pub fn autocomplete() -> AutocompleteElement {
    ui::overlays::autocomplete()
}
pub fn number_field() -> NumberFieldElement {
    ui::overlays::number_field()
}
pub fn input_otp() -> InputOtpElement {
    ui::overlays::input_otp()
}
pub fn slider() -> SliderElement {
    ui::overlays::slider()
}
pub fn toaster() -> ToasterElement {
    ui::overlays::toaster()
}

// Batch 6 constructors
pub fn calendar() -> CalendarElement {
    ui::datetime_color::calendar()
}
pub fn range_calendar() -> RangeCalendarElement {
    ui::datetime_color::range_calendar()
}
pub fn date_field() -> DateFieldElement {
    ui::datetime_color::date_field()
}
pub fn time_field() -> TimeFieldElement {
    ui::datetime_color::time_field()
}
pub fn date_picker() -> DatePickerElement {
    ui::datetime_color::date_picker()
}
pub fn date_range_picker() -> DateRangePickerElement {
    ui::datetime_color::date_range_picker()
}
pub fn color_swatch() -> ColorSwatchElement {
    ui::datetime_color::color_swatch()
}
pub fn color_swatch_picker() -> ColorSwatchPickerElement {
    ui::datetime_color::color_swatch_picker()
}
pub fn color_slider() -> ColorSliderElement {
    ui::datetime_color::color_slider()
}
pub fn color_area() -> ColorAreaElement {
    ui::datetime_color::color_area()
}
pub fn color_field() -> ColorFieldElement {
    ui::datetime_color::color_field()
}
pub fn color_picker() -> ColorPickerElement {
    ui::datetime_color::color_picker()
}

pub mod prelude {
    pub use crate::{
        ButtonSize, ButtonVariant, CardVariant, ChipColor, ChipSize, ChipVariant, HeroTheme,
        HeroThemeMode, SeparatorOrientation, SeparatorVariant, SurfaceVariant, active_theme,
        button, card, card_content, card_description, card_footer, card_header, card_title, chip,
        separator, set_accent, set_theme_mode, surface, toggle_theme_mode,
    };
}

/// Exports the HeroUI component set and theme module to TSX apps importing `"heroui-nsh"`.
#[native_module("heroui-nsh")]
fn native(registry: &mut Registry) {
    ui::register(registry);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helpers_format_hex_and_ring_svg() {
        assert_eq!(ui::helpers::rgba_hex(HERO_DEFAULT_ACCENT), "#0485f7");
        let svg = ui::helpers::ring_svg(32.0, 4.0, hex_rgba(0xe5e5e5ff), HERO_DEFAULT_ACCENT, 0.5);
        assert!(svg.contains("stroke=\"#0485f7\""));
        assert!(svg.contains("stroke-width=\"4\""));
    }

    #[test]
    fn native_module_registers_without_panic() {
        let mut registry = Registry::default();
        ui::register(&mut registry);
    }
}
