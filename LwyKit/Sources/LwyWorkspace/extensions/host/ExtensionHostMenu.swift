import Foundation
import LwyCore
import LwyDaemon

private let log = LwyLog.kit.logger("extension-menu")

/// The daemon's menu (`/api/menu`, lwy arch/21) as the extension host reads it: fetched with the
/// registry through the session's one daemon client, and checked against the hosted features.
extension ExtensionHostAttachment {
    /// The daemon's menu and its body, or `nil` when it served none (an older daemon, an error):
    /// the registry stands without it, its hosted features in their declared groups.
    func fetchMenu(_ connection: ClientConnection) async -> (menu: LwyDaemon.Menu, body: Data)? {
        do {
            let response = try await client(connection).send("GET", "/api/menu")
            guard response.status == 200 else {
                throw ExtensionHostError.transport("menu answered \(response.status)")
            }
            return try (ExtensionCatalog.decodeMenu(response.body), response.body)
        } catch {
            log.error("menu fetch failed: \(LwyLog.code(of: error), privacy: .public)")
            return nil
        }
    }

    /// Log once per registry how many hosted features the menu does not list (they go last in
    /// their declared group); a missing menu was already logged where it failed.
    func logUnlisted() {
        guard let menu else { return }
        let count = ClientFeatureRegistry.unlisted(features, in: menu).count
        if count > 0 { log.notice("menu-unlisted-features count=\(count, privacy: .public)") }
    }
}
