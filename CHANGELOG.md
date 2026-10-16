# Changelog

### v0.7.0 notes

i18n, contract, and wire generators; sun and moon SF Symbols

- feat(i18n): `lwy-i18n`, the generator for every repository's string catalogs: catalog
  validation, generated TypeScript modules, `.xcstrings`, and typed Swift keys, plus the
  `check`, audit, and unused-key gates each repository's `make check` runs (6ada2ce)
- feat(i18n): Apple shared catalogs, kit contracts, and per-target `InfoPlist` catalogs; deleted
  files are skipped (ea5231a)
- feat: `lwy-codegen` and `lwy-wire`, the kits' wire contracts (error body, extension registry,
  host bridge, nav groups) generated from Rust into TypeScript and Swift, with fixtures and
  freshness tests (3a2d96c)
- feat(codegen): internally tagged unions (`oneOf` with a shared `const` tag) render as tagged
  TypeScript interfaces and their union, and as a Swift enum over per-variant structs
- feat(wire): host `clipboard.write` and `download` (`HostContent`) (03d3289)
- feat(wire): `offline_cache`, the offline extension cache layout (root, bundles, staging
  prefix, registry file, `OfflineCachePaths`), with `offline-cache-swift` and
  `offline-cache-fixtures` outputs
- feat(icons): `sun` and `moon` gain SF Symbols (`sun.max.fill`, `moon`) (03d3289)
- refactor(tokens): `tokens.rs` split into parsing, validation, and errors; the generator writes
  through one writer instead of print macros (3e70246, 99b239f)
- chore: adopt the shared Clippy configuration (`clippy.toml`, the subprocess lint) and the
  400-line gate; license under GPL-3.0-only (6a6368a, 96d04c2, e0b2172)

## v0.6.0 — 2026-10-11

popover and dialog elevations and a backdrop role

- feat(tokens): popover and dialog elevations and a backdrop role (ed25c45)

## v0.5.0 — 2026-10-11

code-block roles and a compact font-size scale

- docs(tokens): the Swift renderer also emits the font-size scale (4d2031c)
- docs(tokens): rewrap the contrast test header (3f8fe80)
- feat(tokens): a compact font-size scale (cfe4101)
- feat(tokens): code-bg and code-fg roles for code blocks (b45abbd)

## v0.4.0 — 2026-10-11

radius.lg token

- feat(tokens): add the radius.lg (16) primitive (e46c755)

## v0.3.0 — 2026-10-11

Documented crate, WCAG AA contrast test and color fix, complete catalog icons

- feat(icons): learn gains a Lucide glyph, Library (c21e842)
- fix(tokens): light status colors and cobalt's accent meet WCAG AA (b831d2f)
- feat(icons): SF Symbols for the catalog icons the Apple apps already draw (ef79798)
- test(tokens): WCAG AA contrast for text pairs in both modes and every palette (8acefc6)
- docs(lwy-design-tokens): every public item documented, enforced by deny(missing_docs) (beb26f8)
