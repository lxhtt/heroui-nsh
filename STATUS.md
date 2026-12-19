# HeroUI v3.2.9 → NSH 1:1 Port Status

- Official demo groups in `.ref/heroui/apps/docs/src/demos/en`: **73**
- Implemented (dual Rust + TSX + interactive Gallery page): **73 / 73** (plus `header` from `packages/styles/components/header.css` and `EmptyState`)
- Registered TSX components in `#[native_module("heroui-nsh")]`: **92** (+ `HeroUI` theme module)

## NSH 0.10.1 Primitive Limitations (Honestly Documented)

- **`Slider`, `ColorSlider`, `ColorArea`**: Implemented with discrete clickable segments/grid cells instead of continuous pointer-drag gestures because NSH 0.10.1 lacks unified continuous drag gesture capture.
- **`Spinner`**: Renders a crisp SVG arc ring; NSH 0.10.1 inline SVGs do not run CSS `@keyframes` rotation automatically.
- **`ScrollShadow`**: Renders a translucent bottom edge overlay inside a clipped `scroll()` container rather than CSS `mask-image` gradients.
- **`Modal`, `AlertDialog`, `Drawer`, `Sheet`, `Toaster`**: Rendered via absolute positioning within the root container (no separate native OS portal window).

## Component Parity Matrix

