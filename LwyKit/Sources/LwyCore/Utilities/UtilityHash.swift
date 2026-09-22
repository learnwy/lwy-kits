import CryptoKit
import Foundation

public enum UtilityHashAlgorithm: String, CaseIterable, Sendable {
    case sha256, sha384, sha512

    public var label: String {
        switch self {
        case .sha256: "SHA-256"
        case .sha384: "SHA-384"
        case .sha512: "SHA-512"
        }
    }
}

/// The only CryptoKit seam for developer hashes; callers exchange text and digest strings.
public enum UtilityHash {
    public static func digest(_ source: String, algorithm: UtilityHashAlgorithm) throws -> String {
        try UtilityInput.validate(source)
        let data = Data(source.utf8)
        let bytes: [UInt8]
        switch algorithm {
        case .sha256: bytes = Array(SHA256.hash(data: data))
        case .sha384: bytes = Array(SHA384.hash(data: data))
        case .sha512: bytes = Array(SHA512.hash(data: data))
        }
        try Task.checkCancellation()
        return bytes.map { String(format: "%02x", $0) }.joined()
    }
}
