import Foundation

public enum UtilityJSONFixKind: String, Sendable, CaseIterable {
    case unquotedKey = "unquoted-key"
    case singleQuote = "single-quote"
    case smartQuote = "smart-quote"
    case trailingComma = "trailing-comma"
    case missingComma = "missing-comma"
    case misplacedQuote = "misplaced-quote"
    case pythonLiteral = "python-literal"
}

public struct UtilityJSONFix: Sendable {
    public let kind: UtilityJSONFixKind
    public let path: [String]
}

/// A bounded grammar parser shared by strict inspection and the explicit repair set.
/// Unicode scalars keep JSON syntax independent of Swift grapheme clustering.
enum JSONRepairer {
    static func parse(_ source: String, strict: Bool) throws -> UtilityJSONParseResult {
        var parser = Parser(characters: Array(source.unicodeScalars), strict: strict)
        let value = try parser.readValue(path: [])
        parser.skipWhitespace()
        guard parser.atEnd else { throw UtilityJSONError.invalidJSON }
        return UtilityJSONParseResult(value: value, fixes: parser.fixes,
                                      numberPrecisionLimited: parser.numberPrecisionLimited)
    }

    private struct Parser {
        let characters: [Unicode.Scalar]
        let strict: Bool
        private var index = 0
        private var nodes = 0
        var fixes: [UtilityJSONFix] = []
        var numberPrecisionLimited = false

        init(characters: [Unicode.Scalar], strict: Bool) {
            self.characters = characters
            self.strict = strict
        }

        var atEnd: Bool { index >= characters.count }

        private struct Checkpoint {
            let index: Int
            let fixes: Int
            let precisionLimited: Bool
        }

        private mutating func checkpoint() -> Checkpoint {
            Checkpoint(index: index, fixes: fixes.count, precisionLimited: numberPrecisionLimited)
        }

        private mutating func rollback(_ point: Checkpoint) {
            index = point.index
            fixes.removeLast(fixes.count - point.fixes)
            numberPrecisionLimited = point.precisionLimited
        }

        private static func startsValue(_ value: Unicode.Scalar?) -> Bool {
            guard let value else { return false }
            return value == "{" || value == "[" || value == "-" || isDigit(value) || isQuote(value) || isIdentifier(value)
        }

        private func peek(_ offset: Int = 0) -> Unicode.Scalar? {
            let position = index + offset
            return position < characters.count ? characters[position] : nil
        }

        private func fail() throws -> Never { throw UtilityJSONError.invalidJSON }
        private mutating func record(_ kind: UtilityJSONFixKind, _ path: [String]) {
            fixes.append(UtilityJSONFix(kind: kind, path: path))
        }

        mutating func skipWhitespace() {
            while let value = peek(), [0x20, 0x09, 0x0A, 0x0D].contains(value.value) { index += 1 }
        }

        private static func isDigit(_ value: Unicode.Scalar?) -> Bool {
            guard let value else { return false }
            return (48 ... 57).contains(value.value)
        }

        private static func isQuote(_ value: Unicode.Scalar?) -> Bool {
            guard let value else { return false }
            return [0x22, 0x27, 0x201C, 0x201D, 0x2018, 0x2019].contains(value.value)
        }

        private static func isIdentifier(_ value: Unicode.Scalar) -> Bool {
            value == "_" || value == "$" || (65 ... 90).contains(value.value) || (97 ... 122).contains(value.value)
        }

        private func text(_ range: Range<Int>) -> String {
            String(String.UnicodeScalarView(characters[range]))
        }

        mutating func readValue(path: [String]) throws -> UtilityJSONValue {
            try Task.checkCancellation()
            guard path.count <= 64 else { throw UtilityJSONError.depthLimit }
            guard nodes < 10000 else { throw UtilityJSONError.nodeLimit }
            nodes += 1
            skipWhitespace()
            guard let value = peek() else { try fail() }
            if value == "{" { return try .object(readObject(path: path)) }
            if value == "[" { return try .array(readArray(path: path)) }
            if Self.isQuote(value) {
                guard !strict || value == "\"" else { try fail() }
                let quoted = try readQuoted()
                if let kind = quoted.kind { record(kind, path) }
                return .string(quoted.value)
            }
            if value == "-" || Self.isDigit(value) { return try .number(readNumber()) }
            if Self.isIdentifier(value) { return try readLiteral(path: path) }
            try fail()
        }

