import Foundation
import LwyCore
import LwyDaemon
import LwyDesign
@testable import LwyWorkspace
import Testing
import UniformTypeIdentifiers

@Suite("Extension host attachment: registry, scoped tokens, calls")
@MainActor
struct ExtensionHostAttachmentTests {
    private static let primary = "primary-secret"
    private static let base = URL(string: "http://127.0.0.1:3456")!

    /// A fake daemon that records every request and answers the registry, minting, and data.
    @MainActor
    private final class Daemon {
        var requests: [URLRequest] = []
        var minted = 0
        var registryStatus = 200
        /// Scoped tokens the daemon no longer knows (as after a restart), answered with 401.
        var forgotten: Set<String> = []
        /// Whether the registry also lists an offline static bundle (`lab`).
        var offlineBundle = false
        static let labHash = String(repeating: "ab", count: 32)
        private var labEntry: String {
            """
            ,{"id":"lab","boundary":"base","edition":"oss",
              "features":[{"id":"lab","menu":"Lab","path":"/ext/lab/algorithm-lab.html","group":"learn","order":3,
                           "needs":"offline","ui":"static","offline":true,"snapshot":"\(Self.labHash)"}]}
            """
        }

        func transport(_ request: URLRequest) async throws -> (Data, URLResponse) {
            requests.append(request)
            let path = request.url?.path ?? ""
            let auth = request.value(forHTTPHeaderField: "Authorization") ?? ""
            func response(_ status: Int, _ body: String) -> (Data, URLResponse) {
                (Data(body.utf8), HTTPURLResponse(url: request.url!, statusCode: status, httpVersion: nil,
                                                  headerFields: ["Content-Type": "application/json"])!)
            }
            switch path {
            case "/api/extensions":
                guard auth == "Bearer \(ExtensionHostAttachmentTests.primary)" else { return response(401, "") }
                return response(registryStatus, """
                [{"id":"canteen","boundary":"work","edition":"internal",
                  "features":[{"id":"canteen","menu":"Canteen","path":"/canteen-app","group":"work","order":1,
                               "needs":"daemon","ui":"service","offline":false},
                              {"id":"hidden","menu":"Hidden","path":"/x","group":"work","order":2,
                               "needs":"daemon","ui":"native","offline":false}]}\(offlineBundle ? labEntry : "")]
                """)
            case "/api/extensions/lab/snapshot":
                guard auth == "Bearer \(ExtensionHostAttachmentTests.primary)" else { return response(401, "") }
                return response(200, """
                {"hash":"\(Self.labHash)","files":[{"path":"algorithm-lab.html","size":5},{"path":"assets/app.js","size":2}]}
                """)
            case "/api/ext/canteen/token":
                guard request.httpMethod == "POST", auth == "Bearer \(ExtensionHostAttachmentTests.primary)" else {
                    return response(401, "")
                }
                minted += 1
                return response(200, "{\"token\":\"scoped-\(minted)\",\"expires_in\":3600}")
            default:
                if let body = Self.labFiles[path] { return response(200, body) }
                guard auth.hasPrefix("Bearer scoped-"), !forgotten.contains(auth) else { return response(401, "") }
                if path.hasSuffix("/store/missing") { return response(404, "no such key") }
                return response(200, "{\"menu\":[]}")
            }
        }

        /// The offline bundle's files, served without a token like the daemon's `/ext/` route.
        static let labFiles = ["/ext/lab/algorithm-lab.html": "<h1>x", "/ext/lab/assets/app.js": "1;"]
    }

    private func cacheRoot(_ tag: String) -> URL {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("lwy-ext-cache-\(ProcessInfo.processInfo.processIdentifier)-\(tag)", isDirectory: true)
        try? FileManager.default.removeItem(at: root)
        return root
    }

    private func attachment(_ daemon: Daemon, cache: ExtensionCache? = nil, connected: Bool = true,
                            now: @escaping () -> Date = Date.init) -> ExtensionHostAttachment {
        ExtensionHostAttachment(connection: connected ? ClientConnection(baseURL: Self.base, token: Self.primary) : nil,
                                cache: cache ?? ExtensionCache(root: cacheRoot("default")),
                                transport: { try await daemon.transport($0) }, now: now)
    }

