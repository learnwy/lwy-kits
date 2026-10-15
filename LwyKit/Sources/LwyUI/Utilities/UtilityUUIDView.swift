import LwyCore
import LwyDesign
import LwyI18n
import SwiftUI

struct UtilityUUIDView: View {
    @Environment(\.locale) private var locale
    @Bindable var draft: UtilityStringDraft
    @Binding var count: Int
    var body: some View {
        VStack(alignment: .leading, spacing: LwyTokens.Space.step4) {
            Text(L.key(.utilitiesUuidHint)).foregroundStyle(.secondary)
            Stepper(value: $count, in: 1 ... UtilityUUID.maximumCount) {
                HStack { Text(L.key(.utilitiesUuidCount)); Text(count.formatted()).monospacedDigit() }
            }
            HStack {
                Button {
                    let count = count
                    draft.job.run { try UtilityUUID.generate(count: count, using: { UUID() }).joined(separator: "\n") }
                } label: { Text(L.key(.utilitiesUuidGenerate)) }
                    .buttonStyle(.borderedProminent)
                Button { draft.clear() } label: { Text(L.key(.utilitiesClear)) }
            }
            UtilityCalculationStatus(job: draft.job)
            if let output = draft.job.result { UtilityOutput(label: "UUID v4", value: output) }
            Divider()
            Text(L.key(.utilitiesUuidValidate)).font(.headline)
            TextField(L.string(.utilitiesUuidInput, locale: locale), text: $draft.source)
                .textFieldStyle(.roundedBorder)
                .font(.system(.body, design: .monospaced))
                .autocorrectionDisabled()
            if !draft.source.isEmpty {
                if let info = UtilityUUID.inspect(draft.source) {
                    UtilityOutput(label: L.string(.utilitiesUuidCanonical, locale: locale), value: info.canonical)
                    HStack {
                        Text(L.key(.utilitiesUuidVersion)); Text(String(info.version))
                        Spacer()
                        Text(L.key(info.isRFCVariant ? .utilitiesUuidRFC : .utilitiesUuidNonRFC))
                    }.font(.callout)
                    if info.isVersion4 {
                        Label { Text(L.key(.utilitiesUuidValidV4)) } icon: { AppIcon.check.image }
                            .foregroundStyle(.token(.ok))
                    }
                } else {
                    Label { Text(L.key(.utilitiesUuidInvalid)) } icon: { AppIcon.warning.image }
                        .foregroundStyle(.token(.crit))
                }
            }
        }
        .onChange(of: count) { draft.job.clear() }
    }
}
