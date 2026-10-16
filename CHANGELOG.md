# Changelog

## v0.7.0 — 2026-10-16

LwyDaemon, error presentation, KeychainStore, LwyClock, generated wire types, offline cache layout from lwy-wire

- docs(changelog): notes for v0.7.0 (5abe1cf)
- feat(workspace): offline cache paths from the generated lwy-wire layout (b9468c2)
- docs: match the code after the foundations work (aada441)
- refactor(extensions): UserFacingError, LwyLog.kit, and typed icons; exemptions removed (0b4f6f2)
- feat: Apple foundations — error presentation, one Keychain store, clock, tokens, logging (9ff5951)
- feat(i18n): typed kit string keys from a contract; i18n gates on (a89beaa)
- feat: generated wire types; host bridge events in the apps (880545c)
- feat(daemon): LwyDaemon, the one daemon HTTP client; native web dialogs (0c0a52a)
- chore: license under GPL-3.0-only (42aef28)
- feat(workspace): three-column split view — groups | items | page (bbcdc74)
- feat(workspace): content-addressed offline cache; settings in the Device group (49d3c5d)
- feat(ui): LwyPageFrame with the tabs-only-for-two-or-more rule (2045dd2)
- feat(workspace): research navigation group (54449f4)
- feat(workspace): connection form as settings content, refused-token notice (096db07)
- feat(workspace): verify the connection before using it (28eaf19)
- docs(agents): trailer names the agent, its model, and the address (b568488)
- feat(workspace): a host can keep the connection in a credential store (bf3c6a2)
- feat(workspace): say when the extension registry could not be loaded (209858c)
- fix(workspace): extension host survives reconnects and restarts (52fafbe)
- feat(workspace): host daemon-routed extension features (61534de)
- feat(workspace): cache offline extension bundles by content hash (bd69008)
- feat(workspace): host web extensions from the daemon registry (f4ad00a)

### v0.7.0 notes

Kit primitives (lwy arch/23 step 4): error presentation, one Keychain store, an injected clock,
token and logging lints

- feat(LwyUI): `UserFacingError` (catalog title and message, a diagnostic code),
  `UserFacingErrorConvertible`, and its presentations `ErrorBanner`, `InlineErrorText`, and
  `.errorAlert(_:)`; `DaemonClientError` (per `ErrorCode`, the console's wording) and
  `ClientSessionError` conform in `LwyWorkspace`; the kit contract gains `error.*`
- feat(LwyCore): `KeychainStore` (data-protection keychain, explicit `KeychainAccessibility`,
  legacy-keychain fallback without the entitlement, legacy items moved on read);
  `KeychainCredentialStore` uses it with the same item and accessibility
- feat(LwyCore): `LwyClock`, `SystemClock`, `FixedClock`; `Fmt.relative(_:to:)` measures from
  the given reference (it ignored it before)
- feat(LwyCore): `LwyLog.kit` and `LwyLog.app`; the daemon client logs refusals as codes only
  (it logged the error's description, which could carry a refusal's message)
- feat(lint): `no_localized_description`, `no_ambient_clock`, `no_log_subsystem_literal`,
  `no_empty_catch`, `no_literal_font_size`, `no_literal_spacing`, `no_literal_corner_radius`,
  `no_raw_color`; the extension host is exempt from the error and logging rules until its
  pending change lands
- feat(LwyDesign): `AppIcon.sun` and `AppIcon.moon` (lwy-design `icons.json`)
- refactor(LwyWorkspace): `ExtensionCache` takes its layout from the generated
  `OfflineCacheWire` (lwy-wire `offline_cache`), shared with lwy's installer, with a parity test
  over `Fixtures/offline-cache-wire.json`
- feat(LwyWorkspace)!: `ClientFeature.icon` is non-optional and `group` is required; the
  string-symbol initializer `ClientFeature(id:aliases:title:systemImage:…)` is removed;
  `systemImage` is derived from the icon
- feat!: removed the dead developer-tool surface (`ShellFeatures.tools(drafts:)`,
  `UtilitiesDrafts`, `UtilitiesView`, `UtilityToolView`, `DeveloperTool`, the eight tool views,
  their logic in `LwyCore` (`Utility*`, `JSONRepairer`), and the `utilities.*` contract keys),
  `RequestFailedBanner` (use `ErrorBanner`), and the `Icon` string constants (use `AppIcon`);
  the tools are a hosted web extension

Wire contracts generated from Rust; typed daemon errors; extension events in the apps

- feat(LwyWorkspace)!: `ExtensionHostServices` gains `clipboardWrite(content:)` and
  `download(name:content:)` for the host methods `clipboard.write` and `download`; the
  attachment answers them through `HostSystemEffects` (the system pasteboard, a save panel on
  macOS, a share sheet on iOS), injectable for tests. Content and file names are checked by the
  dispatcher before a service runs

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

Recorded from the commits since v0.6.0:

- feat(daemon): `LwyDaemon`, the one daemon HTTP client; native web dialogs (0c0a52a)
- feat(i18n): typed kit string keys from a contract; the i18n lints on (a89beaa)
- feat(workspace): host web extensions from the daemon registry (f4ad00a) and daemon-routed
  extension features (61534de); the extension host survives reconnects and restarts (52fafbe);
  say when the extension registry could not be loaded (209858c)
- feat(workspace): a content-addressed offline cache of extension bundles (bd69008, 49d3c5d);
  settings in the Device group
- feat(workspace): a three-column split view, groups | items | page (bbcdc74); a research
  navigation group (54449f4)
- feat(ui): `LwyPageFrame`, with tabs only for two or more pages (2045dd2)
- feat(workspace): verify the connection before using it (28eaf19); the connection form as
  settings content, with a refused-token notice (096db07); a host can keep the connection in a
  credential store (bf3c6a2)
- chore: license under GPL-3.0-only (42aef28)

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
