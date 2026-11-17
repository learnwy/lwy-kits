import Foundation
import LwyDaemon

extension URL {
    /// File documents are admitted through the offline root. Web documents and registered
    /// destinations share the same normalized scheme, host and effective port.
    func hasSameExtensionOrigin(as origin: URL) -> Bool {
        !isFileURL && !origin.isFileURL
            && scheme?.lowercased() == origin.scheme?.lowercased()
            && host?.lowercased() == origin.host?.lowercased()
            && (port ?? Self.extensionDefaultPort(scheme)) == (origin.port ?? Self.extensionDefaultPort(origin.scheme))
            && user == nil && password == nil
    }

    private static func extensionDefaultPort(_ scheme: String?) -> Int? {
        switch scheme?.lowercased() {
        case "https": 443
        case "http": 80
        default: nil
        }
    }
}

extension ExtensionCatalog {
    /// Resolve only an unambiguous registered same-origin feature. Extra presentation query
    /// items do not change its identity; the destination is rebuilt from its trusted manifest.
    static func navigationFeature(at url: URL, baseURL: URL, entries: [ExtensionEntry]) -> String? {
        guard url.hasSameExtensionOrigin(as: baseURL),
              let target = URLComponents(url: url, resolvingAgainstBaseURL: false) else { return nil }
        let matches = entries.flatMap(\.features).filter { feature in
            guard let own = URLComponents(string: feature.path), own.path == target.path else { return false }
            return (own.queryItems ?? []).allSatisfy { (target.queryItems ?? []).contains($0) }
        }
        return matches.count == 1 ? matches.first?.id : nil
    }
}

extension ExtensionHostAttachment {
    /// Navigation changes the selected feature, never the outgoing services' credential scope.
    func navigate(to url: URL, from current: String) -> Bool {
        guard let baseURL,
              let id = ExtensionCatalog.navigationFeature(at: url, baseURL: baseURL, entries: entries),
              id != current else { return false }
        requestedFeature = id
        return true
    }
}