    @Test("Offline bundles are cached under their snapshot hash and register without a daemon")
    func offlineCache() async throws {
        let daemon = Daemon()
        daemon.offlineBundle = true
        let cache = ExtensionCache(root: cacheRoot("offline"))
        let online = attachment(daemon, cache: cache)
        await online.refresh()
        #expect(online.features.map(\.id) == ["canteen", "lab"])
        let cached = try #require(cache.cached(feature: "lab", hash: Daemon.labHash))
        #expect(FileManager.default.fileExists(atPath: cached.appendingPathComponent("algorithm-lab.html").path))
        #expect(FileManager.default.fileExists(atPath: cached.appendingPathComponent("assets/app.js").path))
        let fetched = daemon.requests.compactMap { $0.url?.path }.filter { $0.hasPrefix("/ext/lab/") }
        #expect(fetched == ["/ext/lab/algorithm-lab.html", "/ext/lab/assets/app.js"])
        // A second refresh finds the bundle cached and fetches nothing again.
        let before = daemon.requests.count
        await online.refresh()
        #expect(daemon.requests.count == before + 2, "the registry and the menu")
        // Without a daemon, only the cached offline feature registers, from the saved registry.
        let offline = attachment(daemon, cache: cache, connected: false)
        #expect(offline.features.map(\.id) == ["lab"])
        let lab = try #require(offline.entries.first?.features.first)
        #expect(offline.offlineDocument(for: lab)?.lastPathComponent == "algorithm-lab.html")
        let canteen = ExtensionFeatureEntry.fixture(id: "canteen", menu: "Canteen", path: "/canteen-app", group: "work")
        #expect(offline.offlineDocument(for: canteen) == nil)
        try? FileManager.default.removeItem(at: cache.root)
    }

    @Test("Features sharing one bundle hash fetch it once, store it once, and prune what the registry dropped")
    func sharedBundle() async throws {
        let hash = String(repeating: "cd", count: 32)
        let cache = ExtensionCache(root: cacheRoot("shared"))
        let legacy = cache.root.appendingPathComponent("lab/\(Daemon.labHash)", isDirectory: true)
        try FileManager.default.createDirectory(at: legacy, withIntermediateDirectories: true)
        let orphan = cache.directory(hash: String(repeating: "ee", count: 32))
        try FileManager.default.createDirectory(at: orphan, withIntermediateDirectories: true)
        let requests = RequestLog()
        let host = ExtensionHostAttachment(
            connection: ClientConnection(baseURL: Self.base, token: Self.primary), cache: cache,
            transport: { request in
                let path = await requests.record(request)
                let body = switch path {
                case "/api/extensions":
                    """
                    [{"id":"utilities","boundary":"base","edition":"oss","features":[
                      {"id":"tool-json","menu":"JSON","path":"/ext/tool-json/utilities.html?tool=json","group":"tools",
                       "order":1,"needs":"offline","ui":"static","offline":true,"snapshot":"\(hash)"},
                      {"id":"tool-diff","menu":"Diff","path":"/ext/tool-diff/utilities.html?tool=diff","group":"tools",
                       "order":2,"needs":"offline","ui":"static","offline":true,"snapshot":"\(hash)"}]}]
                    """
                case "/api/extensions/tool-json/snapshot":
                    "{\"hash\":\"\(hash)\",\"files\":[{\"path\":\"utilities.html\",\"size\":2}]}"
                default: "ok"
                }
                return (Data(body.utf8), HTTPURLResponse(url: request.url!, statusCode: 200, httpVersion: nil,
                                                         headerFields: nil)!)
            }, now: Date.init
        )
        await host.refresh()
        #expect(await requests.paths == ["/api/extensions", "/api/menu", "/api/extensions/tool-json/snapshot",
                                         "/ext/tool-json/utilities.html"])
        let names = (try? FileManager.default.contentsOfDirectory(atPath: cache.root.path))?.sorted()
        #expect(names == ["bundles", "registry.json"], "legacy per-feature directories are pruned")
        let bundles = try FileManager.default.contentsOfDirectory(atPath: cache.root.appendingPathComponent("bundles").path)
        #expect(bundles == [hash], "one copy; the unreferenced hash is pruned")
        let offline = ExtensionHostAttachment(connection: nil, cache: cache, transport: { _ in throw URLError(.notConnectedToInternet) },
                                              now: Date.init)
        #expect(offline.features.map(\.id) == ["tool-json", "tool-diff"])
        try? FileManager.default.removeItem(at: cache.root)
    }

    /// Records request paths across the transport's concurrency boundary.
    private actor RequestLog {
        private(set) var paths: [String] = []
        func record(_ request: URLRequest) -> String {
            let path = request.url?.path ?? ""
            paths.append(path)
            return path
        }
    }

    @Test("Refresh registers one web feature per hosted entry and skips unknown UI kinds")
    func refresh() async {
        let daemon = Daemon()
        let host = attachment(daemon)
        await host.refresh()
        #expect(host.failure == nil)
        #expect(host.entries.map(\.id) == ["canteen"])
        #expect(host.features.map(\.id) == ["canteen"])
        #expect(host.features.first?.group == .work)
        daemon.registryStatus = 500
        await host.refresh()
        #expect(host.failure?.code?.isEmpty == false)
        host.connectionDidChange(to: nil)
        #expect(host.features.isEmpty && host.entries.isEmpty && host.failure == nil)
        await host.refresh()
        #expect(host.features.isEmpty)
    }

    @Test("A refused token is reported for the shell; another failure or a new connection clears it")
    func credentialRefused() async {
        let daemon = Daemon()
        let host = ExtensionHostAttachment(connection: ClientConnection(baseURL: Self.base, token: "stale"),
                                           cache: ExtensionCache(root: cacheRoot("refused")),
                                           transport: { try await daemon.transport($0) }, now: Date.init)
        await host.refresh()
        #expect(host.credentialRefused)
        #expect(host.failure != nil)
        host.connectionDidChange(to: ClientConnection(baseURL: Self.base, token: Self.primary))
        #expect(!host.credentialRefused)
        daemon.registryStatus = 500
        await host.refresh()
        #expect(!host.credentialRefused)
        #expect(host.failure != nil)
        daemon.registryStatus = 200
        await host.refresh()
        #expect(!host.credentialRefused && host.failure == nil)
    }

    @Test("Calls carry a scoped token minted once with the primary, and never the primary itself")
    func scopedCalls() async throws {
        let daemon = Daemon()
        let host = attachment(daemon)
        let first = try await host.call(extension: "canteen", path: "/api/canteen/menu", init: ExtensionHostCallInit())
        #expect(first.status == 200 && first.body == "{\"menu\":[]}")
        #expect(first.headers["content-type"] == "application/json")
        _ = try await host.call(extension: "canteen", path: "/api/canteen/menu",
                                init: HostCallInit(body: "{}", headers: ["Authorization": "Bearer forged"],
                                                   method: "POST"))
        #expect(daemon.minted == 1)
        let data = daemon.requests.filter { $0.url?.path != "/api/ext/canteen/token" }
        #expect(data.count == 2)
        for request in data {
            #expect(request.value(forHTTPHeaderField: "Authorization") == "Bearer scoped-1")
        }
        #expect(data.last?.httpMethod == "POST")
        #expect(data.last?.httpBody == Data("{}".utf8))
        await #expect(throws: ExtensionHostError.refused("only /api/ paths may be called")) {
            try await host.call(extension: "canteen", path: "/ext/other/", init: ExtensionHostCallInit())
        }
    }
}

