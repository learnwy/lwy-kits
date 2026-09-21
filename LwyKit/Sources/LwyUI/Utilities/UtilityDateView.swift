import SwiftUI
import LwyCore
import LwyI18n

struct UtilityDateView: View {
    @Binding var source: String
    @Binding var mode: UtilityDateInput
    @Environment(\.locale) private var locale

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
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
                .accessibilityLabel(L.string("utilities.dateInput"))
            Button {
                if let value = UtilityDate.now(Date()) {
                    mode = .iso
                    source = value.utc
                }
            } label: { Label { Text(L.key("utilities.now")) } icon: { Image(systemName: "clock") } }
            if let date = UtilityDate.parse(source, as: mode) {
                UtilityOutput(label: "UTC · ISO 8601", value: date.utc)
                UtilityOutput(label: L.string("utilities.local") + " · " + TimeZone.current.identifier,
                              value: date.local(timeZone: .current, locale: locale))
                UtilityOutput(label: L.string("utilities.epochSeconds"), value: date.seconds)
                UtilityOutput(label: L.string("utilities.epochMilliseconds"), value: String(date.milliseconds))
            } else if !source.isEmpty {
                Label { Text(L.key("utilities.dateInvalid")) } icon: { Image(systemName: "exclamationmark.circle") }
                    .foregroundStyle(.red)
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
