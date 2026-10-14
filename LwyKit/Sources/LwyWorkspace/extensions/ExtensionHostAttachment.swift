import Foundation
import LwyDesign
import LwyI18n
import LwyUI
import Observation

/// The session's extension host (lwy arch/21): fetches the daemon's extension registry when a
/// connection is installed, turns each hosted feature into a `ClientFeature`, and makes every
/// daemon call a page asks for with a token scoped to that page's extension. The primary token
/// stays in this object; a page never receives it.
@MainActor
@Observable
public final class ExtensionHostAttachment: ClientSessionAttachment {
    /// One HTTP exchange; `URLSession` by default, injectable for tests.
    public typealias Transport = @Sendable (URLRequest) async throws -> (Data, URLResponse)

    public private(set) var entries: [ExtensionEntry] = []
    public private(set) var features: [ClientFeature] = []
    /// Why the last refresh produced no registry, for the shell to show; `nil` when it succeeded.
    public private(set) var failure: String?
    /// The daemon refused the session's token (401) on the last registry refresh, so the shell
    /// can send the user to the connection settings; `false` for any other outcome.
    public private(set) var credentialRefused = false
    /// Notices pages asked the host to show, newest last; the hosting view presents them.
    public var notices: [ExtensionNotice] = []

    @ObservationIgnored public var transport: Transport = { try await URLSession.shared.data(for: $0) }
    /// The app's current presentation, read at call time so a page sees the latest setting.
    @ObservationIgnored public var presentation: @MainActor () -> EmbeddedPresentation = {
        let defaults = UserDefaults.standard
        return EmbeddedPresentation(themeValue: defaults.string(forKey: ThemeStorage.key) ?? "",
                                    paletteValue: defaults.string(forKey: AppPalette.storageKey) ?? "",
                                    languageValue: defaults.string(forKey: AppLanguage.storageKey) ?? "")
    }

    /// Offline copies of static bundles, kept across connections.
    public let cache: ExtensionCache

    @ObservationIgnored private var connection: ClientConnection?
    @ObservationIgnored private var tokens: [String: (token: String, expires: Date)] = [:]
    @ObservationIgnored private var now: () -> Date = Date.init

    public required convenience init(connection: ClientConnection?) {
        self.init(connection: connection, cache: ExtensionCache(),
                  transport: { try await URLSession.shared.data(for: $0) }, now: Date.init)
    }

    /// Injectable cache, transport, and clock.
    public init(connection: ClientConnection?, cache: ExtensionCache, transport: @escaping Transport,
                now: @escaping () -> Date) {
        self.connection = connection
        self.cache = cache
        self.transport = transport
        self.now = now
        if connection == nil { loadOffline() }
    }

    public func connectionDidChange(to connection: ClientConnection?) {
        self.connection = connection
        tokens = [:]
        entries = []
        features = []
        failure = nil
        credentialRefused = false
        if connection == nil { loadOffline() }
    }

    public var baseURL: URL? { connection?.baseURL }

    /// Reload the registry from the connected daemon; disconnected means the offline registry.
    public func refresh() async {
        guard let connection else {
            loadOffline()
            return
        }
        do {
            let data: Data
            let response: URLResponse
            do {
                (data, response) = try await transport(request(connection, path: "/api/extensions", token: connection.token))
            } catch {
                // No answer says nothing about the token.
                if self.connection == connection { credentialRefused = false }
                throw error
            }
            // The session replaced or dropped the connection while the registry was in flight:
            // that daemon's answer belongs to a session that no longer exists.
            guard self.connection == connection else { return }
            credentialRefused = status(response) == 401
            guard status(response) == 200 else {
                throw ExtensionHostError.transport("extension registry answered \(status(response))")
            }
            let decoded = try ExtensionCatalog.decode(data)
            entries = decoded
            features = hosted(decoded)
            failure = nil
            try? cache.saveRegistry(data)
            await syncOffline(decoded, connection: connection)
        } catch {
            failure = error.localizedDescription
        }
    }

    /// The cached bundle document for an offline feature, when its snapshot is cached.
    public func offlineDocument(for feature: ExtensionFeatureEntry) -> URL? {
        guard feature.offline, let hash = feature.snapshot,
              let directory = cache.cached(feature: feature.id, hash: hash) else { return nil }
        let document = directory.appendingPathComponent(feature.bundleDocument)
        return FileManager.default.fileExists(atPath: document.path) ? document : nil
    }

    private func hosted(_ entries: [ExtensionEntry]) -> [ClientFeature] {
        entries.flatMap { entry in
            entry.features
                .filter { ["service", "static", "route"].contains($0.ui) }
                .map { WebClientFeature.make(extension: entry.id, feature: $0, host: self) }
        }
    }

