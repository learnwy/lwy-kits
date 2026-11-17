import Foundation
import LwyCore
import LwyDaemon

private let log = LwyLog.kit.logger("extension-cache")

/// Offline copies of static extension bundles (lwy arch/21, MVP 6), content-addressed under
/// `<root>/bundles/<hash>/`, plus `registry.json`, the last registry the daemon served. Features
/// that share one static bundle carry the same snapshot hash and so share one copy. A bundle is
/// written to `bundles/.staging-<hash>/` and renamed, so a reader never sees a partial copy.
/// `lwy install app` seeds the same layout into the Mac app's container. The names are the
/// generated ``OfflineCacheWire`` constants (lwy-wire's `offline_cache`), shared with that writer.
///
/// The layout before content addressing, `<root>/<feature>/<hash>/`, is still read so an existing
/// install keeps working offline; ``prune(keeping:)`` removes it after the next registry sync.
@MainActor
public final class ExtensionCache {
    /// The directory under the root that holds every bundle by hash.
    public static let bundlesDirectory = OfflineCacheWire.bundlesDirectory
    private static let registryFile = OfflineCacheWire.registryFile
    private static let stagingPrefix = OfflineCacheWire.stagingPrefix

    public let root: URL

    /// `root` defaults to `Application Support/lwy/extensions` in the app's container.
    public init(root: URL? = nil) {
        self.root = root ?? FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)
            .first.map { $0.appendingPathComponent(OfflineCacheWire.root, isDirectory: true) }
            ?? URL(fileURLWithPath: NSTemporaryDirectory()).appendingPathComponent(OfflineCacheWire.root, isDirectory: true)
    }

    private var bundles: URL { root.appendingPathComponent(Self.bundlesDirectory, isDirectory: true) }

    /// Where the bundle with `hash` lives, cached or not.
    public func directory(hash: String) -> URL {
        bundles.appendingPathComponent(hash, isDirectory: true)
    }

    /// Where the bundle with `hash` is written before it is renamed to ``directory(hash:)``.
    func stagingDirectory(hash: String) -> URL {
        bundles.appendingPathComponent(Self.stagingPrefix + hash, isDirectory: true)
    }

    /// The saved registry file.
    var registryURL: URL {
        root.appendingPathComponent(Self.registryFile)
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
        let file = registryURL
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
        try replace(registryURL, with: data)
    }

    /// The saved menu file: the kit's own, beside the registry (`lwy install app` seeds only the
    /// generated layout, so a seeded cache has no menu until the first online refresh).
    var menuURL: URL {
        root.appendingPathComponent(Self.menuFile)
    }

    private static let menuFile = OfflineCacheWire.menuFile

    /// The menu the daemon last served, when one was saved, so an offline start keeps its order.
    public func loadMenu() -> LwyDaemon.Menu? {
        let file = menuURL
        guard FileManager.default.fileExists(atPath: file.path) else { return nil }
        do {
            return try ExtensionCatalog.decodeMenu(Data(contentsOf: file))
        } catch {
            log.error("saved menu unreadable: \(LwyLog.code(of: error), privacy: .public)")
            return nil
        }
    }

    /// Keep the daemon's menu body for the next offline start; `nil` (the daemon served no menu)
    /// removes the saved one, so an offline start orders as the last online one did.
    public func saveMenu(_ data: Data?) throws {
        guard let data else {
            if FileManager.default.fileExists(atPath: menuURL.path) { try FileManager.default.removeItem(at: menuURL) }
            return
        }
        try replace(menuURL, with: data)
    }

    /// Write `data` beside `file` and rename it over `file`, so a reader never sees a partial copy.
    private func replace(_ file: URL, with data: Data) throws {
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        let staging = root.appendingPathComponent(".\(file.lastPathComponent).tmp")
        try data.write(to: staging, options: .atomic)
        _ = try FileManager.default.replaceItemAt(file, withItemAt: staging)
    }

    /// Fetch every file of `snapshot` through `fetch` (a path relative to the bundle, e.g.
    /// `assets/app.js`) and publish the bundle under its hash. A hash already in `bundles` is a
    /// no-op, whichever feature brought it; a path escaping the bundle fails the whole sync.
    public func sync(snapshot: ExtensionSnapshot, fetch: (String) async throws -> Data) async throws {
        guard Self.isSafe(snapshot.hash) else { throw ExtensionHostError.refused("invalid cache identity") }
        if cached(hash: snapshot.hash) != nil { return }
        let target = directory(hash: snapshot.hash)
        let fm = FileManager.default
        let staging = stagingDirectory(hash: snapshot.hash)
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
