import Foundation
import LwyCore
import LwyDaemon
import LwyDesign
import LwyI18n
import LwyUI

/// `ExtensionHostServices` for one extension, backed by the attachment.
@MainActor
final class AttachmentHostServices: ExtensionHostServices {
    private let extensionID: String
    private unowned let host: ExtensionHostAttachment
    /// Opens an admitted external link; the system browser by default.
    var openExternal: @MainActor (URL) -> Void = BundledReaderController.openInSystemBrowser
    /// The pasteboard and save a page's clipboard and download requests reach; the system's by default.
    var effects = HostSystemEffects.system

    init(extensionID: String, host: ExtensionHostAttachment) {
        self.extensionID = extensionID
        self.host = host
    }

    var callOwner: ExtensionHostCallOwner? { host.callOwner }

    func presentation() -> HostPresentation {
        let hint = host.presentation()
        let regional = hint.regional
        return HostPresentation(currency: regional.currency, hourCycle: regional.hourCycle.rawValue,
                                language: hint.webLanguage, measurement: regional.measurement.rawValue,
                                mode: HostMode(rawValue: hint.theme.rawValue), palette: hint.palette.rawValue,
                                region: regional.region, temperature: regional.temperature.rawValue,
                                timeZone: regional.timeZone, weekStart: regional.weekStart.rawValue)
    }

    func call(path: String, init callInit: HostCallInit) async throws -> HostCallResult {
        try await host.call(extension: extensionID, path: path, init: callInit)
    }

    func events() -> AsyncStream<ExtensionEvent> {
        host.events(for: extensionID)
    }

    private func storePath(_ key: String) -> String {
        let safe = key.addingPercentEncoding(withAllowedCharacters: .urlPathAllowed) ?? key
        let ext = extensionID.addingPercentEncoding(withAllowedCharacters: .urlPathAllowed) ?? extensionID
        return "/api/ext/\(ext)/store/\(safe)"
    }

    func storeGet(key: String) async throws -> JSONValue? {
        let result = try await call(path: storePath(key), init: HostCallInit())
        if result.status == 404 { return nil }
        guard result.status == 200 else { throw ExtensionHostError.transport("store read failed (\(result.status))") }
        do {
            return try JSONDecoder().decode(JSONValue.self, from: Data(result.body.utf8))
        } catch {
            throw ExtensionHostError.transport("store read failed (not JSON)")
        }
    }

    func storeSet(key: String, value: JSONValue) async throws {
        let data = try JSONEncoder().encode(value)
        let result = try await call(path: storePath(key), init: HostCallInit(
            body: String(bytes: data, encoding: .utf8) ?? "null", headers: ["content-type": "application/json"],
            method: "PUT"
        ))
        guard result.status == 204 else { throw ExtensionHostError.transport("store write failed (\(result.status))") }
    }

    func storeDelete(key: String) async throws {
        let result = try await call(path: storePath(key), init: HostCallInit(method: "DELETE"))
        guard result.status == 204 else { throw ExtensionHostError.transport("store delete failed (\(result.status))") }
    }

    func notify(title: String, body: String?) async throws {
        host.notices.append(ExtensionNotice(title: title, body: body))
    }

    func open(url: String) async throws {
        guard let target = URL(string: url), target.scheme?.lowercased() == "https",
              target.host?.isEmpty == false, target.user == nil, target.password == nil else {
            throw ExtensionHostError.refused("only public https URLs may be opened")
        }
        openExternal(target)
    }

    func clipboardWrite(content: HostContent) async throws {
        try effects.writeClipboard(content)
    }

    func download(name: String, content: HostContent) async throws -> HostDownloadOutcome {
        try await effects.save(name, content)
    }
}
