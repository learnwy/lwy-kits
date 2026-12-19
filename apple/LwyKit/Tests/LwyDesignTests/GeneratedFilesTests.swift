#if os(macOS)
import Foundation
import Testing

/// `Tokens.swift` and `AppIcon.swift` (lwy-design-gen), and the wire contracts with their decode
/// fixtures (lwy-wire-gen, from the Rust contract types), are lwy-design output; their bytes
/// belong to the generators in the sibling checkout `../design` (the composition mounts both
/// under `libs/`), and each committed copy must equal a fresh render (`make generate`).
@Suite("Generated design files are fresh")
struct GeneratedFilesTests {
    /// `[generator binary, output, path relative to LwyKit]` for every generated file.
    static let outputs = [
        ("lwy-design-gen", "swift", "Sources/LwyDesign/design-tokens/Tokens.swift"),
        ("lwy-design-gen", "icons-swift", "Sources/LwyDesign/design-icons/AppIcon.swift"),
        ("lwy-design-gen", "countries-swift", "Sources/LwyCore/countries/Countries.generated.swift"),
        ("lwy-wire-gen", "daemon-swift", "Sources/LwyDaemon/DaemonWire.generated.swift"),
        ("lwy-wire-gen", "host-swift", "Sources/LwyWorkspace/extensions/HostWire.generated.swift"),
        ("lwy-wire-gen", "daemon-fixtures", "Fixtures/daemon-wire.json"),
        ("lwy-wire-gen", "host-fixtures", "Fixtures/host-wire.json"),
        ("lwy-wire-gen", "offline-cache-swift", "Sources/LwyWorkspace/extensions/OfflineCacheWire.generated.swift"),
        ("lwy-wire-gen", "offline-cache-fixtures", "Fixtures/offline-cache-wire.json"),
    ]

    private static let kit = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent() // LwyDesignTests
        .deletingLastPathComponent() // Tests
        .deletingLastPathComponent() // LwyKit

    @Test("Each committed file equals a fresh render", arguments: outputs)
    func committedEqualsFresh(binary: String, output: String, path: String) throws {
        let directory = FileManager.default.temporaryDirectory
            .appendingPathComponent("lwy-apple-design-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: directory) }
        let fresh = directory.appendingPathComponent("out")
        let manifest = Self.kit.appendingPathComponent("../../design/Cargo.toml").standardizedFileURL
        let process = Process()
        process.executableURL = URL(fileURLWithPath: "/usr/bin/env")
        process.arguments = ["cargo", "run", "--quiet", "--manifest-path", manifest.path,
                             "--bin", binary, "--", output, fresh.path]
        process.standardOutput = FileHandle.nullDevice
        try process.run()
        process.waitUntilExit()
        try #require(process.terminationStatus == 0, "\(binary) \(output) failed; is libs/design checked out?")
        let committed = try String(contentsOf: Self.kit.appendingPathComponent(path), encoding: .utf8)
        #expect(try committed == String(contentsOf: fresh, encoding: .utf8), "\(path) is stale; run `make generate`")
    }
}
#endif