/// Scoped tokens, page calls, and the services: the same suite, its fake daemon, and helpers.
extension ExtensionHostAttachmentTests {
    @Test("A cached token the daemon refuses is re-minted once and the call retried once")
    func remintOn401() async throws {
        let daemon = Daemon()
        let host = attachment(daemon)
        let path = "/api/canteen/menu"
        _ = try await host.call(extension: "canteen", path: path, init: ExtensionHostCallInit())
        // The daemon restarted: the cached token is unknown, the fresh one works.
        daemon.forgotten = ["Bearer scoped-1"]
        let retried = try await host.call(extension: "canteen", path: path, init: ExtensionHostCallInit())
        #expect(retried.status == 200)
        #expect(daemon.minted == 2)
        // A refusal of the fresh token too is the page's answer: one re-mint, no loop.
        daemon.forgotten = ["Bearer scoped-2", "Bearer scoped-3"]
        let refused = try await host.call(extension: "canteen", path: path, init: ExtensionHostCallInit())
        #expect(refused.status == 401)
        #expect(daemon.minted == 3)
        let data = daemon.requests.filter { $0.url?.path == path }
        #expect(data.count == 5)
    }

    @Test("A freshly minted token refused with 401 is not minted again")
    func noRemintForFreshToken() async throws {
        let daemon = Daemon()
        daemon.forgotten = ["Bearer scoped-1"]
        let host = attachment(daemon)
        let result = try await host.call(extension: "canteen", path: "/api/canteen/menu", init: ExtensionHostCallInit())
        #expect(result.status == 401)
        #expect(daemon.minted == 1)
    }

