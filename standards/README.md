# lwy-standards

Formatters, linters, editor and commit conventions shared by every lwy repository. A repository
that adopts these files formats and lints exactly like every other one; it may tighten a rule
or record an explicit, shrinking baseline, never loosen a rule. This repository has no
dependencies on any other lwy repository.

It is consumed by path: the composition root mounts it at `libs/standards`, next to the
products (`lwy/code`, `self/code`, `work/code`). Paths below are written from a product checked
out two levels below the composition root, so `libs/` is `../../libs`.

## Glossary

`(implied)` marks a concept the rules enforce but this README never names by that word.

- **Adopter** — a repository or configuration that enables a standard by copying a file,
  extending a config, or listing a plugin. The kit and runtime owners (`@learnwy/ui`,
  `@learnwy/presentation`) are not adopters of their own rules.
- **Ambient clock** — code that reads the current time directly (`SystemTime::now`,
  `time::…::now`, `Date.now()`, an argument-less `new Date()`); library code takes a clock
  parameter or `lwy_time::Clock` instead.
- **Carrier** `(implied)` — the `foo.rs` module root paired with a `foo/` directory in the
  2018 layout; it is the folder's module entry and counts toward its parent's file cap.
- **Composition root** — the top-level assembler repository that mounts this library at
  `libs/standards` next to the products; the paths here assume a product two levels below it.
- **Facade** `(implied)` — a module root's public re-export surface (a `foo.rs`/`lib.rs` root
  or an `index.ts`) that hands out a folder's modules; re-exports are allowed only of the same
  folder or a package.
- **Grit plugin** — a Biome rule implemented as a `.grit` file (for example
  `biome/no-ambient-clock.grit`), enabled at a root or inside an `overrides` entry.
- **Pinned collection size** — a test assertion that fixes a collection's literal count
  (`icons.length === 55`, `toHaveLength(n)`); the rules reject literals of 10 or more unless
  the count itself is the behavior.
- **Ratchet** `(implied)` — a control that forbids new regressions and only tightens: a
  consumer may tighten a shared rule or record a shrinking baseline, never loosen one.
- **Shrinking baseline** — a temporary legacy allowlist (migrated `!path` entries or a
  SwiftLint baseline) whose entries disappear as violations are fixed and are never added to;
  each adopter keeps its own.

| Directory | Contents |
| --- | --- |
| `editorconfig/` | `.editorconfig` restating the formatter settings for editors |
| `rust/` | `rustfmt.toml`; `workspace-lints.toml`, the Clippy `[workspace.lints]` preset |
| `biome/` | `biome.json`: Biome formatter and linter for TypeScript, JavaScript, JSON, and CSS; `no-ts-import-extension.grit`, the plugin every adopter lists; the i18n plugins `no-cjk-literal.grit` and `no-handwritten-i18n.grit`; `no-raw-controls.grit`, the opt-in UI-kit plugin; the opt-in host plugins `no-ambient-clock.grit` and `no-raw-local-storage.grit`; `no-raw-browser-launch.grit` for browser tests; `no-pinned-collection-size.grit` for test files; `no-parent-import.grit`, which every web root lists (no `..` in a specifier, re-exports of the same folder or a package only), and `no-app-alias.grit` for the kit; `no-foreign-bundle-import.grit` for movable web bundles; the opt-in design plugins `no-raw-colour.grit`/`no-raw-colour-css.grit`, `no-raw-font-size.grit`/`no-raw-font-size-css.grit`, and `no-raw-relative-time.grit`; `baselines/`, adoption baselines recorded for a consumer; `required-plugins.txt`, the plugins every product web root enables, and `plugins-check.mjs`, its parity check |
| `tsconfig/` | `tsconfig.json`: the base compiler options for browser TypeScript |
| `swift/` | `.swiftformat` (layout) and `.swiftlint.yml` (what formatting cannot express, plus the opt-in i18n rules) |
| `git/` | `commit-convention.md`: types, scopes, trailer, branch names |
| `agents/` | `AGENTS.fragment.md`: the gate, no-app-launch, and derived-data rules for an agent guide |
| `ci/` | `gate.yml`: the GitHub Actions workflow that runs a repository's `make check` |
| `lockfile/` | `check.sh`: every pnpm lockfile package comes from the public registry |
| `versions/` | `catalog.yaml`, the one version catalog of every lwy pnpm workspace; `check.sh`: a workspace's catalog (or a `package.json`) pins only those versions |
| `file-length/` | `check.sh`: maintained source files have at most 400 lines |
| `folder-layout/` | `check.sh`/`test.sh`: a folder holds at most 8 maintained source files directly (`.rs .ts .tsx .mjs .js .css .swift`); only direct children count, generated files (marker or `linguist-generated`) and `lwy-folder-layout-ignore`-attributed resource trees are exempt; the same rule is mirrored by lwy's native `lwy-codecheck` `FolderLayoutChecker` |
| `make/` | `loop-check.sh`: every `for` loop in a Makefile recipe stops on its first failing iteration |
| `fixtures/` | Inputs for the self-check; `fixtures/rejected/` must fail |

