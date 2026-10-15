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
| `@lwy/ui` (`packages/ui`) | React components and hooks: preference store and `usePreferences`, `useI18n`, the daemon session adapter (`useApi`), the boundary list (`useBoundaryList`: one shared `/api/boundaries` read per session token with a `loading`/`ready`/`error` status, so a page waits for `ready` before choosing a default boundary; `useBoundaries` for the list alone; `invalidateBoundaries` to reread), `Icon` with the generated `Icons`/`LUCIDE_ICONS` tables, the page frame (`PageFrame`, `PageHeader`, `Tabs`, `SplitPage`, `useLocationSearch`; see [Page frame](#page-frame)), and `styles.css` (Tailwind v4 theme over the tokens) | The lwy console, boundary React services (canteen) |
| `@lwy/presentation` (`packages/presentation`) | Framework-free: `preferenceChoices`, `preferenceDefaults`, `parsePresentationHint` and its inverse `embeddedPath` (a document source with the host's hint), `resolveLocale`, their types; the i18n runtime (`translate`, `TranslationDictionary`, `catalogLanguage` mapping `zh-CN` to the `zh-Hans` catalog language, `formatNumber` for number placeholders; `@lwy/ui` re-exports them); `preferenceLabel` and the generated `preferenceLabels` (Auto/Light/Dark, language endonyms); `@lwy/presentation/reader` (the vanilla reader bootstrap `startReaderPresentation`, and `startStandaloneTheme` for a reader opened without a host hint: its own stored system/light/dark choice under a key the reader passes); `@lwy/presentation/markdown` (`renderMarkdown(source, policy)`: GitHub-flavoured markdown sanitized under the caller's tag and attribute policy, scripts, styles, and embeds always removed, failing closed without a DOM); `@lwy/presentation/tokens.css` (generated, standalone CSS) | `@lwy/ui`, the console (preferences panel, embedded iframes), the offline learning readers |
| `@lwy/host` (`packages/host`) | Framework-free host API `lwy.host.v1` for extension pages (`createHostClient`/`connectHost` in the page, `createHostServer`/`serveHostInIframe` in the shell); the wire contracts generated from lwy-design's `lwy-wire` Rust types (`host-wire.generated.ts`: host methods and messages; `daemon-wire.generated.ts`: `ErrorBody`/`ErrorCode`, the extension registry, snapshots, `ScopedToken`, `NavGroup`), with Rust-emitted fixtures and a parity test; `readDaemonError`/`DaemonRequestError`, the one reader of a failed daemon response | `@lwy/ui` (hosted session), the console (extension host, daemon error handling) |
| `@lwy/tooling` (`packages/tooling`) | `@lwy/tooling/vite-preset` (`embeddedAppConfig`: predictable `assets/` names for a Rust-embedded app), `@lwy/tooling/reader` (`bundleReader`: one offline HTML file from a shell, an entry, stylesheets, and data), `@lwy/tooling/ssr-loader` (`createSsrLoader`: load TS/TSX modules through Vite in Node tests), `@lwy/tooling/ts-resolve` (`node --import @lwy/tooling/ts-resolve --test`: resolves extensionless relative TypeScript imports, trying `.ts`, `.tsx`, `/index.ts`, `/index.tsx`) | The console and canteen (preset, loader, resolve hook), both readers (bundler) |

Packages ship TypeScript or ESM source; consumers compile them with their own bundler. The
tooling helpers take the consumer's own Vite plugins, esbuild, and `createServer` as arguments,
so a consumer never resolves a second copy of a build tool from this repository.

## Consume a package

Declare a `file:` dependency on the package directory and install:

```json
"@lwy/ui": "link:../../libs/web/packages/ui",
"@lwy/presentation": "link:../../libs/web/packages/presentation"
```

pnpm links the directory. `@lwy/ui` resolves its own imports (React wrappers, Lucide, Marked,
DOMPurify, date libraries, Tailwind's CSS entry) from this repository's `node_modules`, so run
`corepack pnpm install` here before building a consumer that uses it; Vite's React plugin
dedupes React to the consumer's copy. `@lwy/presentation/markdown` resolves Marked and DOMPurify
the same way, so a consumer that imports it also installs here first; the rest of
`@lwy/presentation` and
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

### Page frame

A page follows one pattern: menu item → page → tabs only when the page has two or more
sub-features → content. `PageFrame` from `@lwy/ui` applies it in one place, so a page never
decides on its own whether to show a tab bar:

```tsx
// One feature: content directly, never a tab bar.
<PageFrame title={title} actions={<BoundaryPicker {...picker} />} status={error && <Empty />}>
  <SplitPage aside={list}>{detail}</SplitPage>
</PageFrame>

// Sub-features: two or more sections show tabs; exactly one renders directly.
const [params, setParams] = useSearchParams(); // React Router; omit `search` on a plain page
<PageFrame
  title={title}
  search={{ params, set: setParams }}
  sections={[
    { id: 'summary', label: t('Summary'), render: () => <Summary /> },
    { id: 'events', label: t('Events'), render: () => <EventLog /> },
  ]}
/>
```

The selected section lives in the URL as `?tab=<id>`; the first section is the default and
leaves no parameter, a missing or unknown id selects the first section (an unknown one is
removed from the URL), and selecting a tab replaces the history entry unless
`tabHistory="push"`. Without `search` the frame reads and writes the document's own query
through `useLocationSearch()`. Under the embedded presentation hint (`embedded=1`) the host
already shows the title, so the frame drops its heading and description and keeps tabs and
actions; `hostTitle` states it explicitly. `status` (a loading or error view) replaces the body
while the heading stays. The frame's root fills its container as a flex column, so `SplitPage`
works directly in the page or in a tab. `PageHeader`, `Tabs` (WAI-ARIA tabs with arrow keys,
Home, and End), and `SplitPage` are also exported for pages that compose their own frame.

### Sidebar

`Sidebar` shows the navigation as menu group → item. It takes the navigation as served, one
`NavGroup` per boundary, and `groupOrder` (the catalog group ids in menu order); `menuGroups`
merges every boundary's items into the catalog group each declares (`NavItem.group`, ordered by
`NavItem.order`, served boundary order among equals), so a group appears once however many
boundaries contribute to it. An item that names only its `section` joins the group another item
declares for that label, else a group of that label; a boundary's unsectioned items form a group
under the boundary's label. The declaring boundary's label shows as a badge (`MenuItem.badge`)
only where two items of one group share a title. `activeMenuItem` marks the route's item on its
boundary, else its first entry. The focus bar of a product can reuse `menuGroups` for the same
grouping.

The embedded presentation hint grammar (`embedded=1`, `mode`, `palette`, `lang`), the storage
keys, and the token values are contracts shared with the lwy daemon and the Apple clients; a
change here is a change for every client.

## Generated files

`packages/presentation/src/tokens.css`, `packages/ui/src/components/icon/icons.ts`, and
`packages/ui/src/components/icon/lucide-icons.ts` are rendered by lwy-design's `lwy-design-gen`
from `design/tokens.json` and `design/icons.json`. Never edit them: after bumping `libs/design`,
run `pnpm run generate` (it runs `cargo run --manifest-path ../design/Cargo.toml --bin
lwy-design-gen`), and `tests/design-outputs.test.mjs` fails until each committed file equals a
fresh render. Biome excludes them.

Each `<name>.strings.ts` (today `packages/presentation/src/preference-labels.strings.ts`) is
rendered by lwy-design's `lwy-i18n` from the sibling `<name>.strings.json` catalog, as
`i18n.toml` declares. Change the catalog, never the module: `make i18n` regenerates, and
`make i18n-check` (part of `make check`) fails while a module is stale, a key is unused, or the
audited files carry CJK text or a hand-written translation table. Biome excludes them.

`docs/api/` is the API reference of the three packages, rendered by TypeDoc (a pinned dev
dependency; `typedoc.json` lists the entry points). Open `docs/api/index.html`. After changing
a public declaration or its doc comment, run `make docs`; `make docs-check` (part of
`make check`) fails until the committed reference equals a fresh render.

## Gates

```sh
make check   # pnpm install if needed, i18n-check, Biome lint + format check, tsc for every package, tests, docs-check
```

Requirements: Node 22.18 or newer (TypeScript stripping in tests), a Rust toolchain (freshness
test), and `libs/standards` and `libs/design` checked out next to this repository.

## Versions

Annotated tags `v<major>.<minor>.<patch>`. Consumers record the tag in their submodule pointer.
