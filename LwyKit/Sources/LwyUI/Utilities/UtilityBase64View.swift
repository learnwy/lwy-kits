import LwyCore
import LwyDesign
import LwyI18n
import SwiftUI

struct UtilityBase64View: View {
    @Environment(\.locale) private var locale
    @Bindable var draft: UtilityStringDraft
    var body: some View {
        VStack(alignment: .leading, spacing: LwyTokens.Space.step4) {
            Text(L.key(.utilitiesBase64Hint)).foregroundStyle(.secondary)
            UtilityEditor(source: $draft.source, inputHint: L.key(.utilitiesBase64Limit))
            ViewThatFits(in: .horizontal) {
                HStack { actions }
                VStack(alignment: .leading) { actions }
            }
            UtilityCalculationStatus(job: draft.job)
            if let output = draft.job.result { UtilityOutput(label: L.string(.utilitiesOutput, locale: locale), value: output) }
        }
    }

    @ViewBuilder private var actions: some View {
        Button { let source = draft.source; draft.job.run { try UtilityBase64.encode(source) } }
            label: { Text(L.key(.utilitiesEncode)) }
            .buttonStyle(.borderedProminent)
        Button { let source = draft.source; draft.job.run { try UtilityBase64.decode(source) } }
            label: { Text(L.key(.utilitiesDecode)) }
        Button { draft.clear() } label: { Text(L.key(.utilitiesClear)) }
    }
}
