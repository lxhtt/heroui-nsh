#!/usr/bin/env python3
"""Build an honest inventory audit for official MDX ComponentPreview demos.

This is deliberately an inventory/evidence-gap tool, not a parity verifier: a
route or source file never upgrades a row to matched. New rows are partial when
both official source files and a local MDX slot exist, and blocked when either
official bilingual source or local MDX slot is absent. The ledger must be enriched
with independent browser/source evidence before any row can become matched.
"""
from pathlib import Path
import re
from collections import Counter

ROOT = Path(__file__).resolve().parents[1]
DOCS = ROOT / ".ref/heroui/apps/docs"
EN_DEMOS = DOCS / "src/demos/en"
CN_DEMOS = DOCS / "src/demos/cn"
GALLERY = ROOT / "gallery/src"
LEDGER = ROOT / "DEMO_PARITY.md"
OUT = ROOT / "DEMO_INVENTORY_AUDIT.md"

# Existing hand-written rows are authoritative and should not be replaced.
existing = {}
for line in LEDGER.read_text().splitlines():
    if line.startswith("|") and not line.startswith("| ---"):
        cells = [c.strip() for c in line.strip("|").split("|")]
        if cells and cells[0] not in {"Demo ID", "Component"}:
            existing[cells[0]] = line

preview_name = re.compile(r"""<ComponentPreview\b[^>]*?\sname\s*=\s*(['"])([^'"]+)\1""")
legacy_name = re.compile(r'<ComponentPreview\s+name="([^"]+)"')
docs_root = DOCS / "content/docs"
refs = {}
locales = {locale: set() for locale in ("en", "cn")}
for locale, ids in locales.items():
    for mdx in sorted((docs_root / locale / "react/components").rglob("*.mdx")):
        for match in preview_name.finditer(mdx.read_text()):
            demo = match[2]
            ids.add(demo)
            refs.setdefault(demo, []).append(str(mdx.relative_to(ROOT)))

all_docs = [mdx.read_text() for mdx in docs_root.rglob("*.mdx")]
all_refs = {m[2] for body in all_docs for m in preview_name.finditer(body)}
legacy_refs = {m[1] for body in all_docs for m in legacy_name.finditer(body)}

component_dirs = sorted((p.name for p in EN_DEMOS.iterdir() if p.is_dir()), key=len, reverse=True)

def resolve(demo, base):
    candidates = [demo]
    if demo.startswith("release-"):
        candidates.append(demo[len("release-"):])
    # Official release/legacy preview IDs occasionally use a presentation
    # suffix or a historical component spelling while the TSX directory keeps
    # the canonical demo filename.
    aliases = {
        "text-area": "textarea",
        "text-field": "textfield",
        "kbd-inline-usage": "kbd-inline",
        "kbd-instructional-text": "kbd-instructional",
        "kbd-navigation-keys": "kbd-navigation",
        "kbd-special-keys": "kbd-special",
        "release-button-outline-variant": "button-release-outline-variant",
        "release-chip-vibrant-palette": "chip-release-vibrant-palette",
        "release-date-range-picker-input-container": "date-range-picker-release-input-container",
        "release-list-box-scrollbar-modes": "list-box-release-scrollbar-modes",
        "text-area-custom-styles": "textarea-custom-styles",
        "text-field-custom-styles": "textfield-custom-styles",
    }
    candidates.extend(aliases.get(demo, "").split() if aliases.get(demo) else [])
    for candidate in candidates:
        for component in component_dirs:
            prefix = component + "-"
            if candidate.startswith(prefix):
                name = candidate[len(prefix):]
                path = base / component / f"{name}.tsx"
                if path.exists():
                    return component, name, path
    # A few demos use a component ID that is not a simple prefix; report it.
    return None, None, None

