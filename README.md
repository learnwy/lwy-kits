# lwy-design

Design tokens, the semantic icon vocabulary, and their generators for the lwy clients. Every
client renders the same roles, spacing, radii, colors, and icon identities from the resources
here; each client keeps its own glyphs (Lucide in the browser, SF Symbols on Apple) mapped from
the same semantic name. This repository depends on nothing but `lwy-standards` (formatting and
lint settings).

It is consumed by path: the composition root mounts it at `libs/design`, next to the products
(`lwy/`, `self/`, `work/...`) and `libs/standards`.

| Path | Contents |
| --- | --- |
| `design/tokens.json` | Primitive colors, radius (`sm` 6, `md` 8, `lg` 16), spacing, and compact font-size (`1`–`4` = 10–13) scales; palette accents per mode; semantic roles per mode, including `backdrop`, the panel `shadow`, and the `popover` and `dialog` elevations (`--shadow-popover`, `--shadow-dialog`) |
| `design/icons.json` | The icon vocabulary: kebab-case `id`, optional `lucide` component and `sfSymbol` name, and the `fallback` id |
| `crates/lwy-design-tokens` | Parses, validates, resolves, and renders both resources (embedded at compile time) |
| `crates/lwy-design-tokens/src/bin/lwy-design-gen.rs` | `lwy-design-gen <output> <path>`: writes one output to a consumer path |

## Outputs

| Output | Renders | Consumer expectation |
| --- | --- | --- |
| `css` | Standalone CSS custom properties (`:root`, `[data-palette]`, explicit and system dark), plus `--palette-swatch-<palette>` (each palette's light accent, for a palette picker) | Loaded by any page; no Tailwind directives |
| `swift` | `TokenRole` and `LwyTokens` (colors per palette and scheme, radius, spacing) | The module defines `AppPalette` with one case per palette |
| `icons-rust` | A serde `Icon` enum of every id, `ALL`, and `as_str` | The crate depends on `serde` with `derive` |
| `icons-ts` | `Icons`, `IconName`, and `resolveIcon` for the ids with a Lucide glyph | — |
| `icons-lucide` | `LUCIDE_ICONS`, id → Lucide component | `lucide-react`, and a sibling `types.ts` exporting `IconMap = Record<IconName, LucideIcon>` |
| `icons-swift` | `AppIcon` (case names are camelCase ids, also the raw values) with `systemImage` and `image` | SwiftUI |

```sh
cargo run --bin lwy-design-gen -- css ../web/packages/presentation/src/tokens.css
cargo run --bin lwy-design-gen -- --list
```

A consumer that depends on the crate by path (`lwy-design-tokens = { path = ".../libs/design/crates/lwy-design-tokens" }`)
can call `Output::render` directly, which is how a product keeps its own generator verb and a
committed-equals-fresh test for each generated file. Generated files are excluded from the
consumer's formatters and linters; the test owns their bytes.

## Change a resource

Edit the JSON, run `make check` here, then regenerate every consumer and run its tests. Today
that is three steps after the consumers bump their `libs/design` pointer: `pnpm run generate` in
`libs/web` (`tokens.css`, the console icon tables), `make generate` in `libs/apple`
(`Tokens.swift`, `AppIcon`), and `lwy handbook icons --apply` in lwy (the Rust `Icon` enum).
Each consumer's committed-equals-fresh test fails until its step is done. Never
rename an id or change a glyph casually: a rename is a breaking change for every client that
stores or exchanges the id. Adding an id is compatible: a client without a glyph for it shows
the fallback.

## Gates

```sh
make check   # rustfmt check, Clippy with warnings denied, crate tests (incl. standards parity)
```

Requirements: a Rust toolchain and `libs/standards` checked out next to this repository.

## Versions

Annotated tags `v<major>.<minor>.<patch>`. Consumers record the tag in their submodule pointer.