        private mutating func readObject(path: [String]) throws -> [UtilityJSONProperty] {
            index += 1
            var object: [UtilityJSONProperty] = []
            var keyIndices: [Data: Int] = [:]
            skipWhitespace()
            if peek() == "}" { index += 1; return object }
            while true {
                skipWhitespace()
                let member = try readMember(containerPath: path)
                let identity = Data(member.key.utf8)
                if let position = keyIndices[identity] { object[position] = member }
                else { keyIndices[identity] = object.count; object.append(member) }
                skipWhitespace()
                if peek() == "}" { index += 1; return object }
                guard peek() == "," else {
                    // No separator before another key: a missing comma.
                    if !strict, hasMemberAhead(containerPath: path) {
                        record(.missingComma, path)
                        continue
                    }
                    try fail()
                }
                index += 1
                skipWhitespace()
                if peek() == "}" {
                    guard !strict else { try fail() }
                    record(.trailingComma, path)
                    index += 1
                    return object
                }
            }
        }

        /// Parse one member with a single backtrack point: the standard shape is
        /// key ':' value; if parsing fails at that member, rewind and recover a
        /// misplaced key quote (`"key: "value"` / `"key: 123"`). Healthy input
        /// never backtracks because strict parsing already succeeded.
        private mutating func readMember(containerPath: [String]) throws -> UtilityJSONProperty {
            let point = checkpoint()
            do {
                let key = try readKey(containerPath: containerPath)
                skipWhitespace()
                guard peek() == ":" else { try fail() }
                index += 1
                let value = try readValue(path: containerPath + [key])
                return UtilityJSONProperty(key: key, value: value)
            } catch UtilityJSONError.invalidJSON {
                guard !strict else { throw UtilityJSONError.invalidJSON }
                rollback(point)
                return try readMisplacedQuoteMember(containerPath: containerPath)
            } catch {
                // Limits and cancellation are real failures, not repair opportunities.
                rollback(point)
                throw error
            }
        }

        /// Confirm a key followed by ':' begins here without consuming input.
        private mutating func hasMemberAhead(containerPath: [String]) -> Bool {
            let point = checkpoint()
            do {
                _ = try readKey(containerPath: containerPath)
                skipWhitespace()
                guard peek() == ":" else { try fail() }
                rollback(point)
                return true
            } catch {
                rollback(point)
                return false
            }
        }

        // Recovery for a key whose closing quote landed after the colon:
        // `"status: "200"` (three quotes — value is a quoted string) or
        // `"status: 200"` (two quotes — a dangling close follows the value).
        private mutating func readMisplacedQuoteMember(containerPath: [String]) throws -> UtilityJSONProperty {
            skipWhitespace()
            guard let open = peek(), Self.isQuote(open) else { try fail() }
            let close = open == "“" ? "”" : open == "‘" ? "’" : open
            index += 1
            var key = String.UnicodeScalarView()
            while true {
                guard let current = peek() else { try fail() }
                if current == ":" { break }
                // Close before the colon means a different shape; do not guess.
                if current == close { try fail() }
                if current == "\\" { try readEscaped(into: &key, quote: open) }
                else {
                    guard current.value >= 0x20 else { try fail() }
                    key.append(current)
                    index += 1
                }
            }
            let keyText = String(key).trimmingCharacters(in: .whitespaces)
            guard !keyText.isEmpty else { try fail() }
            index += 1 // ":"
            skipWhitespace()
            let value = try readValue(path: containerPath + [keyText])
            skipWhitespace()
            if peek() == close { index += 1 } // two-quote form's dangling close
            record(.misplacedQuote, containerPath + [keyText])
            return UtilityJSONProperty(key: keyText, value: value)
        }

        private mutating func readArray(path: [String]) throws -> [UtilityJSONValue] {
            index += 1
            var array: [UtilityJSONValue] = []
            skipWhitespace()
            if peek() == "]" { index += 1; return array }
            while true {
                try array.append(readValue(path: path + [String(array.count)]))
                skipWhitespace()
                if peek() == "]" { index += 1; return array }
                guard peek() == "," else { try fail() }
                index += 1
                skipWhitespace()
                if peek() == "]" {
                    guard !strict else { try fail() }
                    record(.trailingComma, path)
                    index += 1
                    return array
                }
            }
        }

