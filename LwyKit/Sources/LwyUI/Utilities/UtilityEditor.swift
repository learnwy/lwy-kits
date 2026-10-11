import LwyCore
import LwyDesign
import LwyI18n
import SwiftUI

struct UtilityEditor: View {
    @Environment(\.locale) private var locale
    @Binding var source: String
    var inputHint = L.key("utilities.inputLimit")
    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            Text(L.key("utilities.input")).font(.headline)
            TextEditor(text: $source)
                .font(.system(.body, design: .monospaced))
                .autocorrectionDisabled()
                .frame(minHeight: 150, maxHeight: 240)
                .overlay(RoundedRectangle(cornerRadius: LwyTokens.Radius.md).stroke(.secondary.opacity(0.25)))
                .accessibilityLabel(L.string("utilities.input", locale: locale))
            Text(inputHint).font(.caption).foregroundStyle(.secondary)
        }
    }
}

struct UtilityCalculationStatus<Value: Sendable>: View {
    let job: UtilityTask<Value>
    var body: some View {
        if job.isWorking {
            HStack { ProgressView(); Text(L.key("utilities.processing")) }
        }
        if let error = job.error {
            Label { Text(errorLabel(error)) } icon: { AppIcon.warning.image }
                .foregroundStyle(.token(.crit))
        }
    }

    private func errorLabel(_ error: any Error) -> LocalizedStringResource {
        guard let error = error as? UtilityInputError else { return L.key("utilities.operationFailed") }
        switch error {
        case .inputTooLarge: return L.key("utilities.inputTooLarge")
        case .invalidBase64: return L.key("utilities.base64Invalid")
        case .invalidUTF8: return L.key("utilities.utf8Invalid")
        case .invalidPercentEncoding: return L.key("utilities.urlInvalid")
        case .tooManyQueryParameters: return L.key("utilities.queryLimit")
        case .invalidBulkCount: return L.key("utilities.uuidCountInvalid")
        }
    }
}
