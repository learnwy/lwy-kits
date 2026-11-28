#if canImport(WebKit)
import LwyDesign
import LwyI18n
import SwiftUI
import WebKit
#if os(macOS)
import AppKit
#else
import UIKit
#endif

/// Where a navigation requested inside a bundled reader may go.
public enum BundledReaderRoute: Equatable, Sendable {
    /// The bundled document itself, with no query or exactly an `EmbeddedPresentation` hint, and
    /// any fragment (the reader's own page).
    case document
    /// A link the reader activated to a public `https` page; it opens in the system browser.
    case externalLink
    /// Anything else: other local files, other queries, other schemes, scripted redirects.
    case blocked
}

/// Owns one web view that shows a bundled, read-only HTML document under the app's presentation
/// hint, following the `EmbeddedPresentation` contract: the document is loaded with the hint as
/// its whole query and nothing else is admitted, the web view keeps no website data, and a
/// presentation change reloads the document in place (the fragment is kept).
@MainActor
public final class BundledReaderController: NSObject, WKNavigationDelegate {
    /// The bundled document's file URL.
    public let document: URL
    /// The presentation the document was last loaded with.
    public private(set) var presentation: EmbeddedPresentation
    private let onFailure: @MainActor () -> Void
    private let openExternal: @MainActor (URL) -> Void

    /// - Parameters:
    ///   - document: The bundled HTML file; its directory is the only readable location.
    ///   - presentation: The app's current presentation.
    ///   - onFailure: Called when a load fails (a load cancelled by a newer one is not a failure).
    ///   - openExternal: Opens an admitted external link; the system browser by default.
    public init(document: URL, presentation: EmbeddedPresentation,
                onFailure: @escaping @MainActor () -> Void,
                openExternal: @escaping @MainActor (URL) -> Void = BundledReaderController.openInSystemBrowser) {
        self.document = document
        self.presentation = presentation
        self.onFailure = onFailure
        self.openExternal = openExternal
    }

    /// The document URL under the current presentation hint, with an optional fragment.
    public func documentURL(fragment: String? = nil) -> URL {
        presentation.url(for: document, fragment: fragment)
    }

    /// Classifies a requested navigation.
    public func route(for url: URL?, navigationType: WKNavigationType) -> BundledReaderRoute {
        guard let url else { return .blocked }
        if isDocument(url) { return .document }
        if navigationType == .linkActivated, isPublicHTTPS(url) { return .externalLink }
        return .blocked
    }

    /// A new web view with no persistent website data, already loading the document.
    public func makeWebView() -> WKWebView {
        let configuration = WKWebViewConfiguration()
        configuration.websiteDataStore = .nonPersistent()
        let view = WKWebView(frame: .zero, configuration: configuration)
        view.navigationDelegate = self
        load(in: view, fragment: nil)
        return view
    }

    /// Reloads the document when the presentation changed, keeping the reader's current page.
    public func apply(_ next: EmbeddedPresentation, to view: WKWebView) {
        guard next != presentation else { return }
        presentation = next
        load(in: view, fragment: view.url?.fragment)
    }

    /// Opens a URL in the system browser.
    public static func openInSystemBrowser(_ url: URL) {
        #if os(macOS)
        NSWorkspace.shared.open(url)
        #else
        UIApplication.shared.open(url)
        #endif
    }

    public func webView(_: WKWebView, decidePolicyFor navigationAction: WKNavigationAction,
                        decisionHandler: @escaping @MainActor (WKNavigationActionPolicy) -> Void) {
        let url = navigationAction.request.url
        switch route(for: url, navigationType: navigationAction.navigationType) {
        case .document:
            decisionHandler(.allow)
        case .externalLink:
            decisionHandler(.cancel)
            if let url { openExternal(url) }
        case .blocked:
            decisionHandler(.cancel)
        }
    }

    public func webView(_: WKWebView, didFail _: WKNavigation!, withError error: Error) {
        report(error)
    }

    public func webView(_: WKWebView, didFailProvisionalNavigation _: WKNavigation!, withError error: Error) {
        report(error)
    }

