import LwyCore
import LwyDesign
import LwyI18n
import SwiftUI

struct UtilityBase64View: View {
    @Environment(\.locale) private var locale
    @Bindable var draft: UtilityStringDraft
    var body: some View {
        VStack(alignment: .leading, spacing: LwyTokens.Space.step4) {
            Text(L.key("utilities.base64Hint")).foregroundStyle(.secondary)
            UtilityEditor(source: $draft.source, inputHint: L.key("utilities.base64Limit"))
            ViewThatFits(in: .horizontal) {
                HStack { actions }
                VStack(alignment: .leading) { actions }
            }
            UtilityCalculationStatus(job: draft.job)
            if let output = draft.job.result { UtilityOutput(label: L.string("utilities.output", locale: locale), value: output) }
        }
    }

    @ViewBuilder private var actions: some View {
        Button { let source = draft.source; draft.job.run { try UtilityBase64.encode(source) } }
            label: { Text(L.key("utilities.encode")) }
            .buttonStyle(.borderedProminent)
        Button { let source = draft.source; draft.job.run { try UtilityBase64.decode(source) } }
            label: { Text(L.key("utilities.decode")) }
        Button { draft.clear() } label: { Text(L.key("utilities.clear")) }
    }
}
