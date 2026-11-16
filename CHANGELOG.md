# Changelog

## Unreleased

- feat(checks): `folder-layout/check.sh` (+ test) enforces at most eight maintained source
  files directly in a folder, with the file-length scope semantics; resource-shaped trees are
  whitelisted per repository through the `lwy-folder-layout-ignore` git attribute
  (`path/**` subtree, `path/*` direct files); runs from `make check` via
  `folder-layout-check`
- feat(biome): `no-test-import.grit` rejects production imports that name a `tests/` path
  segment (static, export, and dynamic forms), with rejected and allowed fixtures and an
  adopter; product roots enable it through production-glob overrides
- feat(rust): adopt snake_case Rust module file names with plain `mod` declarations and the
  2018 `foo.rs` + `foo/` layout (`clippy::mod_module_files` denied); add
  `rust/file-names-check.sh` (+ test) as the naming ratchet and
  `rust/rename-module-files.sh` (+ test), a dry-run-first, idempotent, collision-safe migration
  tool; both run from `make rust-check`
- feat(biome): `no-raw-controls.grit` also rejects a raw `<fieldset>`/`<legend>` (the kit's
  `FieldGroup`, or `PresetChips` for a row of preset buttons); with a rejected fixture
- feat(make): `make/loop-check.sh` rejects a Makefile recipe `for` loop without `set -e` or
  `|| exit 1` (Make 3.81 ignores `.SHELLFLAGS`, so a failed iteration otherwise passes); with a
  rejected fixture and a control; every lwy repository runs it from `make check`
- feat(biome): `biome/required-plugins.txt` and `biome/plugins-check.mjs`: every product web root
  enables the shared plugins, and every listed plugin path resolves; with rejected fixtures
  (missing plugin, inert path, no root) and a control; an owner exemption
  (`exempt <plugin> <package.json name> <reason>`, lwy-web for `no-raw-controls`) with a control
  and rejected reasonless and unrequired exemptions
- docs(biome): the `no-raw-font-size` messages (TSX and CSS) name the named type steps
  (`text-fs-heading`, `-title`, `-display-sm`, `-display`) beside `text-fs-1` … `text-fs-4`
- feat(rust): `rust/allow-invalid-check.sh` proves each `allow-invalid = true` entry of
  `clippy.toml` resolves and fires, against `fixtures/rejected/rust-allow-invalid`
- fix(checks): `file-length/check.sh`, `lockfile/check.sh`, and `versions/check.sh` fail when they
  examined zero files, packages, or pins

- feat(biome): opt-in design plugins `no-raw-colour.grit` and `no-raw-colour-css.grit` (palette
  classes, `dark:`, raw hex/rgb/hsl; QR files left out by the adopter), `no-raw-font-size.grit`
  and `no-raw-font-size-css.grit` (`text-[Npx]`, literal `fontSize`, CSS `font-size: Npx`), and
  `no-raw-relative-time.grit` (`new Intl.RelativeTimeFormat` outside @lwy/ui); with a rejected
  fixture per form and token controls; each adopter keeps its shrinking baseline in its own
  `biome.jsonc`
- feat(biome): `no-foreign-bundle-import.grit` keeps a web bundle (`web/<id>/`) movable between
  repositories: its sources import only `@lwy/*`, `react`, `react-dom` (and subpaths), and
  modules inside the bundle, with each relative climb checked against the importing file's place
  under `src/`; adopted through `overrides` on `*/src/**`; with an accepted bundle fixture and one
  rejected fixture per escape- feat(biome): `no-pinned-collection-size.grit` rejects a test assertion that pins the size of a
  collection (`.length`, `.size`, or an awaited Playwright `.count()` against an integer literal
  of 10 or more, either argument order, through `assert.equal`/`strictEqual`/`deepEqual`/
  `deepStrictEqual`, and `toHaveLength`/`toHaveCount`); adopted on test paths through
  `overrides`; with rejected fixtures and an accepted one for the `biome-ignore` escape
- feat(swift): the SwiftLint rule `no_pinned_collection_size` rejects
  `XCTAssertEqual(x.count, NN)` (either order) and `#expect(x.count == NN)` in test files; with
  rejected fixtures and an accepted one for the `disable:next` escape

## v0.4.0 — 2026-10-16

Lints for the foundations: one output writer, host reads, i18n, kit controls, clock, storage, browser launch, subprocesses, process exit, HTTP clients; one version catalog