    private func report(_ error: Error) {
        let failure = error as NSError
        if failure.domain == NSURLErrorDomain, failure.code == NSURLErrorCancelled { return }
        onFailure()
    }

    private func load(in view: WKWebView, fragment: String?) {
        view.loadFileURL(documentURL(fragment: fragment), allowingReadAccessTo: document.deletingLastPathComponent())
    }

    private func isDocument(_ url: URL) -> Bool {
        guard url.isFileURL, var parts = URLComponents(url: url, resolvingAgainstBaseURL: false),
              EmbeddedPresentation.isHintQuery(parts.percentEncodedQuery) else { return false }
        parts.percentEncodedQuery = nil
        parts.fragment = nil
        return parts.url?.standardizedFileURL == document.standardizedFileURL
    }

    private func isPublicHTTPS(_ url: URL) -> Bool {
        url.scheme?.lowercased() == "https" && url.host?.isEmpty == false && url.user == nil && url.password == nil
    }
}

/// A bundled, read-only HTML reader that follows the app's theme, palette, and language. When the
/// document is missing or fails to load, it shows the product's own wording instead.
public struct BundledReaderView: View {
    private let document: URL?
    private let icon: AppIcon
    private let unavailableTitle: Text
    private let unavailableMessage: Text
    @State private var failed = false
    @AppStorage(ThemeStorage.key) private var theme = AppTheme.system.rawValue
    @AppStorage(AppPalette.storageKey) private var palette = AppPalette.cobalt.rawValue
    @AppStorage(AppLanguage.storageKey) private var language = AppLanguage.system.rawValue
    private var regional = RegionalSettingsStorage()

    /// - Parameters:
    ///   - document: The bundled HTML file, or `nil` when the bundle does not contain it.
    ///   - icon: The feature's glyph, shown with the unavailable state.
    ///   - unavailableTitle: What is unavailable, in the product's wording.
    ///   - unavailableMessage: How to restore it, in the product's wording.
    public init(document: URL?, icon: AppIcon, unavailableTitle: Text, unavailableMessage: Text) {
        self.document = document
        self.icon = icon
        self.unavailableTitle = unavailableTitle
        self.unavailableMessage = unavailableMessage
    }

    public var body: some View {
        if let document, !failed {
            BundledReaderWebView(document: document, failed: $failed,
                                 presentation: EmbeddedPresentation(themeValue: theme, paletteValue: palette,
                                                                    languageValue: language,
                                                                    regional: regional.settings))
        } else {
            ContentUnavailableView {
                Label { unavailableTitle } icon: { icon.image }
            } description: {
                unavailableMessage
            }
        }
    }
}

#if os(macOS)
private struct BundledReaderWebView: NSViewRepresentable {
    let document: URL
    @Binding var failed: Bool
    let presentation: EmbeddedPresentation

    func makeCoordinator() -> BundledReaderController {
        let failed = $failed
        return BundledReaderController(document: document, presentation: presentation) { failed.wrappedValue = true }
    }

    func makeNSView(context: Context) -> WKWebView { context.coordinator.makeWebView() }

    func updateNSView(_ view: WKWebView, context: Context) { context.coordinator.apply(presentation, to: view) }

    static func dismantleNSView(_ view: WKWebView, coordinator _: BundledReaderController) {
        view.stopLoading()
        view.navigationDelegate = nil
    }
}
#else
private struct BundledReaderWebView: UIViewRepresentable {
    let document: URL
    @Binding var failed: Bool
    let presentation: EmbeddedPresentation

    func makeCoordinator() -> BundledReaderController {
        let failed = $failed
        return BundledReaderController(document: document, presentation: presentation) { failed.wrappedValue = true }
    }

    func makeUIView(context: Context) -> WKWebView { context.coordinator.makeWebView() }

    func updateUIView(_ view: WKWebView, context: Context) { context.coordinator.apply(presentation, to: view) }

    static func dismantleUIView(_ view: WKWebView, coordinator _: BundledReaderController) {
        view.stopLoading()
        view.navigationDelegate = nil
    }
}
#endif
#endif
