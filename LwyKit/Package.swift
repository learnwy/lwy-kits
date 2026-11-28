// swift-tools-version: 6.2
// LwyKit — the shared Swift kit of the lwy Mac and iOS apps (lwy-apple).
//
// Libraries are split by **reason to change**:
//
//   LwyCore       Pure value types, formatting, settings storage, `LwyLog` (per-subsystem
//                 `os.Logger` under a codes-and-counts privacy rule), the injected clock
//                 (`LwyClock`), the one Keychain store (`KeychainStore`), and the generated
//                 country reference table (`Country.all`, from lwy-design), and the person-wide
//                 regional preferences validated against it (`RegionalSettings`). Zero dependencies.
//   LwyI18n       Localization mechanics: `L.key` / `L.string`, `AppLanguage`, locale application.
//                 It holds no strings; a product registers the bundle of its own catalog with
//                 `L.register(bundle:)` at startup.
//   LwyDesign     Theme, palette, generated design tokens and icons (`Tokens.swift`, `AppIcon.swift`
//                 from lwy-design), and `EmbeddedPresentation`.
//   LwyUI         Shared views: presentation settings, error presentation (`UserFacingError`),
//                 the status view, the page frame, and the bundled reader.
//   LwyDaemon     The one daemon HTTP client: path and boundary grammar, bearer, timeouts, typed
//                 errors, JSON decoding, the same-origin redirect guard, and the optional TLS pin.
//   LwyWorkspace  The shell: feature registration, the registry over an injected catalog,
//                 navigation, the session, the workspace view, and `ShellFeatures` (settings).
//
// The kit depends on no product. Products register their features, catalog, strings, and
// session attachments; they never reach into these targets' internals.
//
// The package lives in `LwyKit/` rather than at the repository root because SwiftPM names a
// path dependency after its directory: at `libs/apple` it would be `apple`, the same identity as
// lwy's own `clients/apple` package, and the two could not appear in one dependency graph.
import PackageDescription

let package = Package(
    name: "LwyKit",
    // The test catalog's source language; products choose their own.
    defaultLocalization: "en",
    platforms: [.macOS(.v14), .iOS(.v17), .visionOS(.v2), .tvOS(.v17)],
    products: [
        .library(name: "LwyCore", targets: ["LwyCore"]),
        .library(name: "LwyI18n", targets: ["LwyI18n"]),
        .library(name: "LwyDesign", targets: ["LwyDesign"]),
        .library(name: "LwyUI", targets: ["LwyUI"]),
        .library(name: "LwyDaemon", targets: ["LwyDaemon"]),
        .library(name: "LwyWorkspace", targets: ["LwyWorkspace"]),
    ],
    targets: [
        .target(name: "LwyCore"),
        .target(name: "LwyI18n"),
        .target(name: "LwyDesign", dependencies: ["LwyCore", "LwyI18n"]),
        .target(name: "LwyUI", dependencies: ["LwyCore", "LwyI18n", "LwyDesign"]),
        .target(name: "LwyDaemon", dependencies: ["LwyCore"]),
        .target(name: "LwyWorkspace", dependencies: ["LwyCore", "LwyI18n", "LwyDesign", "LwyUI", "LwyDaemon"]),
        // A small synthetic string catalog for the kit's own tests; not a product.
        .target(name: "LwyTestStrings", dependencies: ["LwyI18n"], resources: [.process("Resources")]),
        .testTarget(name: "LwyCoreTests", dependencies: ["LwyCore"]),
        .testTarget(name: "LwyI18nTests", dependencies: ["LwyI18n", "LwyTestStrings"]),
        .testTarget(name: "LwyDesignTests", dependencies: ["LwyCore", "LwyDesign", "LwyTestStrings"]),
        .testTarget(name: "LwyUITests", dependencies: ["LwyUI", "LwyDesign"]),
        .testTarget(name: "LwyDaemonTests", dependencies: ["LwyDaemon"]),
        .testTarget(name: "LwyWorkspaceTests", dependencies: ["LwyCore", "LwyWorkspace", "LwyUI", "LwyDaemon", "LwyTestStrings"]),
    ]
)
