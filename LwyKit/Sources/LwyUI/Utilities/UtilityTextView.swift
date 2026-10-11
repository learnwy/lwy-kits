import LwyCore
import LwyDesign
import LwyI18n
import SwiftUI

struct UtilityTextView: View {
    @Environment(\.locale) private var locale
    @Bindable var draft: UtilityStringDraft
    @State private var statistics = UtilityTask<UtilityTextStatistics>()
    var body: some View {
        VStack(alignment: .leading, spacing: LwyTokens.Space.step4) {
            Text(L.key("utilities.textHint")).foregroundStyle(.secondary)
            UtilityEditor(source: $draft.source)
            if let statistics = statistics.result {
                LazyVGrid(columns: [GridItem(.adaptive(minimum: 120), alignment: .leading)], spacing: LwyTokens.Space.step3) {
                    statistic("utilities.textCharacters", value: statistics.characters)
                    statistic("utilities.textScalars", value: statistics.scalars)
                    statistic("utilities.textBytes", value: statistics.bytes)
                    statistic("utilities.textWords", value: statistics.words)
                    statistic("utilities.textLines", value: statistics.lines)
                }
            }
            UtilityCalculationStatus(job: statistics)
            ViewThatFits(in: .horizontal) {
                HStack { actions }
                VStack(alignment: .leading) { actions }
            }
            UtilityCalculationStatus(job: draft.job)
            if let output = draft.job.result { UtilityOutput(label: L.string("utilities.output", locale: locale), value: output) }
        }
        .task(id: draft.revision) {
            let source = draft.source
            statistics.run { try UtilityText.statistics(source) }
        }
        .onDisappear { statistics.clear() }
    }

    private func statistic(_ key: String.LocalizationValue, value: Int) -> some View {
        VStack(alignment: .leading, spacing: LwyTokens.Space.step1) {
            Text(value.formatted()).font(.title2.monospacedDigit().bold())
            Text(L.key(key)).font(.caption).foregroundStyle(.secondary)
        }
    }

    @ViewBuilder private var actions: some View {
        ForEach(UtilityTextOperation.allCases, id: \.self) { operation in
            Button {
                let source = draft.source
                draft.job.run { try UtilityText.transform(source, operation: operation) }
            } label: { Text(operationLabel(operation)) }
        }
        Button { draft.clear() } label: { Text(L.key("utilities.clear")) }
    }

    private func operationLabel(_ operation: UtilityTextOperation) -> LocalizedStringResource {
        switch operation {
        case .uppercase: L.key("utilities.textUppercase")
        case .lowercase: L.key("utilities.textLowercase")
        case .deduplicateLines: L.key("utilities.textDedupe")
        }
    }
}
