import LwyCore
import LwyDaemon
import LwyDesign
import LwyI18n
import LwyUI
import SwiftUI
import WebKit

private let log = LwyLog.kit.logger("extension-web-view")

/// Owns one web view that shows a hosted extension page from the daemon origin and serves it the
/// host API over the `lwyHost` WebKit message handler. Navigation stays on the daemon origin;
/// an activated public `https` link opens outside; anything else is blocked. The page's
/// `alert`, `confirm`, and `prompt` open a native dialog, one at a time, for the page's own
/// frames only.
@MainActor
public final class WebExtensionController: NSObject, WKNavigationDelegate, WKScriptMessageHandler, WKUIDelegate {
    /// The name the page's `@learnwy/host` looks for under `window.webkit.messageHandlers`.
    public static let handlerName = "lwyHost"
    /// The DOM event the host dispatches to deliver replies and events to the page.
    public static let eventName = "lwy-host-message"

    public let origin: URL
    public private(set) var page: URL
    /// A cached bundle directory the page may be read from instead of the daemon (offline).
    public let fileRoot: URL?
    private let services: ExtensionHostServices
    private let callOwner: ExtensionHostCallOwner
    private let ownsCalls: Bool
    private var generation: UUID
    private let onFailure: @MainActor () -> Void
    private let openExternal: @MainActor (URL) -> Void
    private let presentDialog: WebDialogPresenter
    /// A dialog is on screen; another one the page opens meanwhile is declined.
    private var dialogShown = false
    /// Forwards the daemon's events to the page while its web view is attached.
    private var eventForwarding: Task<Void, Never>?
    private weak var attachedView: WKWebView?

    /// - Parameters:
    ///   - origin: The daemon base URL; only its scheme, host, and port may be navigated.
    ///   - page: The first page to load (already carrying the presentation hint).
    ///   - services: What the page may ask of its host.
    ///   - fileRoot: A cached bundle directory; file URLs inside it are navigable (offline).
    ///   - onFailure: Called when a load fails (a load cancelled by a newer one is not a failure).
    ///   - openExternal: Opens an admitted external link; the system browser by default.
    ///   - presentDialog: Shows a page's dialog; the native alert by default.
    public init(origin: URL, page: URL, services: ExtensionHostServices, fileRoot: URL? = nil,
                onFailure: @escaping @MainActor () -> Void = {},
                openExternal: @escaping @MainActor (URL) -> Void = BundledReaderController.openInSystemBrowser,
                presentDialog: @escaping WebDialogPresenter = WebDialog.presentNative) {
        self.origin = origin
        self.page = page
        self.fileRoot = fileRoot
        self.services = services
        let owner = services.callOwner ?? ExtensionHostCallOwner()
        callOwner = owner
        ownsCalls = services.callOwner == nil
        generation = owner.open()
        self.onFailure = onFailure
        self.openExternal = openExternal
        self.presentDialog = presentDialog
    }

    isolated deinit {
        callOwner.retire(generation)
        eventForwarding?.cancel()
        if ownsCalls { callOwner.close() }
    }

    /// Classifies a requested navigation.
    public func route(for url: URL?, navigationType: WKNavigationType) -> BundledReaderRoute {
        guard let url else { return .blocked }
        if sameOrigin(url) || insideFileRoot(url) { return .document }
        if navigationType == .linkActivated, isPublicHTTPS(url) { return .externalLink }
        return .blocked
    }

    /// A new web view with no persistent website data, the host handler installed, loading the page.
    public func makeWebView() -> WKWebView {
        let configuration = WKWebViewConfiguration()
        configuration.websiteDataStore = .nonPersistent()
        configuration.userContentController.add(self, name: Self.handlerName)
        let view = WKWebView(frame: .zero, configuration: configuration)
        view.navigationDelegate = self
        view.uiDelegate = self
        attachedView = view
        load(page, in: view)
        return view
    }

    /// Loads a changed page, or reloads its unchanged URL when connection replacement revoked
    /// the retained controller binding. The attachment execution budget is never replaced.
    public func apply(page next: URL, to view: WKWebView) {
        guard next != page || !callOwner.isActive(generation) else { return }
        page = next
        load(next, in: view)
    }

    private func load(_ url: URL, in view: WKWebView) {
        replaceDocument()
        if url.isFileURL, let fileRoot {
            view.loadFileURL(url, allowingReadAccessTo: fileRoot)
        } else {
            view.load(URLRequest(url: url))
        }
    }

    private func insideFileRoot(_ url: URL) -> Bool {
        guard url.isFileURL, let fileRoot else { return false }
        let root = fileRoot.standardizedFileURL.path
        return url.standardizedFileURL.path.hasPrefix(root.hasSuffix("/") ? root : root + "/")
    }

    /// Releases the handler the web view retains and stops forwarding events.
    public func detach(_ view: WKWebView) {
        callOwner.retire(generation)
        if ownsCalls { callOwner.close() }
        eventForwarding?.cancel()
        eventForwarding = nil
        attachedView = nil
        view.stopLoading()
        view.navigationDelegate = nil
        view.uiDelegate = nil
        view.configuration.userContentController.removeScriptMessageHandler(forName: Self.handlerName)
    }

