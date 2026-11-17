import LwyUI
import SwiftUI
import WebKit

#if os(macOS)
struct WebExtensionWebView: NSViewRepresentable {
    let origin: URL
    let page: URL
    let fileRoot: URL?
    let services: ExtensionHostServices
    let navigateFeature: @MainActor (URL) -> Bool
    @Binding var failed: Bool

    func makeCoordinator() -> WebExtensionController {
        let failed = $failed
        return WebExtensionController(origin: origin, page: page, services: services, fileRoot: fileRoot, navigateFeature: navigateFeature) {
            failed.wrappedValue = true
        }
    }

    func makeNSView(context: Context) -> WKWebView { context.coordinator.makeWebView() }

    func updateNSView(_ view: WKWebView, context: Context) { context.coordinator.apply(page: page, to: view) }

    static func dismantleNSView(_ view: WKWebView, coordinator: WebExtensionController) { coordinator.detach(view) }
}
#else
struct WebExtensionWebView: UIViewRepresentable {
    let origin: URL
    let page: URL
    let fileRoot: URL?
    let services: ExtensionHostServices
    let navigateFeature: @MainActor (URL) -> Bool
    @Binding var failed: Bool

    func makeCoordinator() -> WebExtensionController {
        let failed = $failed
        return WebExtensionController(origin: origin, page: page, services: services, fileRoot: fileRoot, navigateFeature: navigateFeature) {
            failed.wrappedValue = true
        }
    }

    func makeUIView(context: Context) -> WKWebView { context.coordinator.makeWebView() }

    func updateUIView(_ view: WKWebView, context: Context) { context.coordinator.apply(page: page, to: view) }

    static func dismantleUIView(_ view: WKWebView, coordinator: WebExtensionController) { coordinator.detach(view) }
}
#endif
