import Foundation
import LwyDaemon
@testable import LwyWorkspace
import Testing

/// `Fixtures/daemon-wire.json`: `menuInput` (a scrambled registry of two boundaries) and `menu`
/// (the menu the daemon assembles from it), the parity case the daemon and the web assert too.
private enum MenuFixtures {
    static let url = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent() // LwyWorkspaceTests
        .deletingLastPathComponent() // Tests
        .deletingLastPathComponent() // LwyKit
        .appendingPathComponent("Fixtures/daemon-wire.json")

    static func data(_ name: String) throws -> Data {
        let all = try #require(JSONSerialization.jsonObject(with: Data(contentsOf: url)) as? [String: Any])
        return try JSONSerialization.data(withJSONObject: #require(all[name]))
    }

    static func menu() throws -> LwyDaemon.Menu {
        try ExtensionCatalog.decodeMenu(data("menu"))
    }

    static func registry() throws -> [ExtensionEntry] {
        try ExtensionCatalog.decode(data("menuInput"))
    }
}

@Suite("The daemon's menu places hosted features; the client never sorts")
@MainActor
struct MenuPlacementTests {
    private func cacheRoot(_ tag: String) -> URL {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("lwy-menu-\(ProcessInfo.processInfo.processIdentifier)-\(tag)", isDirectory: true)
        try? FileManager.default.removeItem(at: root)
        return root
    }

    /// A disconnected host over an empty cache: the web features only need it as their host.
    private func host(_ tag: String) -> ExtensionHostAttachment {
        ExtensionHostAttachment(connection: nil, cache: ExtensionCache(root: cacheRoot(tag)),
                                transport: { _ in throw URLError(.notConnectedToInternet) }, now: Date.init)
    }

    /// The registry's features as the host registers them, in the registry's (scrambled) order.
    private func hosted(_ entries: [ExtensionEntry], host: ExtensionHostAttachment) -> [ClientFeature] {
        entries.flatMap { entry in
            entry.features.map { WebClientFeature.make(extension: entry.id, feature: $0, host: host) }
        }
    }

    @Test("The fixture registry renders in exactly the fixture menu's group and item sequence")
    func parity() throws {
        let menu = try MenuFixtures.menu()
        let registry = try ClientFeatureRegistry(features: hosted(MenuFixtures.registry(), host: host("parity")),
                                                 catalog: .empty, menu: menu)
        let groups = registry.groups
        // The same sequence the daemon assembles and the web console renders.
        #expect(groups == [.dashboard, .learn, .tools, .life, .workspace])
        #expect(groups.map { registry.features(in: $0).map(\.id) }
            == [["clock"], ["vocab", "cards", "reader", "history", "study-history"], ["json"], ["budget"], ["notes"]])
        #expect(groups == menu.groups.map { $0.group.map(ClientFeatureGroup.init) ?? .workspace })
        #expect(groups.map { registry.features(in: $0).map(\.id) } == menu.groups.map { $0.items.map(\.id) })
        // Badges only where two items of a group share a title; titles from the menu's map.
        let badges = Dictionary(uniqueKeysWithValues: registry.features.map { ($0.id, $0.badge) })
        #expect(badges["history"] == "lwy")
        #expect(badges["study-history"] == "Self")
        #expect(badges.filter { $0.value != nil }.count == 2)
        let vocab = try #require(menu.groups.flatMap(\.items).first { $0.id == "vocab" })
        let feature = try #require(registry.features.first { $0.id == "vocab" })
        #expect(feature.title(locale: Locale(identifier: "zh-Hans")) == vocab.titles?["zh-CN"])
        #expect(feature.title(locale: Locale(identifier: "en")) == vocab.menu)
    }

