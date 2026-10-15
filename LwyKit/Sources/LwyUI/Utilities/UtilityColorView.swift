import LwyCore
import LwyDesign
import LwyI18n
import SwiftUI

struct UtilityColorView: View {
    @Environment(\.locale) private var locale
    @Binding var source: String

    var body: some View {
        VStack(alignment: .leading, spacing: LwyTokens.Space.step4) {
            Text(L.key(.utilitiesColorHint)).foregroundStyle(.secondary)
            TextField(L.string(.utilitiesColorInput, locale: locale), text: $source)
                .textFieldStyle(.roundedBorder)
                .font(.system(.body, design: .monospaced))
                .autocorrectionDisabled()
            if let color = UtilityColor.parse(source) {
                VStack(alignment: .leading, spacing: 6) {
                    ZStack {
                        HStack(spacing: 0) { Color.white; Color.gray.opacity(0.4) }
                        Color(.sRGB, red: color.red, green: color.green, blue: color.blue, opacity: color.alpha)
                    }
                    .frame(height: 120)
                    .clipShape(RoundedRectangle(cornerRadius: 12))
                    .accessibilityLabel(L.string(.utilitiesPreview, locale: locale))
                    HStack {
                        Text(L.key(.utilitiesRecognized))
                        Text(color.format.rawValue).fontWeight(.semibold)
                    }.font(.caption).foregroundStyle(.secondary)
                }
                UtilityOutput(label: "HEX", value: color.hex)
                UtilityOutput(label: "RGBA", value: color.rgbaDisplay,
                              tag: color.rgbaRounded ? L.string(.utilitiesTwoDecimal, locale: locale) : nil,
                              exactValue: color.rgba)
                UtilityOutput(label: "HSLA", value: color.hslaDisplay,
                              tag: color.hslaRounded ? L.string(.utilitiesTwoDecimal, locale: locale) : nil,
                              exactValue: color.hsla)
                Text(L.key(.utilitiesHexHint)).font(.caption).foregroundStyle(.secondary)
            } else if !source.isEmpty {
                Label { Text(L.key(.utilitiesColorInvalid)) } icon: { AppIcon.warning.image }
                    .foregroundStyle(.token(.crit))
            }
        }
    }
}
