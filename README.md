# lwy-web

The shared web kit for lwy clients: one React component library, one framework-free
presentation vocabulary, the host API for extension pages with the generated Node wire types
(compatibility filenames `daemon-wire.generated.ts`),
and the build and test helpers the web consumers share. It holds mechanisms and vocabularies
only (its own chrome wording included), never product pages, navigation catalogs, product
wording, or personal or organizational content. It depends on `lwy-standards` (Biome, tsconfig) and `lwy-design`
(tokens and icons); it never depends on a product.

It is consumed by path: the composition root mounts it at `libs/web`, next to the products
(`lwy/code`, `self/code`, `work/code`), `libs/standards`, and `libs/design`.

## Glossary

- **kit** — this shared `@learnwy/*` package set: reusable mechanisms and vocabularies that
  the apps compose, rather than product pages.
- **boundary** — one partition of a daemon's data and registry (the daemon serves the list at
  `/api/boundaries`). The kit never names a boundary; a page chooses the one it shows.
- **hosted extension** (hosted extension page) — a static extension page mounted inside the
  native or web host's sandboxed frame. It talks to the daemon through the `lwy.host.v1`
  channel instead of holding a credential.
- **opaque origin** — the placeholder origin (`OPAQUE_ORIGIN`) for a sandboxed frame whose
  browser origin is opaque; the host still pins the message channel to the exact frame window.
- **wire contract** — the typed messages between a page and its host/daemon, generated from
  the Rust contract types (`*.generated.ts`) and checked with JSON fixtures and a parity test.
- **design tokens** — generated, platform-neutral named values (colors, spacing, radii) rendered
  to `tokens.css`; every kit component styles itself from them.
- **palette** — a named color theme (for example `tide`) chosen through the `palette`
  presentation hint and resolved from the design tokens.
- **catalog** — a kit-owned collection of wording, labels, or examples that pages consume; the
  word also names the pnpm `catalog:` version/link map in `pnpm-workspace.yaml`.
- **grit plugin** — a custom Biome lint rule shipped as a `.grit` query in
  `../standards`, enforcing repository-specific constraints such as "no raw controls".

## Packages

