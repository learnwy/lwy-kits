import LwyCore
import LwyDesign
import LwyI18n
import SwiftUI

struct UtilityEditor: View {
    @Environment(\.locale) private var locale
    @Binding var source: String
    var inputHint = L.key(.utilitiesInputLimit)
    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            Text(L.key(.utilitiesInput)).font(.headline)
            TextEditor(text: $source)
                .font(.system(.body, design: .monospaced))
                .autocorrectionDisabled()
                .frame(minHeight: 150, maxHeight: 240)
                .overlay(RoundedRectangle(cornerRadius: LwyTokens.Radius.md).stroke(.secondary.opacity(0.25)))
                .accessibilityLabel(L.string(.utilitiesInput, locale: locale))
            Text(inputHint).font(.caption).foregroundStyle(.secondary)
        }
    }
}

struct UtilityCalculationStatus<Value: Sendable>: View {
    let job: UtilityTask<Value>
    var body: some View {
        if job.isWorking {
            HStack { ProgressView(); Text(L.key(.utilitiesProcessing)) }
        }
        if let error = job.error {
            Label { Text(errorLabel(error)) } icon: { AppIcon.warning.image }
                .foregroundStyle(.token(.crit))
        }
    }

    private func errorLabel(_ error: any Error) -> LocalizedStringResource {
        guard let error = error as? UtilityInputError else { return L.key(.utilitiesOperationFailed) }
        switch error {
        case .inputTooLarge: return L.key(.utilitiesInputTooLarge)
        case .invalidBase64: return L.key(.utilitiesBase64Invalid)
        case .invalidUTF8: return L.key(.utilitiesUtf8Invalid)
        case .invalidPercentEncoding: return L.key(.utilitiesUrlInvalid)
        case .tooManyQueryParameters: return L.key(.utilitiesQueryLimit)
        case .invalidBulkCount: return L.key(.utilitiesUuidCountInvalid)
        }
    }
}
