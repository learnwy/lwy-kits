import Foundation
import LwyUI
@testable import LwyWorkspace
import Testing
import WebKit

@MainActor
private final class NoServices: ExtensionHostServices {
    func presentation() -> [String: String] { [:] }
    func call(path _: String, init _: ExtensionHostCallInit) async throws -> ExtensionHostCallResult {
        ExtensionHostCallResult(status: 204, headers: [:], body: "")
    }

    func storeGet(key _: String) async throws -> Any? { nil }
    func storeSet(key _: String, value _: Any?) async throws {}
    func storeDelete(key _: String) async throws {}
    func notify(title _: String, body _: String?) async throws {}
    func open(url _: String) async throws {}
}

@Suite("Hosted extension web view: navigation policy")
@MainActor
struct WebExtensionControllerTests {
    private let origin = URL(string: "http://127.0.0.1:3456")!

    private func controller() -> WebExtensionController {
        WebExtensionController(origin: origin, page: URL(string: "http://127.0.0.1:3456/canteen-app?embedded=1")!,
                               services: NoServices(), openExternal: { _ in })
    }

    @Test("The daemon origin is navigable, an activated public https link opens outside, the rest is blocked")
    func routes() {
        struct Case {
            let raw: String?
            let type: WKNavigationType
            let expected: BundledReaderRoute
        }
        let web = controller()
        let cases = [
            Case(raw: "http://127.0.0.1:3456/canteen-app?embedded=1&mode=dark", type: .other, expected: .document),
            Case(raw: "http://127.0.0.1:3456/api/canteen/menu", type: .other, expected: .document),
            Case(raw: "http://127.0.0.1:3456/ext/performance-course/", type: .linkActivated, expected: .document),
            Case(raw: "http://127.0.0.1:3456/", type: .other, expected: .document),
            Case(raw: "http://127.0.0.1/", type: .other, expected: .blocked),
            Case(raw: "http://127.0.0.1:7801/", type: .other, expected: .blocked),
            Case(raw: "https://127.0.0.1:3456/", type: .other, expected: .blocked),
            Case(raw: "https://example.com/docs", type: .linkActivated, expected: .externalLink),
            Case(raw: "https://example.com/docs", type: .other, expected: .blocked),
            Case(raw: "http://example.com/", type: .linkActivated, expected: .blocked),
            Case(raw: "https://user:pw@example.com/", type: .linkActivated, expected: .blocked),
            Case(raw: "javascript:alert(1)", type: .linkActivated, expected: .blocked),
            Case(raw: "file:///etc/passwd", type: .other, expected: .blocked),
            Case(raw: nil, type: .other, expected: .blocked),
        ]
        for item in cases {
            let url = item.raw.flatMap { URL(string: $0) }
            #expect(web.route(for: url, navigationType: item.type) == item.expected, "\(item.raw ?? "nil")")
        }
    }

    @Test("Offline, only file URLs inside the cached bundle are navigable")
    func fileRoot() {
        let root = URL(fileURLWithPath: "/Cache/lab/abc", isDirectory: true)
        let web = WebExtensionController(origin: root, page: root.appendingPathComponent("algorithm-lab.html"),
                                         services: NoServices(), fileRoot: root, openExternal: { _ in })
        #expect(web.route(for: root.appendingPathComponent("algorithm-lab.html?embedded=1"), navigationType: .other) == .document)
        #expect(web.route(for: root.appendingPathComponent("assets/app.js"), navigationType: .other) == .document)
        #expect(web.route(for: URL(fileURLWithPath: "/Cache/lab/abcd/x.html"), navigationType: .other) == .blocked)
        #expect(web.route(for: URL(fileURLWithPath: "/Cache/lab/abc/../other/x.html"), navigationType: .other) == .blocked)
        #expect(web.route(for: URL(fileURLWithPath: "/etc/hosts"), navigationType: .other) == .blocked)
        let online = controller()
        #expect(online.route(for: root.appendingPathComponent("algorithm-lab.html"), navigationType: .other) == .blocked,
                "without a file root no file URL is navigable")
    }

    @Test("Applying the same page is a no-op and a new page replaces it")
    func apply() {
        let web = controller()
        let same = web.page
        let view = web.makeWebView()
        defer { web.detach(view) }
        web.apply(page: same, to: view)
        #expect(web.page == same)
        let next = URL(string: "http://127.0.0.1:3456/canteen-app?embedded=1&mode=light")!
        web.apply(page: next, to: view)
        #expect(web.page == next)
    }

    @Test("The web view keeps no website data and exposes the host handler")
    func configuration() {
        let web = controller()
        let view = web.makeWebView()
        defer { web.detach(view) }
        #expect(!view.configuration.websiteDataStore.isPersistent)
        #expect(view.navigationDelegate === web)
    }
}
