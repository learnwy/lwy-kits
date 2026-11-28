import Foundation
import LwyDesign
@testable import LwyUI
import Testing
import WebKit
#if os(macOS)
import AppKit
#endif

@Suite("Bundled reader")
@MainActor
struct BundledReaderTests {
    /// The regional part of a hint whose every regional choice is `system`.
    private static let systemRegional = "region=system&tz=system&currency=system&units=system&temp=system&hour=system&week=system"
    private let file = URL(fileURLWithPath: "/Bundle/Reader/index.html")
    private let english = EmbeddedPresentation(theme: .system, palette: .cobalt, language: .english)

    private func controller(_ presentation: EmbeddedPresentation? = nil, document: URL? = nil,
                            onFailure: @escaping @MainActor () -> Void = {}) -> BundledReaderController {
        BundledReaderController(document: document ?? file, presentation: presentation ?? english,
                                onFailure: onFailure, openExternal: { _ in })
    }

    @Test("Only the document under no query or exactly a hint is admitted; public https links open outside")
    func routes() {
        let reader = controller()
        let base = file.absoluteString
        let scripted: [(String?, BundledReaderRoute)] = [
            (base, .document),
            (reader.documentURL(fragment: "/en/03-chapter.md").absoluteString, .document),
            ("file:///Bundle/Reader/./index.html", .document),
            ("file:///Bundle/index.html", .blocked),
            (base + "?embedded=1&token=secret", .blocked),
            (base + "?chapter=1", .blocked),
            (base + "?embedded=1&embedded=1", .blocked),
            ("https://example.invalid/reference", .blocked),
            (nil, .blocked),
        ]
        let activated: [(String?, BundledReaderRoute)] = [
            (base + "#/zh/02-chapter.md", .document),
            ("file:///Bundle/Reader/other.html", .blocked),
            ("https://example.invalid/reference", .externalLink),
            ("https://user:pass@example.invalid/", .blocked),
            ("http://example.invalid/reference", .blocked),
            ("javascript:alert(1)", .blocked),
        ]
        for (type, cases) in [(WKNavigationType.other, scripted), (.linkActivated, activated)] {
            for (raw, expected) in cases {
                let url = raw.flatMap(URL.init(string:))
                #expect(reader.route(for: url, navigationType: type) == expected, "\(raw ?? "nil")")
            }
        }
    }

    @Test("The document URL carries the presentation hint and nothing else")
    func documentURL() {
        let samples: [(EmbeddedPresentation, String)] = [
            (EmbeddedPresentation(theme: .dark, palette: .classic, language: .simplifiedChinese),
             "file:///Bundle/Reader/index.html?embedded=1&mode=dark&palette=classic&lang=zh-CN&\(Self.systemRegional)"),
            (EmbeddedPresentation(themeValue: "future", paletteValue: "plum", languageValue: "system"),
             "file:///Bundle/Reader/index.html?embedded=1&mode=system&palette=nebula&lang=system&\(Self.systemRegional)"),
        ]
        for (presentation, expected) in samples {
            #expect(controller(presentation).documentURL().absoluteString == expected)
        }
        #expect(controller().documentURL(fragment: "/a.md").fragment == "/a.md")
    }

    #if os(macOS)
    @Test("A presentation change reloads the document in place, without persistent data or failures")
    func loadsAndFollowsPresentation() async throws {
        _ = NSApplication.shared
        let directory = FileManager.default.temporaryDirectory
            .appendingPathComponent("lwy-reader-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let document = directory.appendingPathComponent("index.html")
        // Synthetic fixture: the page reports the query it was loaded with.
        try "<!doctype html><title>reader</title><script>document.title = location.search;</script>"
            .write(to: document, atomically: true, encoding: .utf8)

        var failures = 0
        let reader = controller(EmbeddedPresentation(theme: .dark, palette: .aurora, language: .simplifiedChinese),
                                document: document, onFailure: { failures += 1 })
        let view = reader.makeWebView()
        defer { view.stopLoading(); view.navigationDelegate = nil }
        #expect(!view.configuration.websiteDataStore.isPersistent)
        try await waitForTitle(view, "?embedded=1&mode=dark&palette=aurora&lang=zh-CN&\(Self.systemRegional)")

        _ = try await view.evaluateJavaScript("location.hash = '#/page-2'; 'moved'")
        try await waitUntil { view.url?.fragment == "/page-2" }
        reader.apply(EmbeddedPresentation(theme: .light, palette: .nebula, language: .english), to: view)
        try await waitForTitle(view, "?embedded=1&mode=light&palette=nebula&lang=en&\(Self.systemRegional)")
        #expect(view.url?.fragment == "/page-2")
        #expect(failures == 0)
    }

    private func waitForTitle(_ view: WKWebView, _ expected: String) async throws {
        try await waitUntil { view.title == expected }
    }

    private func waitUntil(_ condition: @MainActor () -> Bool) async throws {
        let deadline = ContinuousClock().now.advanced(by: .seconds(20))
        while ContinuousClock().now < deadline {
            if condition() { return }
            try await Task.sleep(for: .milliseconds(50))
        }
        Issue.record("condition not met before the deadline")
    }
    #endif
}
