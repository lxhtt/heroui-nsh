# heroui-nsh

> **Acceptance status:** implementation is in progress; the complete 1:1 port is not yet accepted. Counts and historical measurements below are not proof of independent demo parity. See [`STATUS.md`](./STATUS.md) for verified evidence and known gaps.

Dual **Rust + TSX** 1:1 port of **HeroUI v3** (`@heroui/styles` 3.2.9) for **Native Shell (NSH `0.10.1`)**.

- **6 Core Systems + 6 Bilingual Handbook Pages**: complete OKLCH/OKLab `colors` + WCAG composited contrast (`src/theme.rs`), named `theming` registry & `HeroThemeOverrides`, `dark-mode` (`System`/`Light`/`Dark` + isolated `theme_scope` / `ThemeProvider`), `styling` utilities & `SlotStyle` (`src/styles.rs`), `animation` & `MotionProvider` (`src/motion.rs`), and `composition` contexts (`SurfaceContext`, `FieldContext` in `src/ui/composition.rs`), plus all 6 EN/ZH-CN Handbook pages at `/<en|zh-CN>/docs/getting-started/{colors,theming,dark-mode,styling,animation,composition}`.
- **From-scratch `Tooltip` & `Sheet`**: `Tooltip` uses anchored `overlay()` portals (`bg-overlay`, `--overlay-shadow`, optional rotated arrow SVG, `0.90` scale enter/exit, configurable delays — zero built-in tooltip/alert); `Sheet` supports all 4 placements, `detached` mode, grabber handle, and official backdrop variants.
- **Sibling icon crate (`gravity-icons-nsh`)**: standalone zero-bloat crate at `/root/work/MCSLTeam/gravity-icons-nsh` (`https://github.com/lxhtt/gravity-icons-nsh`, `nsh-core = "0.10.1"` only, **145** verbatim `@gravity-ui/icons` v2.24.1 MIT SVGs, covering all **115** named icon imports found in the upstream React/docs source, with dual Rust + TSX APIs). `heroui-nsh` exposes it behind the optional `gravity-icons` path feature; gallery icon helpers now render these bundled 16×16 glyphs.
- **Zero extra runtime dependencies**: default `heroui-nsh` depends only on `nsh-core = "0.10.1"`; the optional `gravity-icons` feature adds only the sibling `gravity-icons-nsh` path crate.
- **Single implementation, two APIs**: every component is written once in pure Rust and exported to both **Rust** (`use heroui_nsh as hero;`) and **TSX** (`#[native_module("heroui-nsh")]`).
- **Official design tokens & states**: mapped directly from `@heroui/styles` 3.2.9 (`variables.css` and `components/*.css`), including light/dark themes, live accent overrides, press/hover/focus-visible states, native `overlay()` portals, `backdrop_blur`, `shadow_*`, `animate_spin` / `animate_pulse`, and `mask_linear`.
- **Native continuous dragging**: `Slider`, `ColorSlider`, and `ColorArea` use `nsh-core`'s responder protocol (`claim_touches`, `keep_touches`, `on_responder_grant`/`move`/`release`/`terminate`, `on_layout`) with smooth linear-gradient rainbow and saturation/brightness surfaces. The HeroUI `Slider` now also has keyboard-focusable shared-track range thumbs, stepped dots, localized mark labels, and formatted output. Its Rust change event is now `SliderEvent` (instead of `ValueNumberEvent`); vertical orientation and full compound/render overrides remain incomplete.
- **Independent-demo caveat**: the `703 / 703` slot/source counts below are wiring inventory only; they do not mean every Rust preview is an independent 1:1 behavior match. See `STATUS.md`.
- **73 / 73 component groups** (plus `header` and `EmptyState`), **92** TSX component registrations, **26 / 26** official `DemoControlsPanel` playgrounds (plus `Skeleton` = **27**), **703 / 703** inline official MDX `<ComponentPreview>` slots (**0** placeholders), **703 / 703** verbatim official EN/ZH-CN `.tsx` demo sources in every `TSX` code tab (`gallery/src/demo_sources.rs`), and auto-generated **EN/ZH-CN MDX reference** (`gallery/src/docs_ref.rs`: **5,216** `DocBlock` entries, **1,700** `TocItem` entries, **353** API/CSS tables in exact official MDX order, zero secondary categorization — see [`STATUS.md`](./STATUS.md)).
- **1:1 Motion & Feedback (`src/motion.rs`)**: delayed-unmount `use_presence` enter/exit animations across all **13** overlays, true GPU linear-gradient `Skeleton` shimmer sweep (RTL-aware, parent-synchronized), Sonner-style 6-placement `Toast` stack (hover-to-expand, floating `×`, timeout pause, Promise `loading → success/danger` swap), `InputOTP` caret blink + slot pop-in, `ProgressBar`/`ProgressCircle` indeterminate sweeps, and `reduce_motion()` compliance.
- **Interactive Documentation Gallery (`gallery/`)**: mirrors HeroUI v3 `apps/docs` notebook 3-column layout with:
  - Collapsible EN / ZH-CN sidebar (`264px`, `--docs-fg` items, top/bottom fade mask, no top-left Rust/TSX switcher), `VersionSelector`, and bilingual fuzzy search modal (`⌘K`)
  - Real URL routing (`/<en|zh-CN>/docs/components/<slug>#<anchor>` with `HistoryBehavior::Push/Replace` and browser back/forward support)
  - `AppearancePill` (`System` / `Light` / `Dark` cycle + live accent swatches) & system-default language switcher (`EN` / `简体中文`)
  - `Preview | Code` + `Rust | TSX` + line numbers + collapsible `View code / Hide code` pill + clipboard `Copy` button
  - Zero-dependency monospace syntax highlighter matching HeroUI's official `docsLightTheme` / `docsDarkTheme` palette (`--font-mono`, exact Shiki token colors, horizontal scroll)
  - Flat borderless right-hand `On this page` TOC (`228px`) with smooth scroll-to-section and `← Previous` / `Next →` footer navigation
  - Mobile `< 768px` parity: `h-14` topbar (left Logo | right Search + Bars), right-side borderless drawer (`85%` max `320px`, single `×`, bottom compact actions), compact `h-10` TOC bar (`< 1280px`), zero horizontal overflow
  - Hover `Tooltip` (`Top` / `Bottom` / `Left` / `Right`) and anchored `Popover` / `Modal` / `AlertDialog` / `Drawer` / `Sheet` native portals

