import Foundation

/// An sRGB color recognized from CSS hexadecimal, RGB, or HSL notation.
public struct UtilityColor: Equatable, Sendable {
    public enum Format: String, Sendable { case hex = "HEX", rgb = "RGB", hsl = "HSL" }
    public let red: Double
    public let green: Double
    public let blue: Double
    public let alpha: Double
    public let format: Format

    public static func parse(_ input: String) -> Self? {
        let source = input.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        guard source.utf8.count <= 256 else { return nil }
        if source.hasPrefix("#") { return parseHex(String(source.dropFirst())) }
        guard let opening = source.firstIndex(of: "("), source.hasSuffix(")") else { return nil }
        let name = String(source[..<opening])
        guard ["rgb", "rgba", "hsl", "hsla"].contains(name) else { return nil }
        let body = String(source[source.index(after: opening)..<source.index(before: source.endIndex)])
        let parts: [String]
        if body.contains(",") {
            guard !body.contains("/") else { return nil }
            parts = body.components(separatedBy: ",").map { $0.trimmingCharacters(in: .whitespacesAndNewlines) }
        } else {
            let sections = body.components(separatedBy: "/")
            guard sections.count <= 2 else { return nil }
            let channels = sections[0].split(whereSeparator: \.isWhitespace).map(String.init)
            guard channels.count == 3 else { return nil }
            parts = channels + sections.dropFirst().map { $0.trimmingCharacters(in: .whitespacesAndNewlines) }
        }
        guard (3...4).contains(parts.count),
              let alpha = parts.count == 4 ? channel(parts[3], maximum: 1) : 1 else { return nil }
        if name.hasPrefix("rgb") {
            guard let red = channel(parts[0], maximum: 255),
                  let green = channel(parts[1], maximum: 255),
                  let blue = channel(parts[2], maximum: 255) else { return nil }
            return Self(red: red / 255, green: green / 255, blue: blue / 255, alpha: alpha, format: .rgb)
        }
        guard let hue = hue(parts[0]), parts[1].hasSuffix("%"), parts[2].hasSuffix("%"),
              let saturation = channel(parts[1], maximum: 1),
              let lightness = channel(parts[2], maximum: 1) else { return nil }
        let chroma = 2 * min(lightness, 1 - lightness) * saturation
        let x = chroma * (1 - abs((hue / 60).truncatingRemainder(dividingBy: 2) - 1))
        let base = lightness - chroma / 2
        let rgb: (Double, Double, Double)
        switch hue {
        case ..<60: rgb = (chroma, x, 0)
        case ..<120: rgb = (x, chroma, 0)
        case ..<180: rgb = (0, chroma, x)
        case ..<240: rgb = (0, x, chroma)
        case ..<300: rgb = (x, 0, chroma)
        default: rgb = (chroma, 0, x)
        }
        return Self(red: rgb.0 + base, green: rgb.1 + base, blue: rgb.2 + base, alpha: alpha, format: .hsl)
    }

    public var hex: String {
        let channels = [red, green, blue] + (alpha < 1 ? [alpha] : [])
        return "#" + channels.map { String(format: "%02X", Int(($0 * 255).rounded())) }.joined()
    }

    public var rgba: String {
        "rgba(\(Self.number(red * 255)), \(Self.number(green * 255)), \(Self.number(blue * 255)), \(Self.number(alpha)))"
    }

    public var hsla: String {
        let result = Self.hsl(red: red, green: green, blue: blue, alpha: alpha)
        if Self.parse(result)?.hex == hex { return result }
        // Floating-point conversion can land on the other side of a half-byte boundary.
        // Bias only the HSL representation toward the original color's quantized bytes.
        func inward(_ channel: Double) -> Double {
            let scaled = channel * 255
            let target = scaled.rounded()
            let direction: Double = target == scaled ? 0 : (target > scaled ? 1 : -1)
            return min(255, max(0, scaled + direction * 0.0000000001)) / 255
        }
        return Self.hsl(red: inward(red), green: inward(green), blue: inward(blue), alpha: alpha)
    }

    private static func hsl(red: Double, green: Double, blue: Double, alpha: Double) -> String {
        let high = max(red, green, blue)
        let low = min(red, green, blue)
        let delta = high - low
        let lightness = (high + low) / 2
        let denominator = lightness < 0.5 ? high + low : (1 - high) + (1 - low)
        let saturation = delta == 0 ? 0 : delta / denominator
        var hue: Double = 0
        if delta != 0 {
            if high == red { hue = ((green - blue) / delta).truncatingRemainder(dividingBy: 6) }
            else if high == green { hue = (blue - red) / delta + 2 }
            else { hue = (red - green) / delta + 4 }
            hue *= 60
            if hue < 0 { hue += 360 }
        }
        return "hsla(\(number(hue)), \(number(saturation * 100))%, \(number(lightness * 100))%, \(number(alpha)))"
    }

    private static func parseHex(_ value: String) -> Self? {
        guard [3, 4, 6, 8].contains(value.count), value.allSatisfy(\.isHexDigit) else { return nil }
        let full = value.count <= 4 ? value.map { "\($0)\($0)" }.joined() : value
        guard let integer = UInt32(full, radix: 16) else { return nil }
        let rgba = full.count == 6 ? (integer << 8) | 255 : integer
        return Self(red: Double((rgba >> 24) & 255) / 255,
                    green: Double((rgba >> 16) & 255) / 255,
                    blue: Double((rgba >> 8) & 255) / 255,
                    alpha: Double(rgba & 255) / 255, format: .hex)
    }

    private static func channel(_ token: String, maximum: Double) -> Double? {
        let percentage = token.hasSuffix("%")
        guard let value = decimal(percentage ? String(token.dropLast()) : token),
              value >= 0, value <= (percentage ? 100 : maximum) else { return nil }
        return percentage ? value / 100 * maximum : value
    }

    private static func hue(_ token: String) -> Double? {
        let units: [(String, Double)] = [("turn", 360), ("grad", 0.9), ("deg", 1), ("rad", 180 / .pi)]
        let unit = units.first { token.hasSuffix($0.0) }
        guard let value = decimal(unit.map { String(token.dropLast($0.0.count)) } ?? token) else { return nil }
        let degrees = value * (unit?.1 ?? 1)
        guard degrees.isFinite else { return nil }
        return (degrees.truncatingRemainder(dividingBy: 360) + 360).truncatingRemainder(dividingBy: 360)
    }

    private static func decimal(_ token: String) -> Double? {
        guard token.range(of: #"^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:e[+-]?\d+)?$"#,
                          options: .regularExpression) != nil,
              let value = Double(token), value.isFinite else { return nil }
        return value
    }

    private static func number(_ value: Double) -> String {
        if value == 0 { return "0" }
        let text = String(value)
        return text.hasSuffix(".0") ? String(text.dropLast(2)) : text
    }
}
