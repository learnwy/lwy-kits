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
            Text(L.key("utilities.dateHint")).foregroundStyle(.secondary)
            Picker(selection: $mode) {
                Text("ISO 8601").tag(UtilityDateInput.iso)
                Text(L.key("utilities.seconds")).tag(UtilityDateInput.seconds)
                Text(L.key("utilities.milliseconds")).tag(UtilityDateInput.milliseconds)
            } label: { Text(L.key("utilities.dateFormat")) }
                .pickerStyle(.menu)
            TextField(placeholder, text: $source)
                .textFieldStyle(.roundedBorder)
                .font(.system(.body, design: .monospaced))
                .autocorrectionDisabled()
                .accessibilityLabel(L.string("utilities.dateInput", locale: locale))
            Button {
                if let value = UtilityDate.now(Date()) {
                    mode = .iso
                    source = value.utc
                }
            } label: { Label { Text(L.key("utilities.now")) } icon: { AppIcon.date.image } }
            if let date = UtilityDate.parse(source, as: mode) {
                UtilityOutput(label: "UTC · ISO 8601", value: date.utc)
                UtilityOutput(label: L.string("utilities.local", locale: locale) + " · " + TimeZone.current.identifier,
                              value: date.local(timeZone: .current, locale: locale))
                UtilityOutput(label: L.string("utilities.epochSeconds", locale: locale), value: date.seconds)
                UtilityOutput(label: L.string("utilities.epochMilliseconds", locale: locale), value: String(date.milliseconds))
            } else if !source.isEmpty {
                Label { Text(L.key("utilities.dateInvalid")) } icon: { AppIcon.warning.image }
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
