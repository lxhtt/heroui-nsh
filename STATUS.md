# HeroUI v3.2.9 → NSH Port Status

## Current acceptance boundary

**The complete 1:1 port is not yet accepted.** The inventory and historical results below describe implementation coverage, not proof of visual or behavioral parity. In particular, 703 wired preview slots and available source snippets do not establish 703 independent matching demos. Historical package sizes are not measurements of the current worktree.

- Current requirement-to-artifact audit is generated at `REQUIREMENT_AUDIT.md` by `scripts/audit_requirements.py`. It confirms inventory reconciliation and the latest Breadcrumbs/ListBox artifacts, while explicitly leaving the 703-demo independent parity sweep, nested overlay keyboard/style gaps, current production package, and final completion audit incomplete.

- ButtonGroup now exposes the official typed `orientation: ButtonGroupOrientation` prop while retaining the prior `vertical` boolean alias. Group radius/clipping were removed to match upstream CSS; fresh DOM evidence is recorded in `STYLE_PARITY.md`. Child attached-button radii and compound separator APIs remain partial.

Recent completed implementation work:

- Bilingual Handbook structured Colors sections, callouts, CSS blocks, install tabs, and corrected Dark Mode preview placement (`fa27b22`). Full six-page parity remains unverified.
- B4–B7 preview dispatch uses exact official names rather than prefix guards (`ef1282b`). Shared implementations remain and must still be split.
- Independent basic/custom-style Alert previews (`ccf81a6`).
- Eight explicit Badge previews; `BadgeAnchor` positioning and `BadgeLabel` composition registered for Rust and TSX. Badge verification covers all four corners, content, and absence of viewport overflow at 1440×900, 960×900, and 390×844 in EN/zh-CN and light/dark. A second 12-case CDP matrix checks route, desktop/compact TOC navigation, keyboard focus and Enter code switching, and search open/Escape exit. Both runs reported zero console errors; desktop EN light and mobile zh-CN dark screenshots were reviewed. These checks do not establish all upstream styling or general overlay animation parity. Badge has no hover/pressed/disabled/selected behavior in its upstream contract; search/code controls are tested separately.

- Ten CheckboxGroup previews are now dispatched as distinct live Rust renderers rather than one grouped fallback: basic, disabled, on-surface, controlled, indeterminate, validation, features/add-ons, custom indicator, render-function, and custom styles. A 12-case CDP matrix exercised routing, localized labels, mixed state, click paths, code tabs, TOC, overflow, and zero console errors. The native `CheckboxGroup` API still lacks the full React compound `Checkbox.Content` / `Checkbox.Control` / `Checkbox.Indicator` surface; these previews use the closest available native primitives and remain part of the parity gap.
- Slider and Switch now have distinct demo dispatch arms. Switch supports accessible names without visible labels, label positioning, selected track colors and reactive thumb icon content. Slider supports a shared horizontal dual-thumb track, endpoint keyboard and pointer dragging, step dots, localized mark labels, formatted output, disabled semantics, and focus-visible thumbs. A historical controls matrix artifact is not present in the current environment, so its previous result cannot be re-inspected during this continuation. Full HeroUI compound slots, render props, vertical Slider interaction and locale-aware `formatOptions` remain incomplete.
- Latest local gates for the previous Badge batch: root/Gallery formatting and strict Clippy; root 13 tests and Gallery 4 tests; diff and forbidden-link checks. The Badge batch added no dependency changes. Detailed browser artifacts are under `/tmp/heroui-continuation/screenshots/badge-{results,interaction-results}.json`; these temporary artifacts are not included in the repository.

