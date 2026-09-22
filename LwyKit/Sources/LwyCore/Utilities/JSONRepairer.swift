import Foundation

public enum UtilityJSONFixKind: String, Sendable, CaseIterable {
    case unquotedKey = "unquoted-key"
    case singleQuote = "single-quote"
    case smartQuote = "smart-quote"
    case trailingComma = "trailing-comma"
    case pythonLiteral = "python-literal"
}

public struct UtilityJSONFix: Sendable {
    public let kind: UtilityJSONFixKind
    /// Object keys and array indices (as strings) from the repaired root.
    public let path: [String]
}

/// Lenient repair for JSON that is "almost right": curly quotes, missing key
/// quotes, trailing commas, Python literals. It is a real recursive-descent
/// parser (string-aware), not a regex rewrite. Returns nil outside the
/// explicit fix set so the caller keeps its single generic error.
enum JSONRepairer {
    /// Parse with the explicit fix set enabled. Returns nil when the input is
    /// beyond that set.
    static func repair(_ source: String) -> (value: Any, fixes: [UtilityJSONFix])? {
        parse(source, strict: false)
    }

    /// Accept only grammar-valid JSON. Foundation's JSONSerialization is
    /// lenient about some of the same mistakes (trailing commas), so this is
    /// the strictness gate shared with the web tool's JSON.parse.
    static func strict(_ source: String) -> (value: Any, fixes: [UtilityJSONFix])? {
        parse(source, strict: true)
    }

    static func parse(_ source: String, strict: Bool) -> (value: Any, fixes: [UtilityJSONFix])? {
        var parser = Parser(Array(source), strict: strict)
        do {
            parser.skipWhitespace()
            let value = try parser.readValue(path: [])
            parser.skipWhitespace()
            guard parser.atEnd else { return nil }
            return (value, parser.fixes)
        } catch {
            return nil
        }
    }

    private enum Failure: Error { case failed }

    private struct Parser {
        private let characters: [Character]
        private let strict: Bool
        private var index = 0
        var fixes: [UtilityJSONFix] = []

        init(_ characters: [Character], strict: Bool) {
            self.characters = characters
            self.strict = strict
        }

        var atEnd: Bool { index >= characters.count }

        private mutating func peek(_ offset: Int = 0) -> Character? {
            let position = index + offset
            return position < characters.count ? characters[position] : nil
        }

        private mutating func throwingFail() throws -> Never { throw Failure.failed }

        private mutating func record(_ kind: UtilityJSONFixKind, _ path: [String]) {
            fixes.append(UtilityJSONFix(kind: kind, path: path))
        }

        mutating func skipWhitespace() {
            while !atEnd, characters[index].isWhitespace { index += 1 }
        }

        private static func isDigit(_ character: Character?) -> Bool {
            guard let character else { return false }
            return character.isASCII && character.isNumber
        }

        private static func isQuote(_ character: Character?) -> Bool {
            guard let character else { return false }
            return character == "\"" || character == "'"
                || character == "\u{201C}" || character == "\u{201D}"
                || character == "\u{2018}" || character == "\u{2019}"
        }

        private static func isIdentifierStart(_ character: Character?) -> Bool {
            guard let character else { return false }
            return character == "_" || character == "$" || (character.isASCII && character.isLetter)
        }

        mutating func readValue(path: [String]) throws -> Any {
            skipWhitespace()
            guard let character = peek() else { try throwingFail() }
            if character == "{" { return try readObject(path: path) }
            if character == "[" { return try readArray(path: path) }
            if Self.isQuote(character) {
                if strict && character != "\"" { try throwingFail() }
                let quoted = try readQuoted()
                if let kind = quoted.kind { record(kind, path) }
                return quoted.value
            }
            if character == "-" || Self.isDigit(character) { return try readNumber() }
            if Self.isIdentifierStart(character) { return try readLiteral(path: path) }
            try throwingFail()
        }

        private mutating func readObject(path: [String]) throws -> [String: Any] {
            index += 1
            var object = [String: Any]()
            skipWhitespace()
            if peek() == "}" { index += 1; return object }
            while true {
                skipWhitespace()
                let key = try readKey(containerPath: path)
                skipWhitespace()
                guard peek() == ":" else { try throwingFail() }
                index += 1
                object[key] = try readValue(path: path + [key])
                skipWhitespace()
                let next = peek()
                if next == "," {
                    index += 1
                    skipWhitespace()
                    if peek() == "}" {
                        if strict { try throwingFail() }
                        record(.trailingComma, path)
                        index += 1
                        return object
                    }
                    continue
                }
                if next == "}" { index += 1; return object }
                try throwingFail()
            }
        }

