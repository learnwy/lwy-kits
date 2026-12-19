// Fixture for `make check`: SwiftFormat with `swift/.swiftformat` must leave this file unchanged
// and SwiftLint with `swift/.swiftlint.yml` must report nothing in strict mode.
import Foundation

public enum Palette: String, CaseIterable, Sendable {
    case cobalt
    case tide

    public static let storageKey = "palette"

    public var accent: UInt32 {
        switch self {
        case .cobalt: 0x1677_FFFF
        case .tide: 0x56CC_CCFF
        }
    }
}

public struct Channel: Equatable, Sendable {
    public let r: Double
    public let g: Double
    public let b: Double

    public init?(hex: String) {
        guard hex.count == 6,
              let value = UInt32(hex, radix: 16) else { return nil }
        r = Double((value >> 16) & 0xFF) / 255
        g = Double((value >> 8) & 0xFF) / 255
        b = Double(value & 0xFF) / 255
    }
}

#if os(macOS)
public func describe(_ palette: Palette) -> String {
    let names = [
        "cobalt",
        "tide",
    ]
    return names.contains(palette.rawValue) ? palette.rawValue : "unknown"
}
#endif
