# AGENTS.md — lwy-web

## E2E and application-launch tests are forbidden

Never run end-to-end or app-launch tests here: CLI/API E2E suites (including `api_e2e`),
full browser journeys, native UI launch tests, XCTest/XCUITest runners, and `app-ui-probe`.
Do not launch the app or a synthetic host to verify a change, even with isolated data or a
temporary HOME. Use static checks and unit/package tests that launch nothing. Before an
aggregate (`make test`, `make check`, `web-test`, `app-test`, `libs-check`), inspect its
recipes; skip forbidden targets, run the permitted subset, and report omitted coverage. Never
rename, wrap, delegate, or retry a forbidden test. A request to verify or finish work does not
authorize these tests; this section overrides gate lists and test instructions elsewhere.

## Public, mechanism-only packages

`@learnwy/ui`, `@learnwy/presentation`, `@learnwy/host`, and `@learnwy/tooling` (see
`README.md`) ship reusable mechanisms and vocabularies only: no product pages, navigation
catalogs, product wording, or personal/organizational content, and no dependency on a product.
A file from a personal or organizational repo never moves here; write the generic mechanism
from public sources. Consumers mount this repo at `libs/web` next to `libs/standards` and
`libs/design` and link packages by path in a `pnpm-workspace.yaml` catalog.

Preserve every public export when moving code and keep observable contracts stable: the
preference storage keys (`lwy-theme`, `lwy-palette`, `lwy-layout`, `lwy-language`), the
embedded presentation hint grammar, the rendered token values, and component behavior. A
breaking change lands in two steps — add the new API, migrate every consumer, then remove the
old one.

`@learnwy/presentation` is framework- and dependency-free; `@learnwy/tooling` has no runtime
dependencies (callers supply Vite plugins, esbuild, `createServer`). New components/hooks use
the kebab-case folder layout (`{name}/index.ts` re-exports, `{name}/{name}.tsx`) with tests
under the package's `tests/`. Relative imports omit `.ts`/`.tsx` (the custom Biome plugin and
`tsc` reject them); Node tests run via `node --import @learnwy/tooling/ts-resolve`.

Consumers must not use raw controls (`<button>`, text `<input>`, `<textarea>`, `<select>`,
`<table>`, `window.confirm/alert/prompt`; `no-raw-controls.grit` enforces this): a missing
control is added here as an accessible primitive with Field wiring, tokens, catalog wording,
and a jsdom test (`tests/primitives-*.test.mjs`, `tests/accessibility.test.mjs`). Repeated
helpers move here with tests and all copies migrate. `packages/ui/tests/kit-source-rules.test.mjs`
enforces that the kit never changes caller text case and every scroll container is a
positioning context. Read the README "Known traps" before authoring.

## Formatting, linting, and gates

Use the shared config in `../standards` (lwy-standards); do not hand-format another style, add
a formatter, or loosen a shared rule. A repo may tighten a rule or record a shrinking baseline
in `biome.jsonc` `overrides` with a comment — remove a file once fixed, never add one.

| Language | Format | Lint |
| --- | --- | --- |
| TypeScript / JavaScript / JSON / CSS | `biome format` extending `../standards/biome/biome.json` | `biome lint --error-on-warnings` |

Package `tsconfig.json` extends `../standards/tsconfig/tsconfig.json`. Generated files
(`tokens.css`, `icons.ts`, `glyphs.ts`) are excluded from lint/format; the generator
(`pnpm run generate`) and `tests/design-outputs.test.mjs` own their bytes. User-facing text
lives in `<name>.strings.json`; `make i18n` (lwy-i18n) renders `<name>.strings.ts`, which
Biome excludes and `make i18n-check` owns. Never hand-write a translation table.

Run `make check` after the last change. A completion claim names each gate and its real exit
status; a piped command must not hide the status. Run unit/package tests only, never launch
apps. Commits follow `../standards/git/commit-convention.md`, including the active agent's
`Co-Authored-By: <agent> <model> <email>` trailer.
