import Foundation
import LwyCore
import LwyDaemon
import LwyDesign
import LwyI18n
import LwyUI
import Observation

private let log = LwyLog(subsystem: "learnwy.lwy-apple").logger("extension-host")

/// The session's extension host (lwy arch/21): fetches the daemon's extension registry when a
/// connection is installed, turns each hosted feature into a `ClientFeature`, and makes every
/// daemon call a page asks for with a token scoped to that page's extension. The primary token
/// stays in this object; a page never receives it. Every exchange goes through one
/// `DaemonClient` (`LwyDaemon`), so no request follows a redirect to another origin.
@MainActor
@Observable
public final class ExtensionHostAttachment: ClientSessionAttachment {
    /// One HTTP exchange of the host's `DaemonClient`; the redirect-guarded URLSession by
    /// default, injectable for tests.
    public typealias Transport = DaemonClient.Transport

    public private(set) var entries: [ExtensionEntry] = []
    public private(set) var features: [ClientFeature] = []
    /// Why the last refresh produced no registry, for the shell to show; `nil` when it succeeded.
    public private(set) var failure: String?
    /// The daemon refused the session's token (401) on the last registry refresh, so the shell
    /// can send the user to the connection settings; `false` for any other outcome.
    public private(set) var credentialRefused = false
    /// Notices pages asked the host to show, newest last; the hosting view presents them.
    public var notices: [ExtensionNotice] = []

    @ObservationIgnored public var transport: Transport = DaemonTransport.standard()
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
                  transport: DaemonTransport.standard(), now: Date.init)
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
            let response: DaemonResponse
            do {
                response = try await client(connection).send("GET", "/api/extensions")
            } catch {
                // No answer says nothing about the token.
                if self.connection == connection { credentialRefused = false }
                throw error
            }
            // The session replaced or dropped the connection while the registry was in flight:
            // that daemon's answer belongs to a session that no longer exists.
            guard self.connection == connection else { return }
            credentialRefused = response.status == 401
            guard response.status == 200 else {
                throw ExtensionHostError.transport("extension registry answered \(response.status)")
            }
            let decoded = try ExtensionCatalog.decode(response.body)
            entries = decoded
            features = hosted(decoded)
            failure = nil
            do {
                try cache.saveRegistry(response.body)
            } catch {
                // The online registry stands; only the next offline launch lacks it.
                log.error("registry cache write failed: \(LwyLog.code(of: error), privacy: .public)")
            }
            await syncOffline(decoded, connection: connection)
        } catch {
            log.error("extension registry refresh failed: \(LwyLog.code(of: error), privacy: .public)")
            failure = error.localizedDescription
        }
    }

    /// The daemon client of `connection`: its primary token is the session credential.
    private func client(_ connection: ClientConnection) -> DaemonClient {
        DaemonClient(baseURL: connection.baseURL, credential: DaemonCredential(connection.token), transport: transport)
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
        let client = client(connection)
        do {
            let data = try await client.data("GET", "/api/extensions/\(encode(feature.id))/snapshot")
            let snapshot = try JSONDecoder().decode(ExtensionSnapshot.self, from: data)
            guard snapshot.hash == hash else {
                log.notice("offline bundle skipped: snapshot hash changed")
                return
            }
            try await cache.sync(snapshot: snapshot) { path in
                // Public bundle files carry no token; each path component is encoded so a
                // file name the URL grammar rejects (or a dot segment) fails the sync instead
                // of caching another document under that name.
                let encodedPath = path.split(separator: "/").map { self.encode(String($0)) }.joined(separator: "/")
                return try await client.data("GET", "/ext/\(self.encode(feature.id))/\(encodedPath)", auth: .none)
            }
        } catch {
            // The feature still opens online; the next refresh retries the cache.
            log.error("offline bundle sync failed: \(LwyLog.code(of: error), privacy: .public)")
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
        let minted: ScopedToken
        do {
            let data = try await client(connection).data("POST", "/api/ext/\(encode(extensionID))/token")
            minted = try JSONDecoder().decode(ScopedToken.self, from: data)
        } catch {
            log.error("scoped token mint failed: \(LwyLog.code(of: error), privacy: .public)")
            throw ExtensionHostError.transport("cannot mint a token for \(extensionID)")
        }
        let token = minted.token
        let expiresIn = minted.expiresIn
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
        log.notice("scoped token refused; minting once more")
        tokens[extensionID] = nil
        return try await send(connection, path: path, token: mintScopedToken(for: extensionID), init: callInit)
    }

    private func send(_ connection: ClientConnection, path: String, token: String,
                      init callInit: ExtensionHostCallInit) async throws -> ExtensionHostCallResult {
        let client = client(connection)
        // The client refuses dot segments; the resolved path must also stay under `/api/`, so the
        // page's path is no way onto another route with this token. The client drops any
        // `Authorization` header the page set.
        let request: URLRequest
        do {
            request = try client.request(callInit.method, path, auth: .bearer(token), headers: callInit.headers,
                                         body: callInit.body?.data(using: .utf8))
        } catch {
            throw ExtensionHostError.refused("only /api/ paths may be called")
        }
        guard request.url?.path.hasPrefix("/api/") == true else {
            throw ExtensionHostError.refused("only /api/ paths may be called")
        }
        let response: DaemonResponse
        do {
            response = try await client.send(request)
        } catch let error as DaemonClientError {
            throw ExtensionHostError.transport(Self.describe(error))
        }
        return ExtensionHostCallResult(status: response.status, headers: response.headers,
                                       body: String(bytes: response.body, encoding: .utf8) ?? "")
    }

    /// The reason a page's call failed, as its reply states it: a fixed phrase, no URL or detail.
    private static func describe(_ error: DaemonClientError) -> String {
        switch error {
        case .redirectRefused: "the daemon redirected the call"
        case .fingerprintMismatch, .untrustedCertificate: "the daemon certificate is not trusted"
        case .invalidRequest: "invalid path"
        case .offline, .unauthorized, .http, .invalidResponse: "the daemon did not answer"
        }
    }

    /// The host services one page of `extension` talks to.
    public func services(for extensionID: String) -> ExtensionHostServices {
        AttachmentHostServices(extensionID: extensionID, host: self)
    }

    private func encode(_ component: String) -> String {
        component.addingPercentEncoding(withAllowedCharacters: .urlPathAllowed) ?? component
    }
}

/// The daemon's answer to a scoped-token mint (`POST /api/ext/<id>/token`).
private struct ScopedToken: Decodable {
    let token: String
    let expiresIn: Double

    private enum CodingKeys: String, CodingKey {
        case token
        case expiresIn = "expires_in"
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
