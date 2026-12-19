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
