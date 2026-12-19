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
    @ScaledMetric(relativeTo: .caption) private var paletteCellWidth: CGFloat = 96
    @ScaledMetric(relativeTo: .caption) private var swatchDiameter = LwyTokens.Space.step8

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
                    .pickerStyle(.segmented)
                    .labelsHidden()
            } header: { Text(L.key(.settingsAppearance)) }
            Section {
                paletteGrid
            } header: { Text(L.key(.settingsPalette)) }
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

    private var paletteGrid: some View {
        let selected = AppPalette(persistedRawValue: palette) ?? .cobalt
        let columns = [GridItem(.adaptive(minimum: paletteCellWidth), spacing: LwyTokens.Space.step2)]
        return LazyVGrid(columns: columns, spacing: LwyTokens.Space.step2) {
            ForEach(AppPalette.allCases, id: \.self) { option in
                Button {
                    palette = option.rawValue
                } label: {
                    VStack(spacing: LwyTokens.Space.step2) {
                        Circle()
                            .fill(.token(.accent, palette: option))
                            .frame(width: swatchDiameter, height: swatchDiameter)
                            .overlay {
                                if option == selected {
                                    AppIcon.check.image
                                        .font(.caption.bold())
                                        .foregroundStyle(.token(.accentFg, palette: option))
                                }
                            }
                            .accessibilityHidden(true)
                        Text(option.label)
                            .font(.caption)
                            .foregroundStyle(.primary)
                    }
                    .padding(.vertical, LwyTokens.Space.step2)
                    .frame(maxWidth: .infinity)
                    .contentShape(Rectangle())
                }
                .buttonStyle(.borderless)
                .accessibilityAddTraits(option == selected ? .isSelected : [])
            }
        }
    }
}
