import Foundation

/// One message of a `text/event-stream` answer.
public struct ServerSentEvent: Equatable, Sendable {
    /// The `event:` name; `message` when the server named none.
    public let event: String
    /// The `data:` lines joined with a line feed.
    public let data: String
    /// The last `id:` the stream set, when it set one.
    public let id: String?

    public init(event: String = "message", data: String, id: String? = nil) {
        self.event = event
        self.data = data
        self.id = id
    }
}

/// Incremental `text/event-stream` parser (the WHATWG event-stream grammar): feed it bytes as
/// they arrive, in chunks split anywhere, and it returns each completed message. Lines end with
/// LF or CRLF; a line starting with `:` is a comment (a keep-alive) and is ignored; a blank line
/// ends a message, and a message without `data:` is dropped; `retry:` and unknown fields are
/// ignored.
public struct ServerSentEventParser: Sendable {
    private var line: [UInt8] = []
    private var event = ""
    private var data: [String] = []
    private var lastID: String?

    public init() {}

    /// The messages that `bytes` completes, in order.
    public mutating func feed(_ bytes: some Sequence<UInt8>) -> [ServerSentEvent] {
        var out: [ServerSentEvent] = []
        for byte in bytes {
            guard byte == 0x0A else {
                line.append(byte)
                continue
            }
            if line.last == 0x0D { line.removeLast() }
            if let message = take(line) { out.append(message) }
            line.removeAll(keepingCapacity: true)
        }
        return out
    }

    /// Applies one complete line; a blank line returns the message it ends.
    private mutating func take(_ bytes: [UInt8]) -> ServerSentEvent? {
        guard !bytes.isEmpty else { return dispatch() }
        // A line that is not UTF-8 carries nothing this client can use.
        guard let text = String(bytes: bytes, encoding: .utf8), !text.hasPrefix(":") else { return nil }
        let field: Substring
        var value: Substring
        if let colon = text.firstIndex(of: ":") {
            field = text[..<colon]
            value = text[text.index(after: colon)...]
            if value.first == " " { value = value.dropFirst() }
        } else {
            field = Substring(text)
            value = ""
        }
        switch field {
        case "event": event = String(value)
        case "data": data.append(String(value))
        case "id" where !value.contains("\0"): lastID = String(value)
        default: break
        }
        return nil
    }

    private mutating func dispatch() -> ServerSentEvent? {
        defer {
            event = ""
            data = []
        }
        guard !data.isEmpty else { return nil }
        return ServerSentEvent(event: event.isEmpty ? "message" : event, data: data.joined(separator: "\n"), id: lastID)
    }
}
