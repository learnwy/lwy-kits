import Foundation

public enum UtilityBase64 {
    public static let maximumEncodedBytes = ((UtilityInput.maximumBytes + 2) / 3) * 4

    public static func encode(_ source: String) throws -> String {
        try UtilityInput.validate(source)
        return Data(source.utf8).base64EncodedString()
    }

    /// Accepts standard, canonical padded Base64, allowing ASCII whitespace for wrapped input.
    public static func decode(_ source: String) throws -> String {
        try UtilityInput.validate(source, maximumBytes: maximumEncodedBytes)
        let compact = String(decoding: source.utf8.filter { ![9, 10, 13, 32].contains($0) }, as: UTF8.self)
        guard compact.utf8.count % 4 == 0,
              let data = Data(base64Encoded: compact),
              data.base64EncodedString() == compact else { throw UtilityInputError.invalidBase64 }
        guard data.count <= UtilityInput.maximumBytes else { throw UtilityInputError.inputTooLarge }
        guard String(data: data, encoding: .utf8) != nil else { throw UtilityInputError.invalidUTF8 }
        return String(decoding: data, as: UTF8.self)
    }
}
