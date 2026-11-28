# lwy-apple

The shared Swift kit for the lwy Mac and iOS apps: one SwiftPM package, `LwyKit`, with the
values, localization mechanics, design vocabulary, shared views, and workspace shell every
product uses. It holds mechanisms and vocabularies only, never product features, catalogs,
wording, or personal or organizational content. It depends on `lwy-standards` (SwiftFormat,
SwiftLint) and `lwy-design` (tokens and icons); it never depends on a product.

It is consumed by path: the composition root mounts it at `libs/apple`, next to the products
(`lwy/code`, `self/code`, `work/code`), `libs/standards`, and `libs/design`.

## Libraries

| Library | Contents |
| --- | --- |
| `LwyCore` | Value types and formatting, instance and window identity, `AppSettings` and its storage, `LwyLog` (an `os.Logger` per subsystem and category: `LwyLog.kit` for the kit, `LwyLog.app` for an app bundle, its bundle identifier; the privacy rule allows only static event names, error codes, and counts), the clock (`LwyClock` with `now` and the monotonic `uptime`; `SystemClock`, and `FixedClock` for tests), and `KeychainStore`, the one Keychain store (below); the generated country reference table `Country.all` with `Country.find(_:)`, `Country.of(timeZone:)`, and `localizedName(in:)` from `Locale` |
| `LwyI18n` | `L.key` / `L.string` over a registered bundle (`L.register(bundle:)`), `AppLanguage`; no strings |
| `LwyDesign` | `AppTheme`, `AppPalette`, `AppLayout`, `appPresentation()`, `EmbeddedPresentation`, `TokenStyle` (`.foregroundStyle(.token(.crit))`: a token role resolved against the drawing color scheme), and the generated `Tokens.swift` (`LwyTokens`, `TokenRole`) and `AppIcon.swift` |
| `LwyUI` | `LwyPageFrame` (the page rule: a segmented section picker only for two or more `LwyPageSection`s, no title under the shell's heading, selection bound or kept per feature in `SceneStorage`), `SettingsView` (theme, palette, layout, language), error presentation (below), the status view `ConnectFirstView` (the product passes the wording), and `BundledReaderView` / `BundledReaderController` (a bundled HTML document under the `EmbeddedPresentation` hint and navigation policy, no persistent website data) |
| `LwyDaemon` | `DaemonClient`, the one HTTP client for the lwy Node (keeping the `LwyDaemon` / `DaemonClient` compatibility names): relative paths only (no dot segments), `?boundary=` like the web `useApi`, `DaemonAuth` (session credential, explicit bearer, none), a revocable `DaemonCredential`, timeouts, JSON decoding, and typed `DaemonClientError`s (a refusal whose body is the Node's `ErrorBody` is `.daemon(status:_:)`, so a caller branches on its `ErrorCode`; `.code` and `.status` read either form); `events(_:)` opens a server-sent event stream (`ServerSentEventParser`, `ServerSentEvent`) under the same grammar, guard, and pin, without reconnecting; `DaemonTransport` never follows a redirect to another origin (`RedirectPolicy`) and, with a `TLSPin`, trusts only the pinned certificate. Failures are logged as codes only. The `no_raw_url_session` SwiftLint rule rejects a `URLSession` call anywhere else. The Node's wire types (`ErrorBody`, `ErrorCode`, `ExtensionEntry`, `ExtensionFeatureEntry`, `ExtensionService`, `ExtensionSnapshot`, `ScopedToken`, `ExtensionEvent`, `NavGroup`, `FeatureUi`) are generated (`DaemonWire.generated.swift`) |
| `LwyWorkspace` | `ClientFeature` (a catalog title, an `AppIcon`, and a group), `ClientFeatureGroup` (the generated `NavGroup` in its order, then `workspace`, the group of a manifest group this client does not know), `ClientFeatureCatalog`, `ClientFeatureRegistry`, `ClientSession` with `ClientSessionAttachment` and `KeychainCredentialStore`, `ClientWorkspaceView`, `ShellFeatures` (settings, in the Device group), the error readings of `DaemonClientError` (per `ErrorCode`, the web app's wording) and `ClientSessionError`, and the extension host (`ExtensionHostAttachment`, `WebExtensionView`, and `ExtensionCache`: offline bundles content-addressed under `<root>/bundles/<hash>/` beside `registry.json`, shared by every feature with that snapshot hash, pruned to the hashes the last registry names); the extension web view shows a page's `alert`/`confirm`/`prompt` as native dialogs (`WebDialog`, buttons from `workspace.dialogOK`/`workspace.dialogCancel`) and forwards the extension's daemon events to the page as host events (`ExtensionHostAttachment.events(for:)`: scoped token in `?token=`, re-minted on 401, backoff 1–30 s, at most eight consecutive failures, ended with the page or the connection). The `lwy.host.v1` wire (`HostMethod`, `HostRequest`, `HostReply`, `HostEventMessage`, `HostCallInit`, `HostCallResult`, `HostPresentation`, `JSONValue`) is generated (`HostWire.generated.swift`); `ExtensionHostMethod`, `ExtensionHostCallInit`, and `ExtensionHostCallResult` remain as aliases |

## Consume the kit

The package lives in `LwyKit/`, not at the repository root: SwiftPM names a path dependency
after its directory, and `libs/apple` would collide with lwy's own `clients/apple` package.

```swift
// Package.swift of a product package two levels below the composition root
.package(path: "../../libs/apple/LwyKit"),
// …
.product(name: "LwyWorkspace", package: "LwyKit"),
```

XcodeGen declares it the same way (`packages: LwyKit: path: ../../libs/apple/LwyKit`).

A product supplies what the kit deliberately does not own:

- **Strings.** Register the bundle that holds the product's `Localizable.xcstrings` once at
  startup, before any feature builds a localized title: `L.register(bundle: .module)` from the
  product's own target (lwy's `LwyStrings.register()` in each app's `init`). The kit's views use
  keys from that catalog (`workspace.*`, `settings.*`, `theme.*`, `palette.*`, `layout.*`,
  `language.*`, `error.*`, `conn.*`; the full list is `LwyKit/i18n/keys.json`).
- **The catalog.** Pass a `ClientFeatureCatalog` (ids with their navigation group, in catalog
  order) to `ClientFeatureRegistry(features:catalog:)` and `ClientWorkspaceView(features:catalog:)`.
  A catalog id takes the catalog's group and order; any other id keeps its registered group and
  follows in registration order.
- **Built-ins and features.** A product's scene registers `ShellFeatures.settings(title:content:)`
  beside its own built-ins and its host's features; feature pages arrive as hosted extensions.
- **Its own errors' wording.** A product error conforms to `UserFacingErrorConvertible` with its
  catalog's keys; any other error reads as the generic title with its code.
- **The connection form.** `ClientWorkspaceView(connectionPlacement:)` chooses where the
  endpoint and token are entered. `.sheet` (the default) keeps a header button that presents the
  form. `.settingsFeature` removes that button: the product's settings view embeds
  `ClientConnectionSettings(session:)` and shows it when `session.connectionSettingsRequested`
  is set, then calls `clearConnectionSettingsRequest()`. Either way, a feature that needs the
  daemon shows a notice while disconnected or after the registry refuses the token (401), and
  its button opens the form.
- **Session state.** Transport clients, pairings, and other per-session product state are
  `ClientSessionAttachment`s: `session.attachment(MyState.self)` creates one per session and the
  session tells it about each connection change (a replacement, or `nil` on disconnect).

## Foundations

Each foundation has one owner here and a SwiftLint rule (in `.swiftlint.yml`, mirrored by every
product) that rejects the raw form it replaces:

| Foundation | API | Rule |
| --- | --- | --- |
| Error presentation | `UserFacingError(error, fallback:)` → title and message from the catalog, a diagnostic code; `UserFacingErrorConvertible` for a typed error; shown by `ErrorBanner`, `InlineErrorText`, or `.errorAlert($error)` | `no_localized_description` (`localizedDescription`, `String(describing: error)`) |
| Keychain | `KeychainStore(service:accessibility:)` with `read`/`write`/`delete(account:)`: the data-protection keychain with an explicit `KeychainAccessibility`; without the keychain entitlement (unsigned builds, `swift test`) it falls back to the legacy keychain; an item an earlier build left in the legacy keychain moves to the data-protection keychain on its first read, and the legacy copy is deleted only after that write succeeded | — (one implementation) |
| Clock | `LwyClock` (`now`, `uptime`), `SystemClock`, `FixedClock` | `no_ambient_clock` (`Date()`, `Date.now`, a `Date = .now` default, `systemUptime`) outside `LwyCore/clock/`, tests, and app entry files |
| Time formatting | `Fmt.relative(_:clock:locale:)` (measured from an injected `LwyClock`), `Fmt.absolute(_:locale:timeZone:)` and `Fmt.time(_:locale:timeZone:)` (both name the time zone), `Fmt.bytes(_:locale:)` | `no_relative_time_format` (`.formatted(.relative`, `RelativeDateTimeFormatter`, `style: .relative`/`.offset`/`.timer`, `relativeTo: Date()`/`.now`) outside `LwyCore/Fmt.swift` and tests; `make lint-rules` lints `lint-fixtures/` |
| Tokens | `LwyTokens.Space`/`Radius`/`FontSize`, `.token(_:)`, `AppIcon` | `no_literal_font_size`, `no_literal_spacing` (`spacing: 0` allowed), `no_literal_corner_radius`, `no_raw_color` (named and literal colors; `.primary`/`.secondary` allowed); frame sizes are layout and not checked |
| Logging | `LwyLog.kit` / `LwyLog.app`, `LwyLog.code(of:)` | `no_log_subsystem_literal`, `no_empty_catch` |

## Generated files

`LwyKit/Sources/LwyDesign/design-tokens/Tokens.swift`,
`LwyKit/Sources/LwyDesign/design-icons/AppIcon.swift`, and
`LwyKit/Sources/LwyCore/countries/Countries.generated.swift` are rendered by lwy-design's
`lwy-design-gen` from `design/tokens.json`, `design/icons.json`, and `design/countries.json`. Never edit them: after
bumping `libs/design`, run `make generate` (it runs `cargo run --manifest-path
../design/Cargo.toml --bin lwy-design-gen`), and `GeneratedFilesTests` fails until each committed
file equals a fresh render.

The wire contracts come the same way from lwy-design's `lwy-wire` crate (`lwy-wire-gen`):
`LwyDaemon/DaemonWire.generated.swift`, `LwyWorkspace/extensions/HostWire.generated.swift`,
`LwyWorkspace/extensions/OfflineCacheWire.generated.swift` (the offline cache layout
`ExtensionCache` shares with lwy's installer), and the fixtures `LwyKit/Fixtures/daemon-wire.json`,
`host-wire.json`, and `offline-cache-wire.json`, the values as Rust serializes them. The kit's
tests decode every fixture with the generated types, and check that the host's replies and
events encode to the Rust JSON, that dispatch handles exactly `HostMethod.allCases`, and that
`ExtensionCache` places a bundle, its staging copy, and the registry where the Rust paths say. SwiftFormat and SwiftLint skip `*.generated.swift`.

## Gates

```sh
make check   # .editorconfig parity, i18n-check, SwiftFormat --lint, SwiftLint --strict (with .swiftlint-baseline.json), swift test, make docs
make docs    # DocC archive of every library into build-docc/ (warnings fail; never indexed, ignored)
```

Each library has a documentation catalog (`Sources/<Library>/<Library>.docc`) with its landing
page. `make docs` builds the archives from SwiftPM's symbol graphs with the toolchain's `docc`,
so no package plugin is needed; open one with `xcrun docc preview
LwyKit/Sources/LwyUI/LwyUI.docc --additional-symbol-graph-dir build-docc/graphs/LwyUI`.

`swift test` needs `cargo` for the freshness test. Versions are annotated tags
(`v<major>.<minor>.<patch>`); a breaking change lands in two steps (add the new API, migrate
every product, remove the old one).


## Cancel hosted daemon calls

`lwy.host.v1` accepts an additive `cancel` message with the original request `id` and
`callKey`. Keys are opaque, at most 80 printable ASCII bytes, and never HTTP fields or stored
identities. Updated hosts echo the optional key; legacy callers keep their existing arguments.
Older hosts ignore cancellation and provide local reply suppression only, so remote cancellation
requires updated web/native hosts together with the page kit.

`ExtensionHostAttachment.callOwner` owns execution capacity across controllers, views and
connections. A controller retires only its document generation on navigation or detach. A held
handler keeps its charge until settlement; another controller sharing the attachment cannot
refill the budget. Standalone controller services may supply their own shared `callOwner`.
Final owner close is terminal, revokes delivery and requests cancellation without claiming to
force a noncooperative Task to finish. The default cap is 64 executing calls; the cancellation
deadline is 60 seconds. Actual HTTP stays in DaemonClient/DaemonTransport, whose optional
URLSession configuration supports isolated protocol adapters without changing the default shared
sessions. Requests from subframes cannot enter the native controller bridge.

A retained native controller also reloads an unchanged page URL when connection replacement
revoked its generation. Normal same-page updates therefore recover after a token change or
same-origin disconnect/reconnect. The attachment execution owner remains the same: cancelled
old calls retain capacity until actual settlement, and cannot deliver into the reloaded page.
