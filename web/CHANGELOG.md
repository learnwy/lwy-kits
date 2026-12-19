# Changelog

## v0.7.3 — 2026-10-20

No source path comments in the published JavaScript; publish pushes the release tag

- build(npm): publish pushes the release commit and tag after the last package (691eee9)
- fix(npm): no source path comments in the published JavaScript (0e3ca57)

## v0.7.2 — 2026-10-20

compiled.css: the kit's styles for an app without Tailwind; tailwindcss is an optional peer

- feat(ui): ship compiled.css so an app without Tailwind gets the kit's styles (b674027)
- build(npm): publish skips a version npm already has, so a stopped run can be rerun (fe93743)

## v0.7.1 — 2026-10-20

First npm release: @learnwy/presentation, @learnwy/host, @learnwy/ui (dist only, GPL-3.0-only; for lwy, 0.x, may break in any release)

- docs(npm): say the packages are lwy's, 0.x, and may break in any release (aa871fa)

## v0.7.0 — 2026-10-20

First npm release: @learnwy/presentation, @learnwy/host, @learnwy/ui (dist only, GPL-3.0-only)

- docs(changelog): notes for the first npm release (18eea0a)
- build(npm): pin the public registry in every package and every dist (73c76e8)
- feat(ui): Icon draws our own SVG glyphs; drop lucide-react (06efcdc)
- feat!: publish the kit as @learnwy/* from dist/ only (d71a900)
- feat(ui): a host-free @lwy/ui/standalone entry (27a870e)
- build(ui): require React 19.3 (9b7698e)
- build: develop the kit on React 19.3.1 (70e3fec)
- refactor: call the lwy web client the web app, not the console (28386cb)
- feat(ui)!: the sidebar renders a Menu as served; no client-side grouping or sorting (7e2e203)
- fix(ui): reading a stored value never overwrites it; StreamTicket wire type (beed424)
- fix(ui,presentation): review fixes and the helpers pages needed (a7caae7)
- feat(presentation,ui): global regional settings beside the language; kit money formatting; readerLocale (b0fab63)
- fix(tooling): resolve the app alias in web workers too (192b4a1)
- feat: no `..` in any specifier; #ui imports and the @/ app alias in the tooling (c75d5a6)
- feat(ui): Life group icon; regenerated daemon wire (4f400a8)
- feat(presentation,ui,tooling): shared zones, bytes, durations, numbers, colour, shell words, tables, text measures (4d41f02)
- feat(ui): shared owners for what the lab batch copied page by page (cd9ad16)
- feat(ui): shared owners for read states, time, copy, truncation, boundary choice, drafts (8d2c8cc)
- feat(ui): BoardColumns, a session cache for useResource, and the dashboard group (9679a68)
- feat(ui): ToolFrame, workbench styles, Outcome, and ExtensionRoot in the kit (d64a0c8)
- test: assert properties and named entries, not how much data exists (cc5fc2b)
- feat!: sandboxed extension frames; countries (8ccc45e)
- feat(tooling): static-bundle build; hosted session opt-in; clock icon (6664ab3)

### In detail (since v0.6.0)

Entries written before the scope rename name the packages `@lwy/*`; they are the same packages.

- build(npm)!: the first npm release. The packages are `@learnwy/presentation`, `@learnwy/host`, and `@learnwy/ui` (formerly `@lwy/*`; `@learnwy/tooling` stays unpublished), GPL-3.0-only, and npm receives only each package's `dist/` (ESM per export, declarations, CSS). Every npm entry point pins registry.npmjs.org
- feat(ui)!: `Icon` draws our own SVG drawings (lwy-design's `glyphs`), names its icon in `data-lwy-icon`, and the kit no longer depends on lucide-react; `IconMap` is gone. This supersedes the Lucide `Clock` entry below
- feat(ui)!: React 19.3 (`react`/`react-dom` peers `^19.3.0`); `useElementWidth` returns a `RefObject<T | null>`
- feat(ui): `@learnwy/ui/standalone`, the entry for a page that never runs in an lwy host (no `@learnwy/host` code), and `HostStoreProvider`
- feat(ui)!: the `Sidebar` draws the daemon's assembled menu (`GET /api/menu`, `@lwy/host` `Menu`) in the order served: `menu`, `locale`, and `groupTitle` replace `groups` and `groupOrder`, and `onSelect` receives the wire `MenuItem`. `sidebarMenu` (the view model: `SidebarGroup`/`SidebarItem`), `activeSidebarItem`, and `menuItemTitle` replace `menuGroups` (its merge, `groupOrder` ranking, order sort, and badge computation), `activeMenuItem`, and `asMenuItem`; `NavGroup`, `NavItem`, `MenuGroup`, `MenuItem`, `navigationSections`, `sectionIcon`, and child items are gone

- feat(presentation): time zones and calendar dates in one owner: `wallClock` (seconds and weekday), `offsetMinutes`, `zonedInstant` (`exact`/`ambiguous`/`gap`), `zoneDay`, `hasTransition`, `formatOffset(minutes, { prefix })`, `isTimeZone`, `knownTimeZones`, `hostTimeZone` (a process-edge read); `CivilDay` text (`addDays`, `weekday`, `civilDayIn`, …) and `CivilDate` fields (`shiftDate`, `dayDifference`, `parseCivilDate`, `parseClockTime`, …), from lwy's time-zones, habit-grid, and console cron copies
- feat(presentation): bytes as text: `base64FromBytes`/`bytesFromBase64`, base64url with or without padding, hex in either case with an optional separator; decoders return `undefined` instead of throwing. `@lwy/host` now takes its base64 from here (its `bytesFromBase64` still throws) and depends on `@lwy/presentation`
- feat(presentation): `durationText`/`durationPartText`/`durationPartsText` word durations from one unit catalog (`{value} d` … `{value} ms`); `useDurationText()` in `@lwy/ui`
- feat(presentation): `numberFormat` (cached `Intl.NumberFormat`), `formatShare` (never a false 0% or 100%), `significant`, and `formatBytes(locale, bytes, { base })` with `kB` for powers of 1000 and `KiB` for powers of 1024
- feat(presentation): colour grows beyond hex: `parseCssColor` (hex, `rgb()`, `hsl()` in both syntaxes, refusals as codes), `rgbaToHex`, HSL (`rgbToHsl`, `hslToRgb`, `displayHsl`), the sRGB transfer function, OKLab/OKLCh, and `mixColors` (premultiplied, in `srgb`, `srgb-linear`, `oklab`, or `oklch` the shorter or longer way); `Rgb` now lives in `color-space.ts`, the hex exports are unchanged
- feat(presentation): `quoteShellWord`/`shellCommandLine` (a leading `=` or `~` is quoted) and `splitShellWords` (`$'…'` aware; an escape beyond U+10FFFF stays literal instead of throwing)
- feat(presentation): Markdown table cells and layout: `markdownCell`, `splitTableRow`, `delimiterAligns`, `renderMarkdownTable`; and text sizes: `textSizes`, `utf8Length`, `graphemes`, `displayWidth`, `textPosition`
- feat(ui): `useObjectUrl(blob)`, a `blob:` URL revoked when the blob changes or the component unmounts
- feat(tooling): `@lwy/tooling/unit-tests` (`runUnitTests({ project, esbuild })`, `unitTestFiles`): the unit-test runner each static bundle copied, resolving to the exit status and refusing a project with no unit test

- chore(check): `make check` runs lwy-standards' Biome plugin parity (`make biome-plugins`) over `biome.jsonc`; the kit is the list's exempted owner of `no-raw-controls`
- feat(ui): `ResourceStatus`, the one view of a `useResource` read's states (loading, a failure `alert` with Retry, empty, data kept and marked "May be out of date" while stale)
- feat(ui): `formatRelative`, `formatInstant` (names its zone), and `RelativeTime`, the kit's one owner of time wording over `Intl` with the clock and locale injected; also framework-free at `@lwy/ui/time`
- feat(ui): `CopyButton` (lifted from lwy's dev-tools) reports `copied`/`unsupported`/`denied` in its label, a polite status, and `onOutcome`; `Truncate` cuts one line by CSS and keeps the full text as the name and title
- feat(ui): `useBoundaryChoice(storageKey, { edition, preferred })` and `chooseBoundary`: `null` until the boundary list settles, and a stored choice only while it is still a listed boundary of the edition; `useBoundaries()` is for listing
- feat(ui): `useUnsavedGuard(dirty)` and the Drawer's `confirmClose`: Escape, the backdrop, the close button, and switching files ask before unsaved changes are discarded; the browser's leave prompt while dirty
- feat(ui): `ResourceStatus` `fill` keeps the data in a flex height chain (a `SplitPage` or board inside still scrolls on its own pane), so a page wraps its panes in it and a failed refetch shows its alert with Retry above the kept data
- feat(ui): the Drawer as a side sheet: `side: 'start' | 'end'` (logical edges), `id` for an opener's `aria-controls`, `className` for the sheet's width and surface, and `closeLabel`
- feat(presentation): `formatList(items, locale, { type, style })` over `Intl.ListFormat` (`conjunction`, `disjunction`, `unit`), the one owner of a list in a sentence; `useI18n` returns `list(items, options)` in the page's locale
- feat(ui): the heading and display type steps `text-fs-heading` (15), `text-fs-title` (17), `text-fs-display-sm` (20), and `text-fs-display` (24 px) over lwy-design's `--font-size-<name>`; the Dialog title uses `text-fs-heading`
- feat(ui): tool pages move into the kit from the lwy console, so a page moves between a boundary bundle and lwy unchanged: `ToolFrame`, `ToolPageContext` (which now also carries the router's `search`), `ToolLocalNote`, the `utility-workbench` editor/results styles, and `Outcome`/`ok`/`fail` (also `@lwy/ui/outcome`, framework-free)
- feat(ui): `ExtensionRoot`, what a static extension page's entry mounts its page in: appearance preferences, the render boundary, and the client error report under the page's feature id (the error-reporting component each lab bundle used to copy)
- feat(tooling): `@lwy/tooling/static-bundle` (`buildStaticBundle`, `tailwindStylesheet`, `oneReactPlugin`, `classCandidates`): a static page that renders `@lwy/ui` without Vite, its Tailwind stylesheet compiled with the caller's `compile` over the bundle's and the kit's class candidates and inlined by `bundleReader`; the build each lab bundle used to copy
- feat(ui): `preferHostSession()`: a static extension page opts into the host's session in the console's extension frame too, so its requests carry the extension's scoped token (attached by the host) instead of the console's token from shared storage
- feat(ui): the `clock` icon draws Lucide's `Clock` (lwy-design's `icons.json` gained the mapping)

## v0.6.0 — 2026-10-16

@lwy/host, controls, dialogs, data layer, error capture, error-code wording, storage key registry, kit clock, Playwright helper

- docs(changelog): notes for v0.6.0 (26b330d)
- i18n(ui): clearer Chinese for host refusal and bad request (773b8e1)
- feat(ui): error-code wording, storage key registry, kit clock, Playwright helper (9dddfbe)
- docs: match the code after the foundations work (9978783)
- feat(ui): controls, feedback, data layer, effects, and error capture (a5456dd)
- feat(ui): kit wording from generated catalogs; typed connection status (4eec36f)
- feat(ui): kit wording from generated catalogs; typed connection status (1fa8847)
- feat(host): generated daemon and host-bridge types; one daemon error reader (eec2dd6)
- refactor(presentation): translate runtime moves to @lwy/presentation; generated preference labels (5dd58da)
- feat(tooling): ts-resolve hook for extensionless imports in Node tests (9571ab0)
- refactor(host): index.ts only re-exports; file-length gate (fdff7b3)
- chore: license under GPL-3.0-only (8b54dbd)
- build!: move the kit to a pnpm workspace (08f9687)
- build: pin the public npm registry in .npmrc (ee369e8)
- feat(ui): sidebar grouped by menu group, not by boundary (39de4f3)
- feat(ui): PageFrame, with PageHeader, Tabs, and SplitPage lifted from the console (77fc29f)
- feat(ui): one shared boundary read with an explicit status (15d5021)
- docs(agents): trailer names the agent, its model, and the address (e3469df)
- fix(ui): a one-point line chart draws a level, not a wedge (378c726)
- feat(ui): route the API session through the host under a native shell (336c164)
- feat(host): prefer a native WebKit transport when a shell installs one (2080283)
- feat(host): add @lwy/host, the host API for extension pages (68abdfc)

### v0.6.0 notes

- feat(ui): the data layer moves into the kit: `useResource` (typed `failure`, `loading`, `refetch`, timing through `ResourceTimingProvider`), `invalidate`, `useMutation`, `requestJson`/`sendJson`, and `createRequestOwner`/`useRequestOwner`
- feat(ui): `copyText`/`copyImage`/`downloadBlob`/`downloadText` with a host fallback; `ErrorBoundary`, `installErrorCapture`, and `createClientErrorReporter` for `POST /api/diagnostics/client`
- feat(host): `clipboard.write` and `download` in `lwy.host.v1` (`HostContent`, `HostDownloadOutcome`), checked before dispatch; `pageHost()` shares one client per document
- feat(host): the host wire types derive from the generated `lwy-wire` contract; `dispatch` is exhaustive and a parity test feeds Rust-emitted fixtures through client and server
- feat(host): export the generated daemon wire types (`ErrorBody`, `ErrorCode`, extension registry, `ScopedToken`) and `readDaemonError`/`DaemonRequestError`, one reader for every failed daemon response
- feat(ui): per-`ErrorCode` request-failure wording (`errorCodeMessage`, `useErrorCodeMessage`, exhaustive over `ErrorCode`, the Apple apps' sentences); a refusal reads `Request failed (<status>): <sentence>`
- feat(ui)!: `useClock`/`ClockProvider`/`systemClock` move into the kit; browser storage has one owner (`browserStorage`, `kitStorageKeys`) and `useLocalStorageValue` takes a `StorageKey` from an app's `defineStorageKeys` registry, not a string; the kit adopts lwy-standards' `no-ambient-clock` and `no-raw-local-storage` plugins
- feat(tooling): `@lwy/tooling/playwright` (`browserForFile`, `withBrowser`, `launchBrowser`, `startPreview`), the one headless Chromium launch, channel choice, teardown, and preview origin for every browser test
- build(web): the pnpm catalog is checked against lwy-standards' shared version catalog in `make check`

Recorded from the commits since v0.5.0:

- feat(ui): kit wording from generated catalogs; typed connection status (1fa8847, 4eec36f)
- refactor(presentation): the translate runtime moves to `@lwy/presentation`; generated
  preference labels (5dd58da)
- feat(tooling): `@lwy/tooling/ts-resolve`, the extensionless-import hook for Node tests (9571ab0)
- refactor(host): `index.ts` only re-exports; the 400-line gate (fdff7b3)
- build!: the kit is a pnpm workspace (08f9687); `.npmrc` pins the public registry (ee369e8)
- feat(ui): `PageFrame`, with `PageHeader`, `Tabs`, and `SplitPage` lifted from the console
  (77fc29f); the sidebar groups by menu group, not by boundary (39de4f3); one shared boundary
  read with an explicit status (15d5021)
- feat(host): `@lwy/host`, the host API for extension pages (68abdfc); a native WebKit transport
  when a shell installs one (2080283); the API session routes through the host under a native
  shell (336c164)
- fix(ui): a one-point line chart draws a level, not a wedge (378c726)
- chore: license under GPL-3.0-only (8b54dbd)

## v0.5.0 — 2026-10-11

accessibility baseline (Select, DatePicker, and Switch names now required: breaking), TypeDoc reference, elevation tokens, public-registry lockfile

- build(web): lockfile on the public registry, checked in make check (197ce1a)
- fix(web): docs-check compares TypeDoc's compressed data by content (5562f24)
- docs(web): regenerate the API reference for the Switch change (be28f97)
- fix(ui): accessibility review fixes for Switch, DatePicker, ItemCard (84f6193)
- feat(ui): the drawer uses the shared dialog elevation and backdrop (4323bd2)
- fix(ui): a clickable ItemCard is a native button (3832de6)
- docs(web): a TypeDoc API reference with a currency check (c8dac59)
- fix(ui): accessible names and keyboard paths for the main components (063b102)

## v0.4.0 — 2026-10-11

renderMarkdown, code roles, font-size scale, standalone reader theme; pins marked 18.0.14 and dompurify 3.4.15

- test(ui): Markdown drops forbidden tags and event handlers (7db91b1)
- fix(presentation): an honest markdown policy, one kit pipeline, dompurify 3.4.15 (23e5bfd)
- feat(presentation): startStandaloneTheme for readers opened without a host (a546305)
- build(deps): pin marked 18.0.14 for the kit (b92e4c3)
- feat(ui): text-fs-1 to text-fs-4 from the font-size tokens (e6007e3)
- feat(presentation): render the code-bg and code-fg roles (6768d16)
- feat(presentation): renderMarkdown, a framework-free sanitizing renderer (2a9a0b8)

## v0.3.0 — 2026-10-11

--radius-lg design token

- feat(presentation): render --radius-lg from the design tokens (339b51e)

## v0.2.1 — 2026-10-11

Regenerated design outputs: AA-compliant light colors and the learn icon

- build(ui): regenerate the icon tables with learn's Lucide glyph (55dc317)
- build(presentation): regenerate tokens.css with the AA-compliant light colors (bb03e9c)