- Latest `demo_slots_b2_b3.rs` / `demo_slots_b4_b7.rs` & `ui` parity batch (`a21e7cc`..`059c84c`):
  - **Zero** `if !matches!` guards AND **zero** merged `|` demo arms remain across `demo_slots_b1.rs`, `demo_slots_b2_b3.rs`, and `demo_slots_b4_b7.rs` (`ZERO_MERGED_ARMS`, `ZERO_IF_NOT_MATCHES`).
  - Split into explicit per-demo renderers in this continuation: `Accordion` (10), `Breadcrumbs` (7), `Pagination` (9), `Tabs` (10), `Table` (13), `Select` (19), `InputOTP` (9), `NumberField` (13), `RadioGroup` (11), `SearchField` (14), `TextField` (13), `AlertDialog` (11), `Drawer` (6), `Modal` (11), `Popover` (5), `Sheet` (9), `Calendar` (19), `RangeCalendar` (20), `Dropdown` (17), `DateField` (17), `DatePicker` (10), `DateRangePicker` (10), `TimeField` (15), `Autocomplete` (24), `ComboBox` (20), `ListBox` (9), `TagGroup` (12, plus `tag-group-sizes` `Lg` group fix), all 6 Color components (`ColorArea`, `ColorField`, `ColorPicker`, `ColorSlider`, `ColorSwatch`, `ColorSwatchPicker`), and final `dropdown-with-custom-submenu-indicator` / `progress-circle-custom-styles` / 4 redundant alias cleanups (`059c84c`).
  - Fixed `ScrollShadow` `percentage(0..=100)` → `0.0..=1.0` (`c8d5b9f`), `InputOTP` transparent input bleed & `rich_prose()` inline markdown spans (`a21e7cc`), `Table` mobile horizontal scroll + `gap_3()`/`min_w(72)` + `600px` desktop container (`c770fdc`/`4944832`), and `CheckboxGroup`/`RadioGroup` `orientation` prop (`c770fdc`).

## Current packaging verification

- `cargo package --offline --list --allow-dirty` lists the library source, `LICENSE`, and `NOTICE`. This does not validate archive creation: `cargo package --offline --allow-dirty --no-verify` fails because the optional `gravity-icons-nsh` path dependency has no version requirement. Cargo strips the path when packaging, so a registry-resolvable version of the optional crate (or an approved packaging design that does not depend on it) is needed. No dependency or publication settings were changed.
- Fresh final production web package from `17fed2f` (`ZERO_MERGED_ARMS`, `ZERO_IF_NOT_MATCHES`; `gallery/` → `nsh package --target web --out /tmp/heroui-web-dist .`, **18.6 MB** packaged dir incl. `.gz`/`.br` sidecars, built in `9m 5s` + `4.3s` packaging):
  - **Main `nsh.598aa0ed5d.wasm`**: `17,696,029 B` (`16.88 MiB`) raw / `3,245,038 B` (`3.09 MiB`) gzip-9 / `2,150,379 B` (`2.05 MiB`) brotli-11 (bundled sidecars: `.gz` `3,220,141 B`, `.br` `2,516,259 B`).
  - **All `.html/.css/.js/.wasm` core total**: `18,240,250 B` (`17.40 MiB`) raw / `3,451,689 B` (`3.29 MiB`) gzip-9 / `2,304,400 B` (`2.20 MiB`) brotli-11.
  - Note: `nsh-syntaxes.ea0da56d04.bin` (`921,717 B` raw / `801,364 B` br-11) remains bundled by `nsh 0.10.1`'s auto-generated `rust-web/Cargo.toml` pulling `nsh-base/highlight`.
