import Foundation
import WebKit

extension WebExtensionController {
    /// The workspace handles a registered link, including its native unsaved-draft decision.
    /// Keep this document active until view teardown retires it after confirmed selection.
    func activateFeature(at url: URL?, navigationType: WKNavigationType) -> Bool {
        guard navigationType == .linkActivated, let url,
              route(for: url, navigationType: navigationType) == .document,
              navigateFeature(url) else { return false }
        return true
    }
}
