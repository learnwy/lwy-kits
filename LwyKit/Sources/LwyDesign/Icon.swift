import SwiftUI

// `AppIcon` (semantic icon identity → SF Symbol) is generated from libs/design's
// `design/icons.json` into `design-icons/AppIcon.swift` by `lwy handbook icons --apply`.

/// Source compatibility for hosts that previously used string icon constants.
/// New registrations and public views use AppIcon.
public enum Icon {
    public static let clipboard = AppIcon.clipboard.systemImage
    public static let screenshot = AppIcon.screenshot.systemImage
    public static let entities = AppIcon.entities.systemImage
    public static let models = AppIcon.models.systemImage
    public static let events = AppIcon.events.systemImage
    public static let settings = AppIcon.settings.systemImage
    public static let connected = AppIcon.connected.systemImage
    public static let offline = AppIcon.offline.systemImage
    public static let warning = AppIcon.warning.systemImage
    public static let menuBar = AppIcon.menuBar.systemImage
    public static func image(_ name: String) -> Image { Image(systemName: name) }
}
