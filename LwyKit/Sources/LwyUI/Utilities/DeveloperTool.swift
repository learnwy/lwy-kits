import Foundation
import LwyDesign
import LwyI18n

public enum DeveloperTool: String, CaseIterable, Identifiable, Sendable {
    case color, json, date, base64, url, hash, uuid, text
    public var id: String { rawValue }
    public var title: LocalizedStringResource {
        switch self {
        case .color: L.key("utilities.color")
        case .json: L.key("utilities.json")
        case .date: L.key("utilities.date")
        case .base64: L.key("utilities.base64")
        case .url: L.key("utilities.url")
        case .hash: L.key("utilities.hash")
        case .uuid: L.key("utilities.uuid")
        case .text: L.key("utilities.text")
        }
    }

    public var icon: AppIcon {
        switch self {
        case .color: .color
        case .json: .json
        case .date: .date
        case .base64: .base64
        case .url: .url
        case .hash: .hash
        case .uuid: .uuid
        case .text: .text
        }
    }
}
