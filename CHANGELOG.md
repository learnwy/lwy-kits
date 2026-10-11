# Changelog

## v0.6.0 — 2026-10-11

DocC catalogs and build check; backdrop role

- fix(apple): make docs uses only this run's symbol graphs, from the test build (aa7acfe)
- feat(LwyDesign): the backdrop role from the design tokens (cfe65c4)
- docs(apple): DocC catalogs for every library with a build check (58d277b)

## v0.5.0 — 2026-10-11

LwyLog, code roles, and the font-size scale

- test(LwyCore): drop the LwyLog test that only restated the initializer (5179d9f)
- feat(LwyDesign): LwyTokens.FontSize from the design tokens (ac407f6)
- feat(LwyDesign): TokenRole.codeBg and codeFg from the design tokens (8f31125)
- feat(LwyCore): LwyLog, a per-subsystem logger under a privacy rule (4d655dd)

## v0.4.0 — 2026-10-11

radius.lg, status views, bundled reader

- feat(LwyUI): BundledReaderView for bundled HTML readers (e9b64a7)
- feat(LwyUI): ConnectFirstView and RequestFailedBanner status views (bc2d97e)
- feat(LwyDesign): LwyTokens.Radius.lg, used by the workspace content card (f3a5b1d)

## v0.3.0 — 2026-10-11

Catalog icons in AppIcon and the AA-compliant light colors

- build(design): regenerate Tokens.swift with the AA-compliant light colors (6760b5c)
- build(design): regenerate AppIcon with the catalog icons' SF Symbols (f285015)
