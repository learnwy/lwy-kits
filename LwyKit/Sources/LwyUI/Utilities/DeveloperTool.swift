import Foundation
import LwyDesign
import LwyI18n

public enum DeveloperTool: String, CaseIterable, Identifiable, Sendable {
    case color, json, date, base64, url, hash, uuid, text
    public var id: String { rawValue }
    public var title: LocalizedStringResource {
        switch self {
        case .color: L.key(.utilitiesColor)
        case .json: L.key(.utilitiesJson)
        case .date: L.key(.utilitiesDate)
        case .base64: L.key(.utilitiesBase64)
        case .url: L.key(.utilitiesUrl)
        case .hash: L.key(.utilitiesHash)
        case .uuid: L.key(.utilitiesUuid)
        case .text: L.key(.utilitiesText)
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
