import Foundation
import LwyDaemon
import LwyDesign
@testable import LwyWorkspace
import Testing

@Suite("Extension registry decoding and page URLs")
struct ExtensionCatalogTests {
    /// The regional hint parameters, in order, and their values when every choice is `system`.
    private static let regionalNames = ["region", "tz", "currency", "units", "temp", "hour", "week"]
    private static let regionalSystem = Array(repeating: "system", count: regionalNames.count)

    private let registry = """
    [{"id":"canteen","boundary":"work","edition":"internal",
      "service":{"host":"127.0.0.1","port":7801,"serve":"canteen","listening":true},
      "features":[{"id":"canteen","menu":"Canteen","path":"/canteen-app/?view=week#today","group":"work",
                   "order":10,"icon":"canteen","titles":{"en":"Canteen","zh-Hans":"食堂"},
                   "needs":"daemon","ui":"service","offline":false}]},
     {"id":"learning","boundary":"self","edition":"personal",
      "features":[{"id":"performance-course","menu":"Performance & Stability","path":"/ext/performance-course",
                   "group":"learn","order":50,"icon":"document","needs":"offline","ui":"static","offline":true}]}]
    """

    @Test("The registry decodes into entries with their features, and absent fields stay optional")
    func decodes() throws {
        let entries = try ExtensionCatalog.decode(Data(registry.utf8))
        #expect(entries.map(\.id) == ["canteen", "learning"])
        let canteen = try #require(entries.first?.features.first)
        #expect(canteen.navigationGroup == .work)
        #expect(canteen.titles?["zh-Hans"] == "食堂")
        let course = try #require(entries.last?.features.first)
        #expect(course.titles == nil)
        #expect(course.ui == .static && course.offline)
        #expect(course.navigationGroup == .learn)
    }

    @Test("Titles follow the client's locale and fall back to the wire-language menu")
    func titles() {
        let feature = ExtensionFeatureEntry.fixture(id: "canteen", menu: "Canteen", path: "/canteen-app", group: "work",
                                                    titles: ["en": "Canteen", "zh-Hans": "食堂"])
        #expect(feature.title(for: Locale(identifier: "zh-Hans")) == "食堂")
        #expect(feature.title(for: Locale(identifier: "zh-CN")) == "食堂")
        #expect(feature.title(for: Locale(identifier: "en-US")) == "Canteen")
        #expect(feature.title(for: Locale(identifier: "fr")) == "Canteen")
        let bare = ExtensionFeatureEntry.fixture(id: "x", menu: "Wire", path: "/ext/x", group: "cafeteria")
        #expect(bare.title(for: Locale(identifier: "zh-Hans")) == "Wire")
        #expect(bare.navigationGroup == .workspace)
    }

    @Test("The page URL is the feature path on the daemon origin with the presentation hint appended")
    func pageURL() throws {
        let base = try #require(URL(string: "http://127.0.0.1:3456"))
        let hint = EmbeddedPresentation(theme: .dark, palette: .aurora, language: .english)
        let feature = ExtensionFeatureEntry.fixture(id: "canteen", menu: "Canteen", path: "/canteen-app/?view=week#today",
                                                    group: "work")
        let url = try #require(ExtensionCatalog.url(for: feature, baseURL: base, presentation: hint))
        #expect(url.scheme == "http" && url.host == "127.0.0.1" && url.port == 3456)
        let parts = try #require(URLComponents(url: url, resolvingAgainstBaseURL: false))
        #expect(parts.path == "/canteen-app/")
        #expect(url.fragment == "today")
        let items = try #require(parts.queryItems)
        #expect(items.map(\.name) == ["view", "embedded", "mode", "palette", "lang"] + Self.regionalNames)
        #expect(items.map(\.value) == ["week", "1", "dark", "aurora", "en"] + Self.regionalSystem)
        // Only absolute paths on the origin: a scheme-relative or foreign location is refused.
        let foreign = ExtensionFeatureEntry.fixture(id: "x", menu: "x", path: "//evil.example/", group: "work")
        #expect(ExtensionCatalog.url(for: foreign, baseURL: base, presentation: hint) == nil)
        let relative = ExtensionFeatureEntry.fixture(id: "x", menu: "x", path: "canteen", group: "work")
        #expect(ExtensionCatalog.url(for: relative, baseURL: base, presentation: hint) == nil)
    }

