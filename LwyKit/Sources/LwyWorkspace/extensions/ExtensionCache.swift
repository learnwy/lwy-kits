import Foundation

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

/// Offline copies of static extension bundles (lwy arch/21, MVP 6), under
/// `<root>/<feature>/<hash>/`, plus `registry.json`, the last registry the daemon served. A
/// bundle is written to a staging directory and renamed, so a reader never sees a partial copy;
/// other hashes of the same feature are pruned once the new one is in place. `lwy install app`
/// seeds the same layout into the Mac app's container.
@MainActor
public final class ExtensionCache {
    public let root: URL

    /// `root` defaults to `Application Support/lwy/extensions` in the app's container.
    public init(root: URL? = nil) {
        self.root = root ?? FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)
            .first.map { $0.appendingPathComponent("lwy/extensions", isDirectory: true) }
            ?? URL(fileURLWithPath: NSTemporaryDirectory()).appendingPathComponent("lwy/extensions", isDirectory: true)
    }

    /// Where `feature`'s bundle with `hash` lives, cached or not.
    public func directory(feature: String, hash: String) -> URL {
        root.appendingPathComponent(feature, isDirectory: true).appendingPathComponent(hash, isDirectory: true)
    }

    /// The cached bundle directory for `feature` at `hash`, when complete.
    public func cached(feature: String, hash: String) -> URL? {
        guard Self.isSafe(feature), Self.isSafe(hash) else { return nil }
        let directory = directory(feature: feature, hash: hash)
        var isDirectory: ObjCBool = false
        return FileManager.default.fileExists(atPath: directory.path, isDirectory: &isDirectory) && isDirectory.boolValue
            ? directory : nil
    }

    /// The registry the daemon last served, when one was saved.
    public func loadRegistry() -> [ExtensionEntry]? {
        guard let data = try? Data(contentsOf: root.appendingPathComponent("registry.json")) else { return nil }
        return try? ExtensionCatalog.decode(data)
    }

    /// Keep the daemon's registry body for the next offline start.
    public func saveRegistry(_ data: Data) throws {
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        let staging = root.appendingPathComponent(".registry.json.tmp")
        try data.write(to: staging, options: .atomic)
        _ = try FileManager.default.replaceItemAt(root.appendingPathComponent("registry.json"), withItemAt: staging)
    }

    /// Fetch every file of `snapshot` for `feature` through `fetch` (a path relative to the
    /// bundle, e.g. `assets/app.js`) and publish the bundle under its hash. Already cached is a
    /// no-op; a path escaping the bundle fails the whole sync.
    public func sync(feature: String, snapshot: ExtensionSnapshot,
                     fetch: (String) async throws -> Data) async throws {
        guard Self.isSafe(feature), Self.isSafe(snapshot.hash) else {
            throw ExtensionHostError.refused("invalid cache identity")
        }
        if cached(feature: feature, hash: snapshot.hash) != nil { return }
        let fm = FileManager.default
        let featureDir = root.appendingPathComponent(feature, isDirectory: true)
        let staging = featureDir.appendingPathComponent(".staging-\(snapshot.hash)", isDirectory: true)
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
        let target = directory(feature: feature, hash: snapshot.hash)
        try fm.moveItem(at: staging, to: target)
        for sibling in (try? fm.contentsOfDirectory(at: featureDir, includingPropertiesForKeys: nil)) ?? []
            where sibling.lastPathComponent != snapshot.hash {
            try? fm.removeItem(at: sibling)
        }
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
