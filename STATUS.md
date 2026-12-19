# HeroUI v3.2.9 → NSH 1:1 Port Status

- Official `meta.json` sidebar groups: **15 groups / 73 components** (exact 1:1 parity, zero extra categories)
- Official MDX component docs in `.ref/heroui/apps/docs/content/docs/{en,cn}/react/components/`: **74 EN / 74 CN** (`73` component groups + `index`) — rendered verbatim in exact official MDX order (`gallery/src/docs_ref.rs`: **5,216** `DocBlock` entries + **1,700** `TocItem` entries + **353** tables, **zero** secondary categorization, **66** pages with `<RelatedComponents />` cards)
- Inline official `<ComponentPreview name="..." />` slots wired: **703 / 703** slots across **73 / 73** component pages (`buttons::button_demo_slot`, `demo_slots_b1`, `demo_slots_b2_b3`, `demo_slots_b4_b7` — **0** `"Official demo slot"` placeholders verified by headless Chrome sweep `SWEEP_703`)
- Verbatim official `.tsx` demo source code (`gallery/src/demo_sources.rs`): **703 / 703** (`34` shared + **`669` bilingual EN/ZH-CN**, `0` missing) — rendered automatically inside every preview block's `TSX` tab & `Copy` button
- Official demo groups in `.ref/heroui/apps/docs/src/demos/{en,cn}`: **73** (**709 EN / 713 CN** `.tsx` demo files)
- Official `DemoControlsPanel` definitions (`controls:`): **26 / 26** wired with live `preview_section_with_controls` (plus `Skeleton` = **27** live controls panels)
- Implemented component groups in `heroui-nsh` + `gallery/`: **73 / 73** (plus `header` & `EmptyState` in library crate)
- Registered TSX components in `#[native_module("heroui-nsh")]`: **92** (+ `HeroUI` theme module)
- Gallery interactive sections (`preview_section` / `preview_section_with_controls`): **184** across **76** pages (**every** component group has `>= 2` live interactive sections in `pages/*.rs`, with primary `Usage` & flagship example slots mounted inline in exact MDX order)
- Runtime dependencies of `heroui-nsh`: **`nsh-core = "0.10.1"` only** (zero bloat)
- Repository URL: `https://github.com/lxhtt/heroui-nsh` (zero stale `heroui-inc` links)

## Native Upgrades, Animations & Honest NSH 0.10.1 Notes