    /// The script that delivers one host message (a ``HostReply`` or ``HostEventMessage``) to
    /// the page.
    public static func deliveryScript(for message: some Encodable) -> String? {
        let encoder = JSONEncoder()
        encoder.outputFormatting = .withoutEscapingSlashes
        guard let data = try? encoder.encode(message), let json = String(data: data, encoding: .utf8) else { return nil }
        return "window.dispatchEvent(new CustomEvent('\(eventName)', { detail: \(json) }));"
    }

    public func userContentController(_: WKUserContentController, didReceive message: WKScriptMessage) {
        guard message.frameInfo.isMainFrame else { return }
        let body = message.body
        let view = message.webView
        receive(body) { [weak view] reply in
            guard let view, let script = Self.deliveryScript(for: reply) else { return }
            await Self.deliver(script, to: view, what: "reply")
        }
    }

    /// Dispatch through the stable attachment owner; exposed internally for channel tests.
    func receive(_ body: Any, deliver: @escaping @MainActor (HostReply) async -> Void) {
        callOwner.receive(body, generation: generation, services: services, deliver: deliver)
    }

    func replaceDocument() {
        callOwner.retire(generation)
        generation = callOwner.open()
        eventForwarding?.cancel()
        let current = generation
        eventForwarding = Self.forwardEvents(from: services) { [weak self] script in
            guard let self, generation == current, let view = attachedView else { return }
            await Self.deliver(script, to: view, what: "event")
        }
    }

    public func webView(_: WKWebView, didStartProvisionalNavigation _: WKNavigation!) { replaceDocument() }
    public func webViewWebContentProcessDidTerminate(_: WKWebView) { callOwner.retire(generation) }

    private static func deliver(_ script: String, to view: WKWebView, what: String) async {
        do {
            _ = try await view.evaluateJavaScript(script)
        } catch {
            log.error("host \(what, privacy: .public) delivery failed: \(LwyLog.code(of: error), privacy: .public)")
        }
    }

    /// Forwards every daemon event of `services` to the page as a host event, through
    /// `deliver` (which runs the delivery script). The returned task ends with the event stream
    /// and is cancelled by ``detach(_:)``; cancelling it ends the stream's daemon connection.
    public static func forwardEvents(from services: ExtensionHostServices,
                                     deliver: @escaping @MainActor (String) async -> Void) -> Task<Void, Never> {
        let events = services.events()
        return Task { @MainActor in
            for await event in events {
                guard !Task.isCancelled else { return }
                guard let message = try? ExtensionHostProtocol.event(event),
                      let script = deliveryScript(for: message) else {
                    log.error("host event not serializable")
                    continue
                }
                await deliver(script)
            }
        }
    }

    /// Whether a dialog from a frame at `url` may be shown: the page's own origin or cached
    /// bundle only, so an embedded foreign frame cannot raise the app's alerts.
    public func admitsDialog(from url: URL?) -> Bool {
        guard let url else { return false }
        return sameOrigin(url) || insideFileRoot(url)
    }

    /// Shows `dialog` from a frame at `frameURL` and returns the answer; a foreign frame, or a
    /// second dialog while one is shown, is answered `cancelled` without showing anything.
    public func answer(_ dialog: WebDialog, from frameURL: URL?, over view: WKWebView?) async -> WebDialogAnswer {
        guard admitsDialog(from: frameURL) else {
            log.notice("dialog from a foreign frame declined")
            return .cancelled
        }
        guard !dialogShown else {
            log.notice("dialog declined while another is shown")
            return .cancelled
        }
        dialogShown = true
        defer { dialogShown = false }
        return await presentDialog(dialog, view)
    }

    public func webView(_ webView: WKWebView, runJavaScriptAlertPanelWithMessage message: String,
                        initiatedByFrame frame: WKFrameInfo) async {
        _ = await answer(.alert(message: message), from: frame.request.url, over: webView)
    }

    public func webView(_ webView: WKWebView, runJavaScriptConfirmPanelWithMessage message: String,
                        initiatedByFrame frame: WKFrameInfo) async -> Bool {
        await answer(.confirm(message: message), from: frame.request.url, over: webView) != .cancelled
    }

