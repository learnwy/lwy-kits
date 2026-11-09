import Foundation
import LwyDaemon

extension ExtensionCatalog {
    /// Resolve only an unambiguous registered same-origin feature. Extra presentation query
    /// items do not change its identity; the destination is rebuilt from its trusted manifest.
    static func navigationFeature(at url: URL, baseURL: URL, entries: [ExtensionEntry]) -> String? {
        guard url.scheme == baseURL.scheme, url.host == baseURL.host, url.port == baseURL.port,
              url.user == nil, url.password == nil,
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