## Project Structure

```text
heroui-nsh/
├── src/
│   ├── lib.rs              # Rust builder API & #[native_module("heroui-nsh")] exports
│   ├── theme.rs            # HeroUI v3 light/dark tokens, accent overrides, reactive theme signal
│   └── ui/                 # 73+ component implementations (buttons, forms, overlays, collections, date/time, colors)
├── gallery/
│   ├── nsh.json            # Pure-Rust NSH app config (root: GalleryApp)
│   └── src/
│       ├── catalog.rs      # 15 groups, 76 pages, descriptions, TOC metadata
│       ├── highlight.rs    # Zero-dependency Rust/TSX syntax highlighter
│       ├── i18n.rs         # EN / ZH-CN translations (sidebar, descriptions, TOC, headings)
│       ├── components/     # --docs-* tokens, doc_header, preview_section, SVG icons
│       ├── shell/          # 3-column notebook docs shell, search modal, popovers, Prev/Next footer
│       └── pages/          # Interactive demos organized by category
├── STATUS.md               # Component parity matrix
└── README.md
```

## Usage

### Rust

```rust
use heroui_nsh as hero;
use hero::{ButtonVariant, ChipColor, ChipVariant, TooltipPlacement};

let view = hero::card()
    .child(hero::card_header().child(hero::card_title("HeroUI Card")))
    .child(hero::chip("Ready").color(ChipColor::Success).variant(ChipVariant::Soft))
    .child(
        hero::tooltip("Save changes")
            .placement(TooltipPlacement::Top)
            .child(hero::button("Continue").variant(ButtonVariant::Primary)),
    );
```

