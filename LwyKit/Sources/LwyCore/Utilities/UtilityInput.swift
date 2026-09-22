import Foundation

public enum UtilityInputError: Error, Equatable, Sendable {
    case inputTooLarge, invalidBase64, invalidUTF8, invalidPercentEncoding, invalidBulkCount, tooManyQueryParameters
}

/// Shared admission policy for pasted developer text. No inputs leave process memory.
public enum UtilityInput {
    public static let maximumBytes = 1_000_000

    public static func validate(_ source: String, maximumBytes: Int = UtilityInput.maximumBytes) throws {
        guard source.utf8.count <= maximumBytes else { throw UtilityInputError.inputTooLarge }
        try Task.checkCancellation()
    }
}
