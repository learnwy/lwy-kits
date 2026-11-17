import Foundation
import LwyDaemon
import LwyDesign
@testable import LwyWorkspace
import Testing
import WebKit

@Suite("Registered feature navigation replaces the scoped host")
@MainActor
struct ExtensionFeatureNavigationTests {
    @MainActor
    private final class Calls {
        var summaries: [String] = []
        func transport(_ request: URLRequest) async throws -> (Data, URLResponse) {
            let path = request.url!.path
            let auth = request.value(forHTTPHeaderField: "Authorization") ?? ""
            var status = 200
            let body: String
            switch path {
            case "/api/extensions":
                body = """
                [{"id":"today","boundary":"base","edition":"oss","features":[
                  {"id":"today","menu":"Today","path":"/today","group":"dashboard","order":1,"needs":"daemon","ui":"route","offline":false}]},
                 {"id":"ai-usage","boundary":"base","edition":"oss","features":[
                  {"id":"ai-usage","menu":"AI usage","path":"/ai-usage","group":"dashboard","order":60,"needs":"daemon","ui":"route","offline":false}]}]
                """
            case "/api/menu": body = "{\"groups\":[]}"
            case "/api/ext/today/token": body = "{\"token\":\"synthetic-today\",\"expires_in\":3600}"
            case "/api/ext/ai-usage/token": body = "{\"token\":\"synthetic-usage\",\"expires_in\":3600}"
            case "/api/coding-usage/summary":
                summaries.append(auth)
                status = auth == "Bearer synthetic-usage" ? 200 : 403
                body = "{}"
            default: status = 404; body = "{}"
            }
            return (Data(body.utf8), HTTPURLResponse(url: request.url!, statusCode: status,
                                                     httpVersion: nil, headerFields: [:])!)
        }
    }

    private let origin = URL(string: "https://daemon.example:443")!

    @Test("Today selects the registered destination; its original sensitive scope remains denied")
    func todayTransition() async throws {
        let calls = Calls()
        let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: root) }
        let host = ExtensionHostAttachment(
            connection: ClientConnection(baseURL: origin, token: "synthetic-primary"),
            cache: ExtensionCache(root: root), transport: { try await calls.transport($0) }, now: Date.init
        )
        await host.refresh()
        #expect(host.features.contains { $0.id == "ai-usage" })
        let today = host.services(for: "today")
        let controller = WebExtensionController(origin: origin, page: origin.appendingPathComponent("today"),
                                                services: today, navigateFeature: { host.navigate(to: $0, from: "today") })
        #expect(calls.summaries.isEmpty, "Today discovery performs no summary call")
        #expect(!controller.activateFeature(at: origin.appendingPathComponent("ai-usage"), navigationType: .other))
        #expect(!controller.activateFeature(at: URL(string: "https://foreign.invalid/ai-usage"), navigationType: .linkActivated))
        #expect(!controller.activateFeature(at: URL(string: "https://daemon.example:444/ai-usage"),
                                            navigationType: .linkActivated))
        #expect(host.requestedFeature == nil)
        try #require(controller.activateFeature(at: URL(string: "https://daemon.example/ai-usage"),
                                                navigationType: .linkActivated))
        let requested = try #require(host.requestedFeature)
        let navigation = ClientNavigation(selection: "today")
        let session = ClientSession(featureAliases: [:], credentials: NoCredentialStore())
        navigation.select(requested, session: session)
        let selected = try #require(navigation.selection)
        #expect(selected == "ai-usage")
        let destination = try #require(host.entries.flatMap(\.features).first { $0.id == selected })
        let hint = EmbeddedPresentation(themeValue: "dark", paletteValue: "cobalt", languageValue: "en")
        let page = try #require(ExtensionCatalog.url(for: destination, baseURL: origin, presentation: hint))
        #expect(page.path == "/ai-usage")
        #expect(URLComponents(url: page, resolvingAgainstBaseURL: false)?.queryItems?.contains(URLQueryItem(name: "embedded", value: "1")) == true)
        let result = try await host.services(for: selected).call(path: "/api/coding-usage/summary", init: HostCallInit())
        #expect(result.status == 200)
        #expect(calls.summaries == ["Bearer synthetic-usage"])
        let denied = try await today.call(path: "/api/coding-usage/summary", init: HostCallInit())
        #expect(denied.status == 403)
        #expect(calls.summaries.last == "Bearer synthetic-today")
    }
}
