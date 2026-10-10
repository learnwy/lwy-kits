import Foundation

/// Detects number tokens that floating-point consumers cannot reproduce; the viewer retains exact lexemes.
enum JSONNumberPrecision {
    static func isLimitedToken(_ token: String) -> Bool {
        guard let value = Double(token), value.isFinite else { return true }
        guard let expected = canonical(token) else { return true }
        return expected != canonical(String(value))
    }

    private static func canonical(_ token: String) -> String? {
        let pieces = token.lowercased().split(separator: "e", omittingEmptySubsequences: false)
        guard pieces.count <= 2 else { return nil }
        let negative = pieces[0].hasPrefix("-")
        let mantissa = pieces[0].trimmingCharacters(in: CharacterSet(charactersIn: "+-"))
        let decimal = mantissa.split(separator: ".", omittingEmptySubsequences: false)
        guard decimal.count <= 2 else { return nil }
        var digits = decimal.joined()
        guard !digits.isEmpty, digits.allSatisfy(\.isNumber) else { return nil }
        var exponent = 0
        if pieces.count == 2 {
            guard let parsed = Int(pieces[1]), (-1_000_000 ... 1_000_000).contains(parsed) else { return nil }
            exponent = parsed
        }
        exponent -= decimal.count == 2 ? decimal[1].count : 0
        while digits.first == "0" { digits.removeFirst() }
        if digits.isEmpty { return "0" }
        while digits.last == "0" { digits.removeLast(); exponent += 1 }
        return "\(negative ? "-" : "")\(digits)e\(exponent)"
    }
}