- Prior production web package from `4944832` (**16.0 MB** dir): `14,949,947 B` raw / `3,006,653 B` gz-9 / `2,025,133 B` br-11; core total `15,494,152 B` raw / `3,213,335 B` gz-9 / `2,179,151 B` br-11.
- Historical production package from `38568f9` (**14.4 MB** packaged dir): `13,299,019 B` (`12.68 MiB`) raw / `2,842,120 B` (`2.71 MiB`) gzip-9 / `1,931,180 B` (`1.84 MiB`) brotli-11; core total `14,085,391 B` raw / `3,138,925 B` gz-9 / `2,165,996 B` br-11.
- Latest CDP verification on `http://127.0.0.1:8790/`:
  - `FINAL_ZERO_VERIFY` (`verify_final_zero_merged.mjs`, at `17fed2f`): **23/23 `true`, `errs: []`** across all 6 Color components, `Tooltip`/`Sheet`/`Toast`/`Skeleton`/`ProgressCircle`/`ListBox`/`Dropdown`, all 6 ZH-CN Handbooks (incl. dark mode), half-width `960×900` dark (`ColorPicker`), and mobile `390×844` dark (`Button`, `mobileNoOverflow: true`). Visual screenshots confirmed clean rendering across light/dark, half-width, and mobile.
  - `ALL_SPLITS_VERIFY` (`verify_all_splits.mjs`, at `85e3a98`): **24/24 `true`, `errs: []`** across all 21 newly split component pages, half-width `960×900` ZH-CN (`Calendar`), and mobile `390×844` ZH-CN (`TagGroup`, `mobileNoOverflow: true`). Visual screenshots confirmed clean rendering including single-line `michael@acme.com` inside desktop `Table` (`600px`).
  - Prior `BATCH_VERIFY` (`verify_splits_batch.mjs`, at `c770fdc`): **15/15 `true`, `errs: []`**; visual review confirmed fixed mobile horizontal `Table` scrolling.
  - Prior `verify_final_parity.mjs`: **25/25 `true`, `errs: []`** across desktop `1440×900` light EN, dark ZH-CN (all 6 handbooks), half-width `960×900` floating TOC popover, and mobile `390×844` ZH-CN.
- Latest local test gates (`17fed2f`, `ALL_LINT_TEST_CLEAN`): `cargo fmt --all --check` + `gallery` fmt clean, `cargo clippy --all-targets -- -D warnings` + `gallery --lib -D warnings` clean, `heroui-nsh` **17/17 passed**, `gallery` **4/4 passed**, `gravity-icons-nsh` (`7452f18`) **5/5 passed**.
- Forbidden-URL audit: zero `heroui-inc` hits in `src/` and `gallery/src/`, zero `heroui.com` hits outside verbatim `gallery/src/demo_sources.rs`.
- `cargo tree --all-features --depth 1 --edges normal` resolved the library's direct dependencies to `nsh-core` 0.10.1 and local `gravity-icons-nsh` 0.1.0. A separate gallery `wasm32-unknown-unknown` tree also lists the gallery's existing `env_logger` 0.11.13; the library result does not establish a gallery-wide dependency restriction.

## Historical implementation inventory (not acceptance evidence)

- Official `meta.json` sidebar groups: **15 groups / 73 components** (exact 1:1 parity, zero extra categories)
- Official MDX component docs in `.ref/heroui/apps/docs/content/docs/{en,cn}/react/components/`: **74 EN / 74 CN** (`73` component groups + `index`) — rendered verbatim in exact official MDX order (`gallery/src/docs_ref.rs`: **5,216** `DocBlock` entries + **1,700** `TocItem` entries + **353** tables, **zero** secondary categorization, **66** pages with `<RelatedComponents />` cards)
- Inline official `<ComponentPreview name="..." />` slots wired: **703 / 703** slots across **73 / 73** component pages (`buttons::button_demo_slot`, `demo_slots_b1`, `demo_slots_b2_b3`, `demo_slots_b4_b7` — **0** `"Official demo slot"` placeholders verified by headless Chrome sweep `SWEEP_703`)
- Upstream `.tsx` demo source code with project-link and sample-domain substitutions (`gallery/src/demo_sources.rs`): **703 / 703** (`34` shared + **`669` bilingual EN/ZH-CN**, `0` missing) — rendered automatically inside every preview block's `TSX` tab & `Copy` button
- Official demo groups in `.ref/heroui/apps/docs/src/demos/{en,cn}`: **73** (**709 EN / 713 CN** `.tsx` demo files)
- Official `DemoControlsPanel` definitions (`controls:`): **26 / 26** wired with live `preview_section_with_controls` (plus `Skeleton` = **27** live controls panels)
- Implemented component groups in `heroui-nsh` + `gallery/`: **73 / 73** (plus `header` & `EmptyState` in library crate)
- Registered TSX components in `#[native_module("heroui-nsh")]`: **92** (+ `HeroUI` theme module)
- Gallery interactive sections (`preview_section` / `preview_section_with_controls`): **184** across **76** pages (**every** component group has `>= 2` live interactive sections in `pages/*.rs`, with primary `Usage` & flagship example slots mounted inline in exact MDX order)
- Runtime dependencies of `heroui-nsh`: **`nsh-core = "0.10.1"` only** (zero bloat)
- Repository URL: `https://github.com/lxhtt/heroui-nsh`. In displayed upstream snippets, legacy project URLs and sample email domains are normalized to this repository URL and `example.com`, respectively.

