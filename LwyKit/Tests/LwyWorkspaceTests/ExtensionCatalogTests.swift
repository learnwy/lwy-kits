import Foundation
import LwyDesign
@testable import LwyWorkspace
import Testing

@Suite("Extension registry decoding and page URLs")
struct ExtensionCatalogTests {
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
        #expect(course.ui == "static" && course.offline)
        #expect(course.navigationGroup == .learn)
    }

    @Test("Titles follow the client's locale and fall back to the wire-language menu")
    func titles() {
        let feature = ExtensionFeatureEntry(id: "canteen", menu: "Canteen", path: "/canteen-app", group: "work",
                                            titles: ["en": "Canteen", "zh-Hans": "食堂"])
        #expect(feature.title(for: Locale(identifier: "zh-Hans")) == "食堂")
        #expect(feature.title(for: Locale(identifier: "zh-CN")) == "食堂")
        #expect(feature.title(for: Locale(identifier: "en-US")) == "Canteen")
        #expect(feature.title(for: Locale(identifier: "fr")) == "Canteen")
        let bare = ExtensionFeatureEntry(id: "x", menu: "Wire", path: "/ext/x", group: "cafeteria")
        #expect(bare.title(for: Locale(identifier: "zh-Hans")) == "Wire")
        #expect(bare.navigationGroup == .workspace)
    }

    @Test("The page URL is the feature path on the daemon origin with the presentation hint appended")
    func pageURL() throws {
        let base = try #require(URL(string: "http://127.0.0.1:3456"))
        let hint = EmbeddedPresentation(theme: .dark, palette: .tide, language: .english)
        let feature = ExtensionFeatureEntry(id: "canteen", menu: "Canteen", path: "/canteen-app/?view=week#today",
                                            group: "work")
        let url = try #require(ExtensionCatalog.url(for: feature, baseURL: base, presentation: hint))
        #expect(url.scheme == "http" && url.host == "127.0.0.1" && url.port == 3456)
        let parts = try #require(URLComponents(url: url, resolvingAgainstBaseURL: false))
        #expect(parts.path == "/canteen-app/")
        #expect(url.fragment == "today")
        let items = try #require(parts.queryItems)
        #expect(items.map(\.name) == ["view", "embedded", "mode", "palette", "lang"])
        #expect(items.map(\.value) == ["week", "1", "dark", "tide", "en"])
        // Only absolute paths on the origin: a scheme-relative or foreign location is refused.
        let foreign = ExtensionFeatureEntry(id: "x", menu: "x", path: "//evil.example/", group: "work")
        #expect(ExtensionCatalog.url(for: foreign, baseURL: base, presentation: hint) == nil)
        let relative = ExtensionFeatureEntry(id: "x", menu: "x", path: "canteen", group: "work")
        #expect(ExtensionCatalog.url(for: relative, baseURL: base, presentation: hint) == nil)
    }
}