### TSX

```tsx
import { mount } from "nsh";
import { Button, Card, CardHeader, CardTitle, Chip, HeroUI, Tooltip } from "heroui-nsh";

mount(() => (
  <Card>
    <CardHeader><CardTitle text="HeroUI Card" /></CardHeader>
    <Chip label="Ready" color="success" variant="soft" />
    <Tooltip content="Switch light/dark theme" placement="top">
      <Button label="Toggle Theme" onPress={() => HeroUI.toggleMode()} />
    </Tooltip>
  </Card>
));
```

## Running the Gallery

### Web (Development with Hot Reload)

```sh
cd gallery
CARGO_PROFILE_WEB_DEV_STRIP=true nsh dev --target web --host 0.0.0.0 --port 8790 --auto-reload .
```

### Web (Slim Production Package)

Use NSH's official `nsh package --target web` pipeline to produce a pre-compressed, tree-shaken static bundle with lazy-loaded sidecars (`.br` and `.gz` included):

```sh
cd gallery
nsh package --target web --out dist .
```

### Desktop (Linux GTK 4.14+ / macOS / Windows)

```sh
cargo run --manifest-path gallery/Cargo.toml --features desktop
```

## Web WASM Size Benchmarks

Historical Web WASM measurements from an earlier worktree (not representative of current changes or final acceptance):

| Build Mode | Main WASM Raw | `gzip` | `brotli` | Notes |
| :--- | :---: | :---: | :---: | :--- |
| Default `nsh dev` (unstripped) | 270 MB | — | — | Includes debug/name sections |
| `nsh dev` + `strip` | 23.4 MB | 5.50 MB | — | Fast incremental dev builds |
| Bare `[profile.web]` | 14.19 MB | 4.84 MB | 3.30 MB | Manual cargo web profile |
| **`nsh package --target web`** | **9.45 MiB** (`9,905,265 B`) | **2.25 MiB** (`2,358,625 B`) | **1.79 MiB** (`1,875,144 B`) | `linkable` + `rust-app-parts` + 703/703 inline MDX slots + lazy sidecars |

Initial page transfer with `nsh package --target web` is **1.87 MiB brotli (`1,962,081 B`) / 2.34 MiB gzip (`2,453,091 B`)** (`nsh.673629068b.wasm` + `nsh.9092e24391.js` + `index.html` + `nsh-page.13ca3bf84b.css` + `nsh-prefetch.ff4f135702.js` + `nsh-start.c2514b10c2.js`). Heavy assets (`nsh-woff.6acec85483.wasm`: 104 KB br, `nsh-syntaxes.ea0da56d04.bin`: 813 KB br, `nsh-emoji.7cbf0b728f.bin`: 33 KB br) are split out and loaded on demand. When deploying under deep SPA routes (e.g. `/zh-CN/docs/components/button`), configure your static host/CDN with `<base href="/">` or root-relative asset rewriting.

## Verification

```sh
cargo fmt --all --check
cargo fmt --manifest-path gallery/Cargo.toml --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo check --manifest-path gallery/Cargo.toml --lib
cargo clippy --manifest-path gallery/Cargo.toml --lib -- -D warnings
```

## Roadmap

- Complete 1:1 multi-demo parity across all 73 component pages (reference: HeroUI v3 `apps/docs/src/demos/en/` — 709 demo files; several flagship groups are expanded, but wiring counts do not prove independent behavioral parity).
- Complete the Slider and Switch compound-slot/render surfaces and add true vertical Slider interaction.
- Add interactive `DemoControlsPanel` prop playground inside `preview_section`.
- Full EN / ZH-CN localization for demo internal labels and component prose/API tables.

## Local Reference

For 1:1 inspection, shallow-clone the official HeroUI `v3` branch into `.ref/heroui` (gitignored).

## License

Apache-2.0 (see [`LICENSE`](./LICENSE) and [`NOTICE`](./NOTICE)).