| Status | Component Group | Rust/TSX Module | Gallery Page | Official CSS |
| :--- | :--- | :--- | :--- | :--- |
| `[x]` | `accordion` | `src/ui/collections.rs` | `gallery/src/pages/navigation.rs` | `packages/styles/components/accordion.css` |
| `[x]` | `alert` | `src/ui/display.rs` | `gallery/src/pages/feedback.rs` | `packages/styles/components/alert.css` |
| `[x]` | `alert-dialog` | `src/ui/overlays.rs` | `gallery/src/pages/overlays.rs` | `packages/styles/components/alert-dialog.css` |
| `[x]` | `autocomplete` | `src/ui/overlays.rs` | `gallery/src/pages/collections.rs` | `packages/styles/components/autocomplete.css` |
| `[x]` | `avatar` | `src/ui/display.rs` | `gallery/src/pages/media_type.rs` | `packages/styles/components/avatar.css` |
| `[x]` | `avatar-group` | `src/ui/display.rs` | `gallery/src/pages/media_type.rs` | `packages/styles/components/avatar-group.css` |
| `[x]` | `badge` | `src/ui/display.rs` | `gallery/src/pages/media_type.rs` | `packages/styles/components/badge.css` |
| `[x]` | `breadcrumbs` | `src/ui/collections.rs` | `gallery/src/pages/navigation.rs` | `packages/styles/components/breadcrumbs.css` |
| `[x]` | `button` | `src/ui/button.rs` | `gallery/src/pages/buttons.rs` | `packages/styles/components/button.css` |
| `[x]` | `button-group` | `src/ui/collections.rs` | `gallery/src/pages/buttons.rs` | `packages/styles/components/button-group.css` |
| `[x]` | `calendar` | `src/ui/datetime_color.rs` | `gallery/src/pages/datetime.rs` | `packages/styles/components/calendar.css` |
| `[x]` | `card` | `src/ui/card.rs` | `gallery/src/pages/layout.rs` | `packages/styles/components/card.css` |
| `[x]` | `checkbox` | `src/ui/forms.rs` | `gallery/src/pages/forms.rs` | `packages/styles/components/checkbox.css` |
| `[x]` | `checkbox-group` | `src/ui/forms.rs` | `gallery/src/pages/forms.rs` | `packages/styles/components/checkbox-group.css` |
| `[x]` | `chip` | `src/ui/chip.rs` | `gallery/src/pages/media_type.rs` | `packages/styles/components/chip.css` |
| `[x]` | `close-button` | `src/ui/display.rs` | `gallery/src/pages/buttons.rs` | `packages/styles/components/close-button.css` |
| `[x]` | `color-area` | `src/ui/datetime_color.rs` | `gallery/src/pages/colors.rs` | `packages/styles/components/color-area.css` |
| `[x]` | `color-field` | `src/ui/datetime_color.rs` | `gallery/src/pages/colors.rs` | `packages/styles/components/color-field.css` |
| `[x]` | `color-picker` | `src/ui/datetime_color.rs` | `gallery/src/pages/colors.rs` | `packages/styles/components/color-picker.css` |
| `[x]` | `color-slider` | `src/ui/datetime_color.rs` | `gallery/src/pages/colors.rs` | `packages/styles/components/color-slider.css` |
| `[x]` | `color-swatch` | `src/ui/datetime_color.rs` | `gallery/src/pages/colors.rs` | `packages/styles/components/color-swatch.css` |
| `[x]` | `color-swatch-picker` | `src/ui/datetime_color.rs` | `gallery/src/pages/colors.rs` | `packages/styles/components/color-swatch-picker.css` |
| `[x]` | `combo-box` | `src/ui/overlays.rs` | `gallery/src/pages/collections.rs` | `packages/styles/components/combo-box.css` |
| `[x]` | `date-field` | `src/ui/datetime_color.rs` | `gallery/src/pages/datetime.rs` | `packages/styles/components/date-field.css` |
| `[x]` | `date-picker` | `src/ui/datetime_color.rs` | `gallery/src/pages/datetime.rs` | `packages/styles/components/date-picker.css` |
| `[x]` | `date-range-picker` | `src/ui/datetime_color.rs` | `gallery/src/pages/datetime.rs` | `packages/styles/components/date-range-picker.css` |
| `[x]` | `description` | `src/ui/forms.rs` | `gallery/src/pages/forms.rs` | `packages/styles/components/description.css` |
| `[x]` | `disclosure` | `src/ui/collections.rs` | `gallery/src/pages/navigation.rs` | `packages/styles/components/disclosure.css` |
| `[x]` | `disclosure-group` | `src/ui/collections.rs` | `gallery/src/pages/navigation.rs` | `packages/styles/components/disclosure-group.css` |
| `[x]` | `drawer` | `src/ui/overlays.rs` | `gallery/src/pages/overlays.rs` | `packages/styles/components/drawer.css` |
| `[x]` | `dropdown` | `src/ui/overlays.rs` | `gallery/src/pages/collections.rs` | `packages/styles/components/dropdown.css` |
| `[x]` | `error-message` | `src/ui/forms.rs` | `gallery/src/pages/forms.rs` | `packages/styles/components/error-message.css` |
| `[x]` | `field-error` | `src/ui/forms.rs` | `gallery/src/pages/forms.rs` | `packages/styles/components/field-error.css` |
| `[x]` | `fieldset` | `src/ui/forms.rs` | `gallery/src/pages/forms.rs` | `packages/styles/components/fieldset.css` |
| `[x]` | `form` | `src/ui/forms.rs` | `gallery/src/pages/forms.rs` | `packages/styles/components/form.css` |
| `[x]` | `input` | `src/ui/forms.rs` | `gallery/src/pages/forms.rs` | `packages/styles/components/input.css` |
| `[x]` | `input-group` | `src/ui/forms.rs` | `gallery/src/pages/forms.rs` | `packages/styles/components/input-group.css` |
| `[x]` | `input-otp` | `src/ui/overlays.rs` | `gallery/src/pages/forms.rs` | `packages/styles/components/input-otp.css` |
| `[x]` | `kbd` | `src/ui/display.rs` | `gallery/src/pages/media_type.rs` | `packages/styles/components/kbd.css` |
| `[x]` | `label` | `src/ui/forms.rs` | `gallery/src/pages/forms.rs` | `packages/styles/components/label.css` |
| `[x]` | `link` | `src/ui/display.rs` | `gallery/src/pages/navigation.rs` | `packages/styles/components/link.css` |
| `[x]` | `list-box` | `src/ui/collections.rs` | `gallery/src/pages/collections.rs` | `packages/styles/components/list-box.css` |
| `[x]` | `meter` | `src/ui/display.rs` | `gallery/src/pages/feedback.rs` | `packages/styles/components/meter.css` |
| `[x]` | `modal` | `src/ui/overlays.rs` | `gallery/src/pages/overlays.rs` | `packages/styles/components/modal.css` |
| `[x]` | `number-field` | `src/ui/overlays.rs` | `gallery/src/pages/forms.rs` | `packages/styles/components/number-field.css` |
| `[x]` | `pagination` | `src/ui/collections.rs` | `gallery/src/pages/navigation.rs` | `packages/styles/components/pagination.css` |
| `[x]` | `popover` | `src/ui/overlays.rs` | `gallery/src/pages/overlays.rs` | `packages/styles/components/popover.css` |
| `[x]` | `progress-bar` | `src/ui/display.rs` | `gallery/src/pages/feedback.rs` | `packages/styles/components/progress-bar.css` |
| `[x]` | `progress-circle` | `src/ui/display.rs` | `gallery/src/pages/feedback.rs` | `packages/styles/components/progress-circle.css` |
| `[x]` | `radio-group` | `src/ui/forms.rs` | `gallery/src/pages/forms.rs` | `packages/styles/components/radio-group.css` |
| `[x]` | `range-calendar` | `src/ui/datetime_color.rs` | `gallery/src/pages/datetime.rs` | `packages/styles/components/range-calendar.css` |
| `[x]` | `scroll-shadow` | `src/ui/collections.rs` | `gallery/src/pages/layout.rs` | `packages/styles/components/scroll-shadow.css` |
| `[x]` | `search-field` | `src/ui/forms.rs` | `gallery/src/pages/forms.rs` | `packages/styles/components/search-field.css` |
| `[x]` | `select` | `src/ui/overlays.rs` | `gallery/src/pages/collections.rs` | `packages/styles/components/select.css` |
| `[x]` | `separator` | `src/ui/surface.rs` | `gallery/src/pages/layout.rs` | `packages/styles/components/separator.css` |
| `[x]` | `sheet` | `src/ui/overlays.rs` | `gallery/src/pages/overlays.rs` | `packages/styles/components/sheet.css` |
| `[x]` | `skeleton` | `src/ui/display.rs` | `gallery/src/pages/feedback.rs` | `packages/styles/components/skeleton.css` |
| `[x]` | `slider` | `src/ui/overlays.rs` | `gallery/src/pages/feedback.rs` | `packages/styles/components/slider.css` |
| `[x]` | `spinner` | `src/ui/display.rs` | `gallery/src/pages/feedback.rs` | `packages/styles/components/spinner.css` |
| `[x]` | `surface` | `src/ui/surface.rs` | `gallery/src/pages/layout.rs` | `packages/styles/components/surface.css` |
| `[x]` | `switch` | `src/ui/forms.rs` | `gallery/src/pages/forms.rs` | `packages/styles/components/switch.css` |
| `[x]` | `table` | `src/ui/collections.rs` | `gallery/src/pages/collections.rs` | `packages/styles/components/table.css` |
| `[x]` | `tabs` | `src/ui/collections.rs` | `gallery/src/pages/navigation.rs` | `packages/styles/components/tabs.css` |
| `[x]` | `tag-group` | `src/ui/collections.rs` | `gallery/src/pages/collections.rs` | `packages/styles/components/tag-group.css` |
| `[x]` | `textarea` | `src/ui/forms.rs` | `gallery/src/pages/forms.rs` | `packages/styles/components/textarea.css` |
| `[x]` | `textfield` | `src/ui/forms.rs` | `gallery/src/pages/forms.rs` | `packages/styles/components/textfield.css` |
| `[x]` | `time-field` | `src/ui/datetime_color.rs` | `gallery/src/pages/datetime.rs` | `packages/styles/components/time-field.css` |
| `[x]` | `toast` | `src/ui/overlays.rs` | `gallery/src/pages/overlays.rs` | `packages/styles/components/toast.css` |
| `[x]` | `toggle-button` | `src/ui/collections.rs` | `gallery/src/pages/buttons.rs` | `packages/styles/components/toggle-button.css` |
| `[x]` | `toggle-button-group` | `src/ui/collections.rs` | `gallery/src/pages/buttons.rs` | `packages/styles/components/toggle-button-group.css` |
| `[x]` | `toolbar` | `src/ui/collections.rs` | `gallery/src/pages/layout.rs` | `packages/styles/components/toolbar.css` |
| `[x]` | `tooltip` | `src/ui/overlays.rs` | `gallery/src/pages/overlays.rs` | `packages/styles/components/tooltip.css` |
| `[x]` | `typography` | `src/ui/display.rs` | `gallery/src/pages/media_type.rs` | `packages/styles/components/typography.css` |

## Additional `@heroui/styles` Extras

| Status | Component | Rust/TSX Module | Gallery Page | Official CSS |
| :--- | :--- | :--- | :--- | :--- |
| `[x]` | `header` | `src/ui/display.rs` | `gallery/src/pages/layout.rs` | `packages/styles/components/header.css` |
| `[x]` | `empty-state` | `src/ui/display.rs` | — (exported in `lib.rs` & `#[native_module]`) | — |
