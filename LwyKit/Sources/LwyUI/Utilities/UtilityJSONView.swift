import LwyCore
import LwyDesign
import LwyI18n
import SwiftUI

private func kindLabel(_ kind: UtilityJSONFixKind, locale: Locale) -> String {
    switch kind {
    case .unquotedKey: L.string(.utilitiesFixUnquotedKey, locale: locale)
    case .singleQuote: L.string(.utilitiesFixSingleQuote, locale: locale)
    case .smartQuote: L.string(.utilitiesFixSmartQuote, locale: locale)
    case .trailingComma: L.string(.utilitiesFixTrailingComma, locale: locale)
    case .missingComma: L.string(.utilitiesFixMissingComma, locale: locale)
    case .misplacedQuote: L.string(.utilitiesFixMisplacedQuote, locale: locale)
    case .pythonLiteral: L.string(.utilitiesFixPythonLiteral, locale: locale)
    }
}

struct UtilityJSONView: View {
    @Environment(\.locale) private var locale
    @Bindable var draft: UtilityJSONDraft

    var body: some View {
        VStack(alignment: .leading, spacing: LwyTokens.Space.step4) {
            Text(L.key(.utilitiesJsonHint)).foregroundStyle(.secondary)
            Text(L.key(.utilitiesJsonInput)).font(.headline)
            TextEditor(text: $draft.source)
                .font(.system(.body, design: .monospaced))
                .autocorrectionDisabled()
                .frame(minHeight: 160, maxHeight: 260)
                .overlay(RoundedRectangle(cornerRadius: LwyTokens.Radius.md).stroke(.secondary.opacity(0.3)))
                .accessibilityLabel(L.string(.utilitiesJsonInput, locale: locale))
            HStack(spacing: LwyTokens.Space.step5) {
                Toggle(isOn: $draft.deep) { Text(L.key(.utilitiesDeep)) }
                Toggle(isOn: $draft.autoFix) { Text(L.key(.utilitiesAutoFix)) }
            }
            HStack {
                Button { draft.inspect() } label: { Text(L.key(.utilitiesInspect)) }
                    .buttonStyle(.borderedProminent)
                    .disabled(draft.source.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                Spacer()
                if !draft.source.isEmpty {
                    UtilityCopyButton(value: draft.source)
                        .accessibilityLabel(L.string(.utilitiesCopy, locale: locale) + " " + L.string(.utilitiesJsonInput, locale: locale))
                }
                Button { draft.clear() } label: { Text(L.key(.utilitiesClear)) }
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
                    Text("+\(result.parseCount) " + L.string(.utilitiesParseTag, locale: locale))
                    if result.repaired {
                        Text("+\(fixTotal(result)) " + L.string(.utilitiesAutoFixedTag, locale: locale))
                            .foregroundStyle(.token(.warn))
                            .help(result.repairs
                                .map { "\(kindLabel($0.kind, locale: locale)) ×\($0.count)" }
                                .joined(separator: " · "))
                    }
                }.font(.caption).foregroundStyle(.secondary)
                if result.warnings.contains(.decodeLimit) {
                    Label { Text(L.key(.utilitiesDecodeLimit)) } icon: { AppIcon.warning.image }
                        .foregroundStyle(.token(.warn))
                }
                if result.warnings.contains(.numberPrecision) {
                    Label { Text(L.key(.utilitiesNumberPrecision)) } icon: { AppIcon.warning.image }
                        .foregroundStyle(.token(.warn))
                }
                UtilityJSONNodeView(node: result.root, depth: 0)
            }
            Text(L.key(.utilitiesJsonLimits)).font(.caption).foregroundStyle(.secondary)
        }
    }

    private func fixTotal(_ result: UtilityJSON) -> Int {
        result.repairs.reduce(0) { $0 + $1.count }
    }

    private func errorText(_ error: UtilityJSONError) -> LocalizedStringResource {
        switch error {
        case .invalidJSON: L.key(.utilitiesJsonInvalid)
        case .inputTooLarge: L.key(.utilitiesJsonTooLarge)
        case .depthLimit: L.key(.utilitiesJsonTooDeep)
        case .nodeLimit: L.key(.utilitiesJsonTooManyNodes)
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
                    Text(L.key(.utilitiesOriginalString)).font(.caption).foregroundStyle(.secondary)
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
                    Text("+\(node.parseCount) " + L.string(.utilitiesParseTag, locale: locale))
                        .font(.caption2.bold())
                        .padding(.horizontal, 6).padding(.vertical, 2)
                        .background(.tint.opacity(0.14), in: Capsule())
                        .foregroundStyle(.tint)
                }
                if node.fixed == true {
                    Text("+\(node.fixCount ?? 0) " + L.string(.utilitiesFixedTag, locale: locale))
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
