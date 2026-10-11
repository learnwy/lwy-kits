import LwyCore
import LwyDesign
import LwyI18n
import SwiftUI

struct UtilityHashView: View {
    @Bindable var draft: UtilityStringDraft
    @Binding var algorithm: UtilityHashAlgorithm
    var body: some View {
        VStack(alignment: .leading, spacing: LwyTokens.Space.step4) {
            Text(L.key("utilities.hashHint")).foregroundStyle(.secondary)
            UtilityEditor(source: $draft.source)
            Picker(selection: $algorithm) {
                ForEach(UtilityHashAlgorithm.allCases, id: \.self) { Text($0.label).tag($0) }
            } label: { Text(L.key("utilities.algorithm")) }
                .pickerStyle(.segmented)
            HStack {
                Button {
                    let source = draft.source, algorithm = algorithm
                    draft.job.run { try UtilityHash.digest(source, algorithm: algorithm) }
                } label: { Text(L.key("utilities.hashCalculate")) }
                    .buttonStyle(.borderedProminent)
                Button { draft.clear() } label: { Text(L.key("utilities.clear")) }
            }
            UtilityCalculationStatus(job: draft.job)
            if let output = draft.job.result { UtilityOutput(label: algorithm.label, value: output) }
        }
        .onChange(of: algorithm) { draft.job.clear() }
    }
}