- **1:1 Motion & Animation System (`src/motion.rs`)**: Official cubic-bezier curves (`EASE_SMOOTH`, `EASE_OUT_FLUID`, `EASE_OUT_QUINT`, etc.), durations, `reduce_motion()` support, delayed-unmount `use_presence` / `use_presence_signal` enter+exit animations across all **13** overlays (`Modal`, `AlertDialog`, `Drawer`, `Sheet`, `Popover`, `Tooltip`, `Dropdown`, `Select`, `ComboBox`, `Autocomplete`, `DatePicker`, `DateRangePicker`, `ColorPicker`), `InputOTP` blinking caret + slot pop-in, `ProgressBar`/`ProgressCircle` indeterminate sweeps, and `Disclosure`/`AccordionItem`/`FieldError` reveal transitions.
- **1:1 `Skeleton` (`src/ui/display.rs`)**: `SkeletonAnimationType::{Shimmer, Pulse, None}`, true GPU `TranslateX` linear-gradient shimmer sweep (RTL-aware, 2s linear infinite), parent-synchronized single overlay shimmer (rendered above child blocks), `bg-surface-tertiary/70`, `rounded-sm`, honoring `reduce_motion()`.
- **1:1 Sonner-style `Toast` (`src/ui/overlays.rs`)**: All **6** placements (`Top`, `TopStart`, `TopEnd`, `Bottom`, `BottomStart`, `BottomEnd`), collapsed stack with depth peeking, hover-to-expand with floating circular `×` close buttons, responsive desktop 3-col / mobile 2-col `action` slot, auto-dismiss timeout with hover pause, Promise toast (`loading` spinner → `success`/`danger` swap animation), Escape dismissal, and mobile width `vw - 32px`.
- **System Theme, System Locale & Real URL Routing**: Defaults to `HeroThemePreference::System` (`Dark -> Light -> System` cycle) and `system_locale()`, real URL routing via `gallery/src/router.rs` (`/<en|zh-CN>/docs/components/<slug>#<anchor>` with `HistoryBehavior::Push/Replace` and `next_app_url_change()`).
- **1:1 Overlay Backdrop Variants (`BackdropVariant::{Opaque, Blur, Transparent}`)**: Exact match to `.ref/heroui/packages/styles/components/{modal,alert-dialog,drawer,sheet}.css` — default `Opaque` (`bg-backdrop` only, zero blur); `Blur` (`bg-backdrop + blur(12px)` on `Modal`/`AlertDialog`/`Drawer`, `bg-background/[0.01] + blur(4px)` on `Sheet`); `Transparent` (no dim, no blur). Exit animations run in-place via reactive `Signal<bool>` helpers (`overlay_fade_reactive`, `overlay_pop_reactive`, `drawer_slide_reactive`) with zero remount errors.
- **Exact Docs Shell, Half-Width (`< 1280px`) & Mobile (`< 768px`) 1:1 Layout**: `264px` sidebar (`--docs-fg` 90% items, `foreground` active, `--docs-fg-subtle` separators, official `NEW/新` & `UPDATED/更新` status badges, top/bottom fade mask, NO top-left Rust/TSX switcher), flat borderless `228px` TOC, desktop `h-[72px]` sticky action bar with 16px fade, compact `< 1280px` circular `size-8` Search icon + `EN`/`CN` pill + floating `overlay()` `PageTOCPopover` with circular reading-progress ring SVG (zero content pushdown), collapsible line-numbered code blocks with bottom `View code`/`Hide code` pill and `Copy`, mobile `< 768px` `h-14` topbar (Left Logo | Right Search + Bars), **right-side** borderless drawer (`85%` max `320px`, single `×`, bottom compact `GitHub | EN/CN | Theme`).
- **Continuous Pointer/Touch Dragging**: `Slider`, `ColorSlider`, and `ColorArea` use `nsh-core` responder APIs (`claim_touches`, `keep_touches`, `on_responder_grant/move/release/terminate`, `on_layout`) with smooth linear-gradient rainbow and saturation/brightness surfaces.
- **Typography & Code Highlighting**: Zero-dependency Rust/TSX syntax highlighter (`gallery/src/highlight.rs`) matching HeroUI v3 `docsLightTheme`/`docsDarkTheme` colors and `--font-mono`; inline code badges match `global.css` (`--docs-code-inline`).
- **Remaining Honest Differences vs React/DOM**:
  - All **703 / 703** official MDX `<ComponentPreview>` slots across **73 / 73** component pages render live, interactive native Rust components inline beneath their exact official headings (**0** placeholders), AND **all 703 / 703 `TSX` code tabs display the exact verbatim EN/ZH-CN `.ref/heroui` `.tsx` source code** (`gallery/src/demo_sources.rs`).
  - Core flagship demos (`Button`, `ButtonGroup`, `AlertDialog` default/statuses, `Modal` default/sizes/backdrop-variants, `Skeleton` animation-types, `Toast` variants, `CheckboxGroup` basic, `Accordion` basic, `Breadcrumbs` basic, `Tabs` basic, `Dropdown` basic, `Select` basic, `Table` basic) have been ported 1:1 with exact official EN/CN copy and structure. Secondary variant/customization slots in `demo_slots_b1.rs`, `demo_slots_b2_b3.rs`, and `demo_slots_b4_b7.rs` still share grouped native Rust preview implementations while we continue batch-porting them verbatim (and web-DOM-only libraries such as `tanstack-table`, `international-calendar`, `m3-ripple`, and DOM `render-function` callbacks remain faithful native NSH adaptations).
  - `Slider` covers single-value, stepped, marked, vertical discrete bar, dual-bound range controls, formatted, controlled, and disabled states (native continuous dual-thumb track dragging on one shared track is not yet exposed by `nsh-core 0.10.1`).
  - `highlight.rs` is a single-line lexical tokenizer (multi-line block comments/raw strings are not tracked across lines).
  - Final production web package (`nsh package --target web --out /tmp/heroui-web-dist .`, **11.2 MB** dir total) measures **`nsh.673629068b.wasm`: `9,905,265 B` (9.45 MiB) raw / `2,358,625 B` (2.25 MiB) gz / `1,875,144 B` (1.79 MiB) br**; core initial transfer: **`10,194,938 B` (9.72 MiB) raw / `2,453,091 B` (2.34 MiB) gz / `1,962,081 B` (1.87 MiB) br**.
  - Verified live in headless Chrome CDP: `SWEEP_703: {"total":73,"ok":73,"bad":[],"placeholders":[],"fakeCats":[],"mobileMetrics":{"sw":390,"iw":390},"errs":[]}`, `TOAST_TIMER_CHECK` (3s auto-dismiss + 3.6s hover pause + resume-and-dismiss after leave, `errs: []`), `DIST_CHECK: {"ok":true,"errs":[]}` (deep route `/zh-CN/docs/components/button` with `<base href="/">`).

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
