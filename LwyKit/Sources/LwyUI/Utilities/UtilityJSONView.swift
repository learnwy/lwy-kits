import SwiftUI
import LwyCore
import LwyI18n

struct UtilityJSONView: View {
    @Binding var source: String
    @Binding var deep: Bool
    @Binding var result: UtilityJSON?
    @Binding var error: UtilityJSONError?

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            Text(L.key("utilities.jsonHint")).foregroundStyle(.secondary)
            Text(L.key("utilities.jsonInput")).font(.headline)
            TextEditor(text: $source)
                .font(.system(.body, design: .monospaced))
                .autocorrectionDisabled()
                .frame(minHeight: 160, maxHeight: 260)
                .overlay(RoundedRectangle(cornerRadius: 8).stroke(.secondary.opacity(0.3)))
                .accessibilityLabel(L.string("utilities.jsonInput"))
            Toggle(isOn: $deep) { Text(L.key("utilities.deep")) }
            HStack {
                Button { inspect() } label: { Text(L.key("utilities.inspect")) }
                    .buttonStyle(.borderedProminent)
                    .disabled(source.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                Spacer()
                if !source.isEmpty {
                    UtilityCopyButton(value: source)
                        .accessibilityLabel(L.string("utilities.copy") + " " + L.string("utilities.jsonInput"))
                }
                Button {
                    source = ""
                    result = nil
                    error = nil
                } label: { Text(L.key("utilities.clear")) }
            }
            if let error {
                Label { Text(errorText(error)) } icon: { Image(systemName: "exclamationmark.circle") }
                    .foregroundStyle(.red)
            }
            if let result {
                HStack {
                    Text(L.key("utilities.nodes"))
                    Text(result.nodeCount.formatted())
                    Spacer()
                    Text(L.key("utilities.extraParses"))
                    Text(result.parseCount.formatted())
                }.font(.caption).foregroundStyle(.secondary)
                if result.warnings.contains(.decodeLimit) {
                    Label { Text(L.key("utilities.decodeLimit")) } icon: { Image(systemName: "exclamationmark.triangle") }
                        .foregroundStyle(.orange)
                }
                if result.warnings.contains(.numberPrecision) {
                    Label { Text(L.key("utilities.numberPrecision")) } icon: { Image(systemName: "exclamationmark.triangle") }
                        .foregroundStyle(.orange)
                }
                UtilityJSONNodeView(node: result.root, depth: 0)
            }
            Text(L.key("utilities.jsonLimits")).font(.caption).foregroundStyle(.secondary)
        }
        .onChange(of: source) { result = nil; error = nil }
        .onChange(of: deep) { if result != nil { inspect() } }
    }

    private func inspect() {
        do {
            result = try UtilityJSON.parse(source, deep: deep)
            error = nil
        } catch let failure as UtilityJSONError {
            result = nil
            error = failure
        } catch {
            result = nil
            self.error = .invalidJSON
        }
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
                        LazyVStack(alignment: .leading, spacing: 8) {
                            ForEach(node.children) { child in
                                AnyView(UtilityJSONNodeView(node: child, depth: depth + 1))
                            }
                        }.padding(.leading, 8)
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
        VStack(alignment: .leading, spacing: 4) {
            HStack(alignment: .firstTextBaseline) {
                Text(node.label).fontWeight(.semibold).lineLimit(2)
                if node.parseCount > 0 {
                    Text("+\(node.parseCount) " + L.string("utilities.parseTag"))
                        .font(.caption2.bold())
                        .padding(.horizontal, 6).padding(.vertical, 2)
                        .background(.tint.opacity(0.14), in: Capsule())
                        .foregroundStyle(.tint)
                }
            }
            Text(node.kind == .string ? "\"\(node.value)\"" : node.value)
                .foregroundStyle(node.kind == .string ? .primary : .secondary)
                .textSelection(.enabled)
        }
        .font(.system(.callout, design: .monospaced))
    }
}
