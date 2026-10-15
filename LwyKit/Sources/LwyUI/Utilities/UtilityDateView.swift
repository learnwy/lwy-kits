import LwyCore
import LwyDesign
import LwyI18n
import SwiftUI

struct UtilityDateView: View {
    @Environment(\.locale) private var locale
    @Binding var source: String
    @Binding var mode: UtilityDateInput

    var body: some View {
        VStack(alignment: .leading, spacing: LwyTokens.Space.step4) {
            Text(L.key(.utilitiesDateHint)).foregroundStyle(.secondary)
            Picker(selection: $mode) {
                Text("ISO 8601").tag(UtilityDateInput.iso)
                Text(L.key(.utilitiesSeconds)).tag(UtilityDateInput.seconds)
                Text(L.key(.utilitiesMilliseconds)).tag(UtilityDateInput.milliseconds)
            } label: { Text(L.key(.utilitiesDateFormat)) }
                .pickerStyle(.menu)
            TextField(placeholder, text: $source)
                .textFieldStyle(.roundedBorder)
                .font(.system(.body, design: .monospaced))
                .autocorrectionDisabled()
                .accessibilityLabel(L.string(.utilitiesDateInput, locale: locale))
            Button {
                if let value = UtilityDate.now(Date()) {
                    mode = .iso
                    source = value.utc
                }
            } label: { Label { Text(L.key(.utilitiesNow)) } icon: { AppIcon.date.image } }
            if let date = UtilityDate.parse(source, as: mode) {
                UtilityOutput(label: "UTC · ISO 8601", value: date.utc)
                UtilityOutput(label: L.string(.utilitiesLocal, locale: locale) + " · " + TimeZone.current.identifier,
                              value: date.local(timeZone: .current, locale: locale))
                UtilityOutput(label: L.string(.utilitiesEpochSeconds, locale: locale), value: date.seconds)
                UtilityOutput(label: L.string(.utilitiesEpochMilliseconds, locale: locale), value: String(date.milliseconds))
            } else if !source.isEmpty {
                Label { Text(L.key(.utilitiesDateInvalid)) } icon: { AppIcon.warning.image }
                    .foregroundStyle(.token(.crit))
            }
        }
    }

    private var placeholder: String {
        switch mode {
        case .iso: "2026-09-22T12:34:56.789Z"
        case .seconds: "1712345678.123"
        case .milliseconds: "1712345678123"
        }
    }
}
