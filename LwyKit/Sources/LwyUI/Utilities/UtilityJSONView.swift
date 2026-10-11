import LwyCore
import LwyDesign
import LwyI18n
import SwiftUI

private func kindLabel(_ kind: UtilityJSONFixKind, locale: Locale) -> String {
    switch kind {
    case .unquotedKey: L.string("utilities.fix.unquoted-key", locale: locale)
    case .singleQuote: L.string("utilities.fix.single-quote", locale: locale)
    case .smartQuote: L.string("utilities.fix.smart-quote", locale: locale)
    case .trailingComma: L.string("utilities.fix.trailing-comma", locale: locale)
    case .missingComma: L.string("utilities.fix.missing-comma", locale: locale)
    case .misplacedQuote: L.string("utilities.fix.misplaced-quote", locale: locale)
    case .pythonLiteral: L.string("utilities.fix.python-literal", locale: locale)
    }
}

struct UtilityJSONView: View {
    @Environment(\.locale) private var locale
    @Bindable var draft: UtilityJSONDraft

    var body: some View {
        VStack(alignment: .leading, spacing: LwyTokens.Space.step4) {
            Text(L.key("utilities.jsonHint")).foregroundStyle(.secondary)
            Text(L.key("utilities.jsonInput")).font(.headline)
            TextEditor(text: $draft.source)
                .font(.system(.body, design: .monospaced))
                .autocorrectionDisabled()
                .frame(minHeight: 160, maxHeight: 260)
                .overlay(RoundedRectangle(cornerRadius: LwyTokens.Radius.md).stroke(.secondary.opacity(0.3)))
                .accessibilityLabel(L.string("utilities.jsonInput", locale: locale))
            HStack(spacing: LwyTokens.Space.step5) {
                Toggle(isOn: $draft.deep) { Text(L.key("utilities.deep")) }
                Toggle(isOn: $draft.autoFix) { Text(L.key("utilities.autoFix")) }
            }
            HStack {
                Button { draft.inspect() } label: { Text(L.key("utilities.inspect")) }
                    .buttonStyle(.borderedProminent)
                    .disabled(draft.source.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                Spacer()
                if !draft.source.isEmpty {
                    UtilityCopyButton(value: draft.source)
                        .accessibilityLabel(L.string("utilities.copy", locale: locale) + " " + L.string("utilities.jsonInput", locale: locale))
                }
                Button { draft.clear() } label: { Text(L.key("utilities.clear")) }
            }
            if let error = draft.job.error as? UtilityJSONError {
                Label { Text(errorText(error)) } icon: { AppIcon.warning.image }
                    .foregroundStyle(.token(.crit))
            }
            if draft.job.isWorking { ProgressView() }
            if let result = draft.job.result {
                HStack(spacing: LwyTokens.Space.step3) {
                    Label { Text(result.nodeCount.formatted()) } icon: { AppIcon.json.image }
                    Spacer()
                    Text("+\(result.parseCount) " + L.string("utilities.parseTag", locale: locale))
                    if result.repaired {
                        Text("+\(fixTotal(result)) " + L.string("utilities.autoFixedTag", locale: locale))
                            .foregroundStyle(.token(.warn))
                            .help(result.repairs
                                .map { "\(kindLabel($0.kind, locale: locale)) ×\($0.count)" }
                                .joined(separator: " · "))
                    }
                }.font(.caption).foregroundStyle(.secondary)
                if result.warnings.contains(.decodeLimit) {
                    Label { Text(L.key("utilities.decodeLimit")) } icon: { AppIcon.warning.image }
                        .foregroundStyle(.token(.warn))
                }
                if result.warnings.contains(.numberPrecision) {
                    Label { Text(L.key("utilities.numberPrecision")) } icon: { AppIcon.warning.image }
                        .foregroundStyle(.token(.warn))
                }
                UtilityJSONNodeView(node: result.root, depth: 0)
            }
            Text(L.key("utilities.jsonLimits")).font(.caption).foregroundStyle(.secondary)
        }
    }

    private func fixTotal(_ result: UtilityJSON) -> Int {
        result.repairs.reduce(0) { $0 + $1.count }
    }

    private func errorText(_ error: UtilityJSONError) -> LocalizedStringResource {
        switch error {
        case .invalidJSON: L.key("utilities.jsonInvalid")
        case .inputTooLarge: L.key("utilities.jsonTooLarge")
        case .depthLimit: L.key("utilities.jsonTooDeep")
        case .nodeLimit: L.key("utilities.jsonTooManyNodes")
        }
    }
}

private struct UtilityJSONNodeView: View {
    @Environment(\.locale) private var locale
    let node: UtilityJSONNode
    let depth: Int
    @State private var expanded: Bool

    init(node: UtilityJSONNode, depth: Int) {
        self.node = node
        self.depth = depth
        _expanded = State(initialValue: depth < 2)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            if node.isContainer {
                DisclosureGroup(isExpanded: $expanded) {
                    if expanded {
                        LazyVStack(alignment: .leading, spacing: LwyTokens.Space.step2) {
                            ForEach(node.children) { child in
                                AnyView(UtilityJSONNodeView(node: child, depth: depth + 1))
                            }
                        }.padding(.leading, LwyTokens.Space.step2)
                    }
                } label: { nodeLabel }
            } else { nodeLabel }
            if let original = node.originalString {
                DisclosureGroup {
                    Text(original).font(.system(.caption, design: .monospaced)).textSelection(.enabled)
                } label: {
                    Text(L.key("utilities.originalString")).font(.caption).foregroundStyle(.secondary)
                }
            }
        }
        .padding(.vertical, 3)
    }

    private var nodeLabel: some View {
        VStack(alignment: .leading, spacing: LwyTokens.Space.step1) {
            HStack(alignment: .firstTextBaseline) {
                Text(node.label).fontWeight(.semibold).lineLimit(2)
                if node.parseCount > 0 {
                    Text("+\(node.parseCount) " + L.string("utilities.parseTag", locale: locale))
                        .font(.caption2.bold())
                        .padding(.horizontal, 6).padding(.vertical, 2)
                        .background(.tint.opacity(0.14), in: Capsule())
                        .foregroundStyle(.tint)
                }
                if node.fixed == true {
                    Text("+\(node.fixCount ?? 0) " + L.string("utilities.fixedTag", locale: locale))
                        .font(.caption2.bold())
                        .padding(.horizontal, 6).padding(.vertical, 2)
                        .background(.token(.warnSoft), in: Capsule())
                        .foregroundStyle(.token(.warn))
                        .help(node.fixKinds.map { kindLabel($0, locale: locale) }.joined(separator: " · "))
                }
            }
            Text(node.kind == .string ? "\"\(node.value)\"" : node.value)
                .foregroundStyle(node.kind == .string ? .primary : .secondary)
                .textSelection(.enabled)
        }
        .font(.system(.callout, design: .monospaced))
    }
}
