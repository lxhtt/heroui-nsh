# heroui-nsh

Dual **Rust + TSX** 1:1 port of **HeroUI v3** (`@heroui/styles` 3.2.9) for **Native Shell (NSH `0.10.1`)**.

- **Zero extra runtime dependencies**: `heroui-nsh` depends only on `nsh-core`.
- **Single implementation, two APIs**: every component is written once in pure Rust and exported to both **Rust** (`use heroui_nsh as hero;`) and **TSX** (`#[native_module("heroui-nsh")]`).
- **Official design tokens & states**: mapped directly from `@heroui/styles` 3.2.9 (`variables.css` and `components/*.css`), including light/dark themes, live accent overrides, press/hover/focus-visible states, native `overlay()` portals, `backdrop_blur`, `shadow_*`, `animate_spin` / `animate_pulse`, and `mask_linear`.
- **Native continuous dragging**: `Slider`, `ColorSlider`, and `ColorArea` use `nsh-core`'s responder protocol (`claim_touches`, `keep_touches`, `on_responder_grant`/`move`/`release`/`terminate`, `on_layout`) with smooth linear-gradient rainbow and saturation/brightness surfaces.
- **73 / 73 component groups** (plus `header` and `EmptyState`), **92** TSX component registrations, and **168** interactive gallery sections with **100%** TOC-to-section parity and **94/94** localized EN/ZH-CN section headings (see [`STATUS.md`](./STATUS.md)).
- **Interactive Documentation Gallery (`gallery/`)**: mirrors HeroUI v3 `apps/docs` notebook 3-column layout with:
  - Collapsible EN / ZH-CN sidebar, `VersionSelector`, `Rust | TSX` switcher, and bilingual fuzzy search modal (`⌘K`)
  - `AppearancePill` (light/dark toggle + live accent swatches) & language switcher (`EN` / `简体中文`)
  - `Preview | Code` + `Rust | TSX` + clipboard `Copy` button
  - Zero-dependency monospace syntax highlighter matching HeroUI's official `docsLightTheme` / `docsDarkTheme` palette (`--font-mono`, exact Shiki token colors, horizontal scroll)
  - Right-hand `On this page` TOC with real smooth scroll-to-section and `← Previous` / `Next →` footer navigation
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

Measured on `gallery/` (all 73/73 component groups + full docs shell + syntax highlighter):

| Build Mode | Main WASM Raw | `gzip` | `brotli` | Notes |
| :--- | :---: | :---: | :---: | :--- |
| Default `nsh dev` (unstripped) | 270 MB | — | — | Includes debug/name sections |
| `nsh dev` + `strip` | 23.4 MB | 5.50 MB | — | Fast incremental dev builds |
| Bare `[profile.web]` | 14.19 MB | 4.84 MB | 3.30 MB | Manual cargo web profile |
| **`nsh package --target web`** | **6.93 MiB** (`7,269,260 B`) | **1.87 MiB** (`1,959,140 B`) | **1.48 MiB** (`1,550,196 B`) | `linkable` + `rust-app-parts` + lazy sidecars |

Initial page transfer with `nsh package --target web` is **1.56 MiB brotli (`1,635,910 B`) / 1.96 MiB gzip (`2,052,383 B`)** (`nsh.2b4744e07a.wasm` + `nsh.9092e24391.js` + `index.html` + `nsh-page.13ca3bf84b.css` + `nsh-start.c2514b10c2.js`). Heavy assets (`nsh-woff.e0d9108b7a.wasm`: 104 KB br, `nsh-syntaxes.ea0da56d04.bin`: 813 KB br, `nsh-emoji.7cbf0b728f.bin`: 33 KB br) are split out and loaded on demand.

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

- Complete 1:1 multi-demo parity across all 73 component pages (reference: HeroUI v3 `apps/docs/src/demos/en/` — 709 demo files; `Button`, `Modal`, `Popover`, `Tooltip`, and `Slider` are already expanded).
- Add interactive `DemoControlsPanel` prop playground inside `preview_section`.
- Full EN / ZH-CN localization for demo internal labels and component prose/API tables.

## Local Reference

For 1:1 inspection, shallow-clone the official HeroUI `v3` branch into `.ref/heroui` (gitignored).

## License

Apache-2.0 (see [`LICENSE`](./LICENSE) and [`NOTICE`](./NOTICE)).
