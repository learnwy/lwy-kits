import Foundation
@testable import LwyWorkspace
import Testing

@Suite("Extension cache: hashed bundles and the saved registry")
@MainActor
struct ExtensionCacheTests {
    private func cache(_ tag: String) -> ExtensionCache {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("lwy-cache-tests-\(ProcessInfo.processInfo.processIdentifier)-\(tag)", isDirectory: true)
        try? FileManager.default.removeItem(at: root)
        return ExtensionCache(root: root)
    }

    private let snapshot = ExtensionSnapshot(hash: String(repeating: "0f", count: 32), files: [
        ExtensionSnapshotFile(path: "index.html", size: 3),
        ExtensionSnapshotFile(path: "assets/app.js", size: 2),
    ])

    @Test("A sync publishes the bundle under its hash, once, and prunes other hashes")
    func sync() async throws {
        let cache = cache("sync")
        var fetched: [String] = []
        try await cache.sync(feature: "lab", snapshot: snapshot) { path in
            fetched.append(path)
            return Data(path.utf8)
        }
        let dir = try #require(cache.cached(feature: "lab", hash: snapshot.hash))
        #expect(try String(contentsOf: dir.appendingPathComponent("assets/app.js"), encoding: .utf8) == "assets/app.js")
        #expect(fetched == ["index.html", "assets/app.js"])
        try await cache.sync(feature: "lab", snapshot: snapshot) { _ in
            Issue.record("a cached bundle is not fetched again")
            return Data()
        }
        let stale = cache.directory(feature: "lab", hash: String(repeating: "aa", count: 32))
        try FileManager.default.createDirectory(at: stale, withIntermediateDirectories: true)
        let next = ExtensionSnapshot(hash: String(repeating: "bb", count: 32), files: snapshot.files)
        try await cache.sync(feature: "lab", snapshot: next) { Data($0.utf8) }
        #expect(cache.cached(feature: "lab", hash: next.hash) != nil)
        #expect(cache.cached(feature: "lab", hash: snapshot.hash) == nil, "the previous hash is pruned")
        #expect(!FileManager.default.fileExists(atPath: stale.path))
        try? FileManager.default.removeItem(at: cache.root)
    }

    @Test("Unsafe identities and paths are refused and leave nothing behind")
    func refusals() async throws {
        let cache = cache("refuse")
        await #expect(throws: ExtensionHostError.self) {
            try await cache.sync(feature: "../etc", snapshot: snapshot) { Data($0.utf8) }
        }
        let escaping = ExtensionSnapshot(hash: snapshot.hash, files: [ExtensionSnapshotFile(path: "../x", size: 1)])
        await #expect(throws: ExtensionHostError.self) {
            try await cache.sync(feature: "lab", snapshot: escaping) { Data($0.utf8) }
        }
        #expect(cache.cached(feature: "lab", hash: snapshot.hash) == nil)
        let contents = (try? FileManager.default.contentsOfDirectory(atPath: cache.root.appendingPathComponent("lab").path)) ?? []
        #expect(contents.isEmpty)
        #expect(cache.cached(feature: "lab", hash: "not-hex/../x") == nil)
        try? FileManager.default.removeItem(at: cache.root)
    }

    @Test("The saved registry round-trips and is absent until saved")
    func registry() throws {
        let cache = cache("registry")
        #expect(cache.loadRegistry() == nil)
        let body = """
        [{"id":"lab","boundary":"base","edition":"oss","features":[{"id":"lab","menu":"Lab","path":"/ext/lab/",
          "group":"learn","order":1,"needs":"offline","ui":"static","offline":true,"snapshot":"abc"}]}]
        """
        try cache.saveRegistry(Data(body.utf8))
        let entries = try #require(cache.loadRegistry())
        #expect(entries.first?.features.first?.snapshot == "abc")
        #expect(entries.first?.features.first?.bundleDocument == "index.html")
        try? FileManager.default.removeItem(at: cache.root)
    }
}
