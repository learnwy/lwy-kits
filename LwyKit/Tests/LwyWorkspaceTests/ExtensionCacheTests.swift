import Foundation
import LwyDaemon
@testable import LwyWorkspace
import Testing

@Suite("Extension cache: content-addressed bundles and the saved registry")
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

    private func entries(_ url: URL) -> [String] {
        ((try? FileManager.default.contentsOfDirectory(atPath: url.path)) ?? []).sorted()
    }

    @Test("A sync publishes the bundle under bundles/<hash>, once, whichever feature asks")
    func sync() async throws {
        let cache = cache("sync")
        var fetched: [String] = []
        try await cache.sync(snapshot: snapshot) { path in
            fetched.append(path)
            return Data(path.utf8)
        }
        let dir = try #require(cache.cached(feature: "tool-json", hash: snapshot.hash))
        #expect(dir == cache.root.appendingPathComponent("bundles/\(snapshot.hash)", isDirectory: true))
        #expect(try String(contentsOf: dir.appendingPathComponent("assets/app.js"), encoding: .utf8) == "assets/app.js")
        #expect(fetched == ["index.html", "assets/app.js"])
        // A second feature with the same hash resolves to the same copy and fetches nothing.
        #expect(cache.cached(feature: "tool-diff", hash: snapshot.hash) == dir)
        try await cache.sync(snapshot: snapshot) { _ in
            Issue.record("a cached bundle is not fetched again")
            return Data()
        }
        #expect(entries(cache.root.appendingPathComponent("bundles")) == [snapshot.hash])
        try? FileManager.default.removeItem(at: cache.root)
    }

    @Test("Prune keeps referenced hashes, drops other bundles, staging, and legacy feature directories")
    func prune() async throws {
        let cache = cache("prune")
        let fm = FileManager.default
        let stale = ExtensionSnapshot(hash: String(repeating: "aa", count: 32), files: snapshot.files)
        try await cache.sync(snapshot: snapshot) { Data($0.utf8) }
        try await cache.sync(snapshot: stale) { Data($0.utf8) }
        try cache.saveRegistry(Data("[]".utf8))
        let legacy = cache.root.appendingPathComponent("lab/\(snapshot.hash)", isDirectory: true)
        try fm.createDirectory(at: legacy, withIntermediateDirectories: true)
        let leftover = cache.root.appendingPathComponent("bundles/.staging-\(stale.hash)", isDirectory: true)
        try fm.createDirectory(at: leftover, withIntermediateDirectories: true)
        cache.prune(keeping: [snapshot.hash])
        #expect(entries(cache.root) == ["bundles", "registry.json"])
        #expect(entries(cache.root.appendingPathComponent("bundles")) == [snapshot.hash])
        #expect(cache.cached(hash: stale.hash) == nil)
        try? fm.removeItem(at: cache.root)
    }

    @Test("A legacy <feature>/<hash> copy still opens until the shared copy exists")
    func legacyFallback() async throws {
        let cache = cache("legacy")
        let legacy = cache.root.appendingPathComponent("lab/\(snapshot.hash)", isDirectory: true)
        try FileManager.default.createDirectory(at: legacy, withIntermediateDirectories: true)
        #expect(cache.cached(feature: "lab", hash: snapshot.hash) == legacy)
        #expect(cache.cached(hash: snapshot.hash) == nil, "the legacy copy does not satisfy a sync")
        #expect(cache.cached(feature: "other", hash: snapshot.hash) == nil)
        try await cache.sync(snapshot: snapshot) { Data($0.utf8) }
        #expect(cache.cached(feature: "lab", hash: snapshot.hash) == cache.directory(hash: snapshot.hash))
        try? FileManager.default.removeItem(at: cache.root)
    }

    @Test("Unsafe identities and paths are refused and leave nothing behind")
    func refusals() async throws {
        let cache = cache("refuse")
        await #expect(throws: ExtensionHostError.self) {
            try await cache.sync(snapshot: ExtensionSnapshot(hash: "../etc", files: snapshot.files)) { Data($0.utf8) }
        }
        let escaping = ExtensionSnapshot(hash: snapshot.hash, files: [ExtensionSnapshotFile(path: "../x", size: 1)])
        await #expect(throws: ExtensionHostError.self) {
            try await cache.sync(snapshot: escaping) { Data($0.utf8) }
        }
        #expect(cache.cached(hash: snapshot.hash) == nil)
        #expect(entries(cache.root.appendingPathComponent("bundles")).isEmpty)
        #expect(cache.cached(feature: "lab", hash: "not-hex/../x") == nil)
        #expect(cache.cached(feature: "../etc", hash: snapshot.hash) == nil)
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
