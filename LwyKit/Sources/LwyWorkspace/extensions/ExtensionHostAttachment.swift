import Foundation
import LwyCore
import LwyDaemon
import LwyDesign
import LwyI18n
import LwyUI
import Observation

private let log = LwyLog.kit.logger("extension-host")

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
    /// The daemon's menu (`/api/menu`), fetched with the registry and saved beside it, which
    /// places and orders the hosted features; `nil` when the daemon served none.
    public private(set) var menu: LwyDaemon.Menu?
    /// Why the last refresh produced no registry, as the user may see it (catalog wording and a
    /// diagnostic code, never the error's own text); `nil` when it succeeded.
    public private(set) var failure: UserFacingError?
    /// The daemon refused the session's token (401) on the last registry refresh, so the shell
    /// can send the user to the connection settings; `false` for any other outcome.
    public private(set) var credentialRefused = false
    /// Notices pages asked the host to show, newest last; the hosting view presents them.
    public var notices: [ExtensionNotice] = []

    @ObservationIgnored public var transport: Transport = DaemonTransport.standard()
    /// The event streams' exchange; the redirect-guarded streaming URLSession by default.
    @ObservationIgnored public var streamTransport: DaemonClient.StreamTransport = DaemonTransport.standardStream()
    /// Waits between event-stream reconnects; injectable so tests do not sleep.
    @ObservationIgnored public var pause: @Sendable (Duration) async throws -> Void = { try await Task.sleep(for: $0) }
    /// The app's current presentation, read at call time so a page sees the latest setting.
    @ObservationIgnored public var presentation: @MainActor () -> EmbeddedPresentation = {
        let defaults = UserDefaults.standard
        return EmbeddedPresentation(themeValue: defaults.string(forKey: ThemeStorage.key) ?? "",
                                    paletteValue: defaults.string(forKey: AppPalette.storageKey) ?? "",
                                    languageValue: defaults.string(forKey: AppLanguage.storageKey) ?? "",
                                    regional: RegionalSettings.load(defaults))
    }

    /// Offline copies of static bundles, kept across connections.
    public let cache: ExtensionCache

    @ObservationIgnored private(set) var connection: ClientConnection?
    /// Scoped tokens by extension; read and dropped by the event pump (`ExtensionEventPump.swift`).
    @ObservationIgnored var tokens: [String: (token: String, expires: Date)] = [:]
    @ObservationIgnored private(set) var now: () -> Date = Date.init
    /// The running event pumps by stream; each ends with its consumer or the connection.
    @ObservationIgnored var eventPumps: [UUID: Task<Void, Never>] = [:]

    public required convenience init(connection: ClientConnection?) {
        self.init(connection: connection, cache: ExtensionCache(),
                  transport: DaemonTransport.standard(), now: Date.init)
    }

    /// Injectable cache, transports, and clock.
    public init(connection: ClientConnection?, cache: ExtensionCache, transport: @escaping Transport,
                streamTransport: DaemonClient.StreamTransport? = nil, now: @escaping () -> Date) {
        self.connection = connection
        self.cache = cache
        self.transport = transport
        if let streamTransport { self.streamTransport = streamTransport }
        self.now = now
        if connection == nil { loadOffline() }
    }

    public func connectionDidChange(to connection: ClientConnection?) {
        self.connection = connection
        // Every event stream belongs to the connection that opened it.
        for pump in eventPumps.values {
            pump.cancel()
        }
        eventPumps = [:]
        tokens = [:]
        entries = []
        features = []
        menu = nil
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
            let served = await fetchMenu(connection)
            guard self.connection == connection else { return }
            entries = decoded
            features = hosted(decoded)
            menu = served?.menu
            failure = nil
            logUnlisted()
            do {
                try cache.saveRegistry(response.body)
                try cache.saveMenu(served?.body)
            } catch {
                // The online registry stands; only the next offline launch lacks it.
                log.error("registry cache write failed: \(LwyLog.code(of: error), privacy: .public)")
            }
            await syncOffline(decoded, connection: connection)
        } catch {
            log.error("extension registry refresh failed: \(LwyLog.code(of: error), privacy: .public)")
            failure = UserFacingError(error, fallback: L.key(.workspaceExtensionRegistryFailed))
        }
    }

    /// The daemon client of `connection`: its primary token is the session credential.
    func client(_ connection: ClientConnection) -> DaemonClient {
        DaemonClient(baseURL: connection.baseURL, credential: DaemonCredential(connection.token), transport: transport,
                     streamTransport: streamTransport)
    }

    /// The cached bundle document for an offline feature, when its snapshot is cached.
    public func offlineDocument(for feature: ExtensionFeatureEntry) -> URL? {
        guard feature.offline, let hash = feature.snapshot,
              let directory = cache.cached(feature: feature.id, hash: hash) else { return nil }
        let document = directory.appendingPathComponent(feature.bundleDocument)
        return FileManager.default.fileExists(atPath: document.path) ? document : nil
    }

    /// Every decoded feature is hosted: each `FeatureUi` is a page the web view opens, and the
    /// catalog already left out a feature this client cannot read.
    private func hosted(_ entries: [ExtensionEntry]) -> [ClientFeature] {
        entries.flatMap { entry in
            entry.features.map { WebClientFeature.make(extension: entry.id, feature: $0, host: self) }
        }
    }

    /// Without a daemon, the last registry's offline features whose bundles are cached, placed by
    /// the last menu, so an offline start keeps the online order.
    private func loadOffline() {
        guard let saved = cache.loadRegistry() else { return }
        menu = cache.loadMenu()
        let available = saved.map { entry in
            ExtensionEntry(id: entry.id, boundary: entry.boundary, edition: entry.edition,
                           features: entry.features.filter { offlineDocument(for: $0) != nil },
                           service: entry.service)
        }.filter { !$0.features.isEmpty }
        entries = available
        features = hosted(available)
        logUnlisted()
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
        // A token minted by a daemon the session has since left must not serve the next one.
        guard self.connection == connection else { throw ExtensionHostError.refused("not connected") }
        tokens[extensionID] = (minted.token, now().addingTimeInterval(TimeInterval(minted.expiresIn)))
        return minted.token
    }

    /// A daemon call on behalf of `extension`'s page: `/api/` paths only, scoped token attached.
    public func call(extension extensionID: String, path: String,
                     init callInit: HostCallInit) async throws -> HostCallResult {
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
                      init callInit: HostCallInit) async throws -> HostCallResult {
        let client = client(connection)
        // The client refuses dot segments; the resolved path must also stay under `/api/`, so the
        // page's path is no way onto another route with this token. The client drops any
        // `Authorization` header the page set.
        let request: URLRequest
        do {
            request = try client.request(callInit.effectiveMethod, path, auth: .bearer(token),
                                         headers: callInit.headers ?? [:], body: callInit.body?.data(using: .utf8))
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
        return HostCallResult(status: response.status, headers: response.headers,
                              body: String(bytes: response.body, encoding: .utf8) ?? "")
    }

    /// The reason a page's call failed, as its reply states it: a fixed phrase, no URL or detail.
    private static func describe(_ error: DaemonClientError) -> String {
        switch error {
        case .redirectRefused: "the daemon redirected the call"
        case .fingerprintMismatch, .untrustedCertificate: "the daemon certificate is not trusted"
        case .invalidRequest: "invalid path"
        case .offline, .unauthorized, .daemon, .http, .invalidResponse: "the daemon did not answer"
        }
    }

    /// The host services one page of `extension` talks to.
    public func services(for extensionID: String) -> ExtensionHostServices {
        AttachmentHostServices(extensionID: extensionID, host: self)
    }

    func encode(_ component: String) -> String {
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
    /// The pasteboard and save a page's clipboard and download requests reach; the system's by default.
    var effects = HostSystemEffects.system

    init(extensionID: String, host: ExtensionHostAttachment) {
        self.extensionID = extensionID
        self.host = host
    }

    func presentation() -> HostPresentation {
        let hint = host.presentation()
        let regional = hint.regional
        return HostPresentation(currency: regional.currency, hourCycle: regional.hourCycle.rawValue,
                                language: hint.webLanguage, measurement: regional.measurement.rawValue,
                                mode: HostMode(rawValue: hint.theme.rawValue), palette: hint.palette.rawValue,
                                region: regional.region, temperature: regional.temperature.rawValue,
                                timeZone: regional.timeZone, weekStart: regional.weekStart.rawValue)
    }

    func call(path: String, init callInit: HostCallInit) async throws -> HostCallResult {
        try await host.call(extension: extensionID, path: path, init: callInit)
    }

    func events() -> AsyncStream<ExtensionEvent> {
        host.events(for: extensionID)
    }

    private func storePath(_ key: String) -> String {
        let safe = key.addingPercentEncoding(withAllowedCharacters: .urlPathAllowed) ?? key
        let ext = extensionID.addingPercentEncoding(withAllowedCharacters: .urlPathAllowed) ?? extensionID
        return "/api/ext/\(ext)/store/\(safe)"
    }

    func storeGet(key: String) async throws -> JSONValue? {
        let result = try await call(path: storePath(key), init: HostCallInit())
        if result.status == 404 { return nil }
        guard result.status == 200 else { throw ExtensionHostError.transport("store read failed (\(result.status))") }
        do {
            return try JSONDecoder().decode(JSONValue.self, from: Data(result.body.utf8))
        } catch {
            throw ExtensionHostError.transport("store read failed (not JSON)")
        }
    }

    func storeSet(key: String, value: JSONValue) async throws {
        let data = try JSONEncoder().encode(value)
        let result = try await call(path: storePath(key), init: HostCallInit(
            body: String(bytes: data, encoding: .utf8) ?? "null", headers: ["content-type": "application/json"],
            method: "PUT"
        ))
        guard result.status == 204 else { throw ExtensionHostError.transport("store write failed (\(result.status))") }
    }

    func storeDelete(key: String) async throws {
        let result = try await call(path: storePath(key), init: HostCallInit(method: "DELETE"))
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

    func clipboardWrite(content: HostContent) async throws {
        try effects.writeClipboard(content)
    }

    func download(name: String, content: HostContent) async throws -> HostDownloadOutcome {
        try await effects.save(name, content)
    }
}
