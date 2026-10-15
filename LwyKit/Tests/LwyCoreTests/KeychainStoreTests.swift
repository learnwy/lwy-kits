import Foundation
@testable import LwyCore
import Security
import Testing

/// The two macOS keychains in memory: items by keychain and account, with the accessibility each
/// was written with, and an optional missing entitlement for the data-protection keychain.
private final class FakeKeychain: KeychainBackend, @unchecked Sendable {
    struct Item: Equatable {
        var data: Data
        var accessibility: String?
    }

    private let lock = NSLock()
    private var items: [Keychain: [String: Item]] = [:]
    let entitled: Bool

    init(entitled: Bool = true) { self.entitled = entitled }

    subscript(keychain: Keychain, account: String) -> Item? {
        get { lock.withLock { items[keychain]?[account] } }
        set { lock.withLock { items[keychain, default: [:]][account] = newValue } }
    }

    private func target(_ query: [String: Any]) -> (Keychain, String) {
        let dataProtection = query[kSecUseDataProtectionKeychain as String] as? Bool ?? false
        return (dataProtection ? .dataProtection : .legacy, query[kSecAttrAccount as String] as? String ?? "")
    }

    private func refused(_ keychain: Keychain) -> Bool { keychain == .dataProtection && !entitled }

    func copy(_ query: [String: Any]) -> (OSStatus, Data?) {
        let (keychain, account) = target(query)
        if refused(keychain) { return (errSecMissingEntitlement, nil) }
        guard let item = self[keychain, account] else { return (errSecItemNotFound, nil) }
        return (errSecSuccess, item.data)
    }

    func add(_ item: [String: Any]) -> OSStatus {
        let (keychain, account) = target(item)
        if refused(keychain) { return errSecMissingEntitlement }
        guard self[keychain, account] == nil else { return errSecDuplicateItem }
        self[keychain, account] = Item(data: item[kSecValueData as String] as? Data ?? Data(),
                                       accessibility: item[kSecAttrAccessible as String] as? String)
        return errSecSuccess
    }

    func update(_ query: [String: Any], _ attributes: [String: Any]) -> OSStatus {
        let (keychain, account) = target(query)
        if refused(keychain) { return errSecMissingEntitlement }
        guard self[keychain, account] != nil else { return errSecItemNotFound }
        self[keychain, account] = Item(data: attributes[kSecValueData as String] as? Data ?? Data(),
                                       accessibility: attributes[kSecAttrAccessible as String] as? String)
        return errSecSuccess
    }

    func delete(_ query: [String: Any]) -> OSStatus {
        let (keychain, account) = target(query)
        if refused(keychain) { return errSecMissingEntitlement }
        guard self[keychain, account] != nil else { return errSecItemNotFound }
        self[keychain, account] = nil
        return errSecSuccess
    }
}

@Suite("One Keychain store")
struct KeychainStoreTests {
    private let afterFirstUnlock = kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly as String

    private func store(_ backend: FakeKeychain) -> KeychainStore {
        KeychainStore(service: "test.service", accessibility: .afterFirstUnlockThisDeviceOnly, backend: backend)
    }

    @Test("A write lands in the data-protection keychain with the store's accessibility")
    func writeRead() throws {
        let backend = FakeKeychain()
        let store = store(backend)
        #expect(try store.read(account: "key") == nil)
        try store.write(Data([1, 2]), account: "key")
        try store.write(Data([3]), account: "key")
        #expect(backend[.dataProtection, "key"] == .init(data: Data([3]), accessibility: afterFirstUnlock))
        #expect(backend[.legacy, "key"] == nil)
        #expect(try store.read(account: "key") == Data([3]))
        try store.delete(account: "key")
        #expect(try store.read(account: "key") == nil)
        try store.delete(account: "key")
    }

    #if os(macOS)
    @Test("An item an earlier build kept in the legacy keychain moves on its first read")
    func migratesLegacyItem() throws {
        let backend = FakeKeychain()
        backend[.legacy, "key"] = .init(data: Data([7]), accessibility: nil)
        let store = store(backend)
        #expect(try store.read(account: "key") == Data([7]))
        #expect(backend[.legacy, "key"] == nil)
        #expect(backend[.dataProtection, "key"] == .init(data: Data([7]), accessibility: afterFirstUnlock))
        #expect(try store.read(account: "key") == Data([7]))
    }

    @Test("Without the entitlement the legacy item stays readable and writes fall back to it")
    func unentitledFallsBack() throws {
        let backend = FakeKeychain(entitled: false)
        backend[.legacy, "key"] = .init(data: Data([7]), accessibility: nil)
        let store = store(backend)
        #expect(try store.read(account: "key") == Data([7]))
        #expect(backend[.legacy, "key"]?.data == Data([7]))
        try store.write(Data([8]), account: "key")
        #expect(backend[.legacy, "key"]?.data == Data([8]))
        #expect(try store.read(account: "key") == Data([8]))
        try store.delete(account: "key")
        #expect(try store.read(account: "key") == nil)
    }

    @Test("A write to the data-protection keychain removes a stale legacy copy")
    func writeRemovesLegacyCopy() throws {
        let backend = FakeKeychain()
        backend[.legacy, "key"] = .init(data: Data([7]), accessibility: nil)
        try store(backend).write(Data([9]), account: "key")
        #expect(backend[.legacy, "key"] == nil)
        #expect(backend[.dataProtection, "key"]?.data == Data([9]))
    }
    #endif
}

@Suite("Injected clock")
struct ClockTests {
    @Test("A fixed clock moves only when advanced, both clocks together")
    func fixedClock() {
        let clock = FixedClock(now: Date(timeIntervalSince1970: 100), uptime: 5)
        #expect(clock.now == Date(timeIntervalSince1970: 100))
        clock.advance(by: 2.5)
        #expect(clock.now == Date(timeIntervalSince1970: 102.5))
        #expect(clock.uptime == 7.5)
    }

    @Test("The system clock's uptime never runs backwards")
    func systemUptime() {
        let clock = SystemClock()
        let first = clock.uptime
        #expect(clock.uptime >= first)
    }
}
