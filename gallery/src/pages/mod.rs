//! Page router dispatching every HeroUI v3 catalog entry to its interactive demo page.

pub mod buttons;
pub mod collections;
pub mod colors;
pub mod datetime;
pub mod demo_slots_b1;
pub mod demo_slots_b2_b3;
pub mod demo_slots_b4_b7;
pub mod feedback;
pub mod forms;
pub mod handbook;
pub mod layout;
pub mod media_type;
pub mod navigation;
pub mod overlays;
pub mod overview;

use nsh_core::prelude::*;

use crate::catalog::CompId;

/// Returns a dedicated live interactive preview mapped to an exact official MDX
/// `<ComponentPreview name="..." />` slot so demos render inline in exact official order
/// with zero duplicate headings.
pub fn demo_slot(slug: &str, demo: &str) -> Option<AnyElement> {
    if slug == "button" {
        return buttons::button_demo_slot(demo);
    }
    demo_slots_b1::demo_slot_b1(slug, demo)
        .or_else(|| demo_slots_b2_b3::demo_slot_b2_b3(slug, demo))
        .or_else(|| demo_slots_b4_b7::demo_slot_b4_b7(slug, demo))
}

pub fn render_page(id: CompId, active_page: Signal<CompId>) -> AnyElement {
    match id {
        CompId::Overview => overview::render_overview(active_page).into_element(),
        CompId::Themes => overview::render_themes().into_element(),
        // Handbook
        CompId::HandbookColors => handbook::colors().into_element(),
        CompId::HandbookTheming => handbook::theming().into_element(),
        CompId::HandbookDarkMode => handbook::dark_mode().into_element(),
        CompId::HandbookStyling => handbook::styling().into_element(),
        CompId::HandbookAnimation => handbook::animation().into_element(),
        CompId::HandbookComposition => handbook::composition().into_element(),
        // Buttons
        CompId::Button => buttons::button().into_element(),
        CompId::ButtonGroup => buttons::button_group().into_element(),
        CompId::CloseButton => buttons::close_button().into_element(),
        CompId::ToggleButton => buttons::toggle_button().into_element(),
        CompId::ToggleButtonGroup => buttons::toggle_button_group().into_element(),
        // Forms
        CompId::Checkbox => forms::checkbox().into_element(),
        CompId::CheckboxGroup => forms::checkbox_group().into_element(),
        CompId::Description => forms::description().into_element(),
        CompId::ErrorMessage => forms::error_message().into_element(),
        CompId::FieldError => forms::field_error().into_element(),
        CompId::Fieldset => forms::fieldset().into_element(),
        CompId::Form => forms::form().into_element(),
        CompId::Input => forms::input().into_element(),
        CompId::InputGroup => forms::input_group().into_element(),
        CompId::InputOtp => forms::input_otp().into_element(),
        CompId::Label => forms::label().into_element(),
        CompId::NumberField => forms::number_field().into_element(),
        CompId::RadioGroup => forms::radio_group().into_element(),
        CompId::SearchField => forms::search_field().into_element(),
        CompId::TextArea => forms::textarea().into_element(),
        CompId::TextField => forms::textfield().into_element(),
        // Date and Time
        CompId::Calendar => datetime::calendar().into_element(),
        CompId::DateField => datetime::date_field().into_element(),
        CompId::DatePicker => datetime::date_picker().into_element(),
        CompId::DateRangePicker => datetime::date_range_picker().into_element(),
        CompId::RangeCalendar => datetime::range_calendar().into_element(),
        CompId::TimeField => datetime::time_field().into_element(),
        // Navigation
        CompId::Accordion => navigation::accordion().into_element(),
        CompId::Breadcrumbs => navigation::breadcrumbs().into_element(),
        CompId::Disclosure => navigation::disclosure().into_element(),
        CompId::DisclosureGroup => navigation::disclosure_group().into_element(),
        CompId::Link => navigation::link().into_element(),
        CompId::Pagination => navigation::pagination().into_element(),
        CompId::Tabs => navigation::tabs().into_element(),
        // Overlays
        CompId::AlertDialog => overlays::alert_dialog().into_element(),
        CompId::Drawer => overlays::drawer().into_element(),
        CompId::Modal => overlays::modal().into_element(),
        CompId::Popover => overlays::popover().into_element(),
        CompId::Sheet => overlays::sheet().into_element(),
        CompId::Toast => overlays::toast().into_element(),
        CompId::Tooltip => overlays::tooltip().into_element(),
        // Collections & Pickers
        CompId::Dropdown => collections::dropdown().into_element(),
        CompId::ListBox => collections::list_box().into_element(),
        CompId::TagGroup => collections::tag_group().into_element(),
        CompId::Autocomplete => collections::autocomplete().into_element(),
        CompId::ComboBox => collections::combo_box().into_element(),
        CompId::Select => collections::select().into_element(),
        CompId::Table => collections::table().into_element(),
        // Feedback & Controls
        CompId::Alert => feedback::alert().into_element(),
        CompId::Meter => feedback::meter().into_element(),
        CompId::ProgressBar => feedback::progress_bar().into_element(),
        CompId::ProgressCircle => feedback::progress_circle().into_element(),
        CompId::Skeleton => feedback::skeleton().into_element(),
        CompId::Spinner => feedback::spinner().into_element(),
        CompId::Slider => feedback::slider().into_element(),
        CompId::Switch => feedback::switch().into_element(),
        // Layout & Utilities
        CompId::Card => layout::card().into_element(),
        CompId::Header => layout::header().into_element(),
        CompId::Separator => layout::separator().into_element(),
        CompId::Surface => layout::surface().into_element(),
        CompId::Toolbar => layout::toolbar().into_element(),
        CompId::ScrollShadow => layout::scroll_shadow().into_element(),
        // Media, Typography, Data Display
        CompId::Avatar => media_type::avatar().into_element(),
        CompId::AvatarGroup => media_type::avatar_group().into_element(),
        CompId::Badge => media_type::badge().into_element(),
        CompId::Chip => media_type::chip().into_element(),
        CompId::Kbd => media_type::kbd().into_element(),
        CompId::Typography => media_type::typography().into_element(),
        // Colors
        CompId::ColorArea => colors::color_area().into_element(),
        CompId::ColorField => colors::color_field().into_element(),
        CompId::ColorPicker => colors::color_picker().into_element(),
        CompId::ColorSlider => colors::color_slider().into_element(),
        CompId::ColorSwatch => colors::color_swatch().into_element(),
        CompId::ColorSwatchPicker => colors::color_swatch_picker().into_element(),
    }
}
