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
    public let source: String
    public let root: UtilityJSONNode
    public let parseCount: Int
    public let nodeCount: Int
    public let warnings: [UtilityJSONWarning]
    public let repaired: Bool
    public let repairs: [UtilityJSONRepair]

    public static func parse(_ source: String, deep: Bool, autoFix: Bool = true) throws -> Self {
        try Task.checkCancellation()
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
        return Self(source: source, root: tagged, parseCount: builder.decodes, nodeCount: builder.nodes,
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

    mutating func parseText(_ source: String) throws -> (value: UtilityJSONValue, repaired: Bool, fixes: [UtilityJSONFix]) {
        try Task.checkCancellation()
        guard source.utf16.count <= 1_000_000 else { throw UtilityJSONError.inputTooLarge }
        do {
            let parsed = try JSONRepairer.parse(source, strict: true)
            numberPrecisionLimited = numberPrecisionLimited || parsed.numberPrecisionLimited
            return (parsed.value, false, [])
        } catch UtilityJSONError.invalidJSON {
            guard autoFix else { throw UtilityJSONError.invalidJSON }
            let parsed = try JSONRepairer.parse(source, strict: false)
            numberPrecisionLimited = numberPrecisionLimited || parsed.numberPrecisionLimited
            return (parsed.value, !parsed.fixes.isEmpty, parsed.fixes)
        }
    }

    mutating func node(_ input: UtilityJSONValue, label: String, depth: Int, path: [String]) throws -> UtilityJSONNode {
        try Task.checkCancellation()
        guard depth <= 64 else { throw UtilityJSONError.depthLimit }
        guard nodes < 10_000 else { throw UtilityJSONError.nodeLimit }
        let id = nodes
        nodes += 1
        var value = input
        var count = 0
        let original: String?
        if case .string(let string) = input { original = string } else { original = nil }
        if deep {
            while case .string(let string) = value {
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
        switch value {
        case .object(let object):
            kind = .object
            text = "{\(object.count)}"
            for property in object {
                children.append(try node(property.value, label: property.key, depth: depth + 1, path: path + [property.key]))
            }
        case .array(let array):
            kind = .array
            text = "[\(array.count)]"
            for (index, child) in array.enumerated() {
                children.append(try node(child, label: String(index), depth: depth + 1, path: path + [String(index)]))
            }
        case .string(let string): kind = .string; text = string
        case .number(let token): kind = .number; text = token
        case .boolean(let boolean): kind = .boolean; text = boolean ? "true" : "false"
        case .null: kind = .null; text = "null"
        }
        return UtilityJSONNode(id: id, label: label, kind: kind, value: text, children: children,
                               originalString: count > 0 ? original : nil, parseCount: count,
                               fixed: nil, fixKinds: [], fixCount: nil)
    }

    // Place fixes on the node at each fix path; children are keyed by object
    // key or array index, both of which match UtilityJSONNode.label.
    static func tag(_ node: UtilityJSONNode, fixes: [UtilityJSONFix]) -> UtilityJSONNode {
        var here: [UtilityJSONFixKind] = []
        var buckets = [Data: [UtilityJSONFix]]()
        for fix in fixes {
            if fix.path.isEmpty {
                here.append(fix.kind)
                continue
            }
            let head = fix.path[0]
            let rest = UtilityJSONFix(kind: fix.kind, path: Array(fix.path.dropFirst()))
            buckets[Data(head.utf8), default: []].append(rest)
        }
        let children = node.children.map { child -> UtilityJSONNode in
            guard let bucket = buckets[Data(child.label.utf8)] else { return child }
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
