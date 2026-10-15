import Foundation
import LwyCore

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

/// Keeps the connection in this device's Keychain through LwyCore's `KeychainStore`: one
/// generic-password item, readable only while the device is unlocked, never synced to another
/// device. The item holds the endpoint and the bearer as one JSON document. A failure is logged
/// as a code and leaves the session as the protocol describes: nothing loaded, or nothing saved.
public struct KeychainCredentialStore: ClientCredentialStore {
    private struct Record: Codable {
        var endpoint: String
        var token: String
    }

    private static let log = LwyLog.kit.logger("credentials")
    private let keychain: KeychainStore
    private let account: String

    /// `service` and `account` name the Keychain item; a host with several daemons uses one
    /// account per daemon. An item an earlier build kept in the macOS legacy keychain moves to
    /// the data-protection keychain on its first load.
    public init(service: String = "com.learnwy.lwy.connection", account: String = "daemon") {
        keychain = KeychainStore(service: service, accessibility: .whenUnlockedThisDeviceOnly)
        self.account = account
    }

    public func load() -> ClientConnection? {
        do {
            guard let data = try keychain.read(account: account) else { return nil }
            let record = try JSONDecoder().decode(Record.self, from: data)
            guard let url = URL(string: record.endpoint), !record.token.isEmpty else { return nil }
            return ClientConnection(baseURL: url, token: record.token)
        } catch {
            Self.log.error("saved connection unreadable: \(LwyLog.code(of: error), privacy: .public)")
            return nil
        }
    }

    public func save(_ connection: ClientConnection) {
        let record = Record(endpoint: connection.baseURL.absoluteString, token: connection.token)
        do {
            try keychain.write(JSONEncoder().encode(record), account: account)
        } catch {
            Self.log.error("connection not saved: \(LwyLog.code(of: error), privacy: .public)")
        }
    }

    public func clear() {
        do {
            try keychain.delete(account: account)
        } catch {
            Self.log.error("saved connection not cleared: \(LwyLog.code(of: error), privacy: .public)")
        }
    }
}
