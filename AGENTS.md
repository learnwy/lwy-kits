# AGENTS.md — lwy-web

This repository owns the shared web packages `@learnwy/ui`, `@learnwy/presentation`, `@learnwy/host`, and
`@learnwy/tooling` (see `README.md`). It holds mechanisms and vocabularies only, never product pages,
navigation catalogs, product wording, or personal or organizational content, and it depends on no product. A file that
originated in a personal or organizational repository never moves here; write the generic
mechanism from public sources instead.

Consumers outside this repository import these packages through `link:` catalog entries. Preserve each
package's public exports when moving implementation, and keep the observable contracts stable:
the preference storage keys (`lwy-theme`, `lwy-palette`, `lwy-layout`, `lwy-language`), the
embedded presentation hint grammar, the rendered token values, and component behavior. A
breaking change lands in two steps (add, migrate every consumer, remove).

Keep `@learnwy/presentation` free of frameworks and dependencies, and `@learnwy/tooling` free of
runtime dependencies: callers pass their own Vite plugins, esbuild, and `createServer`. New
components and hooks follow the kebab-case folder convention (`{name}/index.ts` re-exports,
`{name}/{name}.tsx` implements), with focused tests under the package's `tests/`. Relative
imports never name `.ts`/`.tsx` (the standards Biome plugin and `tsc` reject it); Node tests run
under `node --import @learnwy/tooling/ts-resolve`, which resolves the extensionless specifiers.

The kit owns the raw control forms its consumers may not use (`<button>`, text `<input>`,
`<textarea>`, `<select>`, `<table>`, `window.confirm/alert/prompt`; lwy-standards'
`no-raw-controls.grit`): a consumer that needs a control the kit lacks gets it added here, as a
primitive with an accessible name, Field wiring where it is a form control, design tokens only,
catalog wording, and a jsdom behavior test (`tests/primitives-*.test.mjs`,
`tests/accessibility.test.mjs`), rather than a raw element in the app.

The same holds for helpers: when two pages carry the same helper (a formatter, a seeded
generator, a chart, a control, a layout rule), it moves here with tests and every copy is
migrated, rather than a third copy being written. Two layout rules are gated over the kit's
sources (`packages/ui/tests/kit-source-rules.test.mjs`): the kit never transforms the case of
caller text, and every kit scroll container is a positioning context. Read the README's
"Known traps" before authoring: commas in Tailwind arbitrary values, and `\uXXXX` escapes that
an authoring tool decodes (write `\u{…}`).

## Formatting, linting, and gates (from lwy-standards)

This repository formats and lints with the shared configurations in `../standards`. Do not
hand-format to a competing style, add a second formatter, or loosen a shared rule locally; a
repository may tighten a rule or record an explicit, shrinking baseline with a comment (the
`overrides` in `biome.jsonc`: remove a file when it is fixed, never add one).

| Language | Format | Lint |
| --- | --- | --- |
| TypeScript / JavaScript / JSON / CSS | `biome format` extending `../standards/biome/biome.json` | `biome lint --error-on-warnings` |

Package `tsconfig.json` files extend `../standards/tsconfig/tsconfig.json`. Generated files
(`tokens.css`, `icons.ts`, `lucide-icons.ts`) are excluded from formatters and linters; their
generator (`pnpm run generate`) and `tests/design-outputs.test.mjs` own those bytes. User-facing
text lives in `<name>.strings.json` catalogs; `make i18n` (lwy-i18n) generates each
`<name>.strings.ts`, which Biome excludes and `make i18n-check` owns. Never write a translation
table by hand.

Run `make check` after the last change. A completion claim names each gate and its real exit
status; a piped command must not hide the status it reports. Agents run unit and package tests
only, never launch the applications.

Commits follow `../standards/git/commit-convention.md`, including the active agent's
`Co-Authored-By: <agent> <model> <email>` trailer.
