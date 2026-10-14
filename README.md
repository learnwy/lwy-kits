# lwy-web

The shared web kit for lwy clients: one React component library, one framework-free
presentation vocabulary, and the build and test helpers the web consumers share. It holds
mechanisms and vocabularies only, never product pages, navigation catalogs, wording, or personal
or organizational content. It depends on `lwy-standards` (Biome, tsconfig) and `lwy-design`
(tokens and icons); it never depends on a product.

It is consumed by path: the composition root mounts it at `libs/web`, next to the products
(`lwy/`, `self/`, `work/...`), `libs/standards`, and `libs/design`.

## Packages

| Package | Contents | Consumers |
| --- | --- | --- |
| `@lwy/ui` (`packages/ui`) | React components and hooks: preference store and `usePreferences`, `useI18n`, the daemon session adapter (`useApi`), the boundary list (`useBoundaryList`: one shared `/api/boundaries` read per session token with a `loading`/`ready`/`error` status, so a page waits for `ready` before choosing a default boundary; `useBoundaries` for the list alone; `invalidateBoundaries` to reread), `Icon` with the generated `Icons`/`LUCIDE_ICONS` tables, and `styles.css` (Tailwind v4 theme over the tokens) | The lwy console, boundary React services (canteen) |
| `@lwy/presentation` (`packages/presentation`) | Framework-free: `preferenceChoices`, `preferenceDefaults`, `parsePresentationHint` and its inverse `embeddedPath` (a document source with the host's hint), `resolveLocale`, their types; `@lwy/presentation/reader` (the vanilla reader bootstrap `startReaderPresentation`, and `startStandaloneTheme` for a reader opened without a host hint: its own stored system/light/dark choice under a key the reader passes); `@lwy/presentation/markdown` (`renderMarkdown(source, policy)`: GitHub-flavoured markdown sanitized under the caller's tag and attribute policy, scripts, styles, and embeds always removed, failing closed without a DOM); `@lwy/presentation/tokens.css` (generated, standalone CSS) | `@lwy/ui`, the console (preferences panel, embedded iframes), the offline learning readers |
| `@lwy/tooling` (`packages/tooling`) | `@lwy/tooling/vite-preset` (`embeddedAppConfig`: predictable `assets/` names for a Rust-embedded app), `@lwy/tooling/reader` (`bundleReader`: one offline HTML file from a shell, an entry, stylesheets, and data), `@lwy/tooling/ssr-loader` (`createSsrLoader`: load TS/TSX modules through Vite in Node tests) | The console and canteen (preset, loader), both readers (bundler) |

Packages ship TypeScript or ESM source; consumers compile them with their own bundler. The
tooling helpers take the consumer's own Vite plugins, esbuild, and `createServer` as arguments,
so a consumer never resolves a second copy of a build tool from this repository.

## Consume a package

Declare a `file:` dependency on the package directory and install:

```json
"@lwy/ui": "file:../../libs/web/packages/ui",
"@lwy/presentation": "file:../../libs/web/packages/presentation"
```

npm links the directory. `@lwy/ui` resolves its own imports (React wrappers, Lucide, Marked,
DOMPurify, date libraries, Tailwind's CSS entry) from this repository's `node_modules`, so run
`npm ci` here before building a consumer that uses it; Vite's React plugin dedupes React to the
consumer's copy. `@lwy/presentation/markdown` resolves Marked and DOMPurify the same way, so a
consumer that imports it also runs `npm ci` here first; the rest of `@lwy/presentation` and
`@lwy/tooling` have no dependencies and need no install here. A consumer that uses `@lwy/ui` also adds `@source` for `libs/web/packages/ui/src` to its
Tailwind entry so the kit's utility classes are generated.

```ts
// An embedded React app (vite.config.ts)
import { embeddedAppConfig } from '@lwy/tooling/vite-preset';
export default defineConfig(embeddedAppConfig({ base: '/', plugins: [react(), tailwindcss()] }));

// A vanilla reader (entry module)
import { startReaderPresentation } from '@lwy/presentation/reader';
const { locale } = startReaderPresentation(document.documentElement, location.search, navigator.language);
```

The embedded presentation hint grammar (`embedded=1`, `mode`, `palette`, `lang`), the storage
keys, and the token values are contracts shared with the lwy daemon and the Apple clients; a
change here is a change for every client.

## Generated files

`packages/presentation/src/tokens.css`, `packages/ui/src/components/icon/icons.ts`, and
`packages/ui/src/components/icon/lucide-icons.ts` are rendered by lwy-design's `lwy-design-gen`
from `design/tokens.json` and `design/icons.json`. Never edit them: after bumping `libs/design`,
run `npm run generate` (it runs `cargo run --manifest-path ../design/Cargo.toml --bin
lwy-design-gen`), and `tests/design-outputs.test.mjs` fails until each committed file equals a
fresh render. Biome excludes them.

`docs/api/` is the API reference of the three packages, rendered by TypeDoc (a pinned dev
dependency; `typedoc.json` lists the entry points). Open `docs/api/index.html`. After changing
a public declaration or its doc comment, run `make docs`; `make docs-check` (part of
`make check`) fails until the committed reference equals a fresh render.

## Gates

```sh
make check   # npm ci if needed, Biome lint + format check, tsc for every package, npm test, docs-check
```

Requirements: Node 22.18 or newer (TypeScript stripping in tests), a Rust toolchain (freshness
test), and `libs/standards` and `libs/design` checked out next to this repository.

## Versions

Annotated tags `v<major>.<minor>.<patch>`. Consumers record the tag in their submodule pointer.
