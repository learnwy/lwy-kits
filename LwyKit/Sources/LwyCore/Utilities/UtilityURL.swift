import Foundation

public struct UtilityQueryItem: Identifiable, Equatable, Sendable {
    public let id: Int
    public let name: String
    /// nil means a flag without '=', while an empty string is an explicit empty value.
    public let value: String?
}

public enum UtilityURL {
    /// RFC 3986 unreserved characters only; encodes UTF-8 bytes and preserves literal '+' on decode.
    public static func encodeComponent(_ source: String) throws -> String {
        try UtilityInput.validate(source)
        let safe = CharacterSet(charactersIn: "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~")
        return source.addingPercentEncoding(withAllowedCharacters: safe) ?? ""
    }

    public static func decodeComponent(_ source: String) throws -> String {
        try UtilityInput.validate(source)
        guard let result = source.removingPercentEncoding else { throw UtilityInputError.invalidPercentEncoding }
        return result
    }

    /// Accepts a full URL, a leading '?' query, or raw query text. Order and duplicate keys survive.
    public static func inspectQuery(_ source: String) throws -> [UtilityQueryItem] {
        try UtilityInput.validate(source)
        let trimmed = source.trimmingCharacters(in: .whitespacesAndNewlines)
        var query = trimmed[...]
        if let fragment = query.firstIndex(of: "#") { query = query[..<fragment] }
        let isHierarchicalURL = query.range(of: #"^[A-Za-z][A-Za-z0-9+.-]*://"#, options: .regularExpression) != nil
        if isHierarchicalURL || query.hasPrefix("/") {
            guard let question = query.firstIndex(of: "?") else { return [] }
            query = query[query.index(after: question)...]
        } else if query.hasPrefix("?") {
            query = query.dropFirst()
        }
        guard !query.isEmpty else { return [] }
        let items = query.split(separator: "&", omittingEmptySubsequences: true)
        guard items.count <= 1000 else { throw UtilityInputError.tooManyQueryParameters }
        return try items.enumerated().map { index, item in
            try Task.checkCancellation()
            let parts = item.split(separator: "=", maxSplits: 1, omittingEmptySubsequences: false)
            return try UtilityQueryItem(id: index, name: decodeComponent(String(parts[0]).replacingOccurrences(of: "+", with: " ")),
                                        value: parts.count > 1 ? decodeComponent(String(parts[1]).replacingOccurrences(of: "+", with: " ")) : nil)
        }
    }
}
