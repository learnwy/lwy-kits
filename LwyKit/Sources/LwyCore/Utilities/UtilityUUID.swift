import Foundation

public struct UtilityUUIDInfo: Equatable, Sendable {
    public let canonical: String
    public let version: Int
    public let isRFCVariant: Bool
    public var isVersion4: Bool { version == 4 && isRFCVariant }
}

public enum UtilityUUID {
    public static let maximumCount = 1000

    public static func inspect(_ source: String) -> UtilityUUIDInfo? {
        let text = source.trimmingCharacters(in: .whitespacesAndNewlines)
        guard text.utf8.count == 36, let uuid = UUID(uuidString: text) else { return nil }
        let bytes = uuid.uuid
        return UtilityUUIDInfo(canonical: uuid.uuidString.lowercased(), version: Int(bytes.6 >> 4),
                               isRFCVariant: bytes.8 & 0xC0 == 0x80)
    }

    /// Randomness belongs to the caller; the returned values normalize the RFC version and variant bits.
    public static func generate(count: Int, using next: () -> UUID) throws -> [String] {
        guard (1 ... maximumCount).contains(count) else { throw UtilityInputError.invalidBulkCount }
        var result: [String] = []
        result.reserveCapacity(count)
        for _ in 0 ..< count {
            try Task.checkCancellation()
            let uuid = next()
            // Set the RFC version and variant even for deterministic test generators.
            var bytes = uuid.uuid
            bytes.6 = (bytes.6 & 0x0F) | 0x40
            bytes.8 = (bytes.8 & 0x3F) | 0x80
            result.append(UUID(uuid: bytes).uuidString.lowercased())
        }
        return result
    }
}
