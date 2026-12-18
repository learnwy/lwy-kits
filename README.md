# lwy-apple

The shared Swift kit for the lwy Mac and iOS apps is one SwiftPM package, `LwyKit`. It contains the values, localization mechanics, design vocabulary, shared views, and workspace shell every product uses.

The kit holds mechanisms and vocabularies only. It never holds product features, catalogs, wording, or personal or organizational content. It depends on `lwy-standards` (SwiftFormat, SwiftLint) and `lwy-design` (tokens and icons); it never depends on a product.

Products consume it by path. The composition root mounts it at `libs/apple`, next to the products (`lwy/code`, `self/code`, `work/code`), `libs/standards`, and `libs/design`.

## Glossary

- **Kit** — `LwyKit`, the product-neutral Swift package and its libraries; it supplies mechanisms and vocabularies, not product content.
- **Catalog** — `ClientFeatureCatalog`, the product-provided feature IDs with navigation groups and catalog order.
- **Client session attachment** — `ClientSessionAttachment`, the per-session owner for transport clients, pairings, and other product state; it receives connection replacements and disconnects.
- **Embedded presentation hint** — the `EmbeddedPresentation` grammar and navigation policy for bundled HTML or embedded content.
- **Wire contract** — the generated Swift/Rust JSON types and fixtures for daemon, host, and offline-cache payloads.
- **Shrinking baseline** — `.swiftlint-baseline.json`, which carries existing findings while entries are removed when fixed and never added.
- **i18n key contract** — `LwyKit/i18n/keys.json` and generated `LwyI18n/LwyKitStringKey.swift`; every lookup key is declared, and product catalogs supply its text.
- **DocC archive** — the `make docs` output for every library in `build-docc/`; warnings fail, and archives are never indexed and ignored.

## Libraries

### `LwyCore`

- Value types and formatting; instance and window identity; `AppSettings` and its storage.
- `LwyLog`: an `os.Logger` per subsystem and category. `LwyLog.kit` is for the kit, `LwyLog.app` for an app bundle and its bundle identifier. The privacy rule allows only static event names, error codes, and counts.
- Clock support: `LwyClock` with `now` and monotonic `uptime`, `SystemClock`, and `FixedClock` for tests.
- `KeychainStore`, the one Keychain store described below.
- Generated country reference data: `Country.all`, `Country.find(_:)`, `Country.of(timeZone:)`, and `localizedName(in:)` from `Locale`.

### `LwyI18n`

- `L.key` / `L.string` over a registered bundle (`L.register(bundle:)`).
- `AppLanguage`.
- No strings.

### `LwyDesign`

- `AppTheme`, `AppPalette`, `AppLayout`, `appPresentation()`, and `EmbeddedPresentation`.
- `TokenStyle`: `.foregroundStyle(.token(.crit))` resolves a token role against the drawing color scheme.
- Generated `Tokens.swift` (`LwyTokens`, `TokenRole`) and `AppIcon.swift`.

### `LwyUI`

- `LwyPageFrame`: a segmented section picker appears only for two or more `LwyPageSection`s; there is no title under the shell's heading; selection is bound or kept per feature in `SceneStorage`.
- `SettingsView` covers theme, palette, layout, and language.
- Error presentation is described below.
- `ConnectFirstView` is the status view; the product passes the wording.
- `BundledReaderView` / `BundledReaderController` present a bundled HTML document under the `EmbeddedPresentation` hint and navigation policy, with no persistent website data.

### `LwyDaemon`

- `DaemonClient` is the one HTTP client for the lwy Node and keeps the `LwyDaemon` / `DaemonClient` compatibility names.
- Paths are relative only and contain no dot segments; `?boundary=` matches the web `useApi`.
- Authentication includes `DaemonAuth` (session credential, explicit bearer, none), a revocable `DaemonCredential`, timeouts, and JSON decoding.
- Typed errors are `DaemonClientError`s. A refusal whose body is the Node's `ErrorBody` is `.daemon(status:_:)`, so callers branch on its `ErrorCode`; `.code` and `.status` read either form.
- `events(_:)` opens a server-sent event stream through `ServerSentEventParser` and `ServerSentEvent`, under the same grammar, guard, and pin, without reconnecting.
- `DaemonTransport` never follows a redirect to another origin (`RedirectPolicy`). With a `TLSPin`, it trusts only the pinned certificate.
- Failures are logged as codes only. The `no_raw_url_session` SwiftLint rule rejects a `URLSession` call anywhere else.
- The Node wire types (`ErrorBody`, `ErrorCode`, `ExtensionEntry`, `ExtensionFeatureEntry`, `ExtensionService`, `ExtensionSnapshot`, `ScopedToken`, `ExtensionEvent`, `NavGroup`, `FeatureUi`) are generated in `DaemonWire.generated.swift`.

### `LwyWorkspace`