    /// Without a daemon, the last registry's offline features whose bundles are cached.
    private func loadOffline() {
        guard let saved = cache.loadRegistry() else { return }
        let available = saved.map { entry in
            ExtensionEntry(id: entry.id, boundary: entry.boundary, edition: entry.edition,
                           features: entry.features.filter { offlineDocument(for: $0) != nil })
        }.filter { !$0.features.isEmpty }
        entries = available
        features = hosted(available)
    }

    /// Fetch each distinct offline bundle the registry names and not yet cached, through the
    /// first feature that carries its hash, then prune the bundles the registry no longer names.
    private func syncOffline(_ entries: [ExtensionEntry], connection: ClientConnection) async {
        let features = entries.flatMap(\.features)
        var seen = Set<String>()
        for feature in features where feature.offline {
            // Only the content-addressed copy counts: a legacy copy is pruned below.
            guard let hash = feature.snapshot, seen.insert(hash).inserted, cache.cached(hash: hash) == nil else { continue }
            await syncBundle(feature: feature, hash: hash, connection: connection)
        }
        // A newer registry may have started meanwhile; its own sync prunes for it.
        guard self.connection == connection else { return }
        cache.prune(keeping: Set(features.compactMap(\.snapshot)))
    }

    private func syncBundle(feature: ExtensionFeatureEntry, hash: String, connection: ClientConnection) async {
        do {
            let (data, response) = try await transport(request(
                connection, path: "/api/extensions/\(encode(feature.id))/snapshot", token: connection.token
            ))
            guard status(response) == 200 else { return }
            let snapshot = try JSONDecoder().decode(ExtensionSnapshot.self, from: data)
            guard snapshot.hash == hash else { return }
            try await cache.sync(snapshot: snapshot) { path in
                // Public bundle files carry no token; each path component is encoded so a
                // file name the URL grammar rejects fails the sync instead of caching the
                // daemon's root document under that name.
                let encodedPath = path.split(separator: "/").map { self.encode(String($0)) }.joined(separator: "/")
                let url = try self.url(connection, path: "/ext/\(self.encode(feature.id))/\(encodedPath)")
                let (bytes, response) = try await self.transport(URLRequest(url: url))
                guard self.status(response) == 200 else {
                    throw ExtensionHostError.transport("bundle file \(path) answered \(self.status(response))")
                }
                return bytes
            }
        } catch {
            // The feature still opens online; the next refresh retries the cache.
        }
    }

    /// A live token scoped to `extension`, minted with the primary when none is cached.
    public func scopedToken(for extensionID: String) async throws -> String {
        if let cached = liveToken(for: extensionID) { return cached }
        return try await mintScopedToken(for: extensionID)
    }

    /// The cached token for `extensionID` while it has more than a minute left.
    private func liveToken(for extensionID: String) -> String? {
        guard let cached = tokens[extensionID], cached.expires > now().addingTimeInterval(60) else { return nil }
        return cached.token
    }

    private func mintScopedToken(for extensionID: String) async throws -> String {
        guard let connection else { throw ExtensionHostError.refused("not connected") }
        let (data, response) = try await transport(request(
            connection, path: "/api/ext/\(encode(extensionID))/token", token: connection.token, method: "POST"
        ))
        guard status(response) == 200,
              let object = try JSONSerialization.jsonObject(with: data) as? [String: Any],
              let token = object["token"] as? String,
              let expiresIn = object["expires_in"] as? Double else {
            throw ExtensionHostError.transport("cannot mint a token for \(extensionID)")
        }
        // A token minted by a daemon the session has since left must not serve the next one.
        guard self.connection == connection else { throw ExtensionHostError.refused("not connected") }
        tokens[extensionID] = (token, now().addingTimeInterval(expiresIn))
        return token
    }

    /// A daemon call on behalf of `extension`'s page: `/api/` paths only, scoped token attached.
    public func call(extension extensionID: String, path: String,
                     init callInit: ExtensionHostCallInit) async throws -> ExtensionHostCallResult {
        guard path.hasPrefix("/api/") else { throw ExtensionHostError.refused("only /api/ paths may be called") }
        guard let connection else { throw ExtensionHostError.refused("not connected") }
        let reusedToken = liveToken(for: extensionID) != nil
        let result = try await send(connection, path: path, token: scopedToken(for: extensionID), init: callInit)
        // Scoped tokens live in the daemon's memory, so a restart invalidates every cached one
        // (lwy arch/21) long before it expires here: mint once more and retry a reused token.
        guard result.status == 401, reusedToken else { return result }
        tokens[extensionID] = nil
        return try await send(connection, path: path, token: mintScopedToken(for: extensionID), init: callInit)
    }