## Adopt each tool

**Editor.** Copy `editorconfig/.editorconfig` to the repository root.

**Rust.** rustfmt has no `extends`, so copy `rust/rustfmt.toml` next to the workspace
`Cargo.toml` and keep the two equal with a comparison test. Copy the tables of
`rust/workspace-lints.toml`, from the first `[workspace.lints` line to the end, into the root
`Cargo.toml`; add `[lints]` / `workspace = true` to every member and keep the copy equal with
a substring test. Copy `rust/clippy.toml` next to the workspace `Cargo.toml` too (Clippy reads
the nearest file in the manifest directory or an ancestor), likewise kept equal by a comparison
test. The gate is
`cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --all -- --check`.
(`lwy/code/source/cli/tests/standards_parity.rs` is the reference for these tests.)

**Rust file and module layout.** Source files are snake_case (`foo_bar.rs`); declare modules
with plain `mod foo_bar;`, never a `#[path = "..."]` bridge. A directory module uses the 2018
layout `foo.rs` beside `foo/`, not `foo/mod.rs`; the shared Clippy preset denies
`clippy::mod_module_files`. Kebab-case crate directories and Cargo package names are
unaffected (they are Cargo identity, not module file names), and a bin target keeps its
kebab-case name through an explicit `[[bin]] name/path` table even when its source file is
snake_case. `rust/file-names-check.sh` enforces the file-name rule in every repository's
`make check`; `rust/rename-module-files.sh` is the one-shot, dry-run-by-default migration that
performed the family-wide alignment. It stays for the record and for other repositories, with
`rust/rename-module-files-test.sh` covering its plans. A genuinely unavoidable `#[path]`
(structural, such as a shared integration-test helper) is documented with its reason rather
than worked around silently.

**Host reads.** `rust/clippy.toml` disallows `std::env::{var, var_os, vars, vars_os,
current_dir, home_dir}` and `std::time::SystemTime::now`: library code takes the environment,
working directory, and time as parameters. A host (a binary's `main`, one explicit
host-environment module, a build script) reads them behind the narrowest
`#[expect(clippy::disallowed_methods, reason = "...")]`; a test that needs the real clock or
environment does the same. The same rule covers the Rust kit's wall clock and the `time`
crate's readers: `lwy_time::SystemClock::new`, `time::OffsetDateTime::{now_utc, now_local}`,
and `time::UtcDateTime::now` (library code takes a `lwy_time::Clock`). The SwiftLint configuration's `no_ambient_environment` rule rejects
`ProcessInfo.processInfo.environment`, `ProcessInfo().environment`, and `getenv(` outside the
app entry (`*App.swift`, `main.swift`, the launch `*Delegate.swift`), scripts, and tests.
Biome has no rule for one member of a global (`noRestrictedGlobals` bans every `Date` use,
including `new Date(value)`), so `biome/no-ambient-clock.grit` rejects `Date.now()` and an
argument-less `new Date()`; app code takes `useClock()` from `@learnwy/ui` or a `now` parameter,
and the kit's `systemClock` is the one reader, under `// biome-ignore lint/plugin`.

