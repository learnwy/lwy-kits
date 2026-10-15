# Changelog

## Unreleased

Wire contracts generated from Rust; typed daemon errors; extension events in the apps

- feat(LwyDaemon)!: the daemon's wire types are generated from `lwy-wire`
  (`DaemonWire.generated.swift`); the hand-written `ExtensionEntry`, `ExtensionFeatureEntry`,
  `ExtensionSnapshot`, `ExtensionSnapshotFile`, and the private `ScopedToken` are removed. They
  now live in `LwyDaemon`; `ExtensionFeatureEntry.ui` is `FeatureUi`, `ExtensionEntry` gains
  `service`, `ExtensionSnapshotFile.size` is `UInt64`, and the memberwise initializers take every
  required field
- feat(LwyDaemon): `DaemonClientError.daemon(status:_:)` carries a refusal's decoded `ErrorBody`;
  `.code` and `.status` read it; `DaemonClient.check(_:)` maps a whole response
- feat(LwyDaemon): `DaemonClient.events(_:auth:headers:)`, server-sent events over a streaming
  `DaemonTransport` (`standardStream`, `pinnedStream`), parsed by `ServerSentEventParser`
- feat(LwyWorkspace)!: the `lwy.host.v1` wire is generated (`HostWire.generated.swift`);
  `ExtensionHostMethod`, `ExtensionHostCallInit`, and `ExtensionHostCallResult` alias `HostMethod`,
  `HostCallInit`, and `HostCallResult`; `ExtensionHostServices` speaks `HostPresentation` and
  `JSONValue`; `ExtensionHostProtocol.dispatch` answers a `HostReply`, `event` builds a
  `HostEventMessage`, and `answer(_:services:)` answers a parsed request
- feat(LwyWorkspace): hosted pages receive their extension's daemon events
  (`ExtensionHostAttachment.events(for:)`, `ExtensionHostServices.events()`,
  `WebExtensionController.forwardEvents(from:deliver:)`)
- feat(LwyWorkspace): `ClientFeatureGroup` maps to and from the generated `NavGroup`; a test pins
  its order to the contract's
- fix(LwyWorkspace): a registry feature with a `ui` newer than the contract is skipped rather than
  failing the whole registry
- test: every Rust fixture decodes with the generated types; the host's replies and events equal
  the Rust JSON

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