    @Test("Compiled features follow the menu's in their group; an unlisted hosted feature comes last")
    func compiledAndUnlisted() throws {
        let host = host("mixed")
        let listed = try hosted(MenuFixtures.registry(), host: host).filter { $0.id != "reader" }
        let extra = WebClientFeature.make(
            extension: "study",
            feature: .fixture(id: "extra", menu: "Extra", path: "/ext/extra/index.html", group: "learn"),
            host: host
        )
        let features = [extra, .fixture("fixture-learn", group: .learn), .fixture("settings", group: .device)] + listed
        let menu = try MenuFixtures.menu()
        let registry = try ClientFeatureRegistry(features: features, catalog: .empty, menu: menu)
        // `reader` has no hosted feature, so its menu item is skipped.
        #expect(registry.features(in: .learn).map(\.id)
            == ["vocab", "cards", "history", "study-history", "fixture-learn", "extra"])
        // A group only compiled features fill keeps its catalog position among the menu's.
        #expect(registry.groups == [.dashboard, .learn, .tools, .life, .device, .workspace])
        #expect(ClientFeatureRegistry.unlisted(registry.features, in: menu).map(\.id) == ["extra"])
        // Without a menu, hosted features stay in their declared groups in registration order.
        let unplaced = try ClientFeatureRegistry(features: features, catalog: .empty)
        #expect(unplaced.features(in: .learn).map(\.id)
            == ["fixture-learn", "extra", "study-history", "vocab", "history", "cards"])
        #expect(unplaced.features.allSatisfy { $0.badge == nil })
    }

    @Test("A menu group naming a catalog group this client does not know lands in the fallback")
    func unknownGroup() throws {
        let menu = try ExtensionCatalog.decodeMenu(Data("""
        {"groups":[{"group":"someday","label":"Someday","items":[
          {"id":"vocab","boundary":"self","edition":"personal","path":"/ext/vocab/index.html",
           "menu":"Vocabulary","route":false}]}]}
        """.utf8))
        #expect(menu.groups.first?.group == nil)
        let registry = try ClientFeatureRegistry(features: hosted(MenuFixtures.registry(), host: host("unknown")),
                                                 catalog: .empty, menu: menu)
        #expect(registry.features(in: .workspace).first?.id == "vocab")
    }

    @Test("The menu is fetched with the registry and cached, so an offline start keeps its order")
    func offlineOrder() async throws {
        let hash = String(repeating: "cd", count: 32)
        let cache = ExtensionCache(root: cacheRoot("offline"))
        let online = ExtensionHostAttachment(
            connection: ClientConnection(baseURL: URL(string: "http://127.0.0.1:3456")!, token: "primary"),
            cache: cache,
            transport: { request in
                let body = switch request.url?.path ?? "" {
                case "/api/extensions":
                    """
                    [{"id":"utilities","boundary":"base","edition":"oss","features":[
                      {"id":"tool-json","menu":"JSON","path":"/ext/tool-json/utilities.html?tool=json","group":"tools",
                       "order":1,"needs":"offline","ui":"static","offline":true,"snapshot":"\(hash)"},
                      {"id":"tool-diff","menu":"Diff","path":"/ext/tool-diff/utilities.html?tool=diff","group":"tools",
                       "order":2,"needs":"offline","ui":"static","offline":true,"snapshot":"\(hash)"}]}]
                    """
                case "/api/menu":
                    """
                    {"groups":[{"group":"tools","label":"Tools","items":[
                      {"id":"tool-diff","boundary":"base","edition":"oss","path":"/ext/tool-diff/utilities.html?tool=diff",
                       "menu":"Diff","route":false},
                      {"id":"tool-json","boundary":"base","edition":"oss","path":"/ext/tool-json/utilities.html?tool=json",
                       "menu":"JSON","route":false}]}]}
                    """
                case "/api/extensions/tool-json/snapshot":
                    "{\"hash\":\"\(hash)\",\"files\":[{\"path\":\"utilities.html\",\"size\":2}]}"
                default: "ok"
                }
                return (Data(body.utf8), HTTPURLResponse(url: request.url!, statusCode: 200, httpVersion: nil,
                                                         headerFields: nil)!)
            }, now: Date.init
        )
        await online.refresh()
        let menu = try #require(online.menu)
        let order = try ClientFeatureRegistry(features: online.features, catalog: .empty, menu: menu)
            .features(in: .tools).map(\.id)
        #expect(order == ["tool-diff", "tool-json"], "the menu's order, not the registry's")
        let offline = ExtensionHostAttachment(connection: nil, cache: cache,
                                              transport: { _ in throw URLError(.notConnectedToInternet) }, now: Date.init)
        #expect(offline.menu == menu)
        let restored = try ClientFeatureRegistry(features: offline.features, catalog: .empty, menu: offline.menu)
        #expect(restored.features(in: .tools).map(\.id) == order)
        try? FileManager.default.removeItem(at: cache.root)
    }
}
