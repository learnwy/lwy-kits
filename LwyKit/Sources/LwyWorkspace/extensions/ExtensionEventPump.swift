import Foundation
import LwyCore
import LwyDaemon

private let log = LwyLog.kit.logger("extension-events")

/// How an extension's event stream reconnects: capped exponential backoff, and a bounded run of
/// consecutive failures after which the pump stops (the next page load or connection starts
/// another). A stream that delivered an event or stayed open past one keep-alive was healthy and
/// resets the count.
enum ExtensionEventRetry {
    /// Consecutive failed attempts before the pump gives up.
    static let maxConsecutiveFailures = 8
    /// Seconds open after which a dropped stream counts as healthy (the daemon's keep-alive is 30).
    static let healthyDuration: TimeInterval = 35

    /// The wait before the next attempt: 1, 2, 4, 8, 16, then 30 seconds.
    static func delay(after failures: Int) -> Duration {
        .seconds(min(30, 1 << min(max(failures, 1) - 1, 5)))
    }
}

public extension ExtensionHostAttachment {
    /// The daemon's events for `extensionID`'s pages (`GET /api/ext/<id>/events`, server-sent
    /// events). No token rides in that URL: each attempt first mints a one-use `StreamTicket`
    /// (`POST /api/ext/<id>/events/ticket`, the extension's scoped token as the bearer) and opens
    /// the stream with `?ticket=`, as the console does (lwy arch/21).
    ///
    /// The returned stream owns one pump task: it ends when the consumer stops iterating, when
    /// the session's connection changes or drops, when the daemon no longer knows the extension
    /// (404), or after eight consecutive failed attempts (reconnects back off from 1 to 30
    /// seconds; a healthy stream resets the count). Every reconnect mints a fresh ticket; a
    /// refused scoped token (the daemon restarted) is minted once more before the ticket mint is
    /// reported as failed. Without a connection the stream ends at once: offline pages get no events.
    func events(for extensionID: String) -> AsyncStream<ExtensionEvent> {
        let (stream, continuation) = AsyncStream<ExtensionEvent>.makeStream(bufferingPolicy: .bufferingNewest(64))
        guard let connection else {
            continuation.finish()
            return stream
        }
        let id = UUID()
        let task = Task { [weak self] in
            await self?.pump(extensionID, connection: connection, into: continuation)
            continuation.finish()
            self?.eventPumps[id] = nil
        }
        eventPumps[id] = task
        continuation.onTermination = { _ in task.cancel() }
        return stream
    }
}

extension ExtensionHostAttachment {
    /// Connects, forwards, and reconnects until cancelled, disconnected, or out of attempts.
    private func pump(_ extensionID: String, connection: ClientConnection,
                      into continuation: AsyncStream<ExtensionEvent>.Continuation) async {
        var failures = 0
        while !Task.isCancelled, self.connection == connection {
            let opened = now()
            var delivered = false
            do {
                let ticket = try await streamTicket(for: extensionID, connection: connection)
                let query = ticket.addingPercentEncoding(withAllowedCharacters: Self.unreserved) ?? ticket
                let messages = try await client(connection)
                    .events("/api/ext/\(encode(extensionID))/events?ticket=\(query)", auth: .none)
                for try await message in messages {
                    guard let event = Self.extensionEvent(message, for: extensionID) else { continue }
                    delivered = true
                    continuation.yield(event)
                }
            } catch let error as DaemonClientError where error.status == 404 {
                // The daemon no longer serves this extension: no retry can open its stream.
                log.error("event stream refused: unknown extension")
                return
            } catch {
                if !Task.isCancelled {
                    log.notice("event stream dropped: \(LwyLog.code(of: error), privacy: .public)")
                }
            }
            guard !Task.isCancelled, self.connection == connection else { return }
            let healthy = delivered || now().timeIntervalSince(opened) >= ExtensionEventRetry.healthyDuration
            failures = healthy ? 0 : failures + 1
            guard failures < ExtensionEventRetry.maxConsecutiveFailures else {
                log.error("event stream given up after \(failures, privacy: .public) attempts")
                return
            }
            do {
                try await pause(ExtensionEventRetry.delay(after: failures))
            } catch {
                return
            }
        }
    }

    /// A one-use ticket for `extensionID`'s event stream, minted with its scoped token in the
    /// `Authorization` header. A 401 means the daemon forgot the cached scoped token (a restart),
    /// so a fresh one is minted and the ticket asked for once more; a second refusal throws.
    private func streamTicket(for extensionID: String, connection: ClientConnection) async throws -> String {
        let client = client(connection)
        let path = "/api/ext/\(encode(extensionID))/events/ticket"
        var response = try await client.send("POST", path, auth: .bearer(scopedToken(for: extensionID)))
        if response.status == 401 {
            log.notice("scoped token refused for a stream ticket; minting once more")
            tokens[extensionID] = nil
            response = try await client.send("POST", path, auth: .bearer(scopedToken(for: extensionID)))
        }
        try DaemonClient.check(response)
        guard let minted = try? JSONDecoder().decode(StreamTicket.self, from: response.body),
              !minted.ticket.isEmpty else { throw DaemonClientError.invalidResponse }
        return minted.ticket
    }

    /// RFC 3986 unreserved characters: what a query value keeps unencoded.
    private static let unreserved = CharacterSet(charactersIn:
        "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~")

    /// The daemon event a message carries, when it is a known event for `extensionID`.
    static func extensionEvent(_ message: ServerSentEvent, for extensionID: String) -> ExtensionEvent? {
        guard let type = ExtensionEventType(rawValue: message.event),
              let event = try? JSONDecoder().decode(ExtensionEvent.self, from: Data(message.data.utf8)),
              event.type == type, event.extension == extensionID else { return nil }
        return event
    }
}
