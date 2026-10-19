import LwyDesign
import LwyI18n
import SwiftUI

/// Harmless presentation preferences are independent of service and feature state.
public struct SettingsView: View {
    @Binding var theme: AppTheme
    public var accessory: AnyView?
    @AppStorage(AppPalette.storageKey) private var palette = AppPalette.cobalt.rawValue
    @AppStorage(AppLayout.storageKey) private var layout = AppLayout.workspace.rawValue
    @AppStorage(AppLanguage.storageKey) private var language = AppLanguage.system.rawValue

    public init(theme: Binding<AppTheme>, accessory: AnyView? = nil) {
        _theme = theme
        self.accessory = accessory
    }

    public var body: some View {
        Form {
            Section {
                Picker(selection: $theme) {
                    ForEach(AppTheme.allCases, id: \.self) { Text($0.label).tag($0) }
                } label: { Text(L.key(.settingsAppearance)) }
                Picker(selection: Binding(get: { AppPalette(rawValue: palette) ?? .cobalt },
                                          set: { palette = $0.rawValue })) {
                    ForEach(AppPalette.allCases, id: \.self) { value in
                        Label { Text(value.label) } icon: {
                            Circle().fill(value.accent).frame(width: 10, height: 10)
                        }.tag(value)
                    }
                } label: { Text(L.key(.settingsPalette)) }
            }
            Section {
                Picker(selection: Binding(get: { AppLayout(rawValue: layout) ?? .workspace },
                                          set: { layout = $0.rawValue })) {
                    ForEach(AppLayout.allCases, id: \.self) { value in
                        Label { Text(value.label) } icon: { value.icon.image }.tag(value)
                    }
                } label: { Text(L.key(.settingsLayout)) }
                Text(L.key(.settingsLayoutHint)).font(.caption).foregroundStyle(.secondary)
            }
            Section {
                Picker(selection: Binding(get: { AppLanguage(rawValue: language) ?? .system },
                                          set: { language = $0.rawValue })) {
                    ForEach(AppLanguage.allCases, id: \.self) { Text($0.label).tag($0) }
                } label: { Text(L.key(.settingsLanguage)) }
            }
            RegionalSettingsSection()
            if let accessory {
                Section { accessory }
            }
        }
        .formStyle(.grouped)
    }
}