    @Test("Page paths with dot segments are refused before any request")
    func dotSegmentsRefused() async {
        let daemon = Daemon()
        let host = attachment(daemon)
        for path in ["/api/../ext/lab/x", "/api/%2e%2e/ext/lab/x"] {
            await #expect(throws: ExtensionHostError.refused("only /api/ paths may be called")) {
                try await host.call(extension: "canteen", path: path, init: ExtensionHostCallInit())
            }
        }
        #expect(daemon.requests.allSatisfy { $0.url?.path == "/api/ext/canteen/token" })
    }

    @Test("A refused redirect fails the registry and a page call without forwarding the token")
    func redirectRefused() async throws {
        let host = ExtensionHostAttachment(
            connection: ClientConnection(baseURL: Self.base, token: Self.primary),
            cache: ExtensionCache(root: cacheRoot("redirect")),
            transport: { request in
                if request.url?.path == "/api/ext/canteen/token" {
                    let body = Data(#"{"token":"scoped-1","expires_in":3600}"#.utf8)
                    return (body, HTTPURLResponse(url: request.url!, statusCode: 200, httpVersion: nil, headerFields: nil)!)
                }
                // What the guarded URLSession transport leaves after declining a redirect.
                return (Data(), HTTPURLResponse(url: request.url!, statusCode: 302, httpVersion: nil,
                                                headerFields: ["Location": "https://elsewhere.test/"])!)
            }, now: Date.init
        )
        await host.refresh()
        #expect(host.failure != nil)
        #expect(!host.credentialRefused)
        let call = try await host.call(extension: "canteen", path: "/api/canteen/menu", init: ExtensionHostCallInit())
        #expect(call.status == 302, "the page sees the unfollowed redirect, never the other origin's answer")
        let throwing = ExtensionHostAttachment(
            connection: ClientConnection(baseURL: Self.base, token: Self.primary),
            cache: ExtensionCache(root: cacheRoot("redirect-throw")),
            transport: { request in
                if request.url?.path == "/api/ext/canteen/token" {
                    let body = Data(#"{"token":"scoped-1","expires_in":3600}"#.utf8)
                    return (body, HTTPURLResponse(url: request.url!, statusCode: 200, httpVersion: nil, headerFields: nil)!)
                }
                throw DaemonClientError.redirectRefused
            }, now: Date.init
        )
        await #expect(throws: ExtensionHostError.transport("the daemon redirected the call")) {
            try await throwing.call(extension: "canteen", path: "/api/canteen/menu", init: ExtensionHostCallInit())
        }
    }

    @Test("A token is re-minted once it is about to expire")
    func expiry() async throws {
        let daemon = Daemon()
        var clock = Date(timeIntervalSince1970: 1000)
        let host = attachment(daemon) { clock }
        _ = try await host.scopedToken(for: "canteen")
        _ = try await host.scopedToken(for: "canteen")
        #expect(daemon.minted == 1)
        clock = clock.addingTimeInterval(3600 - 30)
        _ = try await host.scopedToken(for: "canteen")
        #expect(daemon.minted == 2)
    }

    @Test("The services for one extension translate store and notify onto the attachment")
    func services() async throws {
        let daemon = Daemon()
        let host = attachment(daemon)
        host.presentation = { EmbeddedPresentation(theme: .dark, palette: .aurora, language: .simplifiedChinese) }
        let services = host.services(for: "canteen")
        #expect(services.presentation() == HostPresentation(
            currency: "system", hourCycle: "system", language: "zh-CN", measurement: "system", mode: .dark,
            palette: "aurora", region: "system", temperature: "system", timeZone: "system", weekStart: "system"
        ))
        let regional = RegionalSettings(region: "GB", timeZone: "Europe/London", currency: "GBP",
                                        measurement: "imperial", temperature: "celsius", hourCycle: "h23",
                                        weekStart: "monday")
        host.presentation = { EmbeddedPresentation(theme: .light, palette: .nebula, language: .english, regional: regional) }
        #expect(services.presentation() == HostPresentation(
            currency: "GBP", hourCycle: "h23", language: "en", measurement: "imperial", mode: .light,
            palette: "nebula", region: "GB", temperature: "celsius", timeZone: "Europe/London", weekStart: "monday"
        ))
        let stored = try await services.storeGet(key: "prefs")
        #expect(stored == .object(["menu": .array([])]))
        #expect(try await services.storeGet(key: "missing") == nil)
        try await services.notify(title: "Hello", body: "world")
        #expect(host.notices.map(\.title) == ["Hello"])
        await #expect(throws: ExtensionHostError.self) { try await services.open(url: "http://insecure.example/") }
        let paths = daemon.requests.compactMap { $0.url?.path }
        #expect(paths.contains("/api/ext/canteen/store/prefs"))
    }

    @Test("A page's clipboard and download requests reach the injected system effects as bytes")
    func effects() async throws {
        let host = attachment(Daemon())
        let services = try #require(host.services(for: "canteen") as? AttachmentHostServices)
        var copied: [Data] = []
        var saved: [(String, String?)] = []
        services.effects = HostSystemEffects(
            writeClipboard: { try copied.append($0.data()) },
            save: { name, content in
                saved.append((name, content.uniformType?.identifier))
                return .cancelled
            }
        )
        try await services.clipboardWrite(content: HostContent(mime: "image/png", base64: "AQID"))
        let outcome = try await services.download(name: "menu.json",
                                                  content: HostContent(mime: "application/json; charset=utf-8", text: "{}"))
        #expect(copied == [Data([1, 2, 3])])
        #expect(outcome == .cancelled)
        #expect(saved.map(\.0) == ["menu.json"])
        let jsonType = try #require(UTType(mimeType: "application/json"))
        #expect(saved.map(\.1) == [jsonType.identifier])
    }
}
