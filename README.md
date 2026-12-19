# lwy-kits

Unified OSS foundation monorepo (Layers L0–L1) for the Learnwy ecosystem (`lwy`, `self`, `work`, `novel`, `game`).

Mounted as a single submodule at `~/.learnwy/libs`.

## Layered Layout (strictly acyclic downward DAG)

- **L0 `standards/`** — cross-language lint/format configs, Biome/Grit plugins, SwiftLint/SwiftFormat rules, and zero-dependency source-scan gates (`standards/crates/lwy-source-scan`).
- **L1a `design/`** — design tokens, icon vocabulary, country table, i18n validator/codegen (`lwy-i18n`), wire error body (`lwy-wire`), and contract codegen (`lwy-codegen`).
- **L1b `rust/`** — product-agnostic Rust primitives (`lwy-fs`, `lwy-proc`, `lwy-diag`, `lwy-output`, `lwy-server`, `lwy-http`, `lwy-time`).
- **L1b `web/`** — product-agnostic TypeScript/React kits (`@learnwy/presentation`, `@learnwy/host`, `@learnwy/ui`, `@learnwy/topology`, `@learnwy/tooling`).
- **L1b `apple/`** — product-agnostic SwiftPM kit (`apple/LwyKit`: `LwyCore`, `LwyI18n`, `LwyDesign`, `LwyUI`, `LwyDaemon`, `LwyWorkspace`).
