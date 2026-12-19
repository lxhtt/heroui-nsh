# HeroUI v3.2.9 → NSH 1:1 Port Status

- Official demo groups in `.ref/heroui/apps/docs/src/demos/en`: **73** (**709** `.tsx` demo files)
- Implemented component groups in `heroui-nsh` + `gallery/`: **73 / 73** (plus `header` & `EmptyState`)
- Registered TSX components in `#[native_module("heroui-nsh")]`: **92** (+ `HeroUI` theme module)
- Gallery interactive sections (`preview_section`): **168** across **76** pages (**94/94** unique section titles localized in EN/ZH-CN; **100%** component TOC-to-section match)
- Runtime dependencies of `heroui-nsh`: **`nsh-core = "0.10.1"` only** (zero bloat)

## Native Upgrades & Honest NSH 0.10.1 Notes

- **Continuous Pointer/Touch Dragging**: `Slider`, `ColorSlider`, and `ColorArea` use `nsh-core` responder APIs (`claim_touches`, `keep_touches`, `on_responder_grant/move/release/terminate`, `on_layout`) with smooth linear-gradient rainbow and saturation/brightness surfaces.
- **Native Portals & Hover**: `Modal`, `AlertDialog`, `Drawer`, `Sheet`, `Toaster`, `Popover`, `Dropdown`, `Select`, `ComboBox`, `Autocomplete`, `DatePicker`, `DateRangePicker`, `ColorPicker`, and `Tooltip` (real `on_mouse_enter`/`on_mouse_leave` hover with `Top`/`Bottom`/`Left`/`Right` placements) use native `overlay()` portals with Escape and outside-click dismissal.
- **Typography & Code Highlighting**: Zero-dependency Rust/TSX syntax highlighter (`gallery/src/highlight.rs`) matching HeroUI v3 `docsLightTheme`/`docsDarkTheme` colors and `--font-mono`; `Kbd` uses monospace font.
- **Remaining Honest Differences vs React/DOM**:
  - `Slider` covers single-value, stepped, marked, formatted, controlled, and disabled states (dual-thumb range and vertical orientation are not yet added).
  - `Toaster` supports manual dismissal (`×` and `Dismiss Latest`) without auto-dismiss timers.
  - `highlight.rs` is a single-line lexical tokenizer (multi-line block comments/raw strings are not tracked across lines).
  - `DemoControlsPanel` prop playground drawer from `apps/docs` is represented as separate interactive `preview_section` presets.
  - Some demo internal labels/buttons are still English while navigation, descriptions, TOC, and section headings are fully bilingual EN/ZH-CN.

## Official Demo Group Coverage Matrix

> Note: `Gallery Sections` counts interactive `preview_section` blocks currently implemented in `gallery/`; `Official .tsx Files` counts every raw file in `.ref/heroui/apps/docs/src/demos/en/<group>/` (including `custom-styles`, `render-function`, release notes, and duplicate variants).

| Status | Component Group | Gallery Sections | Official .tsx Files |
| :--- | :--- | :---: | :---: |
| `[x]` | `accordion` | 2 | 10 |
| `[x]` | `alert` | 1 | 2 |
| `[x]` | `alert-dialog` | 2 | 14 |
| `[x]` | `autocomplete` | 1 | 24 |
| `[x]` | `avatar` | 2 | 7 |
| `[x]` | `avatar-group` | 1 | 7 |
| `[x]` | `badge` | 2 | 8 |
| `[x]` | `breadcrumbs` | 2 | 7 |
| `[x]` | `button` | 8 | 15 |
| `[x]` | `button-group` | 6 | 9 |
| `[x]` | `calendar` | 2 | 19 |
| `[x]` | `card` | 3 | 7 |
| `[x]` | `checkbox` | 5 | 15 |
| `[x]` | `checkbox-group` | 3 | 10 |
| `[x]` | `chip` | 3 | 6 |
| `[x]` | `close-button` | 3 | 4 |
| `[x]` | `color-area` | 2 | 7 |
| `[x]` | `color-field` | 2 | 13 |
| `[x]` | `color-picker` | 2 | 6 |
| `[x]` | `color-slider` | 2 | 9 |
| `[x]` | `color-swatch` | 2 | 7 |
| `[x]` | `color-swatch-picker` | 2 | 10 |
| `[x]` | `combo-box` | 1 | 24 |
| `[x]` | `date-field` | 2 | 17 |
| `[x]` | `date-picker` | 2 | 11 |
| `[x]` | `date-range-picker` | 1 | 12 |
| `[x]` | `description` | 2 | 2 |
| `[x]` | `disclosure` | 2 | 3 |
| `[x]` | `disclosure-group` | 1 | 3 |
| `[x]` | `drawer` | 2 | 9 |
| `[x]` | `dropdown` | 2 | 17 |
| `[x]` | `error-message` | 2 | 2 |
| `[x]` | `field-error` | 2 | 2 |
| `[x]` | `fieldset` | 2 | 3 |
| `[x]` | `form` | 1 | 3 |
| `[x]` | `input` | 3 | 7 |
| `[x]` | `input-group` | 2 | 21 |
| `[x]` | `input-otp` | 2 | 11 |
| `[x]` | `kbd` | 2 | 7 |
| `[x]` | `label` | 2 | 2 |
| `[x]` | `link` | 2 | 6 |
| `[x]` | `list-box` | 2 | 10 |
| `[x]` | `meter` | 2 | 6 |
| `[x]` | `modal` | 3 | 14 |
| `[x]` | `number-field` | 2 | 17 |
| `[x]` | `pagination` | 2 | 9 |
| `[x]` | `popover` | 3 | 6 |
| `[x]` | `progress-bar` | 2 | 7 |
| `[x]` | `progress-circle` | 1 | 7 |
| `[x]` | `radio-group` | 2 | 12 |
| `[x]` | `range-calendar` | 2 | 20 |
| `[x]` | `scroll-shadow` | 1 | 7 |
| `[x]` | `search-field` | 2 | 15 |
| `[x]` | `select` | 2 | 19 |
| `[x]` | `separator` | 2 | 7 |
| `[x]` | `sheet` | 2 | 14 |
| `[x]` | `skeleton` | 1 | 8 |
| `[x]` | `slider` | 6 | 14 |
| `[x]` | `spinner` | 1 | 5 |
| `[x]` | `surface` | 1 | 4 |
| `[x]` | `switch` | 5 | 15 |
| `[x]` | `table` | 2 | 13 |
| `[x]` | `tabs` | 2 | 10 |
| `[x]` | `tag-group` | 2 | 12 |
| `[x]` | `textarea` | 2 | 7 |
| `[x]` | `textfield` | 2 | 13 |
| `[x]` | `time-field` | 2 | 15 |
| `[x]` | `toast` | 2 | 11 |
| `[x]` | `toggle-button` | 5 | 7 |
| `[x]` | `toggle-button-group` | 5 | 10 |
| `[x]` | `toolbar` | 1 | 5 |
| `[x]` | `tooltip` | 3 | 6 |
| `[x]` | `typography` | 1 | 6 |
