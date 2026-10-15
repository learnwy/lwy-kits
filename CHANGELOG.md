# Changelog

## Unreleased

- feat(ui): the data layer moves into the kit: `useResource` (typed `failure`, `loading`, `refetch`, timing through `ResourceTimingProvider`), `invalidate`, `useMutation`, `requestJson`/`sendJson`, and `createRequestOwner`/`useRequestOwner`
- feat(ui): `copyText`/`copyImage`/`downloadBlob`/`downloadText` with a host fallback; `ErrorBoundary`, `installErrorCapture`, and `createClientErrorReporter` for `POST /api/diagnostics/client`
- feat(host): `clipboard.write` and `download` in `lwy.host.v1` (`HostContent`, `HostDownloadOutcome`), checked before dispatch; `pageHost()` shares one client per document
- feat(host): the host wire types derive from the generated `lwy-wire` contract; `dispatch` is exhaustive and a parity test feeds Rust-emitted fixtures through client and server
- feat(host): export the generated daemon wire types (`ErrorBody`, `ErrorCode`, extension registry, `ScopedToken`) and `readDaemonError`/`DaemonRequestError`, one reader for every failed daemon response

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