**Browser storage.** `biome/no-raw-local-storage.grit` rejects `localStorage` and
`sessionStorage`, bare or through `window`, `globalThis`, or `self`. Storage goes through
`@learnwy/ui` (`browserStorage()`, `useLocalStorageValue(key)`), whose key type only an app's one
`defineStorageKeys` registry module produces, so every stored key is listed in one place. The
kit's owner module is the one exception, under `// biome-ignore lint/plugin`. Adopt both host
plugins through `overrides` in the root `biome.jsonc` (or `plugins` in a nested app config),
like the UI-kit plugin below.

**Browser launch.** `biome/no-raw-browser-launch.grit` rejects `chromium`, `firefox`, or
`webkit` `.launch(…)` and `.launchPersistentContext(…)`: browser tests launch through
`@learnwy/tooling/playwright`, which owns headless mode, the channel, and teardown. Every web root
lists it in its top-level `plugins`; the helper is the one exception.

**Pinned collection sizes.** A test asserts the property every entry of a growing collection
holds and names the entries callers depend on; it does not pin how many entries the repository
has today (`icons.length === 55` fails on every legitimate addition and passes when a wrong entry
replaces a right one; the lwy `testing` skill, references/bad-cases.md).
`biome/no-pinned-collection-size.grit` rejects `assert.equal`,
`strictEqual`, `deepEqual`, or `deepStrictEqual` between a `.length`, a `.size`, or an awaited
Playwright `.count()` and an integer literal of 10 or more, in either argument order, and
`expect(…).toHaveLength(n)` / `toHaveCount(n)`. The threshold keeps counts a test builds by hand
(three lines in, three rows out) out of the rule; repository catalogs are almost never that small.
A count that is the behavior (24 hours in a day, a limit of 20) says so under
`// biome-ignore lint/plugin: count is the behavior: <reason>`. Every web root adopts it through
`overrides` on its test paths (`**/tests/**`, `**/test/**`, `**/*.test.*`, `**/*.browser.mjs`).
The SwiftLint rule `no_pinned_collection_size` rejects the same shape in Swift tests
(`XCTAssertEqual(x.count, 249)`, `#expect(x.count == 249)`); its escape is a reason comment and
`// swiftlint:disable:next no_pinned_collection_size`.

