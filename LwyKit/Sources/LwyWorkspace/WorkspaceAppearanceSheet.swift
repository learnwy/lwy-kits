import LwyDesign
import LwyI18n
import LwyUI
import SwiftUI

struct WorkspaceAppearanceSheet: View {
    @Environment(\.dismiss) private var dismiss
    @AppStorage(ThemeStorage.key) private var themeValue = AppTheme.system.rawValue

    var body: some View {
        NavigationStack {
            SettingsView(theme: Binding(get: { AppTheme(rawValue: themeValue) ?? .system },
                                        set: { themeValue = $0.rawValue }))
                .navigationTitle(Text(L.key("settings.personalize")))
                .toolbar {
                    ToolbarItem(placement: .confirmationAction) {
                        Button { dismiss() } label: { Text(L.key("workspace.done")) }
                    }
                }
        }
        .frame(minWidth: 320, minHeight: 390)
        .appPresentation()
    }
}