    public func webView(_ webView: WKWebView, runJavaScriptTextInputPanelWithPrompt prompt: String,
                        defaultText: String?, initiatedByFrame frame: WKFrameInfo) async -> String? {
        let answer = await answer(.prompt(message: prompt, defaultText: defaultText), from: frame.request.url,
                                  over: webView)
        guard case let .accepted(text) = answer else { return nil }
        return text ?? ""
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

    public func webView(_: WKWebView, didFail _: WKNavigation!, withError error: Error) { report(error) }

    public func webView(_: WKWebView, didFailProvisionalNavigation _: WKNavigation!, withError error: Error) {
        report(error)
    }

    private func report(_ error: Error) {
        let failure = error as NSError
        if failure.domain == NSURLErrorDomain, failure.code == NSURLErrorCancelled { return }
        onFailure()
    }

    private func sameOrigin(_ url: URL) -> Bool {
        // A file URL is never "the origin"; offline documents are admitted by the file root only.
        !url.isFileURL && !origin.isFileURL
            && url.scheme?.lowercased() == origin.scheme?.lowercased()
            && url.host?.lowercased() == origin.host?.lowercased()
            && (url.port ?? defaultPort(url.scheme)) == (origin.port ?? defaultPort(origin.scheme))
            && url.user == nil && url.password == nil
    }

    private func defaultPort(_ scheme: String?) -> Int? {
        switch scheme?.lowercased() {
        case "https": 443
        case "http": 80
        default: nil
        }
    }

    private func isPublicHTTPS(_ url: URL) -> Bool {
        url.scheme?.lowercased() == "https" && url.host?.isEmpty == false && url.user == nil && url.password == nil
    }
}

/// A hosted extension page under the app's presentation. Disconnected or failed, it shows the
/// shell's own wording; a notice the page raised is shown as an alert.
public struct WebExtensionView: View {
    private let extensionID: String
    private let feature: ExtensionFeatureEntry
    private let host: ExtensionHostAttachment
    @State private var failed = false
    @AppStorage(ThemeStorage.key) private var theme = AppTheme.system.rawValue
    @AppStorage(AppPalette.storageKey) private var palette = AppPalette.cobalt.rawValue
    @AppStorage(AppLanguage.storageKey) private var language = AppLanguage.system.rawValue
    private var regional = RegionalSettingsStorage()

    public init(extensionID: String, feature: ExtensionFeatureEntry, host: ExtensionHostAttachment) {
        self.extensionID = extensionID
        self.feature = feature
        self.host = host
    }

    private var presentation: EmbeddedPresentation {
        EmbeddedPresentation(themeValue: theme, paletteValue: palette, languageValue: language,
                             regional: regional.settings)
    }

    /// Online: the page on the daemon. Otherwise the cached bundle document, when the feature
    /// is offline-capable and its snapshot is cached.
    private struct Source {
        let origin: URL
        let page: URL
        let fileRoot: URL?
    }

    private var source: Source? {
        if let origin = host.baseURL,
           let page = ExtensionCatalog.url(for: feature, baseURL: origin, presentation: presentation) {
            return Source(origin: origin, page: page, fileRoot: nil)
        }
        guard let document = host.offlineDocument(for: feature) else { return nil }
        return Source(origin: document,
                      page: ExtensionCatalog.offlineURL(for: feature, document: document, presentation: presentation),
                      fileRoot: document.deletingLastPathComponent())
    }

    public var body: some View {
        Group {
            if let source, !failed {
                WebExtensionWebView(origin: source.origin, page: source.page, fileRoot: source.fileRoot,
                                    services: host.services(for: extensionID), failed: $failed)
            } else {
                ContentUnavailableView {
                    Label { Text(L.key(.workspaceExtensionUnavailable)) } icon: { AppIcon.networkOffline.image }
                } description: { Text(L.key(.workspaceExtensionUnavailableHint)) }
            }
        }
        .alert(host.notices.last?.title ?? "", isPresented: Binding(
            get: { !host.notices.isEmpty },
            set: { shown in if !shown { host.notices.removeAll() } }
        )) {
            Button(role: .cancel) {} label: { Text(L.key(.workspaceDismissNotice)) }
        } message: {
            if let body = host.notices.last?.body { Text(verbatim: body) }
        }
    }
}

#if os(macOS)
private struct WebExtensionWebView: NSViewRepresentable {
    let origin: URL
    let page: URL
    let fileRoot: URL?
    let services: ExtensionHostServices
    @Binding var failed: Bool

    func makeCoordinator() -> WebExtensionController {
        let failed = $failed
        return WebExtensionController(origin: origin, page: page, services: services, fileRoot: fileRoot) {
            failed.wrappedValue = true
        }
    }

    func makeNSView(context: Context) -> WKWebView { context.coordinator.makeWebView() }

    func updateNSView(_ view: WKWebView, context: Context) { context.coordinator.apply(page: page, to: view) }

    static func dismantleNSView(_ view: WKWebView, coordinator: WebExtensionController) { coordinator.detach(view) }
}
#else
private struct WebExtensionWebView: UIViewRepresentable {
    let origin: URL
    let page: URL
    let fileRoot: URL?
    let services: ExtensionHostServices
    @Binding var failed: Bool

    func makeCoordinator() -> WebExtensionController {
        let failed = $failed
        return WebExtensionController(origin: origin, page: page, services: services, fileRoot: fileRoot) {
            failed.wrappedValue = true
        }
    }

    func makeUIView(context: Context) -> WKWebView { context.coordinator.makeWebView() }

    func updateUIView(_ view: WKWebView, context: Context) { context.coordinator.apply(page: page, to: view) }

    static func dismantleUIView(_ view: WKWebView, coordinator: WebExtensionController) { coordinator.detach(view) }
}
#endif
