import Foundation
import Security

/// When a Keychain item may be read. Both choices keep the item on this device: it is never
/// synced to iCloud Keychain or restored onto another device from a backup.
public enum KeychainAccessibility: Sendable {
    /// Only while the device is unlocked: a credential the user's own action needs.
    case whenUnlockedThisDeviceOnly
    /// After the first unlock since boot, also while locked: a key that background work (such as
    /// clipboard capture) needs.
    case afterFirstUnlockThisDeviceOnly

    var attribute: CFString {
        switch self {
        case .whenUnlockedThisDeviceOnly: kSecAttrAccessibleWhenUnlockedThisDeviceOnly
        case .afterFirstUnlockThisDeviceOnly: kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
        }
    }
}

/// A Keychain call failed with this `OSStatus` (`-34018`, `errSecMissingEntitlement`, means the
/// process lacks the keychain entitlement).
public struct KeychainError: Error, Equatable, Sendable {
    public let status: OSStatus

    public init(status: OSStatus) {
        self.status = status
    }
}

/// The one Keychain store of the apps: generic-password items under one `service`, one per
/// `account`, in the data-protection keychain with an explicit ``KeychainAccessibility``.
///
/// macOS has two keychains. Items live in the data-protection keychain, which behaves as on iOS.
/// A process without the keychain entitlement (an unsigned build, `swift test`) cannot reach it
/// and gets `errSecMissingEntitlement`; it falls back to the legacy file keychain rather than
/// failing, so a development build still remembers its items. An item an earlier build wrote to
/// the legacy keychain is found there on read and moved into the data-protection keychain with
/// this store's accessibility; the legacy copy is deleted only after the move succeeded.
public struct KeychainStore: Sendable {
    public let service: String
    public let accessibility: KeychainAccessibility
    private let backend: any KeychainBackend

    public init(service: String, accessibility: KeychainAccessibility) {
        self.init(service: service, accessibility: accessibility, backend: SystemKeychain())
    }

    init(service: String, accessibility: KeychainAccessibility, backend: any KeychainBackend) {
        self.service = service
        self.accessibility = accessibility
        self.backend = backend
    }

    /// The item's bytes, or `nil` when none is saved. Throws on any other Keychain failure, so a
    /// caller never mistakes an unreadable item for a missing one and replaces it.
    public func read(account: String) throws -> Data? {
        let (status, data) = backend.copy(query(account, in: .dataProtection))
        switch status {
        case errSecSuccess: return data
        case errSecItemNotFound, errSecMissingEntitlement: break
        default: throw KeychainError(status: status)
        }
        #if os(macOS)
        let (legacyStatus, legacy) = backend.copy(query(account, in: .legacy))
        switch legacyStatus {
        case errSecSuccess:
            guard let legacy else { return nil }
            moveToDataProtection(legacy, account: account)
            return legacy
        case errSecItemNotFound: return nil
        default: throw KeychainError(status: legacyStatus)
        }
        #else
        return nil
        #endif
    }

    /// Saves `data` as the item, replacing any saved one.
    public func write(_ data: Data, account: String) throws {
        let status = upsert(data, account: account, in: .dataProtection)
        if status == errSecSuccess {
            #if os(macOS)
            _ = backend.delete(query(account, in: .legacy))
            #endif
            return
        }
        #if os(macOS)
        guard status == errSecMissingEntitlement else { throw KeychainError(status: status) }
        let legacy = upsert(data, account: account, in: .legacy)
        guard legacy == errSecSuccess else { throw KeychainError(status: legacy) }
        #else
        throw KeychainError(status: status)
        #endif
    }

    /// Deletes the item from both keychains; deleting a missing item succeeds.
    public func delete(account: String) throws {
        for keychain in Keychain.allCases {
            let status = backend.delete(query(account, in: keychain))
            guard [errSecSuccess, errSecItemNotFound, errSecMissingEntitlement].contains(status) else {
                throw KeychainError(status: status)
            }
        }
    }

    private func moveToDataProtection(_ data: Data, account: String) {
        let log = LwyLog.kit.logger("keychain")
        let status = upsert(data, account: account, in: .dataProtection)
        guard status == errSecSuccess else {
            log.notice("legacy keychain item kept: \(status, privacy: .public)")
            return
        }
        _ = backend.delete(query(account, in: .legacy))
        log.notice("legacy keychain item moved to the data-protection keychain")
    }

    private func upsert(_ data: Data, account: String, in keychain: Keychain) -> OSStatus {
        var item = query(account, in: keychain)
        let attributes: [String: Any] = [
            kSecValueData as String: data,
            kSecAttrAccessible as String: accessibility.attribute,
        ]
        let status = backend.update(item, attributes)
        guard status == errSecItemNotFound else { return status }
        item.merge(attributes) { _, new in new }
        return backend.add(item)
    }

    private func query(_ account: String, in keychain: Keychain) -> [String: Any] {
        [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account,
            kSecUseDataProtectionKeychain as String: keychain == .dataProtection,
        ]
    }
}

/// The two macOS keychains (on iOS both name the one keychain).
enum Keychain: CaseIterable {
    case dataProtection
    case legacy
}

/// The Security calls the store makes; the system in production, an in-memory fake in tests.
protocol KeychainBackend: Sendable {
    /// `SecItemCopyMatching` for one item's data.
    func copy(_ query: [String: Any]) -> (OSStatus, Data?)
    func add(_ item: [String: Any]) -> OSStatus
    func update(_ query: [String: Any], _ attributes: [String: Any]) -> OSStatus
    func delete(_ query: [String: Any]) -> OSStatus
}

struct SystemKeychain: KeychainBackend {
    func copy(_ query: [String: Any]) -> (OSStatus, Data?) {
        var read = query
        read[kSecReturnData as String] = true
        read[kSecMatchLimit as String] = kSecMatchLimitOne
        var item: CFTypeRef?
        let status = SecItemCopyMatching(read as CFDictionary, &item)
        return (status, item as? Data)
    }

    func add(_ item: [String: Any]) -> OSStatus { SecItemAdd(item as CFDictionary, nil) }

    func update(_ query: [String: Any], _ attributes: [String: Any]) -> OSStatus {
        SecItemUpdate(query as CFDictionary, attributes as CFDictionary)
    }

    func delete(_ query: [String: Any]) -> OSStatus { SecItemDelete(query as CFDictionary) }
}