- `ClientFeature` contains a catalog title, an `AppIcon`, and a group.
- `ClientFeatureGroup` uses the generated `NavGroup` in its order, then `workspace`, the group for a manifest group this client does not know.
- `ClientFeatureCatalog`, `ClientFeatureRegistry`, `ClientSession` with `ClientSessionAttachment` and `KeychainCredentialStore`, and `ClientWorkspaceView`.
- `ShellFeatures` provides settings in the Device group.
- Error readings include the `DaemonClientError` readings per `ErrorCode` using the web app's wording, plus `ClientSessionError`.
- Extension host support: `ExtensionHostAttachment`, `WebExtensionView`, and `ExtensionCache`.
- `ExtensionCache` stores offline bundles content-addressed under `<root>/bundles/<hash>/` beside `registry.json`. Every feature with that snapshot hash shares the bundle, and pruning removes hashes not named by the last registry.
- The extension web view shows a page's `alert`/`confirm`/`prompt` as native dialogs (`WebDialog`), with buttons from `workspace.dialogOK` / `workspace.dialogCancel`.
- Extension daemon events are forwarded to the page as host events through `ExtensionHostAttachment.events(for:)`: the scoped token is in `?token=`, re-minted on 401, with backoff of 1–30 s, at most eight consecutive failures, and ending with the page or connection.
- The `lwy.host.v1` wire (`HostMethod`, `HostRequest`, `HostReply`, `HostEventMessage`, `HostCallInit`, `HostCallResult`, `HostPresentation`, `JSONValue`) is generated in `HostWire.generated.swift`.
- `ExtensionHostMethod`, `ExtensionHostCallInit`, and `ExtensionHostCallResult` remain as aliases.

## Consume the kit

The package lives in `LwyKit/`, not at the repository root. SwiftPM names a path dependency after its directory, and `libs/apple` would collide with lwy's own `clients/apple` package.

```swift
// Package.swift of a product package two levels below the composition root
.package(path: "../../libs/apple/LwyKit"),
// …
.product(name: "LwyWorkspace", package: "LwyKit"),
```

XcodeGen declares it the same way (`packages: LwyKit: path: ../../libs/apple/LwyKit`).

A product supplies what the kit deliberately does not own:

- **Strings.** Register the bundle holding the product's `Localizable.xcstrings` once at startup, before any feature builds a localized title: `L.register(bundle: .module)` from the product's own target (lwy's `LwyStrings.register()` in each app's `init`). Kit views use keys from that catalog (`workspace.*`, `settings.*`, `theme.*`, `palette.*`, `layout.*`, `language.*`, `error.*`, `conn.*`; the full list is `LwyKit/i18n/keys.json`).
- **The catalog.** Pass a `ClientFeatureCatalog` (ids with navigation group, in catalog order) to `ClientFeatureRegistry(features:catalog:)` and `ClientWorkspaceView(features:catalog:)`. A catalog id takes the catalog's group and order; any other id keeps its registered group and follows in registration order.
- **Built-ins and features.** A product scene registers `ShellFeatures.settings(title:content:)` beside its own built-ins and its host's features; feature pages arrive as hosted extensions.
- **Its own errors' wording.** A product error conforms to `UserFacingErrorConvertible` with its catalog's keys; any other error reads as the generic title with its code.
- **The connection form.** `ClientWorkspaceView(connectionPlacement:)` chooses where endpoint and token are entered. `.sheet` (the default) keeps a header button that presents the form. `.settingsFeature` removes that button: the product's settings view embeds `ClientConnectionSettings(session:)` and shows it when `session.connectionSettingsRequested` is set, then calls `clearConnectionSettingsRequest()`. Either way, a feature that needs the daemon shows a notice while disconnected or after the registry refuses the token (401), and its button opens the form.
- **Session state.** Transport clients, pairings, and other per-session product state are `ClientSessionAttachment`s: `session.attachment(MyState.self)` creates one per session, and the session tells it about each connection change (a replacement, or `nil` on disconnect).

## Foundations

Each foundation has one owner here and a SwiftLint rule in `.swiftlint.yml`, mirrored by every product, that rejects the raw form it replaces.

