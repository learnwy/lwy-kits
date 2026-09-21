import CoreFoundation
import Foundation

public enum UtilityJSONError: Error, Equatable, Sendable {
    case invalidJSON, inputTooLarge, depthLimit, nodeLimit
}

public enum UtilityJSONWarning: Equatable, Sendable {
    case decodeLimit, numberPrecision
}

/// Counts describe additional successful string decodes, excluding the source parse.
public struct UtilityJSONNode: Identifiable, Sendable {
    public enum Kind: String, Sendable { case object, array, string, number, boolean, null }
    public let id: Int
    public let label: String
    public let kind: Kind
    public let value: String
    public let children: [UtilityJSONNode]
    public let originalString: String?
    public let parseCount: Int
    public var isContainer: Bool { kind == .object || kind == .array }
}

public struct UtilityJSON: Sendable {
    public let root: UtilityJSONNode
    public let parseCount: Int
    public let nodeCount: Int
    public let warnings: [UtilityJSONWarning]

    public static func parse(_ source: String, deep: Bool) throws -> Self {
        var builder = JSONTreeBuilder(deep: deep)
        let value = try builder.decode(source, depth: 0)
        let root = try builder.node(value, label: "$", depth: 0)
        var warnings: [UtilityJSONWarning] = []
        if builder.decodeLimitReached { warnings.append(.decodeLimit) }
        if builder.numberPrecisionLimited { warnings.append(.numberPrecision) }
        return Self(root: root, parseCount: builder.decodes, nodeCount: builder.nodes, warnings: warnings)
    }
}

private struct JSONTreeBuilder {
    let deep: Bool
    var nodes = 0
    var decodes = 0
    var decodeLimitReached = false
    var numberPrecisionLimited = false

    mutating func decode(_ source: String, depth: Int) throws -> Any {
        guard source.utf16.count <= 1_000_000 else { throw UtilityJSONError.inputTooLarge }
        // Check structural depth before handing bytes to the system parser.
        var nesting = depth
        var quoted = false
        var escaped = false
        for character in source {
            if quoted {
                if escaped { escaped = false }
                else if character == "\\" { escaped = true }
                else if character == "\"" { quoted = false }
            } else if character == "\"" { quoted = true }
            else if character == "{" || character == "[" {
                nesting += 1
                guard nesting <= 64 else { throw UtilityJSONError.depthLimit }
            } else if character == "}" || character == "]" { nesting -= 1 }
        }
        guard let result = try? JSONSerialization.jsonObject(with: Data(source.utf8), options: [.fragmentsAllowed])
        else { throw UtilityJSONError.invalidJSON }
        if !numberPrecisionLimited { numberPrecisionLimited = JSONNumberPrecision.isLimited(source) }
        return result
    }

    mutating func node(_ input: Any, label: String, depth: Int) throws -> UtilityJSONNode {
        guard depth <= 64 else { throw UtilityJSONError.depthLimit }
        guard nodes < 10_000 else { throw UtilityJSONError.nodeLimit }
        let id = nodes
        nodes += 1
        var value = input
        var count = 0
        let original = input as? String
        if deep {
            while let string = value as? String {
                guard count < 32, decodes < 10_000 else {
                    decodeLimitReached = true
                    break
                }
                do {
                    value = try decode(string, depth: depth)
                    count += 1
                    decodes += 1
                } catch UtilityJSONError.invalidJSON { break }
            }
        }
        let kind: UtilityJSONNode.Kind
        let text: String
        var children: [UtilityJSONNode] = []
        if let object = value as? [String: Any] {
            kind = .object
            text = "{\(object.count)}"
            for key in object.keys.sorted() {
                if let child = object[key] { children.append(try node(child, label: key, depth: depth + 1)) }
            }
        } else if let array = value as? [Any] {
            kind = .array
            text = "[\(array.count)]"
            for (index, child) in array.enumerated() {
                children.append(try node(child, label: String(index), depth: depth + 1))
            }
        } else if let string = value as? String {
            kind = .string
            text = string
        } else if let number = value as? NSNumber {
            kind = CFGetTypeID(number) == CFBooleanGetTypeID() ? .boolean : .number
            text = kind == .boolean ? (number.boolValue ? "true" : "false") : number.stringValue
        } else {
            kind = .null
            text = "null"
        }
        return UtilityJSONNode(id: id, label: label, kind: kind, value: text, children: children,
                               originalString: count > 0 ? original : nil, parseCount: count)
    }
}
