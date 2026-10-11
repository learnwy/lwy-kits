import LwyDesign
import SwiftUI

/// Shown in place of a feature whose content needs a service connection that is not configured
/// yet. The product passes its own wording: what connecting unlocks, and where to connect.
public struct ConnectFirstView: View {
    private let title: Text
    private let icon: AppIcon
    private let message: Text

    /// - Parameters:
    ///   - title: A short call to connect, such as the feature's name.
    ///   - icon: The feature's glyph.
    ///   - message: Where and how to connect.
    public init(title: Text, icon: AppIcon, message: Text) {
        self.title = title
        self.icon = icon
        self.message = message
    }

    public var body: some View {
        ContentUnavailableView {
            Label { title } icon: { icon.image }
        } description: {
            message
        }
    }
}

/// A full-width inline banner that reports a failed request above the content it concerns. The
/// product passes the message; the banner owns the critical styling.
public struct RequestFailedBanner: View {
    private let message: Text
    private let icon: AppIcon

    /// - Parameters:
    ///   - message: What failed, in the product's wording.
    ///   - icon: The leading glyph; a warning sign unless the product needs another.
    public init(message: Text, icon: AppIcon = .warning) {
        self.message = message
        self.icon = icon
    }

    public var body: some View {
        Label { message } icon: { icon.image }
            .font(.callout)
            .foregroundStyle(.token(.crit))
            .padding(LwyTokens.Space.step3)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(.token(.critSoft))
    }
}
