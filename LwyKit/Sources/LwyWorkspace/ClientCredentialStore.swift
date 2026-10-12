import Foundation
import Security

/// Where a session keeps its connection between launches. The kit never chooses a store: a
/// host that wants the connection remembered passes one (the apps pass the Keychain); tests
/// and hosts that want a per-launch session pass nothing.
public protocol ClientCredentialStore: Sendable {
    /// The connection saved by the last `save`, or `nil`.
    func load() -> ClientConnection?
    /// Remember `connection`, replacing any saved one.
    func save(_ connection: ClientConnection)
    /// Forget the saved connection.
    func clear()
}

/// Keeps nothing: every launch starts disconnected.
public struct NoCredentialStore: ClientCredentialStore {
    public init() {}
    public func load() -> ClientConnection? { nil }
    public func save(_: ClientConnection) {}
    public func clear() {}
}

/// Keeps the connection for the life of the process; for tests and previews.
public final class InMemoryCredentialStore: ClientCredentialStore, @unchecked Sendable {
    private let lock = NSLock()
    private var saved: ClientConnection?

    public init(_ initial: ClientConnection? = nil) { saved = initial }

    public func load() -> ClientConnection? { lock.withLock { saved } }
    public func save(_ connection: ClientConnection) { lock.withLock { saved = connection } }
    public func clear() { lock.withLock { saved = nil } }
}

/// Keeps the connection in this device's Keychain: one generic-password item, readable only
/// while the device is unlocked, never synced to another device. The item holds the endpoint
/// and the bearer as one JSON document.
public struct KeychainCredentialStore: ClientCredentialStore {
    private struct Record: Codable {
        var endpoint: String
        var token: String
    }

    private let service: String
    private let account: String

    /// `service` and `account` name the Keychain item; a host with several daemons uses one
    /// account per daemon.
    public init(service: String = "com.learnwy.lwy.connection", account: String = "daemon") {
        self.service = service
        self.account = account
    }

    private var query: [String: Any] {
        [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account,
        ]
    }

    public func load() -> ClientConnection? {
        var read = query
        read[kSecReturnData as String] = true
        read[kSecMatchLimit as String] = kSecMatchLimitOne
        var item: CFTypeRef?
        guard SecItemCopyMatching(read as CFDictionary, &item) == errSecSuccess,
              let data = item as? Data,
              let record = try? JSONDecoder().decode(Record.self, from: data),
              let url = URL(string: record.endpoint),
              !record.token.isEmpty else { return nil }
        return ClientConnection(baseURL: url, token: record.token)
    }

    public func save(_ connection: ClientConnection) {
        let record = Record(endpoint: connection.baseURL.absoluteString, token: connection.token)
        guard let data = try? JSONEncoder().encode(record) else { return }
        let attributes: [String: Any] = [
            kSecValueData as String: data,
            kSecAttrAccessible as String: kSecAttrAccessibleWhenUnlockedThisDeviceOnly,
        ]
        let status = SecItemUpdate(query as CFDictionary, attributes as CFDictionary)
        if status == errSecItemNotFound {
            var add = query
            add.merge(attributes) { _, new in new }
            SecItemAdd(add as CFDictionary, nil)
        }
    }

    public func clear() {
        SecItemDelete(query as CFDictionary)
    }
}