slots = Counter(re.findall(r'DocBlock::Preview\s*\{\s*demo:\s*"([^"]+)"', (GALLERY / "docs_ref.rs").read_text()))
snippets = set(re.findall(r'^        "([^"]+)" => Some\(', (GALLERY / "demo_sources.rs").read_text(), re.M))
rows = []
for demo in sorted(refs):
    component, name, en = resolve(demo, EN_DEMOS)
    cn = CN_DEMOS / component / f"{name}.tsx" if component else None
    has_cn = bool(cn and cn.exists())
    has_slot = demo in slots
    if demo in existing:
        rows.append(existing[demo])
        continue
    status = "partial" if en and has_cn and has_slot else "blocked"
    source = (
        f"`.ref/heroui/apps/docs/src/demos/{{en,cn}}/{component}/{name}.tsx`"
        if en and has_cn else
        f"EN={en.relative_to(ROOT) if en else 'missing'}; CN={cn.relative_to(ROOT) if cn else 'missing'}"
    )
    evidence = (
        "Official bilingual TSX sources and a local MDX slot were found by this audit (not proof of dispatch); "
        "no independent content/layout/state/style/browser evidence has been recorded yet."
        if status == "partial" else
        "Independent verification is blocked because the official bilingual source or local MDX slot is missing."
    )
    gap = (
        "Compare official TSX content, composition, defaults, variants, interaction, validation/loading/disabled behavior, bilingual meaning, Rust/TSX snippets, and computed/accessibility behavior; do not upgrade from inventory alone."
        if status == "partial" else
        "Resolve the missing source/slot, then perform the full independent comparison and browser/API checks."
    )
    rows.append(f"| {demo} | {source} | {status} | {evidence} | {gap} |")

header = """# Official MDX demo inventory audit\n\nThis generated section covers every unique `<ComponentPreview>` ID in official English/Chinese React component MDX. It is an evidence-gap ledger, not a parity claim. Existing hand-written records in `DEMO_PARITY.md` are retained verbatim. Generated `partial` rows only prove that bilingual source files and a local MDX slot exist, not that the slot dispatches to a dedicated demo; generated `blocked` rows identify absent source/slot evidence. Every generated row still requires independent TSX/content/layout/state/style/accessibility verification before it can be considered complete.\n\nSource inventory: `.ref/heroui/apps/docs/content/docs/{en,cn}/react/components/**/*.mdx`; official demos: `.ref/heroui/apps/docs/src/demos/{en,cn}/`; local inventory: `gallery/src/{docs_ref,demo_sources}.rs`.\n\n| Demo ID | Official TSX source | Status | Evidence | Required independent work |\n| --- | --- | --- | --- | --- |\n"""
def listing(ids):
    return ", ".join(f"`{demo}`" for demo in sorted(ids)) or "none"

reconciliation = [
    f"- Component preview IDs: {len(refs)} unique; "
    f"EN {len(locales['en'])}, CN {len(locales['cn'])}, "
    f"{sum(map(len, refs.values()))} total MDX references.",
    f"- Earlier scanner: {len(legacy_refs)} across all docs. "
    f"IDs missed by requiring name to be the first attribute: {listing(all_refs - legacy_refs)}.",
    f"- Outside component pages ({len(all_refs - refs.keys())}), not counted toward the component objective:",
]
for demo in sorted(all_refs - refs.keys()):
    component, name, _ = resolve(demo, EN_DEMOS)
    source = f".ref/heroui/apps/docs/src/demos/{{en,cn}}/{component}/{name}.tsx"
    pages = [
        str(mdx.relative_to(ROOT)) for mdx in sorted(docs_root.rglob("*.mdx"))
        if any(m[2] == demo for m in preview_name.finditer(mdx.read_text()))
    ]
    state = "blocked: absent from generated local MDX slots" if demo not in slots else "partial: slot exists"
    reconciliation.append(f"  - `{demo}` — {state}; TSX `{source}`; MDX {listing(pages)}.")
reconciliation.extend([
    f"- EN-only component IDs: {listing(locales['en'] - locales['cn'])}; "
    f"CN-only: {listing(locales['cn'] - locales['en'])}.",
    f"- Local slots missing: {listing(refs.keys() - slots.keys())}; "
    f"extra: {listing(slots.keys() - refs.keys())}; "
    f"duplicate: {listing(d for d, count in slots.items() if count > 1)}.",
    f"- Local snippets missing: {listing(refs.keys() - snippets)}; "
    f"extra: {listing(snippets - refs.keys())}.",
])
OUT.write_text(header + "\n".join(rows) + "\n\n## Count reconciliation\n\n" + "\n".join(reconciliation) + "\n")
print(f"unique={len(refs)} existing={sum(d in existing for d in refs)} generated={sum(d not in existing for d in refs)} output={OUT}")
print("unresolved:", [d for d in sorted(refs) if resolve(d, EN_DEMOS)[0] is None])
print("missing cn:", [d for d in sorted(refs) if (lambda x: x[0] and not (CN_DEMOS / x[0] / f'{x[1]}.tsx').exists())(resolve(d, EN_DEMOS))][:30])
print("\n".join(reconciliation))