- docs(changelog): notes for v0.4.0 (222a9d3)
- feat(biome): host, storage, and browser-launch plugins; one version catalog (0f0b143)
- docs: match the code after the foundations work (1fb56b9)
- feat(rust): ban ad-hoc reqwest clients, ambient time, and raw NDJSON sinks (79a4260)
- feat(biome): no-raw-controls — app code uses the kit's controls and dialogs (b60b862)
- feat(rust): ban std::process::exit in the shared Clippy config (0345fc7)
- feat(rust): Clippy rejects raw subprocesses outside lwy-proc (df7871c)
- feat(i18n): Biome and SwiftLint rules against hand-written translations (8402ba2)
- feat(biome): reject relative imports with a TypeScript extension (c9a2abe)
- feat!: gates for host reads, facades, and file length (25ab886)
- feat!: one output writer per language, enforced by lint (8dfdc2f)
- chore: license under GPL-3.0-only (ba32688)
- build!: pnpm workspaces; the lockfile check reads pnpm-lock.yaml (50b0984)
- build: pin the public npm registry in .npmrc (771ea5a)
- docs(git): the trailer names the agent, its model, and the address (89b35c1)
- docs(git): the gate checks type and trailer; the rest is guidance (b6149d6)

### v0.4.0 notes

- feat(rust): `clippy.toml` disallows building reqwest clients directly
  (`reqwest::{Client, blocking::Client}::{new, builder}`, `ClientBuilder::new`,
  `reqwest::{get, blocking::get}`, all `allow-invalid`); outbound clients come from lwy-http
- feat(biome): `no-ambient-clock.grit` (moved from the lwy console's `host-clock.grit`) rejects
  `Date.now()` and `new Date()`; `no-raw-local-storage.grit` rejects raw `localStorage` and
  `sessionStorage` outside the UI kit's storage owner; both with rejected fixtures
- feat(biome): `no-raw-browser-launch.grit` rejects `chromium`/`firefox`/`webkit` `.launch()` and
  `.launchPersistentContext()` outside `@lwy/tooling/playwright`; with a rejected fixture
- feat(versions): `versions/catalog.yaml`, the one version catalog of every lwy pnpm workspace,
  and `versions/check.sh`, which fails when a workspace catalog or `package.json` pins a version
  the shared catalog does not; fixture-tested and run in `make check`

Recorded from the commits since v0.3.2:

- feat(rust): the shared Clippy configuration bans ambient time and raw NDJSON sinks (79a4260),
  `std::process::exit` (0345fc7), and raw subprocesses outside lwy-proc (df7871c)
- feat(biome): `no-raw-controls.grit`, app code uses the kit's controls and dialogs (b60b862)
- feat(i18n): Biome (`no-cjk-literal`, `no-handwritten-i18n`) and SwiftLint rules against
  hand-written translations (8402ba2)
- feat(biome): `no-ts-import-extension.grit` rejects relative imports with a TypeScript
  extension (c9a2abe)
- feat!: gates for host reads (Clippy `disallowed-methods` for the environment, working
  directory, and clock), facades, and file length (25ab886)
- feat!: one output writer per language, enforced by lint (Clippy print macros, Biome
  `noConsole`, SwiftLint `no_print_or_nslog`) (8dfdc2f)
- build!: pnpm workspaces; the lockfile check reads `pnpm-lock.yaml` (50b0984); `.npmrc` pins
  the public registry (771ea5a)
- docs(git): the trailer names the agent, its model, and the address; the gate checks type and
  trailer (89b35c1, b6149d6)
- chore: license under GPL-3.0-only (ba32688)

## v0.3.2 — 2026-10-11

lockfiles on the public registry, with a lockfile check

- build(standards): lockfiles on the public registry, with a check (6a09a52)

## v0.3.1 — 2026-10-11

the gate workflow fetches npm tarballs from the public registry

- fix(ci): fetch npm tarballs from the public registry on the runner (0c39afd)

## v0.3.0 — 2026-10-11

gate workflow template; commit-message check documented

- ci(standards): a gate workflow template, adopted by lwy-standards (9f84c32)
- docs(git): describe the inline commit-message check (8cc3a5a)

## v0.2.0 — 2026-10-11

One release script for every lwy library

- fix(release): the trailer is its own paragraph so git parses it (06aea07)
- feat(release): one release script for every lwy library (c805b26)
