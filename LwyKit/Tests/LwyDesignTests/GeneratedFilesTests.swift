#if os(macOS)
import Foundation
import Testing

/// `Tokens.swift` and `AppIcon.swift` are lwy-design-gen output; their bytes belong to the
/// generator in the sibling checkout `../design` (the composition mounts both under `libs/`), and
/// each committed copy must equal a fresh render (`make generate`).
@Suite("Generated design files are fresh")
struct GeneratedFilesTests {
    /// `[lwy-design-gen output, path relative to LwyKit]` for every generated file.
    static let outputs = [
        ("swift", "Sources/LwyDesign/design-tokens/Tokens.swift"),
        ("icons-swift", "Sources/LwyDesign/design-icons/AppIcon.swift"),
    ]

    private static let kit = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent() // LwyDesignTests
        .deletingLastPathComponent() // Tests
        .deletingLastPathComponent() // LwyKit

    @Test("Each committed file equals a fresh render", arguments: outputs)
    func committedEqualsFresh(output: String, path: String) throws {
        let directory = FileManager.default.temporaryDirectory
            .appendingPathComponent("lwy-apple-design-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: directory) }
        let fresh = directory.appendingPathComponent("out")
        let manifest = Self.kit.appendingPathComponent("../../design/Cargo.toml").standardizedFileURL
        let process = Process()
        process.executableURL = URL(fileURLWithPath: "/usr/bin/env")
        process.arguments = ["cargo", "run", "--quiet", "--manifest-path", manifest.path,
                             "--bin", "lwy-design-gen", "--", output, fresh.path]
        process.standardOutput = FileHandle.nullDevice
        try process.run()
        process.waitUntilExit()
        try #require(process.terminationStatus == 0, "lwy-design-gen \(output) failed; is libs/design checked out?")
        let committed = try String(contentsOf: Self.kit.appendingPathComponent(path), encoding: .utf8)
        #expect(try committed == String(contentsOf: fresh, encoding: .utf8), "\(path) is stale; run `make generate`")
    }
}
#endif
