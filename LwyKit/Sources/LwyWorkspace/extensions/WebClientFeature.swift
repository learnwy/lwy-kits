import LwyDaemon
import LwyDesign
import SwiftUI

/// A `ClientFeature` for one hosted extension feature (lwy arch/21): the manifest's placement
/// and wording, a web view on the daemon page as content. The shell registers these at runtime
/// from the extension registry; nothing about the feature is compiled into a client.
public enum WebClientFeature {
    @MainActor
    public static func make(extension extensionID: String, feature: ExtensionFeatureEntry,
                            host: ExtensionHostAttachment) -> ClientFeature {
        ClientFeature(id: feature.id,
                      title: { feature.title(for: $0) },
                      icon: AppIcon(wireName: feature.icon),
                      group: feature.navigationGroup,
                      order: feature.order,
                      refreshesWithConnection: true,
                      content: { _ in
                          AnyView(WebExtensionView(extensionID: extensionID, feature: feature, host: host))
                      })
    }
}

public extension AppIcon {
    /// The icon the manifest named on the wire (kebab-case, `network-offline`), or the fallback
    /// glyph when the vocabulary lacks it.
    init(wireName: String?) {
        guard let wireName else {
            self = .feature
            return
        }
        let parts = wireName.split(separator: "-").map(String.init)
        let camel = parts.enumerated().map { index, part in
            index == 0 ? part : part.prefix(1).uppercased() + part.dropFirst()
        }.joined()
        self = AppIcon(rawValue: camel) ?? .feature
    }
}
