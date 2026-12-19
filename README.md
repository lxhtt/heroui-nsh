# heroui-nsh

Dual **Rust + TSX** 1:1 port of **HeroUI v3** (`@heroui/styles` 3.2.9) for **Native Shell (NSH `0.10.1`)**.

- Same pure-Rust implementation powers both **Rust** apps (`use heroui_nsh as hero;`) and **TSX** apps (`import { Button, Card, Chip, Calendar, Toaster, HeroUI } from "heroui-nsh";` via `#[native_module("heroui-nsh")]`).
- Design tokens translated directly from official `packages/styles/themes/default/variables.css`.
- Component metrics & states mapped from official `packages/styles/components/*.css`.
- **73 / 73** official demo groups from `apps/docs/src/demos/en/` plus `header` (`@heroui/styles/components/header.css`), with **92** TSX component registrations (see [`STATUS.md`](./STATUS.md)).
- Includes a 3-column HeroUI v3 documentation Gallery (`gallery/`) with HeroUI logo, `v3.2.9` badge, search modal, light/dark appearance pill, categorized sidebar, Preview/Code (`Rust` / `TSX`) tabs, and right-hand TOC.

## Usage

### Rust

```rust
use heroui_nsh as hero;
use hero::{ButtonVariant, ChipColor, ChipVariant};

let view = hero::card()
    .child(hero::card_header().child(hero::card_title("HeroUI Card")))
    .child(hero::chip("Ready").color(ChipColor::Success).variant(ChipVariant::Soft))
    .child(hero::button("Continue").variant(ButtonVariant::Primary));
```

### TSX

```tsx
import { mount } from "nsh";
import { Button, Card, CardHeader, CardTitle, Chip, HeroUI } from "heroui-nsh";

mount(() => (
  <Card>
    <CardHeader><CardTitle text="HeroUI Card" /></CardHeader>
    <Chip label="Ready" color="success" variant="soft" />
    <Button label="Toggle Theme" onPress={() => HeroUI.toggleMode()} />
  </Card>
));
```

## Verification

```sh
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo check --manifest-path gallery/Cargo.toml --lib
cargo clippy --manifest-path gallery/Cargo.toml --lib -- -D warnings
# On machines with GTK 4.14+ dev headers:
cargo run --manifest-path gallery/Cargo.toml --features desktop
```

## Local Reference

The official HeroUI `v3` branch is shallow-cloned into `.ref/heroui` (gitignored) for 1:1 inspection.

## License

Apache-2.0 (see [`LICENSE`](./LICENSE) and [`NOTICE`](./NOTICE)).