    @Test("A hint name the feature path already carries appears once, with the hint's value")
    func hintReplacesSameName() throws {
        let base = try #require(URL(string: "http://127.0.0.1:3456"))
        let hint = EmbeddedPresentation(theme: .dark, palette: .aurora, language: .english)
        let feature = ExtensionFeatureEntry.fixture(id: "x", menu: "x", path: "/ext/x/x.html?lang=zh-CN&tool=a&mode=light",
                                                    group: "tools")
        let url = try #require(ExtensionCatalog.url(for: feature, baseURL: base, presentation: hint))
        let items = try #require(URLComponents(url: url, resolvingAgainstBaseURL: false)?.queryItems)
        #expect(items.filter { $0.name == "lang" }.map(\.value) == ["en"])
        #expect(items.filter { $0.name == "mode" }.map(\.value) == ["dark"])
        #expect(items.first?.name == "tool")
        let offline = ExtensionCatalog.offlineURL(for: feature, document: URL(fileURLWithPath: "/tmp/x.html"),
                                                  presentation: hint)
        let offlineItems = try #require(URLComponents(url: offline, resolvingAgainstBaseURL: false)?.queryItems)
        #expect(offlineItems.filter { $0.name == "lang" }.map(\.value) == ["en"])
    }

    @Test("Offline, the cached document keeps the feature path's query and fragment ahead of the hint")
    func offlineURL() throws {
        let hint = EmbeddedPresentation(theme: .light, palette: .cobalt, language: .simplifiedChinese)
        let document = URL(fileURLWithPath: "/tmp/extensions/bundles/abc/utilities.html")
        func page(_ path: String) throws -> URLComponents {
            let feature = ExtensionFeatureEntry.fixture(id: "tool", menu: "Tool", path: path, group: "tools")
            let url = ExtensionCatalog.offlineURL(for: feature, document: document, presentation: hint)
            #expect(url.isFileURL && url.path == document.path)
            return try #require(URLComponents(url: url, resolvingAgainstBaseURL: false))
        }
        let json = try page("/ext/tool-json/utilities.html?tool=json#tree")
        #expect(json.queryItems?.map(\.name) == ["tool", "embedded", "mode", "palette", "lang"] + Self.regionalNames)
        #expect(json.queryItems?.map(\.value) == ["json", "1", "light", "cobalt", "zh-CN"] + Self.regionalSystem)
        #expect(json.fragment == "tree")
        // Two features sharing the bundle open different pages.
        #expect(try page("/ext/tool-diff/utilities.html?tool=diff").queryItems?.first?.value == "diff")
        // Without a query the hint is the whole query, as before.
        let bare = try page("/ext/lab/algorithm-lab.html")
        #expect(bare.queryItems?.map(\.name) == ["embedded", "mode", "palette", "lang"] + Self.regionalNames)
        #expect(bare.fragment == nil)
    }

    @Test("A feature with a ui value newer than the contract is left out; its entry and siblings stay")
    func unknownUi() throws {
        let body = """
        [{"id":"lab","boundary":"lab","edition":"personal","features":[
          {"id":"a","menu":"A","path":"/ext/a/","group":"learn","order":1,"needs":"daemon","ui":"native","offline":false},
          {"id":"b","menu":"B","path":"/ext/b/","group":"learn","order":2,"needs":"daemon","ui":"route","offline":false}]}]
        """
        let entries = try ExtensionCatalog.decode(Data(body.utf8))
        #expect(entries.map(\.id) == ["lab"])
        #expect(entries.first?.features.map(\.id) == ["b"])
    }

    @Test("The Rust registry fixture reads through the catalog, keeping each feature's placement")
    func rustRegistry() throws {
        let fixture = try JSONDecoder().decode([String: JSONValue].self, from: Data(contentsOf: Self.daemonFixtures))
        let entries = try ExtensionCatalog.decode(JSONEncoder().encode(#require(fixture["registry"])))
        #expect(entries.map(\.id) == ["lab", "empty"])
        let lab = try #require(entries.first)
        #expect(lab.features.map(\.ui) == [.static, .service, .route])
        #expect(lab.features.allSatisfy { $0.navigationGroup == .learn })
        #expect(lab.features.first?.bundleDocument == "algorithm-lab.html")
        #expect(lab.features.first?.title(for: Locale(identifier: "zh-Hans")) == "Lab")
        #expect(lab.service?.port == 4610)
    }

    @Test("The shell's catalog groups are exactly the generated NavGroup, in its order, then workspace")
    func navGroupOrder() {
        #expect(ClientFeatureGroup.allCases.dropLast().map(\.rawValue) == NavGroup.allCases.map(\.rawValue))
        #expect(ClientFeatureGroup.allCases.last == .workspace)
        #expect(ClientFeatureGroup.workspace.navGroup == nil)
        for group in NavGroup.allCases {
            #expect(ClientFeatureGroup(group).navGroup == group)
        }
    }

    private static let daemonFixtures = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent() // LwyWorkspaceTests
        .deletingLastPathComponent() // Tests
        .deletingLastPathComponent() // LwyKit
        .appendingPathComponent("Fixtures/daemon-wire.json")
}