**No climbing imports.** `biome/no-parent-import.grit` rejects `..` anywhere in an import or
export specifier, static or dynamic, in sources, tests, and scripts alike: a module outside the
importer's folder is named from its package's root. An app (the lwy web app, a page bundle) uses
`@/<path>` for its `src/` (tsconfig `"paths": {"@/*": ["${configDir}/src/*"]}` in the
workspace's shared tsconfig base; `@learnwy/tooling`'s Vite preset and `ts-resolve` hook resolve it
per importing package); a source-shipped kit package and a test or script outside `src/` use the
package's own `package.json` `imports` (`#ui/<folder>` → `./src/<folder>/index.ts`). Only a module
in the same folder stays relative (`./name`). The plugin also rejects a re-export
(`export … from`) of anything but the same folder or a package: a folder that re-exports its
parent's or a sibling's content hands out what it does not own, so the consumer imports it from
the owner. Every web root lists it in its top-level `plugins`. `biome/no-app-alias.grit` keeps `@/`
out of a kit package (its `src/` compiles inside each consumer, whose `paths` and bundler would
map `@/` to the consumer's own `src/`); the kit adopts it for `packages/*/src/**`.

**Movable bundles.** A web bundle (`web/<id>/` with its own `package.json`, the shape the lab
and lwy share) moves between repositories as a folder, so `biome/no-foreign-bundle-import.grit`
holds its sources to imports that resolve the same in both: `@learnwy/*`, `react`, `react-dom`, their
subpaths, its own sources through `@/`, and `./` modules of the same folder. A climb, a `..` after
a name, and any other bare specifier (`node:*`, a package the kit does not wrap) are rejected. A
web root adopts it through `overrides` on `*/src/**`, excluding its Node unit tests
(`!*/src/**/*.test.ts`).

**Bounded subprocesses.** `rust/clippy.toml` also disallows running a subprocess directly:
`std::process::Command::{output, status, spawn}`, `std::os::unix::process::CommandExt::exec`,
and their `tokio::process::Command` forms. Building a `Command` stays allowed; running it goes
through `lwy-proc` from the Rust kit (`run_bounded` / `run_limited`: a named timeout, the
process group killed on expiry, a per-stream output cap whose truncation is reported, and
`replace_process` for exec). An interactive host path (a foreground harness or build step the
person watches, a detached service the host then owns) carries the narrowest
`#[expect(clippy::disallowed_methods, reason = "...")]`. `make check` proves the rule with the
`fixtures/rejected/rust-spawn` fixture.

**Exit status at the edge.** `rust/clippy.toml` disallows `std::process::exit`: a binary
returns its status from `main` as an `ExitCode`, so destructors run and buffered output is
flushed. A diverging startup refusal that runs before anything is owned carries the narrowest
`#[expect(clippy::disallowed_methods, reason = "...")]`. Clippy cannot name the
`ExitCode::from(u8)` trait call, so a repository that names its statuses (lwy's
`lwy_base_api::Exit`) keeps numeric literals out with its own source check. `make check`
proves the rule with the `fixtures/rejected/rust-exit` fixture.

**Outbound HTTP and the event stream.** `rust/clippy.toml` disallows building a reqwest client
directly (`reqwest::{Client, blocking::Client}::{new, builder}`, `ClientBuilder::new`,
`reqwest::{get, blocking::get}`): outbound clients come from `lwy-http` in the Rust kit, with a
named policy and an egress hook. It also disallows `lwy_diag::NdjsonSink::new`, so one place in
a product (lwy's `lwy_events::EventStream`) owns the event stream's path. These entries are
`allow-invalid`, so a repository without those crates adopts the file unchanged. Clippy ignores
an `allow-invalid` path that resolves to nothing, so `rust/allow-invalid-check.sh` (run by
`make check`) lints `fixtures/rejected/rust-allow-invalid`, which calls each such path once, and
fails unless every one is reported; a new `allow-invalid` entry needs a call there.

**One output writer per language.** Programs never write to the terminal with the raw calls:
the preset denies Clippy's `print_stdout`, `print_stderr`, and `dbg_macro` (Rust code uses
`lwy-output` from the Rust kit; a build script's `cargo:` directives are allowed by a named
`#[allow(..., reason = ...)]`), the Biome configuration makes `suspicious/noConsole` an error
outside `scripts/` and tests, and the SwiftLint configuration's `no_print_or_nslog` rule rejects
`print`, `debugPrint`, and `NSLog` outside `Scripts/` and tests (Swift logs through `LwyLog`).
`make check` proves each with a rejected fixture.

**TypeScript and JavaScript.** Pin `@biomejs/biome` (2.5.14) as an exact devDependency and add a
`biome.jsonc` that only scopes inputs:

```jsonc
{
  "extends": ["../../libs/standards/biome/biome.json"],
  "plugins": ["../../libs/standards/biome/no-ts-import-extension.grit"],
  "files": { "includes": ["packages/**", "!**/dist", "!**/node_modules"] }
}
```

The plugin rejects a relative import or export specifier ending in `.ts`, `.tsx`, `.mts`, or
`.cts`. Biome resolves plugin paths against the root configuration, never the extended one, so
the base cannot carry it: each root `biome.jsonc` lists it next to its `extends`. Node tests load
extensionless TypeScript through the lwy-web hook: `node --import @learnwy/tooling/ts-resolve --test`.

**Generated i18n.** User-facing text lives in i18n catalogs (`<name>.strings.json` beside the
module they serve) and `lwy-i18n` from lwy-design generates the modules that carry it
(`<name>.strings.ts`, `Localizable.xcstrings`, Swift accessors); see lwy-design's README. Two
Biome plugins keep wording out of hand-written code:

- `no-cjk-literal.grit` rejects a string literal, template chunk, JSX text or attribute, or
  literal property name with CJK text. The ranges are written out (U+3400–4DBF, U+4E00–9FFF,
  U+F900–FAFF, U+20000–2FA1F, U+3000–303F, U+FF00–FFEF), never `\p{Han}`, and match the
  SwiftLint rules and the `lwy-i18n` audit.
- `no-handwritten-i18n.grit` rejects a hand-written dictionary (an object literal passed to
  `useI18n`, or declared `satisfies TranslationDictionary` or `: TranslationDictionary`),
  `translate('<locale>', ...)` with a literal locale, and branching on a Chinese locale
  (`=== 'zh-CN'`, `.startsWith('zh')`, `case 'zh-Hans':`).

A repository adopts them folder by folder as its wording moves into catalogs: list them through
`overrides` in the root `biome.jsonc` (Biome resolves plugin paths against the root file), and
exclude the generated modules from Biome, because `lwy-i18n check` owns their bytes. When every
folder is migrated, the plugins move up beside `no-ts-import-extension.grit`. The i18n runtime
(`@learnwy/presentation`) is not an adopter.

```jsonc
{
  "files": { "includes": ["packages/**", "!**/*.strings.ts"] },
  "overrides": [
    {
      // Migrated to catalogs (i18n work package N); widen as folders follow.
      "includes": ["apps/lwy/src/features/utilities/**"],
      "plugins": [
        "../../libs/standards/biome/no-cjk-literal.grit",
        "../../libs/standards/biome/no-handwritten-i18n.grit"
      ]
    }
  ]
}
```

**UI-kit controls.** App code builds its controls and dialogs from the lwy UI kit (`@learnwy/ui`
in lwy-web), so styling, accessible names, label/hint/error wiring, focus handling, and catalog
wording have one owner. `no-raw-controls.grit` rejects, in the folders that adopt it:

| Raw form | Kit replacement |
| --- | --- |
| `<button>` | `Button` (variant, size, icon, loading) |
| `<input>` (text-like) | `TextInput` or `NumberInput`, inside a `Field` |
| `<textarea>` | `TextArea`, inside a `Field` |
| `<select>` | `Select`, inside a `Field` |
| `<table>` | `Table` |
| `<fieldset>` / `<legend>` | `FieldGroup` (legend, appearance, layout, disabled), or `PresetChips` for a row of preset buttons |
| `window.confirm` / `window.prompt` (also `globalThis.`) | `useConfirm()` |
| `window.alert` (also `globalThis.`) | `useToast().show(...)` or `Notice` |

Only lowercase JSX names are DOM elements, so `<Button>` and `<form.input>` pass; an `<input>`
whose `type` is `checkbox`, `radio`, `file`, `hidden`, `range`, or `color` passes, because the
kit does not wrap those; a local function named `confirm` is not the global. The kit itself is
never an adopter. Adopt it folder by folder as each folder moves to the kit, through
`overrides` in the root `biome.jsonc`, and widen the list as folders follow; a deliberate
exception carries `// biome-ignore lint/plugin: <reason>`:

```jsonc
{
  "overrides": [
    {
      // Migrated to the UI kit primitives; widen as folders follow.
      "includes": ["apps/lwy/src/features/feature-registry/**"],
      "plugins": ["../../libs/standards/biome/no-raw-controls.grit"]
    }
  ]
}
```

**Design tokens and time.** Colour, type size, and relative time each have one owner (the
lwy-design tokens through `@learnwy/ui/styles.css`, and `@learnwy/ui`'s `formatRelative`,
`formatInstant`, and `RelativeTime`), so five opt-in plugins reject the hand-made forms in the
folders that adopt them. A Biome plugin has one language, so the colour and size rules come as a
script half and a style-sheet half; adopt both.

| Plugin | Rejects |
| --- | --- |
| `no-raw-colour.grit` (JS/TS/JSX strings) | a Tailwind palette class (`bg-red-500`, `text-slate-700/50`, `border-white`, any variant prefix), an arbitrary colour class (`bg-[#0af]`), the `dark:` variant, a raw hex colour, a numeric `rgb()`/`rgba()`/`hsl()`/`hsla()` |
| `no-raw-colour-css.grit` (CSS) | a hex colour value; a numeric `rgb()`/`rgba()`/`hsl()`/`hsla()` (`rgb(var(--x) / 50%)` and `color-mix()` over tokens pass) |
| `no-raw-font-size.grit` (JS/TS/JSX) | an arbitrary size class (`text-[13px]`, `text-[0.8rem]`); `fontSize` as a number or a length string in an object literal |
| `no-raw-font-size-css.grit` (CSS) | `font-size:` with a literal `px`, `rem`, or `em` length |
| `no-raw-relative-time.grit` (JS/TS) | `new Intl.RelativeTimeFormat(…)` |

The token sheet (lwy-design's generated `tokens.css`) and the kit that owns the formatter never
adopt them. A QR code's modules are data, not theme, so the colour override leaves `**/*qr*` out;
any other exception carries `// biome-ignore lint/plugin: <reason>`
(`/* … */` in CSS). An adopter enables them with `overrides` entries in its own root
`biome.jsonc`: one entry per rule per source tree, listing the plugin paths and, as `!path`
includes, the files that violated the rule on adoption. Each adopter keeps its own shrinking
baseline there and nowhere else; this library holds no copy (lwy's, in
`lwy/code/web/biome.jsonc`, is live). The shape of one entry:

```jsonc
{
  "overrides": [
    {
      // Type sizes from the scale; the `!` paths are the shrinking adoption baseline.
      "includes": ["apps/lwy/src/**", "!apps/lwy/src/styles.css"],
      "plugins": [
        "../../../libs/standards/biome/no-raw-font-size.grit",
        "../../../libs/standards/biome/no-raw-font-size-css.grit"
      ]
    }
  ]
}
```

Remove a path when its file is migrated and never add one; a path that stays on purpose says why
in the comment above it.

Add `"lint": "biome lint --error-on-warnings ."` and `"format:check": "biome format ."` to
`package.json` and run both from `make check`. Exclude generated files and test-fixture bytes.
Record existing violations as `overrides` entries that disable one rule for exactly the files
that violated it, each with a comment; never disable a rule repository-wide.

**tsconfig.** In each package: `"extends": "<relative path>/libs/standards/tsconfig/tsconfig.json"`,
then add only what the package needs (`include`, `types`, `lib`). Never enable
`allowImportingTsExtensions`: without it `tsc` rejects a `.ts` import specifier (TS5097).

**Swift.** Run `swiftformat --lint --base-config <libs/standards>/swift/.swiftformat <paths>`;
a local `.swiftformat` may add `--exclude` lines. Add a local `.swiftlint.yml` that starts with
`parent_config: <relative path>/libs/standards/swift/.swiftlint.yml`, run
`swiftlint lint --strict`, and record existing violations either as exact names in the rule's
`excluded` list or in a `swiftlint --write-baseline` file applied with `--baseline`, with a
comment in the local config. Tool versions: SwiftFormat 0.63, SwiftLint 0.65.

The base defines three i18n rules and disables them until a repository opts in:
`no_cjk_literal` (a string literal with CJK text, outside tests), `no_cjk_comment` (a comment
with CJK text), and `no_raw_l10n_key` (`L.key("…")`, `L.string("…")`, `String(localized: "…")`,
`NSLocalizedString("…")`, `LocalizedStringResource("…")`, or `LocalizedStringKey("…")` outside
the generated `*StringKeys.swift` accessors and tests). Opt in for the whole repository in its
`.swiftlint.yml`, or for one folder with a nested `.swiftlint.yml` there, which SwiftLint merges
for the files below it:

```yaml
opt_in_rules:
  - no_cjk_literal
  - no_cjk_comment
  - no_raw_l10n_key
```

**Commits.** Follow `git/commit-convention.md`.

**Agent guide.** Paste `agents/AGENTS.fragment.md` into the repository's `AGENTS.md`, adjusting
the paths to where `libs/standards` sits relative to it.

## Run the gate in CI

`ci/gate.yml` runs `make check` on pushes to `main` and on pull requests, on macOS with pinned
Rust, Node, SwiftFormat, and SwiftLint versions, using no secrets (`contents: read`). Copy it to
`.github/workflows/gate.yml`; this repository runs it as is, and `make ci-check` keeps its copy
equal to the template.

A repository whose gate needs sibling lwy repositories (the libraries, lwy, and self all do)
cannot adopt it yet: those repositories are private, and the workflow's token cannot read
another private repository. That requires a read-only token secret or public repositories;
the owner decides. The organization repository is not on GitHub.

## Use one pnpm workspace per repository

Every lwy repository's JavaScript root is a pnpm workspace: a `pnpm-workspace.yaml` listing its
projects, one `pnpm-lock.yaml`, `"packageManager": "pnpm@<version>"` in the root `package.json`,
and an `.npmrc` with `registry=https://registry.npmjs.org/`. Run pnpm through Node's corepack
(`corepack pnpm …`), which uses exactly the pinned version; there is no `package-lock.json`.
A library from a sibling repository is a `link:` dependency.

## Keep lockfiles on the public registry

`lockfile/check.sh <pnpm-lock.yaml>...` fails when any package does not come from
`https://registry.npmjs.org/`: a library lockfile must not record an organization-internal
registry, and a hosted CI runner cannot reach one. A registry package's resolution holds only
its integrity hash, so the pinned registry serves it; a `tarball:` URL elsewhere, or a git or
directory resolution, fails. Run it from the repository's `make check` (this repository and
lwy-web do).

## Pin each JavaScript dependency once

`versions/catalog.yaml` is the one version catalog for every lwy pnpm workspace (lwy-web, the
lwy web app, and each boundary's web workspace). pnpm cannot import a catalog from another
workspace, so each `pnpm-workspace.yaml` keeps a `catalog:` that lists only what it uses, and
`versions/check.sh <pnpm-workspace.yaml | package.json>...` fails when a versioned entry is
missing from the shared catalog or pins a different version; `link:`, `workspace:`, and
`catalog:` values pass. To add or bump a dependency, change `catalog.yaml` first, then each
workspace that uses it, and reinstall that workspace (`corepack pnpm install`) so its lockfile
follows. Every lwy repository with a pnpm workspace runs it next to the lockfile check in
`make check`; this repository checks its own `package.json`.

## Keep source files within 400 lines

`file-length/check.sh [path...]`, run from anywhere inside a repository, fails when a maintained
source file (`.rs`, `.ts`, `.tsx`, `.mjs`, `.js`, `.css`, `.swift`) has more than 400 lines and
names each offender with its count; split a longer file by responsibility. It reads
`git ls-files` (tracked plus untracked, minus ignored), skips `node_modules`, `dist`, `target`,
`build`, and `.build` path segments, and exempts generated files: those whose first five lines
say both "generated" and "do not edit", or that `.gitattributes` marks `linguist-generated`
(for output whose header the generator owns, such as a documentation tool's stylesheet). It
needs only git and POSIX tools, no network. The rules match lwy's `lwy-codecheck` file-length
test. Every lwy repository runs it from `make check`; Swift-only repositories may rely on
SwiftLint's `file_length` (400 under `--strict`) instead. There is no baseline.

Every check here fails when it examined nothing: `file-length/check.sh` and
`folder-layout/check.sh` on paths with no source file, `lockfile/check.sh` on a missing or
empty lockfile, `versions/check.sh` on a file with no pins, and each check without arguments.
A gate that passes on zero inputs hides a moved tree or a mistyped path.

## Keep a folder to eight source files

`folder-layout/check.sh [path...]`, run from anywhere inside a repository, fails when a folder
holds more than eight maintained source files directly in it and names each offending folder
with its count; split a wider folder by responsibility. Descendant folders count toward
themselves, never toward an ancestor, so a tree is measured one folder at a time. It shares the
file-length scope exactly: the same `git ls-files` input, the seven source extensions, the
`node_modules`, `dist`, `target`, `build`, and `.build` segment exclusions, and the two
generated-file exemptions. It needs only git and POSIX tools, no network. The rules match lwy's
`lwy-codecheck` folder-layout test.

A data-shaped tree rather than an authored module folder — an icon set, a translation catalog,
design resources, and similar — is whitelisted per repository, never inside the rule. Mark it
with the custom git attribute in the repository's own `.gitattributes`:

```gitattributes
resources/icons/** lwy-folder-layout-ignore
```

`path/**` covers the whole subtree; `path/*` exempts only the folder's direct files. Git
attributes do not descend from a bare directory pattern, and an unmarked sibling folder is
still checked. The rule itself ships no whitelist entries. There is no baseline.


## Make recipe loops stop on failure

A shell `for` loop's status is its last iteration's, and GNU Make 3.81 (macOS) ignores
`.SHELLFLAGS`, so `-e` there does not stop a loop. `make/loop-check.sh <Makefile>...` fails on
any recipe line with a `for … in …; do` loop that neither runs `set -e` nor carries `|| exit 1`;
every lwy repository runs it over `$(MAKEFILE_LIST)` from `make check`.

## Enable the shared Biome plugins in every web root

`biome/required-plugins.txt` is the one list of plugins each product web root enables (at its
top level or in any override). `node biome/plugins-check.mjs <biome.json[c]>...` fails when a root
configuration lacks one, when any listed plugin path names no file (Biome resolves it against the
file that lists it; a wrong path leaves the rule inert), or when no root configuration was given.
lwy, work, self, and lab run it over `web/biome.jsonc` and each `web/*/biome.jsonc` from
`make check`. The repository that owns what a plugin points adopters to is exempted in the list
itself, `exempt <plugin> <package.json name> <reason>`, matched against the `package.json` beside
the root configuration: lwy-web (the UI kit) leaves `no-raw-controls` off and runs the check over
its `biome.jsonc`. An exemption without a reason, or for a plugin the list does not require, fails.

## Self-check

```sh
make check
```

It runs rustfmt and Clippy on `fixtures/rust` (and checks the fixture carries the preset
verbatim), Biome and `tsc` on `fixtures/biome` (Biome again through `fixtures/biome-adopter`,
configured the way an adopter lists the plugins), and SwiftFormat and SwiftLint on
`fixtures/swift` (SwiftLint again through `fixtures/swift-i18n-adopter`, which opts in to the i18n
rules); each must pass unchanged. Every rejected Biome fixture (`fixtures/rejected/biome*/`)
names what must reject it in a `rejects:` line among its first five lines (`format`, a rule's
category such as `lint/suspicious/noConsole`, or `plugin <name>`), and `biome/fixtures-test.mjs`
lints each one and holds it to exactly that: it fails on an accepted fixture, a plugin that does
not compile, any other diagnostic, or a fixture that names nothing. A plugin fixture runs through
its tree's adopter (`fixtures/<tree>-adopter/`, else `fixtures/biome-adopter/`), so a new fixture
needs no Makefile line. The `fixtures/rejected/swift-*` fixtures pass without their rules, so
each rejection is the rule's own. Each tool's checks live in `make/<tool>.mk`, which the
Makefile includes. It runs `file-length/test.sh`, `folder-layout/test.sh`,
`lockfile/test.sh`, `versions/test.sh`, `make/test.sh`, `biome/plugins-test.sh`, and
`rust/allow-invalid-test.sh` against fixtures, then each check on this repository. It also checks that this repository's own
`.editorconfig` equals `editorconfig/.editorconfig`. Each tool must also reject its fixture under
`fixtures/rejected/`, which proves the configuration is actually applied. Requirements: a Rust
toolchain, Node (Biome and TypeScript are pinned in `package.json`; `make` runs `corepack pnpm install --frozen-lockfile`), and
`swiftformat` and `swiftlint` on `PATH`.

## Versions

Annotated tags `v<major>.<minor>.<patch>`. A change that makes previously accepted code fail is
a minor version bump while below 1.0, and lands only after every consumer passes with it.

## Release a library

Every lwy library releases with `release/release.sh`, run from the library's own checkout on its
landed `main` with a clean tree:

```sh
../standards/release/release.sh 0.3.0 "One line on what this release adds"
```

It sets the version in every manifest the repository has (the root `Cargo.toml`
`[workspace.package]` or `[package]` version with `Cargo.lock` refreshed offline; the root
`package.json` and every pnpm workspace package, through `pnpm version -r`), prepends a `CHANGELOG.md` entry
listing the commit subjects since the previous tag, commits `chore(release): v<version>`, and
creates the annotated tag `v<version>` with the message `lwy-<name> v<version>: <summary>`. It
never pushes: it prints the exact-ref pushes for the branch and the tag. `RELEASE_DATE` overrides
the entry date and `RELEASE_TRAILER` appends a trailer line (agent-made releases add the
`Co-Authored-By` line). Commit subjects become the changelog, so they must already be fit for a
public-capable repository (the commit convention requires that). `make check` runs
`release/test.sh` against throwaway fixture repositories.
