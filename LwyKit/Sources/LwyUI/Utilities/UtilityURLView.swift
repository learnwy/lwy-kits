import LwyCore
import LwyDesign
import LwyI18n
import Observation
import SwiftUI

@MainActor @Observable
final class UtilityURLDraft {
    var source = "" { didSet { if !oldValue.utf8.elementsEqual(source.utf8) { job.clear() } } }
    let job = UtilityTask<UtilityURLResult>()
    func clear() { source = ""; job.clear() }
}

enum UtilityURLResult: Sendable {
    case component(String)
    case query([UtilityQueryItem])
}

struct UtilityURLView: View {
    @Environment(\.locale) private var locale
    @Bindable var draft: UtilityURLDraft
    var body: some View {
        VStack(alignment: .leading, spacing: LwyTokens.Space.step4) {
            Text(L.key(.utilitiesUrlHint)).foregroundStyle(.secondary)
            UtilityEditor(source: $draft.source)
            ViewThatFits(in: .horizontal) {
                HStack { actions }
                VStack(alignment: .leading) { actions }
            }
            UtilityCalculationStatus(job: draft.job)
            if let result = draft.job.result {
                switch result {
                case let .component(output): UtilityOutput(label: L.string(.utilitiesOutput, locale: locale), value: output)
                case let .query(items):
                    Text(L.key(.utilitiesQueryParameters)).font(.headline)
                    if items.isEmpty { Text(L.key(.utilitiesQueryEmpty)).foregroundStyle(.secondary) }
                    LazyVStack(alignment: .leading, spacing: 10) {
                        ForEach(items) { item in
                            if item.value == nil {
                                Text(L.key(.utilitiesQueryFlag)).font(.caption).foregroundStyle(.secondary)
                            }
                            UtilityOutput(label: item.name.isEmpty ? L.string(.utilitiesQueryEmptyName, locale: locale) : item.name,
                                          value: item.value ?? "")
                        }
                    }
                }
            }
        }
    }

    @ViewBuilder private var actions: some View {
        Button {
            let source = draft.source
            draft.job.run { try .component(UtilityURL.encodeComponent(source)) }
        } label: { Text(L.key(.utilitiesEncode)) }
            .buttonStyle(.borderedProminent)
        Button {
            let source = draft.source
            draft.job.run { try .component(UtilityURL.decodeComponent(source)) }
        } label: { Text(L.key(.utilitiesDecode)) }
        Button {
            let source = draft.source
            draft.job.run { try .query(UtilityURL.inspectQuery(source)) }
        } label: { Text(L.key(.utilitiesInspectQuery)) }
        Button { draft.clear() } label: { Text(L.key(.utilitiesClear)) }
    }
}
