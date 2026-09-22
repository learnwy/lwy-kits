import Foundation

public struct UtilityTextStatistics: Equatable, Sendable {
    public let characters: Int
    public let scalars: Int
    public let bytes: Int
    public let words: Int
    public let lines: Int
}

public enum UtilityTextOperation: String, CaseIterable, Sendable {
    case uppercase, lowercase, deduplicateLines
}

public enum UtilityText {
    /// Characters are extended graphemes, words are whitespace-delimited tokens.
    /// CRLF and CR are normalized for line operations; a final terminator is not an extra line.
    public static func statistics(_ source: String) throws -> UtilityTextStatistics {
        try UtilityInput.validate(source)
        return UtilityTextStatistics(characters: source.count, scalars: source.unicodeScalars.count,
                                     bytes: source.utf8.count, words: source.split(whereSeparator: \.isWhitespace).count,
                                     lines: lines(source).values.count)
    }

    public static func transform(_ source: String, operation: UtilityTextOperation) throws -> String {
        try UtilityInput.validate(source)
        switch operation {
        case .uppercase: return source.uppercased()
        case .lowercase: return source.lowercased()
        case .deduplicateLines:
            let input = lines(source)
            var seen: Set<Data> = []
            let unique = try input.values.filter {
                try Task.checkCancellation()
                return seen.insert(Data($0.utf8)).inserted
            }
            return unique.joined(separator: "\n") + (input.terminated ? "\n" : "")
        }
    }

    private static func lines(_ source: String) -> (values: [String], terminated: Bool) {
        guard !source.isEmpty else { return ([], false) }
        let normalized = source.replacingOccurrences(of: "\r\n", with: "\n").replacingOccurrences(of: "\r", with: "\n")
        let terminated = normalized.hasSuffix("\n")
        var values = normalized.components(separatedBy: "\n")
        if terminated { values.removeLast() }
        return (values, terminated)
    }
}
