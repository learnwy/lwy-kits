import LwyDesign
import LwyI18n
import SwiftUI

/// A full-width banner that reports a failure above the content it concerns, in the critical
/// token colors.
public struct ErrorBanner: View {
    private let error: UserFacingError
    private let dismiss: (() -> Void)?

    /// `dismiss`, when given, adds a button that clears the failure.
    public init(_ error: UserFacingError, dismiss: (() -> Void)? = nil) {
        self.error = error
        self.dismiss = dismiss
    }

    public var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: LwyTokens.Space.step2) {
            AppIcon.warning.image
            VStack(alignment: .leading, spacing: LwyTokens.Space.step1) {
                Text(error.title).font(.callout.weight(.semibold))
                if let message = error.message { Text(message).font(.caption) }
                ErrorCodeText(code: error.code)
            }
            Spacer(minLength: 0)
            if let dismiss {
                Button(action: dismiss) { Text(L.key(.errorDismiss)) }
                    .buttonStyle(.borderless)
            }
        }
        .foregroundStyle(.token(.crit))
        .padding(LwyTokens.Space.step3)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(.token(.critSoft))
        .accessibilityElement(children: .combine)
        .accessibilityIdentifier("error.banner")
    }
}

/// A failure shown beside the control that caused it, such as a form field or a toggle.
public struct InlineErrorText: View {
    private let error: UserFacingError

    public init(_ error: UserFacingError) {
        self.error = error
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: LwyTokens.Space.step1) {
            Text(error.title)
            if let message = error.message { Text(message) }
            ErrorCodeText(code: error.code)
        }
        .font(.caption)
        .foregroundStyle(.token(.crit))
        .accessibilityElement(children: .combine)
        .accessibilityIdentifier("error.inline")
    }
}

public extension View {
    /// Presents `error` as an alert while it is set, and clears it when the user dismisses it.
    func errorAlert(_ error: Binding<UserFacingError?>) -> some View {
        alert(error.wrappedValue.map { Text($0.title) } ?? Text(verbatim: ""),
              isPresented: Binding(get: { error.wrappedValue != nil },
                                   set: { if !$0 { error.wrappedValue = nil } }),
              presenting: error.wrappedValue) { _ in
            Button(role: .cancel) { error.wrappedValue = nil } label: { Text(L.key(.errorDismiss)) }
        } message: { shown in
            alertMessage(shown)
        }
    }
}

/// An alert shows one `Text` as its message: the explanation, then the code on its own line.
private func alertMessage(_ error: UserFacingError) -> Text {
    let message = error.message.map { Text($0) } ?? Text(verbatim: "")
    guard let code = error.code else { return message }
    return message + Text(verbatim: "\n") + Text(L.key(.errorCode)) + Text(verbatim: " \(code)")
}

/// The diagnostic code in small print, labelled from the catalog.
private struct ErrorCodeText: View {
    let code: String?

    var body: some View {
        if let code {
            HStack(spacing: LwyTokens.Space.step1) {
                Text(L.key(.errorCode))
                Text(verbatim: code).monospaced()
            }
            .font(.caption2)
            #if !os(tvOS)
            .textSelection(.enabled)
            #endif
        }
    }
}
