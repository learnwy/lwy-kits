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
            #expect(AppPalette.load(defaults) == palette)
            #expect(AppLayout.load(defaults) == .workspace)
        }
        for layout in AppLayout.allCases {
            defaults.set(layout.rawValue, forKey: AppLayout.storageKey)
            #expect(AppLayout.load(defaults) == layout)
        }
    }

    @Test("Every semantic icon resolves to a real native symbol")
    @MainActor
    func symbolsExist() {
        for icon in AppIcon.allCases {
            #expect(NSImage(systemSymbolName: icon.systemImage, accessibilityDescription: nil) != nil,
                    "Unavailable symbol for \(icon.rawValue): \(icon.systemImage)")
        }
        #expect(Icon.clipboard == AppIcon.clipboard.systemImage)
        #expect(AppIcon(rawValue: "clipboard") == .clipboard)
        #expect(AppIcon(rawValue: "doc.on.clipboard") == nil)
    }
}
