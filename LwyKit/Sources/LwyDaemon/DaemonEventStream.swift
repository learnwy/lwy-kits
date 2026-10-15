import Foundation
import LwyCore

public extension DaemonClient {
    /// Seconds a server-sent event stream may stay silent before it counts as dropped; the
    /// daemon sends a keep-alive comment every 30 seconds.
    static let streamIdleTimeout: TimeInterval = 75

    /// The most bytes of a refusal's body read to find its ``ErrorBody``.
    internal static let refusalBodyLimit = 64 * 1024

    /// Opens `path` as a server-sent event stream (`text/event-stream`) under the client's
    /// path grammar, redirect policy, and pin, and returns its messages as they arrive.
    ///
    /// A refusal throws the same ``DaemonClientError`` as ``data(_:_:auth:headers:body:)``. The
    /// returned stream ends when the daemon closes the answer and throws
    /// ``DaemonClientError/offline`` when the connection drops; it does not reconnect, so the
    /// caller owns that policy. Ending its iteration (or cancelling the iterating task) closes
    /// the connection.
    func events(_ path: String, auth: DaemonAuth = .session,
                headers: [String: String] = [:]) async throws -> AsyncThrowingStream<ServerSentEvent, any Error> {
        var request = try request("GET", path, auth: auth, headers: headers)
        request.setValue("text/event-stream", forHTTPHeaderField: "Accept")
        request.timeoutInterval = Self.streamIdleTimeout
        let response: URLResponse
        let body: AsyncThrowingStream<Data, any Error>
        do {
            (response, body) = try await streamTransport(request)
        } catch let error as DaemonClientError {
            Self.log.error("daemon stream refused: \(String(describing: error), privacy: .public)")
            throw error
        } catch {
            Self.log.error("daemon stream failed: \(LwyLog.code(of: error), privacy: .public)")
            throw DaemonClientError.offline
        }
        guard let http = response as? HTTPURLResponse else { throw DaemonClientError.invalidResponse }
        guard (200 ..< 300).contains(http.statusCode) else {
            try await Self.check(DaemonResponse(status: http.statusCode, headers: [:], body: Self.prefix(of: body)))
            throw DaemonClientError.invalidResponse
        }
        let type = http.value(forHTTPHeaderField: "Content-Type")?.lowercased() ?? ""
        guard type.hasPrefix("text/event-stream") else { throw DaemonClientError.invalidResponse }
        return Self.parse(body)
    }

    /// The first ``refusalBodyLimit`` bytes of a refused answer's body; a body cut short is
    /// whatever arrived.
    private static func prefix(of body: AsyncThrowingStream<Data, any Error>) async -> Data {
        var collected = Data()
        do {
            for try await chunk in body {
                collected.append(chunk.prefix(refusalBodyLimit - collected.count))
                if collected.count >= refusalBodyLimit { break }
            }
        } catch {
            log.notice("refusal body cut short: \(LwyLog.code(of: error), privacy: .public)")
        }
        return collected
    }

    /// `body` as parsed messages. The parsing task belongs to the returned stream: it ends with
    /// the body and is cancelled when the consumer stops iterating.
    private static func parse(_ body: AsyncThrowingStream<Data, any Error>) -> AsyncThrowingStream<ServerSentEvent, any Error> {
        let (stream, continuation) = AsyncThrowingStream<ServerSentEvent, any Error>.makeStream()
        let task = Task {
            var parser = ServerSentEventParser()
            do {
                for try await chunk in body {
                    for message in parser.feed(chunk) {
                        continuation.yield(message)
                    }
                }
                continuation.finish()
            } catch is CancellationError {
                continuation.finish()
            } catch let error as DaemonClientError {
                continuation.finish(throwing: error)
            } catch {
                log.notice("daemon stream dropped: \(LwyLog.code(of: error), privacy: .public)")
                continuation.finish(throwing: DaemonClientError.offline)
            }
        }
        continuation.onTermination = { _ in task.cancel() }
        return stream
    }
}