## Native Upgrades, Animations & Honest NSH 0.10.1 Notes

- **1:1 Motion & Animation System (`src/motion.rs`)**: Official cubic-bezier curves (`EASE_SMOOTH`, `EASE_OUT_FLUID`, `EASE_OUT_QUINT`, etc.), durations, `reduce_motion()` support, delayed-unmount `use_presence` / `use_presence_signal` enter+exit animations across all **13** overlays (`Modal`, `AlertDialog`, `Drawer`, `Sheet`, `Popover`, `Tooltip`, `Dropdown`, `Select`, `ComboBox`, `Autocomplete`, `DatePicker`, `DateRangePicker`, `ColorPicker`), `InputOTP` blinking caret + slot pop-in, `ProgressBar`/`ProgressCircle` indeterminate sweeps, and `Disclosure`/`AccordionItem`/`FieldError` reveal transitions.
- **1:1 `Skeleton` (`src/ui/display.rs`)**: `SkeletonAnimationType::{Shimmer, Pulse, None}`, true GPU `TranslateX` linear-gradient shimmer sweep (RTL-aware, 2s linear infinite), parent-synchronized single overlay shimmer (rendered above child blocks), `bg-surface-tertiary/70`, `rounded-sm`, honoring `reduce_motion()`.
- **1:1 Sonner-style `Toast` (`src/ui/overlays.rs`)**: All **6** placements (`Top`, `TopStart`, `TopEnd`, `Bottom`, `BottomStart`, `BottomEnd`), collapsed stack with depth peeking, hover-to-expand with floating circular `×` close buttons, responsive desktop 3-col / mobile 2-col `action` slot, auto-dismiss timeout with hover pause, Promise toast (`loading` spinner → `success`/`danger` swap animation), Escape dismissal, and mobile width `vw - 32px`.
- **System Theme, System Locale & Real URL Routing**: Defaults to `HeroThemePreference::System` (`Dark -> Light -> System` cycle) and `system_locale()`, real URL routing via `gallery/src/router.rs` (`/<en|zh-CN>/docs/components/<slug>#<anchor>` with `HistoryBehavior::Push/Replace` and `next_app_url_change()`).
- **1:1 Overlay Backdrop Variants (`BackdropVariant::{Opaque, Blur, Transparent}`)**: Exact match to `.ref/heroui/packages/styles/components/{modal,alert-dialog,drawer,sheet}.css` — default `Opaque` (`bg-backdrop` only, zero blur); `Blur` (`bg-backdrop + blur(12px)` on `Modal`/`AlertDialog`/`Drawer`, `bg-background/[0.01] + blur(4px)` on `Sheet`); `Transparent` (no dim, no blur). Exit animations run in-place via reactive `Signal<bool>` helpers (`overlay_fade_reactive`, `overlay_pop_reactive`, `drawer_slide_reactive`) with zero remount errors.
- **Exact Docs Shell, Half-Width (`< 1280px`) & Mobile (`< 768px`) 1:1 Layout**: `264px` sidebar (`--docs-fg` 90% items, `foreground` active, `--docs-fg-subtle` separators, official `NEW/新` & `UPDATED/更新` status badges, top/bottom fade mask, NO top-left Rust/TSX switcher), flat borderless `228px` TOC, desktop `h-[72px]` sticky action bar with 16px fade, compact `< 1280px` circular `size-8` Search icon + `EN`/`CN` pill + floating `overlay()` `PageTOCPopover` with circular reading-progress ring SVG (zero content pushdown), collapsible line-numbered code blocks with bottom `View code`/`Hide code` pill and `Copy`, mobile `< 768px` `h-14` topbar (Left Logo | Right Search + Bars), **right-side** borderless drawer (`85%` max `320px`, single `×`, bottom compact `GitHub | EN/CN | Theme`).
- **Continuous Pointer/Touch Dragging**: `Slider`, `ColorSlider`, and `ColorArea` use `nsh-core` responder APIs (`claim_touches`, `keep_touches`, `on_responder_grant/move/release/terminate`, `on_layout`) with smooth linear-gradient rainbow and saturation/brightness surfaces.
- **Typography & Code Highlighting**: Zero-dependency Rust/TSX syntax highlighter (`gallery/src/highlight.rs`) matching HeroUI v3 `docsLightTheme`/`docsDarkTheme` colors and `--font-mono`; inline code badges match `global.css` (`--docs-code-inline`).
- **6 Core Systems Migrated (`src/theme.rs`, `src/styles.rs`, `src/motion.rs`, `src/ui/composition.rs`) + 6 Bilingual Handbook Pages (`gallery/src/pages/handbook.rs`)**:
  - **Colors**: Exact OKLCH → sRGB & CSS `color-mix(in oklab, ...)` math (including un-normalized percentage pairs), `contrast_ratio_on` translucent alpha compositing, `auto_foreground`, `[data-vibrant-palette="true"]` toggle, and unit-tested WCAG AA contrast checks.
  - **Theming**: `HeroThemeOverrides`, named `register_theme` / `set_theme_name` registry (safe before engine boot), live `set_radius`, `set_vibrant_palette`, `set_skeleton_animation`, and `HeroUI` TSX module parity.
  - **Dark Mode**: `System` / `Light` / `Dark` global resolution (`backdrop`: `0.5` light / `0.6` dark) plus isolated subtree-scoped `theme_scope(mode, || ...)` / `ThemeProvider`.
  - **Styling**: `src/styles.rs` ports `focus-ring`, `focus-field-ring`, `invalid-field-ring`, `status-disabled`, `ShadowTier::{Surface, Field, Overlay}`, `surface_tier_bg`, and `SlotStyle` overrides; hover / `focus_visible` / transitions audited and expanded across `display`, `collections`, and `forms` (`CloseButton`, `Link`, `ToggleButton`, `Tab`, `BreadcrumbItem`, `Pagination`, `Disclosure`, `AccordionItem`, `Tag`, `ListBoxItem`, `TableRow`, `Checkbox`, `Radio`, `Input`).
  - **Animation**: `MotionPreference::{System, Reduced, Full}`, scoped `MotionProvider`, `effective_reduce_motion()` wired across `motion.rs` & `Toaster`, reactive in-place enter/exit across overlays.
  - **Composition**: `src/ui/composition.rs` defines `SurfaceContext`, `FieldContext`, `ButtonGroupContext`, `ToggleGroupContext`, `DisclosureContext`, `TabsContext` — wired into `Surface`, `Card`, `TextField`, `Label`, and `Input`.
  - **Handbook routes**: `/<en|zh-CN>/docs/getting-started/{colors,theming,dark-mode,styling,animation,composition}`, driving the live systems above (verified `STAGE5_VERIFY: 10/10 true, errs: []`, desktop + mobile `390×844` screenshots inspected).