| Package | Contents | Consumers |
| --- | --- | --- |
| `@learnwy/ui` (`packages/ui`) | React components, hooks, and `styles.css`: preferences and i18n, the hosted session/daemon adapter, boundary selection, icons, page and tool frames, controls and feedback, tables and charts, the data layer, time wording, and clipboard/download helpers. The full export inventory is [below](#ui-inventory); the contracts are detailed in the sections that follow. | The lwy web app and hosted React services |
| `@learnwy/presentation` (`packages/presentation`) | Framework-free: `preferenceChoices`, `preferenceDefaults`, `parsePresentationHint` and its inverse `embeddedPath` (a document source with the host's hint), `resolveLocale`, their types; the i18n runtime (`translate`, which also selects `{count, plural, one {# file} other {# files}}` blocks with `Intl.PluralRules`, `TranslationDictionary`, `catalogLanguage` mapping `zh-CN` to the `zh-Hans` catalog language, `formatNumber` for number placeholders, `formatList(items, locale, { type })` for a list inside a sentence over `Intl.ListFormat`; `@learnwy/ui` re-exports them and `useI18n` returns `list`); `preferenceLabel` and the generated `preferenceLabels` (Auto/Light/Dark, language endonyms); `@learnwy/presentation/reader` (the vanilla reader bootstrap `startReaderPresentation`, and `startStandaloneTheme` for a reader opened without a host hint: its own stored system/light/dark choice under a key the reader passes); `@learnwy/presentation/markdown` (`renderMarkdown(source, policy)`: GitHub-flavoured markdown sanitized under the caller's tag and attribute policy, scripts, styles, and embeds always removed, failing closed without a DOM); `@learnwy/presentation/tokens.css` (generated, standalone CSS); `@learnwy/presentation/countries` (the generated country reference data `countries`, `CountryCode`, and `countrySources`, with `findCountry`, `countryOfZone`, and `countryName` from `Intl.DisplayNames`); the shared helpers pages used to copy (see [Shared helpers](#shared-helpers)): time zones and calendar dates, bytes as base64/base64url/hex, duration wording, number and byte-size formatting, colour (hex, CSS text, HSL, OKLab/OKLCh, CSS mixing), shell words, Markdown table cells, and text sizes | `@learnwy/ui`, the web app (preferences panel, embedded iframes), the offline learning readers |
| `@learnwy/host` (`packages/host`) | Framework-free host API `lwy.host.v1` for extension pages (`createHostClient`/`connectHost` in the page, posting to `window.parent` with target `'*'` and accepting only that window's messages; `createHostServer`/`serveHostInIframe` in the shell, accepting only the frame's window at the given origin, `OPAQUE_ORIGIN` for a sandboxed frame; `pageHost()`, the document's one client; `isFramed()`; `hostPresence(window)`; `clipboard.write` and `download` with `HostContent` checked by `checkHostContent`/`checkDownloadName`); the wire contracts generated from lwy-design's `lwy-wire` Rust types (`host-wire.generated.ts`: host methods and messages; `daemon-wire.generated.ts`: `ErrorBody`/`ErrorCode`, the extension registry, snapshots, `ScopedToken`, `NavGroup`; `records-wire.generated.ts`: the records route's `RecordListing`/`RecordEntry`), with Rust-emitted fixtures and a parity test; `readDaemonError`/`DaemonRequestError`, the one reader of a failed daemon response | `@learnwy/ui` (hosted session), the web app (extension host, daemon error handling) |
| `@learnwy/tooling` (`packages/tooling`) | `@learnwy/tooling/vite-preset` (`embeddedAppConfig`: predictable `assets/` names for a Rust-embedded app), `@learnwy/tooling/reader` (`bundleReader`: one offline HTML file from a shell, an entry, stylesheets, and data), `@learnwy/tooling/static-bundle` (`buildStaticBundle`: a static page that renders `@learnwy/ui` without Vite, its stylesheet compiled with the caller's `tailwindcss` `compile` over the class candidates of the bundle's and the kit's sources, then inlined with the entry by `bundleReader`, React resolved once from the bundle; `tailwindStylesheet`, `oneReactPlugin`, and `classCandidates` on their own), `@learnwy/tooling/unit-tests` (`runUnitTests({ project, esbuild })`: a static bundle's `src/**/*.test.ts` bundled by the caller's esbuild and run by `node --test`, resolving to its exit status; a project with no unit test is refused), `@learnwy/tooling/ssr-loader` (`createSsrLoader`: load TS/TSX modules through Vite in Node tests), `@learnwy/tooling/ts-resolve` (`node --import @learnwy/tooling/ts-resolve --test`: resolves extensionless relative TypeScript imports, trying `.ts`, `.tsx`, `/index.ts`, `/index.tsx`), `@learnwy/tooling/playwright` (`browserForFile`/`withBrowser`/`launchBrowser`: one headless Chromium per test file or per test, channel from `PLAYWRIGHT_CHROMIUM_CHANNEL`, closed on failure; `startPreview`: a built Vite app on an ephemeral loopback port and its origin; `expectOnlyPanesScroll`: the pane layout rule; `expectDialogDismissal(page, opener, { dialog, backdrop, timeout })`: Escape and a backdrop click each close the dialog and return focus to the opener; `expectNoHorizontalScroll(page, { scroller })`: neither the document nor the named scroller scrolls sideways; `failOnThirdPartyRequests(page, allowedOrigins)`: a `page.route` guard that aborts and records requests to any origin other than the page's own, the listed ones, and `data:`/`blob:`, with `violations()` and `assertNone()`) | The web app and hosted React services (preset, loader, resolve hook), both readers (bundler), the lab's static extension pages (static-page builder), every browser test (Playwright helper) |

Packages ship TypeScript or ESM source; consumers compile them with their own bundler. The
tooling helpers take the consumer's own Vite plugins, esbuild, `createServer`, `preview`, and
Playwright `chromium` as arguments,
so a consumer never resolves a second copy of a build tool from this repository.

### UI inventory

`@learnwy/ui` is the React layer. These groups are the export map; the detailed contracts
(states, timing, accessibility, and traps) live in the sections below.

- **Preferences and language** — the preference store `usePreferences` and `useI18n`;
  `useLocalStorageValue`, which keeps a framed page's value in the host's per-extension store
  under the same key. The storage keys `lwy-theme`, `lwy-palette`, `lwy-layout`, and
  `lwy-language` are contracts.
- **Host session and boundaries** — `useApi` routes every request through the host under a
  native host or sandboxed frame, so the page never holds or reads a token;
  `preferHostSession()` is a deprecated opt-in retained for older entries because sessions are
  selected automatically. `useBoundaryList` makes one shared `/api/boundaries` read per
  session token with `loading`/`ready`/`error`, so a page waits for `ready` before choosing a
  default boundary; `useBoundaries` lists alone and `useBoundaryChoice` chooses the shown one.
- **Icons** — `Icon` renders an inline SVG drawn by the kit from the generated `Icons` /
  `ICON_GLYPHS` tables; no icon library.
- **Page frame** — `PageFrame` (with `examples`), `PageHeader`, `Tabs`, `SplitPage`,
  `BoardColumns`, `useOpenSection`, and `useLocationSearch` ([Page frame](#page-frame)).
- **Tool pages** — `ToolFrame`, `ToolPageContext`, `useExamples`, and the `ToolLocalNote`
  on-device badge; the `utility-workbench` editor/results classes in `styles.css`; and the
  `Outcome` result type (`ok`/`fail`) from the React-free `@learnwy/ui/outcome`
  ([Tool pages](#tool-pages)).
- **Extension entry** — `ExtensionRoot` mounts a static extension page with appearance
  preferences, the render boundary, and the client error report under the page's feature id.
- **Controls and feedback** — `Button`, `Field`, `FieldGroup`, `PresetChips`, `TextInput`,
  `TextArea`, `NumberInput`, `Select`, `Notice`/`useNotice`, `Dialog`/`useConfirm`, and
  `ToastProvider`/`useToast` ([Controls and feedback](#controls-and-feedback)).
- **Data display** — `Table`, `Truncate`, and `LineChart`/`BarChart`/`BarRow`.
- **Data layer** — `useResource` with its `ResourceStatus` view, `invalidate`,
  `useMutation`, `requestJson`/`sendJson`, and `createRequestOwner`
  ([Data, effects, and errors](#data-effects-and-errors)).
- **Time wording** — `formatRelative`, `formatInstant`, and `RelativeTime`, also available
  framework-free from `@learnwy/ui/time`.
- **Drawer and unsaved edits** — `useUnsavedGuard` plus the Drawer's `confirmClose`; the
  Drawer is a start- or end-side sheet configured with `side`, `id` (for `aria-controls`),
  `className`, and `closeLabel`.
- **Clipboard and download** — `CopyButton`, `copyText`, `copyImage`, `downloadBlob`, and
  `downloadText`.
- **Errors and objects** — `ErrorBoundary` and the client error report; `useDurationText`
  (durations worded from the kit catalog in the page locale); `useObjectUrl` (a `blob:` URL
  revoked when its blob changes or the component unmounts).
- **Styling** — `styles.css`, the Tailwind v4 theme built over the design tokens.

## Consume a package

Declare a `link:` entry for the package directory once, in the consumer workspace's
`pnpm-workspace.yaml` catalog (pnpm resolves it against that workspace root), name it with
`catalog:` in each package, and install:

```yaml
catalog:
  '@learnwy/ui': link:../../../libs/web/packages/ui
  '@learnwy/presentation': link:../../../libs/web/packages/presentation
```

pnpm links the directory. `@learnwy/ui` resolves its own imports (React wrappers, Marked,
DOMPurify, date libraries, Tailwind's CSS entry) from this repository's `node_modules`, so run
`corepack pnpm install` here before building a consumer that uses it; Vite's React plugin
dedupes React to the consumer's copy. `@learnwy/presentation/markdown` resolves Marked and DOMPurify
the same way, so a consumer that imports it also installs here first; the rest of
`@learnwy/presentation` and
`@learnwy/tooling` have no dependencies and need no install here. A consumer that uses `@learnwy/ui` also adds `@source` for `libs/web/packages/ui/src` to its
Tailwind entry so the kit's utility classes are generated.

```ts
// An embedded React app (vite.config.ts)
import { embeddedAppConfig } from '@learnwy/tooling/vite-preset';
export default defineConfig(embeddedAppConfig({ base: '/', plugins: [react(), tailwindcss()] }));

// A vanilla reader (entry module)
import { startReaderPresentation } from '@learnwy/presentation/reader';
const { locale } = startReaderPresentation(document.documentElement, location.search, navigator.language);
```

### Page frame

A page follows one pattern: menu item → page → tabs only when the page has two or more
sub-features → content. `PageFrame` from `@learnwy/ui` applies it in one place, so a page never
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
already shows the title, so the frame keeps its heading for assistive technology only
(visually hidden), drops the description, keeps the tabs, and makes the actions the page's
header bar (`page-frame.css`): one row as wide as the content column, sticky at the top with the
page background behind it; `hostTitle` states it explicitly. `status` (a loading or error view) replaces the body
while the heading stays. The frame's root fills its container as a flex column, so `SplitPage`
works directly in the page or in a tab. `PageHeader`, `Tabs` (WAI-ARIA tabs with arrow keys,
Home, and End), and `SplitPage` are also exported for pages that compose their own frame.

`examples` (the same `ToolExamples` as `ToolFrame`'s, below) puts the example picker first among
the actions, so a page that saves its data, and so is not a `ToolFrame`, offers named examples the
same way. Page code opens a section with `useOpenSection()`: the returned function writes
`?tab=<id>` to the query the frame reads (a host's `ToolPageContext` query, else the document's;
pass `{ search }` when the page gives the frame its own, and `{ history: 'push' }` to match
`tabHistory="push"`), does nothing for the open section or a hidden tool, and the frame drops an
unknown id as it does any other. `useSelectedSection(ids, { search? })` reads the shown section's
id from the same query (the first id when it is missing or unknown, or the tool is hidden):

```tsx
const openSection = useOpenSection();
const load = (id: ExampleId) => {
  setInput(EXAMPLES[id].text);
  openSection(EXAMPLES[id].section); // the example belongs to another tab
};
```

On a `height="content"` standalone page from 821 px, the workbench is capped at the viewport
less the header bar and, on a sectioned page, the tab row (`--lwy-page-bar-offset` and
`--lwy-page-tabs-offset`, published by the frame), so a framed tabbed tool fits exactly as an
untabbed one does: its panes scroll and the document does not.

Side-by-side columns whose lengths differ (a kanban, a worklog board) use `BoardColumns`:

```tsx
<PageFrame title={title}>
  <BoardColumns
    label={title}
    minColumnWidth={240}
    columns={stages.map((stage) => ({
      id: stage.id,
      title: stage.label,
      count: stage.items.length,
      description: stage.hint,
      children: <CardList items={stage.items} />,
    }))}
  />
</PageFrame>
```

From the `lg` breakpoint the board takes the height left under the heading and the document
does not scroll: each column has a fixed header and its body scrolls on its own (a focusable
region named by the column title), and the board scrolls sideways when the columns do not fit
at `minColumnWidth`. It is a flex item (`flex: 1; min-height: 0`), so every element from the
page's scroll container to the board must be one flex column with a height: `PageFrame` is, so
a page opts in by rendering the board directly in the frame or a tab; a wrapper in between
needs `flex min-h-0 flex-1 flex-col`, and a standalone page's root `h-full` (with `html`,
`body`, and the mount point at `height: 100%`). Below `lg` the columns wrap and the page
scrolls. Browser tests assert it with `expectOnlyPanesScroll(page, paneSelector, {
pageSelector })` from `@learnwy/tooling/playwright`: the page does not scroll, a pane overflows,
and a wheel over it scrolls the pane. Tiles of differing heights use `Masonry` (a waterfall in
CSS columns); a `SectionCard` never shrinks in a page frame's flex column, so its content is
never clipped.

### Tool pages

A developer tool is a page on `ToolFrame`: `PageFrame` with the on-device badge
(`ToolLocalNote`, "On-device · no input saved") as its action, then the tool or its sections as
tabs. A standalone page passes `title` and `description`; a host that mounts several tools (the
lwy web app's Tools page) sets `ToolPageContext` around each with the wording, whether the tool
is the routed one, and the router's query (`search`), and a hidden, kept-alive tool gets an
idle query so it never rewrites the routed tool's `?tab=`. The tool lays itself out on the
workbench classes in `styles.css` (`utility-workbench` holding `utility-editor` and
`utility-results`, with `utility-description`, `utility-help`, `utility-examples`,
`utility-error`, `utility-empty`, `utility-select`, and `utility-input-action` inside a pane):
two panes side by side, stacked below 820 px. Parsers return `Outcome<T>` (`ok(value)` or
`fail(message)`); pure modules import it from `@learnwy/ui/outcome`, which loads no React.

A tool with named examples passes them to `ToolFrame`, which shows a picker (`Select`, named
"Examples" unless `label` says otherwise) before the badge; with none there is no picker
(`ToolFrame` passes them to `PageFrame`'s `examples`, which a `PageFrame` page uses directly):

`useExamples(EXAMPLES, { apply, label, pickerLabel?, initial? })` keeps that picker's state: it
applies the chosen example, remembers which one the inputs hold, and forgets it once the reader
edits (`edited()`, or a setter wrapped in `editing(set)`):

```tsx
const { examples, editing } = useExamples(EXAMPLES, {
  apply: (example) => setInputs(example.inputs),
  label: (example) => t(example.label),
});
<ToolFrame title={title} description={description} examples={examples}>
  <NumberField label={t('Distance')} value={distance} onChange={editing(setDistance)} />
</ToolFrame>
```

A group of fields under a legend is a `FieldGroup` (a `fieldset`): `legend` names it, `appearance`
`plain` (default), `boxed` (a border with the legend on it, for parallel groups such as the two
ends of a range), or `segmented` (a tight strip around a row of mode buttons), `layout` `stack`
(default) or `row`, `legendDisplay="hidden"` for a legend only assistive technology reads,
`disabled` to disable every control inside, and `part` for a `data-part` test hook. A row of
preset buttons is a `PresetChips` (`label`, `items: { id, label, title? }[]`, `value` — one id,
several, or unset for plain actions — `onChange`, `appearance` `chips` or `segmented`): a
hidden-legend `FieldGroup` of small `Button`s that say whether they are pressed and carry
`data-preset`. Consumers never write a raw `fieldset`/`legend` (lwy-standards'
`no-raw-controls.grit`).

A static extension page's entry mounts its page component in `ExtensionRoot` with the feature
id the daemon accepts for its error reports and the host's monotonic clock:
`<ExtensionRoot page="dev-tools" now={() => performance.now()}><DevToolsPage /></ExtensionRoot>`.
It applies the appearance preferences and reports render failures, uncaught errors, and
unhandled rejections by kind only, the concerns the web app's shell provides to a page it
renders natively. It also lays the page out (`extension-root.css`): centred at the page width
with the page gutters, one flex column, and its mount point given the full-height chain under
the kit's `html, body { height: 100% }`. With `height="viewport"` (the default) the page is
exactly the viewport's height from 821 px, so a workbench, `SplitPage`, or `BoardColumns` under
the heading binds to it and each pane scrolls; `height="content"` grows with the content, but
from 821 px a workbench in it is at most the viewport's height less the page padding and the
header bar, so the panes still scroll on their own and a scroll at a pane's end continues to the
page. Framed, the viewport is the host's frame, which the shell sizes to its content area. A page
component therefore renders its frame directly: no wrapper `div`, no `#root` height rule. It
sets its tab title and `lang` with `useDocumentTitle(t('Title'))` (`<title> · lwy`).

`ExtensionRoot` also mounts `HostStoreProvider`, which gives every `useLocalStorageValue` below it
the host's per-extension store when the document is framed by an lwy host (a sandboxed frame has
no `localStorage`). The hook itself reads only `PageStoreContext` and falls back to
`localStorage`, so an entry that can be framed without `ExtensionRoot` (the web app's offline
bundles and hosted React services) wraps its root in `HostStoreProvider`.

A page that never runs in an lwy host imports `@learnwy/ui/standalone`: the components, hooks, render
boundary, `Outcome`, and time wording whose module graph never reaches `@learnwy/host` or the daemon
(`tests/standalone-entry.test.mjs` walks it, type-only imports included). It leaves out the data
layer (`useApi`, `useResource`, `useMutation`, the boundary list), the host effects (clipboard,
download, `CopyButton`), and the lwy shell pieces (`ExtensionRoot`, `HostStoreProvider`,
`Sidebar`, `BoundaryPicker`, `ResourceStatus`). Its values stay in `localStorage`.

Every kit scroll container (workbench panes, `SplitPage` panes, board columns, tables, the
drawer body) is a positioning context, so an absolutely positioned descendant such as a
visually hidden status stays inside the pane that scrolls it; `tests/kit-source-rules.test.mjs`
fails on a kit scroller that is not.

### Controls and feedback

Pages build controls and messages from the kit, never from raw `<button>`, `<input>`,
`<textarea>`, `<select>`, `<table>`, or `window.confirm/alert/prompt`; lwy-standards'
`no-raw-controls.grit` rejects those forms in the folders that adopt it.

```tsx
<Field label={t('Name')} hint={t('Lowercase letters')} error={nameError} required>
  <TextInput value={name} onChange={setName} mono />
</Field>
<Button variant="primary" icon={Icons.Check} loading={saving} onClick={save}>{t('Save')}</Button>
<Button variant="ghost" icon={Icons.Copy} label={t('Copy path')} onClick={copy} />

const [notice, setNotice] = useNotice<{ tone: NoticeTone; text: string }>();
{notice && <Notice tone={notice.tone} title={notice.text} onDismiss={() => setNotice(null)} />}

const { confirm, prompt, dialog } = useConfirm();
if (await confirm({ title: t('Delete this file?'), tone: 'danger', confirmLabel: t('Delete') })) remove();
return <>{page}{dialog}</>;

useToast().show({ tone: 'ok', title: t('Copied') }); // under one <ToastProvider> at the app root
```

- `Button`: `variant` `primary` | `secondary` (default) | `ghost` | `danger`, `size` `sm` | `md`,
  a leading `icon`, and `loading` (spinner, `aria-busy`, disabled; the label stays, so the name
  never changes). It is `type="button"` unless told otherwise. An icon-only button takes no
  children and must carry `label`, its accessible name and tooltip.
- `Field` wraps one control: the label names it (`htmlFor`), the hint and error describe it
  (`aria-describedby`), an error marks it `aria-invalid`, and `required` sets the native flag.
  `TextInput` (`type` text, search, email, url, password, tel), `TextArea`, `NumberInput`
  (`number | null`; it keeps the typed draft, so `-` or `1.` is not replaced), `Select`,
  `DatePicker`, `DateField`, and `DateTimeField` read that wiring; outside a `Field` they take
  `aria-label` and `invalid`. The
  label keeps the case it is given: the kit never sets `uppercase` or another case transform on
  caller text (it turned λ into Λ, and means nothing in a script without case);
  `tests/kit-source-rules.test.mjs` rejects one.
- `NumberField` is a number that is always a number (`value: number`; an emptied field stays
  empty while typing and reports nothing), with an optional `unit` after it and, with
  `slider` plus `min` and `max`, a range slider beside it that the field's label also names.
  `ColorInput` is the native colour picker beside a hex `TextInput` that stays marked invalid
  until it reads as `#rgb`/`#rrggbb` (`parseHex` from `@learnwy/presentation`) and reports
  lowercase `#rrggbb`; in a `Field` the label names the hex field and "<label> picker" the
  picker, outside one `label` names both the same way.
- A date a person types or picks is a `DateField` (`value` `YYYY-MM-DD` or `''`, `onChange`,
  `label` or an enclosing `Field`, `min`/`max`, `disabledDays`, `required`): a text box with a
  calendar button. Digits format as typed (`19900120` → `1990-01-20`, caret kept); `1990/1/20`,
  `1990.1.20`, `20/01/1990` and `01/20/1990` (the region's order decides a year-last date whose
  numbers could swap, and the hint names the assumption), the Chinese year-month-day style, and
  full-width digits are read and echoed ("Read as January 20, 1990."), and leaving the field
  rewrites an unambiguous reading as `YYYY-MM-DD`. An impossible date says why at once
  ("February 1990 has 28 days…"), an unfinished one once the reader leaves; `onChange` hears
  `''` until the text names an acceptable date, so a page never computes with half a date; a
  typed date refused by `min`/`max`/`disabledDays` is reported once those bounds move to accept
  it, without the reader touching the field (a bound that moves to refuse a reported date marks
  it and reports nothing, so the page can still compare it with the bound).
  `DateTimeField` adds a typed time of day (`2130` → `21:30`, `9:30 pm`, `11 pm`) beside the date, value
  `YYYY-MM-DDTHH:mm` with no zone and `min`/`max` of the same form. `DatePicker` is the
  click-only button (a day picked from the calendar, `workdayOnly`, `min`/`max`,
  `disabledDays`, `disabled`). Every calendar has month and year dropdowns, opens on the value's
  month or today's moved into the bounds (today from `useClock` in the person's time zone),
  renders no buttons for the neighbouring months' days, and stays inside a 390 px screen. The
  pure readers (`readDateEntry`, `formatDateTyping`, `readTimeEntry`, `formatTimeTyping`,
  `readerDateOrder`) are in `@learnwy/ui/time` for a page rule that needs the same reading.
- `Notice` is an inline message with the status vocabulary `info` | `ok` | `warn` | `crit`
  (`Pill`'s tones): `crit` is an `alert`, the others a `status`. `useNotice<N>()` holds the last
  outcome and clears `ok` and `info` after `NOTICE_TIMEOUT_MS` (5 s); `warn` and `crit` stay.
- `Dialog` is a modal DOM `<dialog>` (`showModal`, so the page behind is inert; it works in the
  Apple apps' web view too): titled, Escape and the backdrop close it, focus moves to
  `initialFocus` or the first control and returns to the opener on close. `useConfirm()` gives
  `confirm` (resolves `boolean`) and `prompt` (resolves `string | null`, with `validate`) as
  promises and the `dialog` element to render; a `danger` question starts on Cancel, asking
  again or unmounting answers the open question as cancelled.
- `ToastProvider` renders one polite live region (named "Notifications"); `useToast()` gives
  `show` (returns an id) and `dismiss`. `ok`/`info` toasts leave after 5 s unless `duration`
  says otherwise, `warn`/`crit` stay; a toast pauses while hovered or focused; `crit` is an
  `alert`.
- `Table` adds `rowNumbers` (a `#` row-header column), `maxHeight` (a scroll box with a sticky
  header and number column), `compact` (monospace, no wrapping), and per-column `cellTitle`
  and `cellTone: 'warn'`. `Truncate` shows one line cut by CSS (`text`, `mono`); the DOM keeps
  the whole text, so it is the accessible name and the title. `BarChart` draws one column per bucket with a gap for a missing
  value; each bar's `label` is its accessible name.
- `LineChart` without an axis is a sparkline stretched to its container. Given `xAxis` or
  `yAxis` (`label`, `min`, `max`, `scale: 'linear' | 'log'`, `ticks`, `format`) or `markers`,
  it is drawn to scale in real pixels at its container's width (`useElementWidth`): round or
  decade ticks, axis captions, lines clipped at the plot's edge (an infinite value lands just
  past it), markers with an accessible name, and with `legend` each labelled series' colour and
  dash pattern (`Series.dash`; `SeriesSwatch` draws the same sample elsewhere). `label` names
  the drawing; `area={false}` drops the fill under the first line. `resolveAxis`,
  `linearTicks`, and `decadeTicks` are the pure scale math. `bands` (`{ from, to, tone, label,
  id }`, `tone` one of `ok`, `warn`, `crit`, `info`, `muted`) shade value ranges across the plot
  behind the lines in the tone's soft token with a dashed edge; an open end is `±Infinity`,
  finite ends widen an unset y axis, the legend lists them after the series, and the drawing's
  description (`aria-describedby` on a `<desc>`) names each range with its bounds in the y
  axis's format. Bands draw the chart to scale, as an axis does.
- `Markdown` with `headingIds` gives each heading a GitHub-style slug id (`headingSlug`,
  deduplicated with `-1`, `-2`), so in-document links reach it.

Small framework-free formatters live in `@learnwy/presentation`, with tests there: `toTsv(header,
rows)` (spreadsheet rows for a `CopyButton`), `clockText(ms, 'down' | 'up')` (`m:ss`,
`h:mm:ss`), `durationParts(seconds)` (the parts a page words through its catalog), the seeded
generator (`randomFromSeed`, `mulberry32`, `hashSeed` = FNV-1a over UTF-8, `uniform`,
`between`, `pick`, `nextSeed`), and hex colours (`parseHex`, `hexToRgb`, `rgbToHex`, `mixHex`,
`relativeLuminance`, `readableText`, `colorText`, `trimNumber`). A page never keeps its own copy.

Money and exact decimals: `parseDecimal(text, { places, scale?, maxWholeDigits?, max?,
trailingSeparator? })` reads a typed amount digit by digit into a scaled integer (never a float
product), `decimalText(scaled, places, { trim?, minPlaces? })` writes it back as plain text with a
dot (a field, a CSV cell), `decimalPlaceholder(places)`; `minorPerMajor(currency)`,
`toMinor(major, perMajor)`, `currencyPlaces(currency, scale)` and `minorStep(currency, scale)` for
a store at its own scale, `formatMinor(locale, currency, minor, { perMajor? })` (`notation:
'compact'` for an axis, `CN¥1.2M`); `divideHalfUp(n, d)` (halves away from zero, `number`
or `bigint`) and `allocate(total, weights)` (largest remainder, exact in `bigint`). Calendar text:
`formatCivilDay(locale, day, style)` and `formatCivilDayRange` (a civil day formatted at UTC
midnight, cached), `weekdayName`/`weekdayNames`, with `isLeapYear`, `daysInMonth`, and
`addMonths` (clamped) beside the civil-date arithmetic. Also `nextFreeId(prefix, taken)` /
`nextFreeIndex` for row ids, `isPlainObject(value)` before checking a stored value's fields,
`csvField`/`toCsv(rows, { delimiter?, lineEnding? })` (RFC 4180, CRLF by default),
`parseInertFragment(html, dom)` (pasted markup parsed with no browsing context, so nothing runs
or loads), and `CSS_PX_PER_UNIT` (the CSS absolute units in px).

### Data, effects, and errors

Reads, writes, browser effects, and failures each have one kit owner, so a page never
hand-rolls fetch state, cache-busting, clipboard code, or an error screen.

| Need | Use |
| --- | --- |
| Read a daemon route | `useResource<T>(path, boundary?)` → `{ data, stale, error, failure, loading, refetch }`: the latest answer only (a newer path, refetch, or unmount aborts the read in flight); `error` is the catalog sentence, `failure` the typed `DaemonError`; reads report to the nearest `ResourceTimingProvider`. Every answer stays in the document's in-memory `resourceCache` (token, boundary, path; never browser storage): a revisit shows it at once with `stale: true` and `loading: true` while it reads again, a newer answer replaces it, a failed read keeps it and sets `failure`, and a reload or token change empties it |
| Show a read's states | `<ResourceStatus resource={read} empty={…} isEmpty?={…} fill?>{(data) => …}</ResourceStatus>`: a polite "Loading…" until the first answer, a failure as an `alert` with the read's sentence and a Retry button (`refetch`), the `empty` view for `null` or an empty array (or `isEmpty`), and the data, kept while a refetch runs and marked "May be out of date" while `stale`; a failed refetch adds the alert above the kept data. Pass `fill` when the data is a `SplitPage`, board, or other pane layout in a flex height chain, so each pane still scrolls on its own |
| Choose the boundary a page shows | `useBoundaryChoice(appStorageKeys.key, { edition?, preferred? })` → `null` until the boundary list settles, then `{ boundary, boundaries, setBoundary, status }`: a stored choice counts only while it is a listed boundary of the edition, else `preferred`, else the first (`boundary: null` when none is). `chooseBoundary(list, stored, options)` is the pure rule. `useBoundaries()` stays for listing only |
| Word a time | `formatRelative(then, now, locale)` ("3 minutes ago", "in 2 days") and `formatInstant(then, locale, { zone?, seconds? })` (the absolute time naming its zone), `Intl` with the clock and locale passed in; also framework-free from `@learnwy/ui/time`. `<RelativeTime value={iso} zone?="UTC" />` renders the phrase from `useClock()` in a `<time>` whose title is the zoned instant. Never `new Intl.RelativeTimeFormat` in a page |
| Guard unsaved edits | `const { confirmDiscard, dialog } = useUnsavedGuard(dirty, { message? })`: the browser's leave prompt while dirty, and `confirmDiscard()` asks "Discard unsaved changes?" (resolves `true` at once when clean). Pass it as `<Drawer confirmClose={confirmDiscard}>`, which asks before Escape, a backdrop click, the close button, and switching `files`; a page that swaps the drawer's subject awaits it first; render `dialog` once |
| Refresh reads after a write | `invalidate('/api/feature/registry')` (the route, any query) or `invalidate({ prefix: '/api/feature' })`; never a `?r=` cache-bust |
| Run a write | `useMutation((input, { api, signal }) => sendJson(api, 'POST', path, input), { invalidates: [path] })` → `{ run, reset, busy, ok, result, error, message }`; `run` resolves `ok`, `failed` (a `DaemonRequestError`), or `cancelled` |
| Word a refusal | `useErrorCodeMessage()(code)`: one catalog sentence per `ErrorCode` (exhaustive; the Apple apps' wording); `useResource`/`useMutation` messages read `Request failed (<status>): <sentence>` |
| Read the time | `useClock().now()`; `ClockProvider` injects a fixed clock in tests. `Date.now()`/`new Date()` are rejected by lwy-standards' `no-ambient-clock` plugin outside `systemClock` |
| Keep the time or the day current | `useNow({ everyMs, running? })` (`everyMs: 'frame'` for an animation), `useTickingNow(…)` → `[now, refresh]` (`refresh()` stores and returns the instant, for a press), and `useToday()` (the civil day in the person's zone): read on mount, every `everyMs` while running (a minute for `useToday`), and whenever the tab becomes visible again. Never a page-local `setInterval` around `clock.now()` |
| Honour reduced motion in script | `useReducedMotion(preference?)` over `browserMotion` (the `prefers-reduced-motion` query, full motion without `matchMedia`) or an injected `MotionPreference`; CSS animations use Tailwind's `motion-reduce:` |
| Word money kept in minor units | `useMoneyText({ currency?, perMajor? })` → `(minor) => string` through `formatMinor`, in the person's currency setting unless the page passes its own label |
| Read a store the page parses itself | `useLocalStorageValue(key, initial, anyStoredValue)`: every parsed value reaches the page's own lenient reader |
| Keep a value in the browser | `useLocalStorageValue(appStorageKeys.name, initial, validate?)`, where `appStorageKeys = defineStorageKeys({ … })` is the app's one key registry; the kit's own keys are `kitStorageKeys`. Raw `localStorage` is rejected by `no-raw-local-storage` outside `browserStorage()` |
| One request at a time outside React state | `createRequestOwner()` / `useRequestOwner()`: `run(signal => …)` resolves `loaded`, `failed`, or `cancelled`; only the latest publishes |
| Keep a page's documents in a boundary's data plane | The records client, with `scope = { boundary, collection }` named by the page (and declared in its manifest's `api`); the kit never names a boundary. `useRecordCollection(scope \| null, parse)` → `{ status, entries, truncated, problem, message, refetch }` (the listing, then each record, read again only when its `modified_ms` changes; `null` is `standalone`), `useRecord(scope, key, parse)` (absent is `ready` with `value: null`, a document that does not parse `failed` as `unreadable`), `useRecordWrite(scope)` (`{ key, document \| null }`), `useRecordUpdate(scope, parse)` (read fresh, `change(current)`, write; never over an unreadable record), and `writeRecord`/`updateRecord`/`readRecord` imperatively. A write is done on its 204; only one with no answer (`check: 'network'`) is reconciled by reading the record back (same JSON, or no record for a delete). `recordsProblem(failure)` and `canRetry(problem)` give the page its problem; the wording stays in its catalog. The listing types are `RecordListing`/`RecordEntry` from `@learnwy/host` (lwy-wire) |
| Export and import a page's data as JSON | `<DataTransferDialog open onClose exportText fileName read countOf onImport words />`: copy or save the export, paste or pick a file, confirm the replacement with its count; `read` is usually `readJson(text, check, say, notJson)` from `@learnwy/ui/outcome`, which returns an `Outcome` |
| Own a Web Audio context | `createAudioOwner(factory = browserAudio)` → `{ acquire(), current(), close() }`: created on the first `acquire()` (a press), resumed when suspended, closed once |
| Pick a chart's value range | `niceRange(values, { step?, count?, pad?, floor? })` → `{ min, max, ticks }` (round steps of 1, 2, 2.5, or 5 × 10ⁿ); `LineChart` sizes its value axis from the widest tick label |
| Know whether an entry has a host | `hostPresence(window)` from `@learnwy/host` → `native`, `framed`, or `none`; `standalone = location.protocol === 'file:' && hostPresence(window) === 'none'` |
| Read or send JSON imperatively | `requestJson(api, path, init)` / `sendJson(api, method, path, body)`: every failure is a `DaemonRequestError` (`check: 'network'` without a response, `'response-format'` for a non-JSON success) |
| Copy | `copyText(text)`, `copyImage(blobOrPromise)` → `copied`/`unsupported`/`denied`; the browser Clipboard API first, then the host's `clipboard.write`. `<CopyButton text={…} label? onOutcome? />` wraps `copyText`: its label reads "Copied", "Copy failed", or "Copy unavailable" for 1.5 s and a polite status repeats it |
| Save a file | `downloadBlob(blob, name)`, `downloadText(text, name, type)` → `saved`/`offered`/`cancelled`/`failed`; the host's `download` under a native host, a browser download otherwise |
| Contain a render failure | `<ErrorBoundary onError={() => report('render')}>`; the default fallback is worded from the kit catalog |
| Report page failures | `createClientErrorReporter({ send, page, hosted, now })` and `installErrorCapture(report)`; posts `{ kind, page?, hosted }` to `POST /api/diagnostics/client`, never a message, stack, or URL |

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

### Shared helpers

`@learnwy/presentation` owns the framework-free helpers that pages used to copy; a page imports
them rather than writing a second copy. Each one reads nothing from the environment except
`hostTimeZone()`, which a page calls once at its entry and passes down.

| Need | Use |
| --- | --- |
| Wall clocks and DST | `wallClock(zone, instant)` (with seconds and weekday), `offsetMinutes`, `zonedInstant(zone, civil)` → `exact`/`ambiguous` (with `later`)/`gap`, `zoneDay` (23/25-hour days), `hasTransition`, `formatOffset(minutes, { prefix })` (`UTC+05:30`, `−03:00`), `isTimeZone`, `knownTimeZones()`, `hostTimeZone()` |
| Calendar dates | `YYYY-MM-DD` text (`CivilDay`): `isCivilDay`, `addDays`, `weekday`, `dayNumber`, `civilDayIn(instant, zone)`; fields (`CivilDate`): `shiftDate`, `dayDifference`, `parseCivilDate`/`formatCivilDate`, `parseClockTime`/`formatClockTime` |
| Bytes as text | `base64FromBytes`/`bytesFromBase64`, `base64UrlFromBytes(bytes, { padding })`/`bytesFromBase64Url`, `hexFromBytes(bytes, { case, separator })`/`bytesFromHex`; decoders return `undefined` for text not in their encoding |
| Durations in words | `durationText(locale, seconds)` ("43 min 12 s", `undefined` for one that never ends), `durationPartText`, `durationPartsText`; `useDurationText()` in `@learnwy/ui` |
| Numbers | `numberFormat(locale, options)` (cached `Intl.NumberFormat`), `formatShare` (never a false 0% or 100%), `significant`, `formatBytes(locale, bytes, { base: 'si' \| 'iec' })` (`kB` vs `KiB`) |
| Colour | `parseCssColor` (hex, `rgb()`, `hsl()`; refusals are codes), `rgbaToHex`, `rgbToHsl`/`hslToRgb`/`displayHsl`, `srgbToLinear`/`linearToSrgb`, `rgbToOklab`/`oklabToRgb`/`oklabToOklch`/`oklchToOklab`, `mixColors(from, to, amount, { space, hue })` (premultiplied, as `color-mix()`); the hex helpers (`parseHex`, `mixHex`, `relativeLuminance`, `colorText`) unchanged |
| Shell words | `quoteShellWord`, `shellCommandLine(words)`, `splitShellWords(line)` (quotes, `$'…'`, line continuations; unclosed quotes reported with their offset) |
| Markdown tables | `markdownCell(text, { lineBreak })`, `splitTableRow`, `delimiterAligns`, `renderMarkdownTable(rows, aligns, { indent })` (padded by monospace width) |
| Text sizes | `textSizes` (code points, graphemes, UTF-16, UTF-8), `utf8Length`, `graphemes`, `displayWidth` (East Asian wide and emoji as two columns), `textPosition(text, offset)` → line and column |

A static bundle's `scripts/unit-tests.mjs` is one call:

```js
import { fileURLToPath } from 'node:url';
import { runUnitTests } from '@learnwy/tooling/unit-tests';
import * as esbuild from 'esbuild';

process.exitCode = await runUnitTests({ project: fileURLToPath(new URL('..', import.meta.url)), esbuild });
```

## Known traps

- **Commas in a Tailwind arbitrary value.** A static bundle's stylesheet holds only the classes
  `@learnwy/tooling/static-bundle` finds in the sources (`classCandidates`). It used to split
  candidates on commas, which silently dropped a class such as
  `[grid-template-columns:repeat(2,minmax(0,1fr))]`; it no longer does, and a test pins that.
  A Vite build or another scanner can still differ, so prefer `_` for spaces and plain CSS in
  the bundle's stylesheet for anything long, and check the class in the built page.
- **`\uXXXX` in authored source.** Some authoring tools decode a `\uXXXX` escape in the text
  they write into the character itself, so the escape of a CJK code point lands in the file as
  the literal character (which the i18n audit then rejects), and a control escape as a control
  character. Write code-point
  escapes as `\u{4e2d}`, which those tools leave alone and JavaScript reads the same way.

## Generated files

`packages/presentation/src/tokens.css`, `packages/presentation/src/countries.generated.ts`,
`packages/ui/src/components/icon/icons.ts`, and `packages/ui/src/components/icon/glyphs.ts`
are rendered by lwy-design's `lwy-design-gen` from `design/tokens.json`, `design/countries.json`,
and `design/icons.json`. Never edit them: after bumping `libs/design`,
run `pnpm run generate` (it runs `cargo run --manifest-path ../design/Cargo.toml --bin
lwy-design-gen`), and `tests/design-outputs.test.mjs` fails until each committed file equals a
fresh render. Biome excludes them.

Each `<name>.strings.ts` (the preference labels in `@learnwy/presentation` and one catalog beside
each `@learnwy/ui` component or hook that shows wording) is rendered by lwy-design's `lwy-i18n` from the sibling `<name>.strings.json` catalog, as
`i18n.toml` declares. Change the catalog, never the module: `make i18n` regenerates, and
`make i18n-check` (part of `make check`) fails while a module is stale, a key is unused, or the
audited files carry CJK text or a hand-written translation table. Biome excludes them.

`docs/api/` is the API reference of the four packages, rendered by TypeDoc (a pinned dev
dependency; `typedoc.json` lists the entry points). Open `docs/api/index.html`. After changing
a public declaration or its doc comment, run `make docs`; `make docs-check` (part of
`make check`) fails until the committed reference equals a fresh render.

## Gates

```sh
make check   # standards layout/length/loop gates, public-terms scan, i18n-check, Biome lint + format check, tsc for every package, dist, tests, docs-check
```

Requirements: Node 22.18 or newer (TypeScript stripping in tests), a Rust toolchain (freshness
test), and `libs/standards` and `libs/design` checked out next to this repository.

## Versions

Annotated tags `v<major>.<minor>.<patch>`. Consumers record the tag in their submodule pointer.

## Publish to npm

`@learnwy/presentation`, `@learnwy/host`, and `@learnwy/ui` are published to the public npm
registry under the `learnwy` account, GPL-3.0-only; `@learnwy/tooling` is not published. They
are published for learnwy's own projects, not as a stable public API: 0.x, any release (a patch
too) may break, and each depends on its siblings' exact version, since all three release in
lockstep. Each package's npm README says so (its Status section, from `scripts/build-dist.mjs`).
The components are styled with Tailwind v4 classes, so `@learnwy/ui`'s `dist/` also carries
`compiled.css`: `styles.css` compiled by Tailwind over every class the sources name (preflight,
tokens, utilities), plain CSS for an app without Tailwind. `styles.css` stays the Tailwind source
for apps that build with Tailwind v4, and `tailwindcss` is an optional peer dependency for that
case only. This
repository stays private: npm receives only each package's `dist/`, which
`scripts/build-dist.mjs` builds from the sources (ESM bundles per export, the declarations, the
style sheets, a generated package.json, the licence, a README) and checks: every manifest target
exists, no TypeScript source or `#ui/` import is left, and `@learnwy/ui/standalone` loads no
`@learnwy/host` code. `make check` builds it every time.

```sh
make pack      # dist/ for each package, packed into pack/ for review; nothing is published
../standards/release/release.sh 0.7.0 "…"   # the lockstep release commit and tag
make publish   # from that clean, tagged commit: npm publish each dist/ (your npm login and
               # one-time password), then push the release commit and its tag; rerun to finish
```

Every npm entry point pins the public registry, so a machine whose npm config names a mirror
still publishes to npmjs: the root `.npmrc` (pnpm and the workspace), each package's `.npmrc`
(npm run inside `packages/<name>/`), and in each `dist/` both `publishConfig.registry` and an
`.npmrc` (npm leaves it out of the tarball); `make pack` and `make publish` also pass
`--registry`. The build fails if a `dist/` loses either pin.

Publish in dependency order (presentation, host, ui), which `make publish` does; it pushes the
`v<version>` tag only after every package is on npm, so a pushed tag always names a published
version, and the release script never pushes. The JavaScript in `dist/` has no source maps and
none of esbuild's `// src/…` module path comments; the dist check rejects either. There is no CI
publish: the gate needs the private sibling checkouts (`../standards`, `../design`).


## Cancel hosted daemon calls

`lwy.host.v1` accepts an additive `cancel` message with the original request `id` and
`callKey`. Keys are opaque, at most 80 printable ASCII bytes, and never HTTP fields or stored
identities. Updated hosts echo the optional key; legacy callers keep their existing arguments.
Older hosts ignore cancellation and provide local reply suppression only, so remote cancellation
requires updated web/native hosts together with the page kit.

`Host.call(path, init, { signal })` keeps the signal local. Browser adapters supply a
per-document key factory; low-level `createHostClient` users opting into cancellation inject
`callKey(id)`. `HostHandlers.call` receives optional `{ signal }` context and forwards that
signal through fetch and response-body consumption. `useApi` does this forwarding automatically.

Share one `createHostCallOwner()` above document/component replacement and pass it into
`createHostServer` or `serveHostInIframe`. The default cap is 64 executing calls and cancellation
deadline 60 seconds. Retiring a document aborts delivery immediately; cancelled noncooperative
handlers keep their charges until actual settlement. New generations share that cap. Close the
owner only at final attachment shutdown; a closed owner never reopens. No cancellation rolls
back completed HTTP effects. Pending keys, listeners and timers are removed on settlement.

The browser adapter's document keys use `<opaque document nonce>:<request id>`. It retires the
old generation when that nonce changes, including when a new document posts before its load
event. The later load preserves already-admitted new-document calls. Other low-level key forms
retain legacy load handling; they do not establish browser document-generation identity.

Document nonces use 16 bytes from `crypto.getRandomValues`, encoded as 32 hexadecimal
characters through the presentation byte encoder. This preserves established insecure HTTP
origins: the [Web Crypto interface](https://www.w3.org/TR/webcrypto/#crypto-interface) places
`randomUUID` behind `SecureContext` while leaving `getRandomValues` available, and its
[getRandomValues algorithm](https://www.w3.org/TR/webcrypto/#Crypto-method-getRandomValues)
requires cryptographically secure bytes. There is no weak randomness fallback. Nonce creation
is lazy inside the hosted call-key factory; missing/failing entropy rejects the daemon call
before sending and does not make hosted API sessions fall back to page-owned credentials.