        private mutating func readArray(path: [String]) throws -> [Any] {
            index += 1
            var array: [Any] = []
            skipWhitespace()
            if peek() == "]" { index += 1; return array }
            while true {
                array.append(try readValue(path: path + [String(array.count)]))
                skipWhitespace()
                let next = peek()
                if next == "," {
                    index += 1
                    skipWhitespace()
                    if peek() == "]" {
                        if strict { try throwingFail() }
                        record(.trailingComma, path)
                        index += 1
                        return array
                    }
                    continue
                }
                if next == "]" { index += 1; return array }
                try throwingFail()
            }
        }

        // Records the quote/unquoted fix at the property path so the tag lands
        // on the key's node rather than on the container.
        private mutating func readKey(containerPath: [String]) throws -> String {
            guard let character = peek() else { try throwingFail() }
            let key: String
            let kind: UtilityJSONFixKind?
            if Self.isQuote(character) {
                if strict && character != "\"" { try throwingFail() }
                let quoted = try readQuoted()
                key = quoted.value
                kind = quoted.kind
            } else {
                if strict { try throwingFail() }
                let start = index
                while !atEnd {
                    guard let current = peek() else { break }
                    if current == ":" || current == "}" || current == "," || current == "]" || current.isWhitespace { break }
                    index += 1
                }
                key = String(characters[start..<index]).trimmingCharacters(in: .whitespaces)
                kind = .unquotedKey
            }
            if key.isEmpty { try throwingFail() }
            if let kind { record(kind, containerPath + [key]) }
            return key
        }

        private mutating func readQuoted() throws -> (value: String, kind: UtilityJSONFixKind?) {
            let quote = characters[index]
            let kind: UtilityJSONFixKind?
            let close: Character
            switch quote {
            case "\"": kind = nil; close = "\""
            case "'": kind = .singleQuote; close = "'"
            case "\u{201C}": kind = .smartQuote; close = "\u{201D}"
            case "\u{2018}": kind = .smartQuote; close = "\u{2019}"
            default: kind = .smartQuote; close = quote
            }
            index += 1
            var value = ""
            while !atEnd {
                let character = characters[index]
                if character == close {
                    index += 1
                    return (value, kind)
                }
                if character == "\\" {
                    guard let next = peek(1) else { try throwingFail() }
                    if next == "u" {
                        let start = index + 2
                        let end = index + 6
                        guard end <= characters.count else { try throwingFail() }
                        let hex = String(characters[start..<end])
                        if let scalar = UInt32(hex, radix: 16), let unicode = Unicode.Scalar(scalar) {
                            value.append(Character(unicode))
                            index = end
                            continue
                        }
                        value.append(character)
                        index += 1
                        continue
                    }
                    let escapes: [Character: Character] = [
                        "\"": "\"", "'": "'", "\\": "\\", "/": "/",
                        "b": "\u{8}", "f": "\u{C}", "n": "\n", "r": "\r", "t": "\t",
                    ]
                    value.append(escapes[next] ?? next)
                    index += 2
                    continue
                }
                value.append(character)
                index += 1
            }
            try throwingFail()
        }

        private mutating func readNumber() throws -> Any {
            let start = index
            if peek() == "-" { index += 1 }
            guard Self.isDigit(peek()) else { try throwingFail() }
            while Self.isDigit(peek()) { index += 1 }
            if peek() == "." {
                index += 1
                guard Self.isDigit(peek()) else { try throwingFail() }
                while Self.isDigit(peek()) { index += 1 }
            }
            if peek() == "e" || peek() == "E" {
                index += 1
                if peek() == "+" || peek() == "-" { index += 1 }
                guard Self.isDigit(peek()) else { try throwingFail() }
                while Self.isDigit(peek()) { index += 1 }
            }
            guard let value = Double(String(characters[start..<index])), value.isFinite else { try throwingFail() }
            return value
        }

        private mutating func readLiteral(path: [String]) throws -> Any {
            let start = index
            while !atEnd {
                let character = characters[index]
                let identifier = character == "_" || character == "$" || (character.isASCII && (character.isLetter || character.isNumber))
                if identifier { index += 1 } else { break }
            }
            switch String(characters[start..<index]) {
            case "true": return true
            case "false": return false
            case "null": return NSNull()
            case "True", "TRUE":
                if strict { try throwingFail() }
                record(.pythonLiteral, path)
                return true
            case "False", "FALSE":
                if strict { try throwingFail() }
                record(.pythonLiteral, path)
                return false
            case "None", "NULL":
                if strict { try throwingFail() }
                record(.pythonLiteral, path)
                return NSNull()
            default:
                try throwingFail()
            }
        }
    }
}
