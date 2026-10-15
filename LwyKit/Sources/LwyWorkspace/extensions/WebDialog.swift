import LwyI18n
import WebKit
#if os(macOS)
import AppKit
#else
import UIKit
#endif

/// A JavaScript dialog a hosted page opened (`window.alert`, `confirm`, or `prompt`).
public enum WebDialog: Equatable, Sendable {
    case alert(message: String)
    case confirm(message: String)
    case prompt(message: String, defaultText: String?)

    /// The page's text, shown verbatim.
    public var message: String {
        switch self {
        case let .alert(message), let .confirm(message), let .prompt(message, _): message
        }
    }

    /// Catalog keys of the buttons, the accepting one first. An alert only acknowledges.
    public var buttonKeys: [String] {
        switch self {
        case .alert: [Self.okKey]
        case .confirm, .prompt: [Self.okKey, Self.cancelKey]
        }
    }

    public static let okKey = "workspace.dialogOK"
    public static let cancelKey = "workspace.dialogCancel"
}

/// The person's answer to a ``WebDialog``.
public enum WebDialogAnswer: Equatable, Sendable {
    /// Cancelled, or never shown: `confirm` gets `false`, `prompt` gets `null`.
    case cancelled
    /// Accepted; `text` is the prompt's field, `nil` for an alert or a confirm.
    case accepted(text: String?)
}

/// Shows one dialog over `view` and returns the answer; the platform's native alert by default.
public typealias WebDialogPresenter = @MainActor (WebDialog, WKWebView?) async -> WebDialogAnswer

public extension WebDialog {
    /// The native alert: a sheet on the web view's window (macOS) or an alert controller over the
    /// window's topmost view controller (iOS), with button titles from the registered catalog.
    @MainActor
    static func presentNative(_ dialog: WebDialog, over view: WKWebView?) async -> WebDialogAnswer {
        #if os(macOS)
        let alert = NSAlert()
        alert.messageText = dialog.message
        for key in dialog.buttonKeys {
            alert.addButton(withTitle: L.string(String.LocalizationValue(key)))
        }
        var field: NSTextField?
        if case let .prompt(_, defaultText) = dialog {
            let input = NSTextField(string: defaultText ?? "")
            input.frame = NSRect(x: 0, y: 0, width: 280, height: 24)
            alert.accessoryView = input
            alert.window.initialFirstResponder = input
            field = input
        }
        let response = if let window = view?.window {
            await alert.beginSheetModal(for: window)
        } else {
            alert.runModal()
        }
        guard response == .alertFirstButtonReturn else { return .cancelled }
        return .accepted(text: field?.stringValue)
        #else
        var presenter = view?.window?.rootViewController
        while let next = presenter?.presentedViewController {
            presenter = next
        }
        guard let presenter else { return .cancelled }
        return await withCheckedContinuation { continuation in
            let controller = UIAlertController(title: nil, message: dialog.message, preferredStyle: .alert)
            if case let .prompt(_, defaultText) = dialog {
                controller.addTextField { $0.text = defaultText }
            }
            let titles = dialog.buttonKeys.map { L.string(String.LocalizationValue($0)) }
            controller.addAction(UIAlertAction(title: titles[0], style: .default) { [weak controller] _ in
                let text = MainActor.assumeIsolated { controller?.textFields?.first?.text }
                continuation.resume(returning: .accepted(text: text))
            })
            if titles.count > 1 {
                controller.addAction(UIAlertAction(title: titles[1], style: .cancel) { _ in
                    continuation.resume(returning: .cancelled)
                })
            }
            presenter.present(controller, animated: true)
        }
        #endif
    }
}
