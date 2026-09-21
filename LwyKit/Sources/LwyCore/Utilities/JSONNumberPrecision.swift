import Foundation

/// Detects number tokens that the system's numeric representation cannot reproduce exactly.
enum JSONNumberPrecision {
    static func isLimited(_ source: String) -> Bool {
        let pattern = #""(?:\\.|[^"\\])*"|(-?(?:0|[1-9]\d*)(?:\.\d+)?(?:[eE][+-]?\d+)?)"#
        guard let expression = try? NSRegularExpression(pattern: pattern) else { return false }
        var limited = false
        expression.enumerateMatches(in: source, range: NSRange(source.startIndex..., in: source)) { match, _, stop in
            guard let match, let range = Range(match.range(at: 1), in: source) else { return }
            let token = String(source[range])
            let expected = canonical(token)
            // Most ordinary numbers need no additional system parse.
            if let value = Double(token), expected == canonical(String(value)) { return }
            if let number = try? JSONSerialization.jsonObject(with: Data(token.utf8), options: [.fragmentsAllowed]) as? NSNumber,
               expected != nil, expected == canonical(number.stringValue) { return }
            limited = true
            stop.pointee = true
        }
        return limited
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
            guard let parsed = Int(pieces[1]), (-1_000_000...1_000_000).contains(parsed) else { return nil }
            exponent = parsed
        }
        exponent -= decimal.count == 2 ? decimal[1].count : 0
        while digits.first == "0" { digits.removeFirst() }
        if digits.isEmpty { return "0" }
        while digits.last == "0" { digits.removeLast(); exponent += 1 }
        return "\(negative ? "-" : "")\(digits)e\(exponent)"
    }
}
