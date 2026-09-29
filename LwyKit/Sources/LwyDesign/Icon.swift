import SwiftUI

/// Semantic icon identity. SF Symbol spelling belongs only to this mapping.
public enum AppIcon: String, CaseIterable, Sendable, Codable {
    case clipboard, screenshot, entities, models, events, settings
    case connected, offline, warning, menuBar, document, network, networkOffline
    case tools, color, json, date, base64, url, hash, uuid, text, copy, check
    case grid, learn, error, chevronLeft, chevronRight, sidebar, focus, language, palette, search
    case computer, processor, memory, disk, battery, charging, upload, download, clock, refresh, quit

    public var systemImage: String {
        switch self {
        case .clipboard: "doc.on.clipboard"
        case .screenshot: "camera.viewfinder"
        case .entities: "cube.box"
        case .models: "brain"
        case .events: "list.bullet.rectangle"
        case .settings: "gearshape"
        case .connected: "checkmark.circle.fill"
        case .offline: "wifi.slash"
        case .warning: "exclamationmark.triangle.fill"
        case .menuBar: "square.stack.3d.up"
        case .document: "doc"
        case .network: "network"
        case .networkOffline: "network.slash"
        case .tools: "wrench.and.screwdriver"
        case .color: "paintpalette"
        case .json: "curlybraces"
        case .date: "clock"
        case .base64: "character.cursor.ibeam"
        case .url: "link"
        case .hash: "number"
        case .uuid: "key"
        case .text: "text.alignleft"
        case .copy: "doc.on.doc"
        case .check: "checkmark"
        case .grid: "square.grid.2x2"
        case .learn: "books.vertical"
        case .error: "exclamationmark.circle"
        case .chevronLeft: "chevron.left"
        case .chevronRight: "chevron.right"
        case .sidebar: "sidebar.left"
        case .focus: "rectangle.topthird.inset.filled"
        case .language: "globe"
        case .palette: "paintbrush.pointed"
        case .search: "magnifyingglass"
        case .computer: "desktopcomputer"
        case .processor: "cpu"
        case .memory: "memorychip"
        case .disk: "internaldrive"
        case .battery: "battery.100"
        case .charging: "bolt.fill"
        case .upload: "arrow.up"
        case .download: "arrow.down"
        case .clock: "clock"
        case .refresh: "arrow.clockwise"
        case .quit: "power"
        }
    }

    public var image: Image { Image(systemName: systemImage) }
}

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
