import AppKit
import Foundation
@testable import LwyDesign
import Testing

@Suite("Presentation preferences and semantic icons")
struct AppPresentationTests {
    @Test("Missing, unknown and wrong-type preferences recover independently")
    func preferenceRecovery() throws {
        let name = "lwy.presentation.test.\(UUID().uuidString)"
        let defaults = try #require(UserDefaults(suiteName: name))
        defer { defaults.removePersistentDomain(forName: name) }
        #expect(AppPalette.load(defaults) == .cobalt)
        #expect(AppLayout.load(defaults) == .workspace)
        defaults.set("future-palette", forKey: AppPalette.storageKey)
        defaults.set(42, forKey: AppLayout.storageKey)
        #expect(AppPalette.load(defaults) == .cobalt)
        #expect(AppLayout.load(defaults) == .workspace)
        for palette in AppPalette.allCases {
            defaults.set(palette.rawValue, forKey: AppPalette.storageKey)
            for theme in AppTheme.allCases {
                ThemeStorage.save(theme, to: defaults)
                #expect(ThemeStorage.load(defaults) == theme)
                #expect(AppPalette.load(defaults) == palette)
            }
            #expect(AppLayout.load(defaults) == .workspace)
        }
        for layout in AppLayout.allCases {
            defaults.set(layout.rawValue, forKey: AppLayout.storageKey)
            #expect(AppLayout.load(defaults) == layout)
        }
    }

    @Test("Each palette uses its own localization key")
    func paletteLabels() {
        for palette in AppPalette.allCases {
            #expect(palette.label.key == "palette.\(palette.rawValue)")
        }
    }

    @Test("Legacy palette names load from preferences and decode from JSON, then encode canonically")
    func legacyPalettes() throws {
        let name = "lwy.presentation.test.\(UUID().uuidString)"
        let defaults = try #require(UserDefaults(suiteName: name))
        defer { defaults.removePersistentDomain(forName: name) }
        let aliases: [(String, AppPalette)] = [("tide", .aurora), ("slate", .classic), ("plum", .nebula)]
        for (legacy, canonical) in aliases {
            defaults.set(legacy, forKey: AppPalette.storageKey)
            #expect(AppPalette.load(defaults) == canonical)
            let decoded = try JSONDecoder().decode(AppPalette.self, from: JSONEncoder().encode(legacy))
            #expect(decoded == canonical)
            #expect(try JSONDecoder().decode(String.self, from: JSONEncoder().encode(decoded)) == canonical.rawValue)
        }
    }

    @Test("Every semantic icon resolves to a real native symbol")
    @MainActor
    func symbolsExist() {
        for icon in AppIcon.allCases {
            #expect(NSImage(systemSymbolName: icon.systemImage, accessibilityDescription: nil) != nil,
                    "Unavailable symbol for \(icon.rawValue): \(icon.systemImage)")
        }
        #expect(AppIcon(rawValue: "clipboard") == .clipboard)
        #expect(AppIcon(rawValue: "doc.on.clipboard") == nil)
    }
}