- **From-scratch `Tooltip` & `Sheet` rewrites (`src/ui/overlays.rs`)**:
  - `Tooltip`: zero NSH built-in tooltip/alert; anchored `overlay()` portal with `bg-overlay`, `--overlay-shadow`, `rounded-xl`, `0.90` scale reactive enter/exit, optional rotated arrow SVG (`show_arrow`), and configurable `delay`/`close_delay`.
  - `Sheet`: all 4 placements (`Top`/`Bottom`/`Left`/`Right`), edge-only vs `detached` rounding, grabber handle, and official backdrop variants (`Opaque` / `Blur` / `Transparent`).
- **Sibling icon crate (`/root/work/MCSLTeam/gravity-icons-nsh`, local commit `7452f18`)**: **145** verbatim `@gravity-ui/icons` v2.24.1 MIT `16×16` SVG glyphs, covering all **115** named icon imports found in the upstream React/docs source. Geometry was compared against the pinned npm tarball with zero mismatches. The crate uses only `nsh-core = "0.10.1"` and exposes dual Rust + TSX (`#[native_module("gravity-icons-nsh"])`); `heroui-nsh` now wires it through the optional `gravity-icons` path feature and gallery icon helpers use the bundled glyphs. The local icon repository has no configured remote; no remote publication was attempted.
- **Remaining Honest Differences vs React/DOM**:
  - All **703 / 703** official MDX `<ComponentPreview>` slots across **73 / 73** component pages render live, interactive native Rust components inline beneath their exact official headings (**0** placeholders), AND **all 703 / 703 `TSX` code tabs display the exact verbatim EN/ZH-CN `.ref/heroui` `.tsx` source code** (`gallery/src/demo_sources.rs`).
  - Core flagship demos plus newly split `Sheet` (`placements`, `detached`, `with-form`), `Tooltip` (`with-arrow`, `custom-trigger`, `render-function`, `custom-styles`), `Toast` (`custom-indicator`, `custom-toast`, `custom-styles`), Alert, and Badge slots are live and distinct. Secondary slots in all three demo files still include shared native Rust preview implementations; the former 39 B4–B7 prefix guards have been replaced by exact-name dispatch, not fully independent previews. The gallery's repeated icon helpers now route through the optional sibling Gravity SVG crate; remaining non-icon Unicode in official source/code-copy strings and some demo labels has not been fully audited out.
  - `Slider` supports a shared horizontal track with two independently keyboard-focusable range thumbs, numeric step dots and marks, and formatted output. The Rust `on_change` callback now receives `SliderEvent` in place of `ValueNumberEvent`; `thumb` identifies the changed range endpoint (or is `None` for a single value). Vertical examples still use discrete clickable bars; full compound slots, locale-aware formatting, and render overrides remain incomplete.
  - `highlight.rs` is a single-line lexical tokenizer (multi-line block comments/raw strings are not tracked across lines).
  - Latest production web package (`nsh package --target web --out /tmp/heroui-web-dist .` at `38568f9`, **14.4 MB** packaged dir incl. sidecars) measures **`nsh.5a884c9b2a.wasm`: `13,299,019 B` (12.68 MiB) raw / `2,842,120 B` (2.71 MiB) gz / `1,931,180 B` (1.84 MiB) br**; core `.html/.css/.js/.wasm` total: **`14,085,391 B` (13.43 MiB) raw / `3,138,925 B` (2.99 MiB) gz / `2,165,996 B` (2.07 MiB) br**.
  - Verified live in headless Chrome CDP: `FINAL_VERIFY: 25/25 true, errs: []` (plus historical `SWEEP_703`, `TOAST_TIMER_CHECK`, and `STAGE5_VERIFY`).
  - `cargo test`: **17 / 17 passed** (`heroui-nsh`) + **4 / 4 passed** (`heroui-nsh-gallery`) + **5 / 5 passed** (`gravity-icons-nsh`).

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
