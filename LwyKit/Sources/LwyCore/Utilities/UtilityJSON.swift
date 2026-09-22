import CoreFoundation
import Foundation

public enum UtilityJSONError: Error, Equatable, Sendable {
    case invalidJSON, inputTooLarge, depthLimit, nodeLimit
}

public enum UtilityJSONWarning: Equatable, Sendable {
    case decodeLimit, numberPrecision
}

public struct UtilityJSONRepair: Sendable {
    public let kind: UtilityJSONFixKind
    public let count: Int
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
    public let fixed: Bool?
    public let fixKinds: [UtilityJSONFixKind]
    public let fixCount: Int?
    public var isContainer: Bool { kind == .object || kind == .array }
}

public struct UtilityJSON: Sendable {
    public let root: UtilityJSONNode
    public let parseCount: Int
    public let nodeCount: Int
    public let warnings: [UtilityJSONWarning]
    public let repaired: Bool
    public let repairs: [UtilityJSONRepair]

    public static func parse(_ source: String, deep: Bool, autoFix: Bool = true) throws -> Self {
        var builder = JSONTreeBuilder(deep: deep, autoFix: autoFix)
        let parsed = try builder.parseText(source)
        builder.allFixes.append(contentsOf: parsed.fixes)
        let root = try builder.node(parsed.value, label: "$", depth: 0, path: [])
        let tagged = JSONTreeBuilder.tag(root, fixes: builder.allFixes)
        var warnings: [UtilityJSONWarning] = []
        if builder.decodeLimitReached { warnings.append(.decodeLimit) }
        if builder.numberPrecisionLimited { warnings.append(.numberPrecision) }
        let counts = Dictionary(grouping: builder.allFixes, by: { $0.kind })
            .map { UtilityJSONRepair(kind: $0.key, count: $0.value.count) }
            .sorted { $0.kind.rawValue < $1.kind.rawValue }
        return Self(root: tagged, parseCount: builder.decodes, nodeCount: builder.nodes,
                   warnings: warnings, repaired: parsed.repaired, repairs: counts)
    }
}

private struct JSONTreeBuilder {
    let deep: Bool
    let autoFix: Bool
    var nodes = 0
    var decodes = 0
    var decodeLimitReached = false
    var numberPrecisionLimited = false
    var allFixes: [UtilityJSONFix] = []

    /// Strict grammar first (Foundation accepts some of the mistakes we repair,
    /// such as trailing commas, so it cannot be the strictness gate); repair
    /// runs only when enabled and only beyond the strict grammar.
    mutating func parseText(_ source: String) throws -> (value: Any, repaired: Bool, fixes: [UtilityJSONFix]) {
        guard source.utf16.count <= 1_000_000 else { throw UtilityJSONError.inputTooLarge }
        try checkNesting(source)
        if let strict = JSONRepairer.strict(source) {
            if !numberPrecisionLimited { numberPrecisionLimited = JSONNumberPrecision.isLimited(source) }
            return (strict.value, false, [])
        }
        guard autoFix, let mended = JSONRepairer.repair(source) else { throw UtilityJSONError.invalidJSON }
        notePrecision(of: mended.value)
        return (mended.value, true, mended.fixes)
    }

    // Check structural depth before parsing. Only straight quotes delimit strings.
    private func checkNesting(_ source: String) throws {
        var nesting = 0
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
    }

    mutating func notePrecision(of value: Any) {
        guard let data = try? JSONSerialization.data(withJSONObject: value, options: [.fragmentsAllowed]),
              let canonical = String(data: data, encoding: .utf8) else { return }
        if JSONNumberPrecision.isLimited(canonical) { numberPrecisionLimited = true }
    }

    mutating func node(_ input: Any, label: String, depth: Int, path: [String]) throws -> UtilityJSONNode {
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
                    let parsed = try parseText(string)
                    value = parsed.value
                    if parsed.repaired {
                        allFixes.append(contentsOf: parsed.fixes.map {
                            UtilityJSONFix(kind: $0.kind, path: path + $0.path)
                        })
                    }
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
                if let child = object[key] {
                    children.append(try node(child, label: key, depth: depth + 1, path: path + [key]))
                }
            }
        } else if let array = value as? [Any] {
            kind = .array
            text = "[\(array.count)]"
            for (index, child) in array.enumerated() {
                children.append(try node(child, label: String(index), depth: depth + 1, path: path + [String(index)]))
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
                               originalString: count > 0 ? original : nil, parseCount: count,
                               fixed: nil, fixKinds: [], fixCount: nil)
    }

    // Place fixes on the node at each fix path; children are keyed by object
    // key or array index, both of which match UtilityJSONNode.label.
    static func tag(_ node: UtilityJSONNode, fixes: [UtilityJSONFix]) -> UtilityJSONNode {
        var here: [UtilityJSONFixKind] = []
        var buckets = [String: [UtilityJSONFix]]()
        for fix in fixes {
            if fix.path.isEmpty {
                here.append(fix.kind)
                continue
            }
            let head = fix.path[0]
            let rest = UtilityJSONFix(kind: fix.kind, path: Array(fix.path.dropFirst()))
            buckets[head, default: []].append(rest)
        }
        let children = node.children.map { child -> UtilityJSONNode in
            guard let bucket = buckets[child.label] else { return child }
            return tag(child, fixes: bucket)
        }
        if here.isEmpty {
            return UtilityJSONNode(id: node.id, label: node.label, kind: node.kind, value: node.value,
                                   children: children, originalString: node.originalString,
                                   parseCount: node.parseCount, fixed: node.fixed,
                                   fixKinds: node.fixKinds, fixCount: node.fixCount)
        }
        let kinds = here.reduce(into: [UtilityJSONFixKind]()) { if !$0.contains($1) { $0.append($1) } }
        return UtilityJSONNode(id: node.id, label: node.label, kind: node.kind, value: node.value,
                               children: children, originalString: node.originalString,
                               parseCount: node.parseCount, fixed: true, fixKinds: kinds,
                               fixCount: here.count)
    }
}