    private func send(_ connection: ClientConnection, path: String, token: String,
                      init callInit: ExtensionHostCallInit) async throws -> ExtensionHostCallResult {
        var request = try request(connection, path: path, token: token, method: callInit.method)
        // The resolved path must stay under `/api/`: dot segments in the page's path are not a
        // way onto another route with this token.
        guard request.url?.path.hasPrefix("/api/") == true else {
            throw ExtensionHostError.refused("only /api/ paths may be called")
        }
        for (name, value) in callInit.headers where name.lowercased() != "authorization" {
            request.setValue(value, forHTTPHeaderField: name)
        }
        request.httpBody = callInit.body?.data(using: .utf8)
        let (data, response) = try await transport(request)
        var headers: [String: String] = [:]
        for (name, value) in (response as? HTTPURLResponse)?.allHeaderFields ?? [:] {
            if let name = name as? String, let value = value as? String { headers[name.lowercased()] = value }
        }
        return ExtensionHostCallResult(status: status(response), headers: headers,
                                       body: String(bytes: data, encoding: .utf8) ?? "")
    }

    /// The host services one page of `extension` talks to.
    public func services(for extensionID: String) -> ExtensionHostServices {
        AttachmentHostServices(extensionID: extensionID, host: self)
    }

    private func request(_ connection: ClientConnection, path: String, token: String,
                         method: String = "GET") throws -> URLRequest {
        var request = try URLRequest(url: url(connection, path: path))
        request.httpMethod = method
        request.setValue("Bearer \(token)", forHTTPHeaderField: "Authorization")
        return request
    }

    /// `path` on the daemon origin; a path the URL grammar rejects is refused rather than sent
    /// to the origin's root.
    private func url(_ connection: ClientConnection, path: String) throws -> URL {
        guard let url = URL(string: path, relativeTo: connection.baseURL)?.absoluteURL else {
            throw ExtensionHostError.refused("invalid path")
        }
        return url
    }

    private func status(_ response: URLResponse) -> Int { (response as? HTTPURLResponse)?.statusCode ?? 0 }

    private func encode(_ component: String) -> String {
        component.addingPercentEncoding(withAllowedCharacters: .urlPathAllowed) ?? component
    }
}

/// A notice a page asked the host to show.
public struct ExtensionNotice: Equatable, Identifiable, Sendable {
    public let id: UUID
    public let title: String
    public let body: String?

    public init(title: String, body: String?) {
        id = UUID()
        self.title = title
        self.body = body
    }
}

/// `ExtensionHostServices` for one extension, backed by the attachment.
@MainActor
final class AttachmentHostServices: ExtensionHostServices {
    private let extensionID: String
    private unowned let host: ExtensionHostAttachment
    /// Opens an admitted external link; the system browser by default.
    var openExternal: @MainActor (URL) -> Void = BundledReaderController.openInSystemBrowser

    init(extensionID: String, host: ExtensionHostAttachment) {
        self.extensionID = extensionID
        self.host = host
    }

    func presentation() -> [String: String] {
        let hint = host.presentation()
        return ["mode": hint.theme.rawValue, "palette": hint.palette.rawValue, "language": hint.webLanguage]
    }

    func call(path: String, init callInit: ExtensionHostCallInit) async throws -> ExtensionHostCallResult {
        try await host.call(extension: extensionID, path: path, init: callInit)
    }

    private func storePath(_ key: String) -> String {
        let safe = key.addingPercentEncoding(withAllowedCharacters: .urlPathAllowed) ?? key
        let ext = extensionID.addingPercentEncoding(withAllowedCharacters: .urlPathAllowed) ?? extensionID
        return "/api/ext/\(ext)/store/\(safe)"
    }

    func storeGet(key: String) async throws -> Any? {
        let result = try await call(path: storePath(key), init: ExtensionHostCallInit())
        if result.status == 404 { return nil }
        guard result.status == 200, let data = result.body.data(using: .utf8) else {
            throw ExtensionHostError.transport("store read failed (\(result.status))")
        }
        return try JSONSerialization.jsonObject(with: data, options: [.fragmentsAllowed])
    }

    func storeSet(key: String, value: Any?) async throws {
        let data = try JSONSerialization.data(withJSONObject: value ?? NSNull(), options: [.fragmentsAllowed])
        let result = try await call(path: storePath(key), init: ExtensionHostCallInit(
            method: "PUT", headers: ["content-type": "application/json"],
            body: String(bytes: data, encoding: .utf8) ?? "null"
        ))
        guard result.status == 204 else { throw ExtensionHostError.transport("store write failed (\(result.status))") }
    }

    func storeDelete(key: String) async throws {
        let result = try await call(path: storePath(key), init: ExtensionHostCallInit(method: "DELETE"))
        guard result.status == 204 else { throw ExtensionHostError.transport("store delete failed (\(result.status))") }
    }

    func notify(title: String, body: String?) async throws {
        host.notices.append(ExtensionNotice(title: title, body: body))
    }

    func open(url: String) async throws {
        guard let target = URL(string: url), target.scheme?.lowercased() == "https",
              target.host?.isEmpty == false, target.user == nil, target.password == nil else {
            throw ExtensionHostError.refused("only public https URLs may be opened")
        }
        openExternal(target)
    }
}