- **Error presentation** — `UserFacingError(error, fallback:)` produces title and message from the catalog and a diagnostic code; `UserFacingErrorConvertible` supports typed errors. Display with `ErrorBanner`, `InlineErrorText`, or `.errorAlert($error)`. Rule: `no_localized_description` (`localizedDescription`, `String(describing: error)`).
- **Keychain** — `KeychainStore(service:accessibility:)` exposes `read`/`write`/`delete(account:)` and uses the data-protection keychain with an explicit `KeychainAccessibility`. Without the keychain entitlement (unsigned builds, `swift test`), it falls back to the legacy keychain. An item left in the legacy keychain by an earlier build moves to the data-protection keychain on first read; the legacy copy is deleted only after that write succeeds. There is one implementation.
- **Clock** — `LwyClock` (`now`, `uptime`), `SystemClock`, and `FixedClock`. Rule: `no_ambient_clock` (`Date()`, `Date.now`, a `Date = .now` default, `systemUptime`) outside `LwyCore/clock/`, tests, and app entry files.
- **Time formatting** — `Fmt.relative(_:clock:locale:)` is measured from an injected `LwyClock`; `Fmt.absolute(_:locale:timeZone:)` and `Fmt.time(_:locale:timeZone:)` both name the time zone; `Fmt.bytes(_:locale:)` formats bytes. Rule: `no_relative_time_format` (`.formatted(.relative`, `RelativeDateTimeFormatter`, `style: .relative`/`.offset`/`.timer`, `relativeTo: Date()`/`.now`) outside `LwyCore/Fmt.swift` and tests. `make lint-rules` lints `lint-fixtures/`.
- **Tokens** — `LwyTokens.Space` / `Radius` / `FontSize`, `.token(_:)`, and `AppIcon`. Rules: `no_literal_font_size`, `no_literal_spacing` (`spacing: 0` allowed), `no_literal_corner_radius`, and `no_raw_color` (named and literal colors; `.primary`/`.secondary` allowed). Frame sizes are layout and are not checked.
- **Logging** — `LwyLog.kit` / `LwyLog.app` and `LwyLog.code(of:)`. Rules: `no_log_subsystem_literal` and `no_empty_catch`.

## Generated files and wire contracts

The following rendered files must never be edited:

- `LwyKit/Sources/LwyDesign/design-tokens/Tokens.swift`
- `LwyKit/Sources/LwyDesign/design-icons/AppIcon.swift`
- `LwyKit/Sources/LwyCore/countries/Countries.generated.swift`

They are rendered by lwy-design's `lwy-design-gen` from `design/tokens.json`, `design/icons.json`, and `design/countries.json`. After bumping `libs/design`, run `make generate`; it runs `cargo run --manifest-path ../design/Cargo.toml --bin lwy-design-gen`. `GeneratedFilesTests` fails until each committed file equals a fresh render.

Wire contracts come the same way from lwy-design's `lwy-wire` crate (`lwy-wire-gen`):

- `LwyDaemon/DaemonWire.generated.swift`
- `LwyWorkspace/extensions/HostWire.generated.swift`
- `LwyWorkspace/extensions/OfflineCacheWire.generated.swift` — the offline cache layout `ExtensionCache` shares with lwy's installer.
- Fixtures: `LwyKit/Fixtures/daemon-wire.json`, `host-wire.json`, and `offline-cache-wire.json`, containing the values as Rust serializes them.

The kit tests decode every fixture with the generated types, check that host replies and events encode to the Rust JSON, verify that dispatch handles exactly `HostMethod.allCases`, and verify that `ExtensionCache` places a bundle, its staging copy, and the registry where the Rust paths say. SwiftFormat and SwiftLint skip `*.generated.swift`.

## Gates and DocC

```sh
make check   # .editorconfig parity, i18n-check, SwiftFormat --lint, SwiftLint --strict (with .swiftlint-baseline.json), swift test, make docs
make docs    # DocC archive of every library into build-docc/ (warnings fail; never indexed, ignored)
```

Each library has a documentation catalog (`Sources/<Library>/<Library>.docc`) with its landing page. `make docs` builds archives from SwiftPM's symbol graphs with the toolchain's `docc`, so no package plugin is needed. Open one with:

```sh
xcrun docc preview LwyKit/Sources/LwyUI/LwyUI.docc --additional-symbol-graph-dir build-docc/graphs/LwyUI
```

`swift test` needs `cargo` for the freshness test. Versions are annotated tags (`v<major>.<minor>.<patch>`). A breaking change lands in two steps: add the new API, migrate every product, then remove the old one.

## Cancel hosted daemon calls

`lwy.host.v1` accepts an additive `cancel` message with the original request `id` and `callKey`. Keys are opaque, at most 80 printable ASCII bytes, and never HTTP fields or stored identities. Updated hosts echo the optional key; legacy callers keep their existing arguments. Older hosts ignore cancellation and provide local reply suppression only, so remote cancellation requires updated web/native hosts together with the page kit.

`ExtensionHostAttachment.callOwner` owns execution capacity across controllers, views, and connections. A controller retires only its document generation on navigation or detach. A held handler keeps its charge until settlement; another controller sharing the attachment cannot refill the budget. Standalone controller services may supply their own shared `callOwner`.

Final owner close is terminal: it revokes delivery and requests cancellation without claiming to force a noncooperative Task to finish. The default cap is 64 executing calls; the cancellation deadline is 60 seconds. Actual HTTP stays in `DaemonClient`/`DaemonTransport`, whose optional `URLSession` configuration supports isolated protocol adapters without changing the default shared sessions. Requests from subframes cannot enter the native controller bridge.

A retained native controller also reloads an unchanged page URL when connection replacement revoked its generation. Normal same-page updates therefore recover after a token change or same-origin disconnect/reconnect. The attachment execution owner remains the same: cancelled old calls retain capacity until actual settlement and cannot deliver into the reloaded page.