        private mutating func readKey(containerPath: [String]) throws -> String {
            guard let value = peek() else { try fail() }
            let key: String
            let kind: UtilityJSONFixKind?
            if Self.isQuote(value) {
                guard !strict || value == "\"" else { try fail() }
                let quoted = try readQuoted()
                key = quoted.value
                kind = quoted.kind
            } else {
                guard !strict else { try fail() }
                let start = index
                while let current = peek(), ![":", "}", ",", "]"].contains(current),
                      !current.properties.isWhitespace { index += 1 }
                key = text(start ..< index)
                guard !key.isEmpty else { try fail() }
                kind = .unquotedKey
            }
            if let kind { record(kind, containerPath + [key]) }
            return key
        }

        private mutating func readQuoted() throws -> (value: String, kind: UtilityJSONFixKind?) {
            let quote = characters[index]
            let kind: UtilityJSONFixKind? = quote == "\"" ? nil : quote == "'" ? .singleQuote : .smartQuote
            let close: Unicode.Scalar = quote == "“" ? "”" : quote == "‘" ? "’" : quote
            index += 1
            var value = String.UnicodeScalarView()
            while let current = peek() {
                if index % 1024 == 0 { try Task.checkCancellation() }
                if current == close { index += 1; return (String(value), kind) }
                guard current.value >= 0x20 else { try fail() }
                if current == "\\" { try readEscaped(into: &value, quote: quote); continue }
                value.append(current)
                index += 1
            }
            try fail()
        }

        /// Consumes an escape positioned at the backslash, appending it to `value`.
        private mutating func readEscaped(into value: inout String.UnicodeScalarView, quote: Unicode.Scalar) throws {
            index += 1
            guard let escaped = peek() else { try fail() }
            index += 1
            switch escaped {
            case "u": try value.append(readUnicodeEscape())
            case "\"", "\\", "/": value.append(escaped)
            case "'":
                guard quote == "'" || quote == "‘" || quote == "’" else { try fail() }
                value.append(escaped)
            case "b": value.append("\u{8}")
            case "f": value.append("\u{C}")
            case "n": value.append("\n")
            case "r": value.append("\r")
            case "t": value.append("\t")
            default: try fail()
            }
        }

        private mutating func readHexUnit() throws -> UInt32 {
            guard index + 4 <= characters.count else { try fail() }
            let digits = text(index ..< (index + 4))
            guard digits.utf8.allSatisfy({ (48 ... 57).contains($0) || (65 ... 70).contains($0) || (97 ... 102).contains($0) }),
                  let unit = UInt32(digits, radix: 16) else { try fail() }
            index += 4
            return unit
        }

        private mutating func readUnicodeEscape() throws -> Unicode.Scalar {
            let first = try readHexUnit()
            if (0xD800 ... 0xDBFF).contains(first) {
                guard peek() == "\\", peek(1) == "u" else { try fail() }
                index += 2
                let second = try readHexUnit()
                guard (0xDC00 ... 0xDFFF).contains(second),
                      let scalar = Unicode.Scalar(0x10000 + (first - 0xD800) * 0x400 + second - 0xDC00) else { try fail() }
                return scalar
            }
            guard let scalar = Unicode.Scalar(first) else { try fail() }
            return scalar
        }

        private mutating func readNumber() throws -> String {
            let start = index
            if peek() == "-" { index += 1 }
            guard Self.isDigit(peek()) else { try fail() }
            if peek() == "0" { index += 1 }
            else { while Self.isDigit(peek()) { index += 1 } }
            if peek() == "." {
                index += 1
                guard Self.isDigit(peek()) else { try fail() }
                while Self.isDigit(peek()) { index += 1 }
            }
            if peek() == "e" || peek() == "E" {
                index += 1
                if peek() == "+" || peek() == "-" { index += 1 }
                guard Self.isDigit(peek()) else { try fail() }
                while Self.isDigit(peek()) { index += 1 }
            }
            let token = text(start ..< index)
            if JSONNumberPrecision.isLimitedToken(token) { numberPrecisionLimited = true }
            return token
        }

        private mutating func readLiteral(path: [String]) throws -> UtilityJSONValue {
            let start = index
            while let value = peek(), Self.isIdentifier(value) || Self.isDigit(value) { index += 1 }
            switch text(start ..< index) {
            case "true": return .boolean(true)
            case "false": return .boolean(false)
            case "null": return .null
            case "True", "TRUE":
                guard !strict else { try fail() }; record(.pythonLiteral, path); return .boolean(true)
            case "False", "FALSE":
                guard !strict else { try fail() }; record(.pythonLiteral, path); return .boolean(false)
            case "None", "NULL":
                guard !strict else { try fail() }; record(.pythonLiteral, path); return .null
            default: try fail()
            }
        }
    }
}
