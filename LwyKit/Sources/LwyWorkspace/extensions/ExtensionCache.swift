import Foundation
import LwyCore

private let log = LwyLog(subsystem: "learnwy.lwy-apple").logger("extension-cache")

/// One file of a bundle snapshot, as the daemon lists it.
public struct ExtensionSnapshotFile: Decodable, Equatable, Sendable {
    public let path: String
    public let size: Int64

    public init(path: String, size: Int64) {
        self.path = path
        self.size = size
    }
}

/// A bundle's identity and file list (`GET /api/extensions/<feature>/snapshot`).
public struct ExtensionSnapshot: Decodable, Equatable, Sendable {
    public let hash: String
    public let files: [ExtensionSnapshotFile]

    public init(hash: String, files: [ExtensionSnapshotFile]) {
        self.hash = hash
        self.files = files
    }
}

/// Offline copies of static extension bundles (lwy arch/21, MVP 6), content-addressed under
/// `<root>/bundles/<hash>/`, plus `registry.json`, the last registry the daemon served. Features
/// that share one static bundle carry the same snapshot hash and so share one copy. A bundle is
/// written to `bundles/.staging-<hash>/` and renamed, so a reader never sees a partial copy.
/// `lwy install app` seeds the same layout into the Mac app's container.
///
/// The layout before content addressing, `<root>/<feature>/<hash>/`, is still read so an existing
/// install keeps working offline; ``prune(keeping:)`` removes it after the next registry sync.
@MainActor
public final class ExtensionCache {
    /// The directory under the root that holds every bundle by hash.
    public static let bundlesDirectory = "bundles"
    private static let registryFile = "registry.json"
    private static let stagingPrefix = ".staging-"

    public let root: URL

    /// `root` defaults to `Application Support/lwy/extensions` in the app's container.
    public init(root: URL? = nil) {
        self.root = root ?? FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)
            .first.map { $0.appendingPathComponent("lwy/extensions", isDirectory: true) }
            ?? URL(fileURLWithPath: NSTemporaryDirectory()).appendingPathComponent("lwy/extensions", isDirectory: true)
    }

    private var bundles: URL { root.appendingPathComponent(Self.bundlesDirectory, isDirectory: true) }

    /// Where the bundle with `hash` lives, cached or not.
    public func directory(hash: String) -> URL {
        bundles.appendingPathComponent(hash, isDirectory: true)
    }

    /// The content-addressed bundle directory with `hash`, when complete.
    public func cached(hash: String) -> URL? {
        Self.isSafe(hash) ? existingDirectory(directory(hash: hash)) : nil
    }

    /// The bundle directory `feature` opens at `hash`: the content-addressed copy, else the
    /// legacy per-feature copy an older install left.
    public func cached(feature: String, hash: String) -> URL? {
        if let shared = cached(hash: hash) { return shared }
        guard Self.isSafe(feature), Self.isSafe(hash) else { return nil }
        return existingDirectory(root.appendingPathComponent(feature, isDirectory: true)
            .appendingPathComponent(hash, isDirectory: true))
    }

    private func existingDirectory(_ url: URL) -> URL? {
        var isDirectory: ObjCBool = false
        return FileManager.default.fileExists(atPath: url.path, isDirectory: &isDirectory) && isDirectory.boolValue
            ? url : nil
    }

    /// The registry the daemon last served, when one was saved.
    public func loadRegistry() -> [ExtensionEntry]? {
        let file = root.appendingPathComponent(Self.registryFile)
        // Never saved is the ordinary first-launch state, not a failure.
        guard FileManager.default.fileExists(atPath: file.path) else { return nil }
        do {
            return try ExtensionCatalog.decode(Data(contentsOf: file))
        } catch {
            log.error("saved registry unreadable: \(LwyLog.code(of: error), privacy: .public)")
            return nil
        }
    }

    /// Keep the daemon's registry body for the next offline start.
    public func saveRegistry(_ data: Data) throws {
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        let staging = root.appendingPathComponent(".registry.json.tmp")
        try data.write(to: staging, options: .atomic)
        _ = try FileManager.default.replaceItemAt(root.appendingPathComponent(Self.registryFile), withItemAt: staging)
    }

    /// Fetch every file of `snapshot` through `fetch` (a path relative to the bundle, e.g.
    /// `assets/app.js`) and publish the bundle under its hash. A hash already in `bundles` is a
    /// no-op, whichever feature brought it; a path escaping the bundle fails the whole sync.
    public func sync(snapshot: ExtensionSnapshot, fetch: (String) async throws -> Data) async throws {
        guard Self.isSafe(snapshot.hash) else { throw ExtensionHostError.refused("invalid cache identity") }
        if cached(hash: snapshot.hash) != nil { return }
        let target = directory(hash: snapshot.hash)
        let fm = FileManager.default
        let staging = bundles.appendingPathComponent(Self.stagingPrefix + snapshot.hash, isDirectory: true)
        try? fm.removeItem(at: staging)
        try fm.createDirectory(at: staging, withIntermediateDirectories: true)
        for file in snapshot.files {
            guard Self.isSafePath(file.path) else {
                try? fm.removeItem(at: staging)
                throw ExtensionHostError.refused("snapshot path escapes the bundle: \(file.path)")
            }
            let destination = staging.appendingPathComponent(file.path)
            try fm.createDirectory(at: destination.deletingLastPathComponent(), withIntermediateDirectories: true)
            try await fetch(file.path).write(to: destination, options: .atomic)
        }
        do {
            try fm.moveItem(at: staging, to: target)
        } catch {
            // Another sync published the same content first; its copy is as good as ours.
            try? fm.removeItem(at: staging)
            if existingDirectory(target) == nil { throw error }
        }
    }

    /// Remove what the current registry no longer needs: every entry of `bundles` whose hash is
    /// not in `hashes` (with its staging directory), and every legacy per-feature directory.
    /// `registry.json` and `bundles` themselves stay.
    public func prune(keeping hashes: Set<String>) {
        let fm = FileManager.default
        var stale: [URL] = []
        // A missing directory has nothing to prune.
        for entry in (try? fm.contentsOfDirectory(at: bundles, includingPropertiesForKeys: nil)) ?? [] {
            let name = entry.lastPathComponent
            let hash = name.hasPrefix(Self.stagingPrefix) ? String(name.dropFirst(Self.stagingPrefix.count)) : name
            if !hashes.contains(hash) { stale.append(entry) }
        }
        for entry in (try? fm.contentsOfDirectory(at: root, includingPropertiesForKeys: nil)) ?? []
            where entry.lastPathComponent != Self.bundlesDirectory && existingDirectory(entry) != nil {
            stale.append(entry)
        }
        var failed = 0
        for entry in stale {
            do { try fm.removeItem(at: entry) } catch { failed += 1 }
        }
        if failed > 0 { log.error("cache prune left \(failed, privacy: .public) entries") }
    }

    static func isSafe(_ component: String) -> Bool {
        !component.isEmpty && component.count <= 128 && !component.hasPrefix(".")
            && component.allSatisfy { $0.isLetter || $0.isNumber || $0 == "-" || $0 == "_" }
    }

    static func isSafePath(_ path: String) -> Bool {
        let parts = path.split(separator: "/", omittingEmptySubsequences: false)
        return !parts.isEmpty && parts.allSatisfy { !$0.isEmpty && $0 != "." && $0 != ".." && !$0.contains("\\") }
    }
}
