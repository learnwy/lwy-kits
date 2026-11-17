import Foundation
import UniformTypeIdentifiers
#if os(macOS)
import AppKit
#else
import UIKit
#endif

/// The most bytes a host accepts in one ``HostContent`` (16 MiB, decoded); the Rust contract's
/// `HOST_CONTENT_MAX_BYTES`.
public let hostContentMaxBytes = 16 * 1024 * 1024

public extension HostContent {
    /// This content as the contract allows it: a media type, exactly one of `text` or `base64`,
    /// at most ``hostContentMaxBytes``. Throws a fixed refusal otherwise (the same wording as
    /// `@learnwy/host`).
    func checked() throws -> HostContent {
        guard mime.contains("/") else { throw ExtensionHostError.refused("content mime must be a media type") }
        guard (text == nil) != (base64 == nil) else {
            throw ExtensionHostError.refused("content must carry exactly one of text or base64")
        }
        guard try data().count <= hostContentMaxBytes else { throw ExtensionHostError.refused("content is too large") }
        return self
    }

    /// The content's bytes: UTF-8 for text, decoded base64 otherwise.
    func data() throws -> Data {
        if let text { return Data(text.utf8) }
        guard let base64, let data = Data(base64Encoded: base64) else {
            throw ExtensionHostError.refused("content base64 is not valid")
        }
        return data
    }

    /// The uniform type of the media type, parameters (`;charset=utf-8`) ignored.
    var uniformType: UTType? {
        let essence = mime.split(separator: ";", maxSplits: 1).first.map(String.init) ?? mime
        return UTType(mimeType: essence.trimmingCharacters(in: .whitespaces).lowercased())
    }

    /// `name` when it is a plain file name: non-empty, at most 255 characters, no separator.
    static func checkedFileName(_ name: String) throws -> String {
        let trimmed = name.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty, trimmed.count <= 255, !trimmed.contains("/"), !trimmed.contains("\\"),
              trimmed != ".", trimmed != ".." else {
            throw ExtensionHostError.refused("name must be a plain file name")
        }
        return trimmed
    }
}

/// The system effects a hosted page may ask for: the pasteboard and a save. Injectable so the
/// host services are testable without touching the person's clipboard or opening a panel.
@MainActor
public struct HostSystemEffects {
    public var writeClipboard: @MainActor (HostContent) throws -> Void
    public var save: @MainActor (_ name: String, _ content: HostContent) async throws -> HostDownloadOutcome

    public init(writeClipboard: @escaping @MainActor (HostContent) throws -> Void,
                save: @escaping @MainActor (_ name: String, _ content: HostContent) async throws -> HostDownloadOutcome) {
        self.writeClipboard = writeClipboard
        self.save = save
    }

    /// The system pasteboard, and a save panel (macOS) or share sheet (iOS).
    public static let system = HostSystemEffects(writeClipboard: systemWriteClipboard, save: systemSave)

    private static func systemWriteClipboard(_ content: HostContent) throws {
        let type = content.uniformType ?? .data
        #if os(macOS)
        let pasteboard = NSPasteboard.general
        pasteboard.clearContents()
        let written = if let text = content.text {
            pasteboard.setString(text, forType: .string)
        } else {
            try pasteboard.setData(content.data(), forType: NSPasteboard.PasteboardType(type.identifier))
        }
        guard written else { throw ExtensionHostError.refused("the clipboard write was refused") }
        #else
        if let text = content.text {
            UIPasteboard.general.string = text
        } else {
            try UIPasteboard.general.setData(content.data(), forPasteboardType: type.identifier)
        }
        #endif
    }

    private static func systemSave(_ name: String, _ content: HostContent) async throws -> HostDownloadOutcome {
        let data = try content.data()
        #if os(macOS)
        let panel = NSSavePanel()
        panel.nameFieldStringValue = name
        if let type = content.uniformType { panel.allowedContentTypes = [type] }
        let response = await withCheckedContinuation { continuation in
            panel.begin { continuation.resume(returning: $0) }
        }
        guard response == .OK, let url = panel.url else { return .cancelled }
        do {
            try data.write(to: url, options: .atomic)
        } catch {
            throw ExtensionHostError.transport("the file could not be written")
        }
        return .saved
        #else
        return try await share(data, name: name)
        #endif
    }

    #if os(iOS)
    /// Hands a temporary copy to the share sheet; the copy is removed when the sheet closes.
    private static func share(_ data: Data, name: String) async throws -> HostDownloadOutcome {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        let file = directory.appendingPathComponent(name)
        do {
            try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
            try data.write(to: file, options: .atomic)
        } catch {
            throw ExtensionHostError.transport("the file could not be written")
        }
        defer { try? FileManager.default.removeItem(at: directory) }
        let window = UIApplication.shared.connectedScenes
            .compactMap { ($0 as? UIWindowScene)?.keyWindow }.first
        var presenter = window?.rootViewController
        while let next = presenter?.presentedViewController {
            presenter = next
        }
        guard let presenter else { throw ExtensionHostError.refused("no window to present from") }
        return await withCheckedContinuation { continuation in
            let sheet = UIActivityViewController(activityItems: [file], applicationActivities: nil)
            sheet.popoverPresentationController?.sourceView = presenter.view
            sheet.popoverPresentationController?.sourceRect = CGRect(
                x: presenter.view.bounds.midX, y: presenter.view.bounds.midY, width: 0, height: 0
            )
            sheet.completionWithItemsHandler = { _, completed, _, _ in
                continuation.resume(returning: completed ? .saved : .cancelled)
            }
            presenter.present(sheet, animated: true)
        }
    }
    #endif
}
