# heroui-nsh

Dual **Rust + TSX** 1:1 port of **HeroUI v3** (`@heroui/styles` 3.2.9) for **Native Shell (NSH `0.10.1`)**.

- Same pure-Rust implementation powers both **Rust** apps (`use heroui_nsh as hero;`) and **TSX** apps (`import { Button, Card, Chip, Surface, Separator, HeroUI } from "heroui-nsh";` via `#[native_module("heroui-nsh")]`).
- Design tokens converted directly from official `packages/styles/themes/default/variables.css`.
- Component metrics & states mapped 1:1 from official `packages/styles/components/*.css`.
- Gallery tracks all **73** official demo groups from `apps/docs/src/demos/en/` (see [`STATUS.md`](./STATUS.md)).

## Usage

### Rust

```rust
use heroui_nsh as hero;
use hero::{ButtonVariant, ChipColor, ChipVariant};

let view = hero::card()
    .child(hero::card_header().child(hero::card_title("Server")))
    .child(hero::chip("Running").color(ChipColor::Success).variant(ChipVariant::Soft))
    .child(hero::button("Start").variant(ButtonVariant::Primary));
```

### TSX

```tsx
import { mount } from "nsh";
import { Button, Card, CardHeader, CardTitle, Chip, HeroUI } from "heroui-nsh";

mount(() => (
  <Card>
    <CardHeader><CardTitle text="Server" /></CardHeader>
    <Chip label="Running" color="success" variant="soft" />
    <Button label="Toggle Theme" onPress={() => HeroUI.toggleMode()} />
  </Card>
));
```

## Verification

```sh
cargo check
cargo check --manifest-path gallery/Cargo.toml --lib
# On machines with GTK 4.14+ dev headers:
cargo run --manifest-path gallery/Cargo.toml --features desktop
```

## Local Reference

The official HeroUI `v3` branch is shallow-cloned into `.ref/heroui` (gitignored) for 1:1 inspection.

## License

Apache-2.0 (see [`LICENSE`](./LICENSE) and [`NOTICE`](./NOTICE)).
