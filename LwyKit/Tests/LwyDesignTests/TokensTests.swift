import Foundation
@testable import LwyDesign
import SwiftUI
import Testing

@Suite("Design tokens shared with the web app")
struct TokensTests {
    /// `design/tokens.json` of the shared lwy-design library, mounted next to this repository.
    private func resource() throws -> [String: Any] {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent() // LwyDesignTests
            .deletingLastPathComponent() // Tests
            .deletingLastPathComponent() // LwyKit
            .deletingLastPathComponent() // repository root (libs/apple)
            .deletingLastPathComponent() // libs
            .appendingPathComponent("design/design/tokens.json")
        let object = try JSONSerialization.jsonObject(with: Data(contentsOf: url))
        return try #require(object as? [String: Any])
    }

    @Test("Roles and palettes match the shared resource")
    func vocabularyMatchesResource() throws {
        let tokens = try resource()
        let semantic = try #require(tokens["semantic"] as? [String: [String: Any]])
        for mode in ["light", "dark"] {
            // Shadows and elevations are layer lists, not color roles.
            let roles = try #require(semantic[mode]).keys
                .filter { $0 != "shadow" && $0 != "elevation" }
                .sorted()
            #expect(roles == TokenRole.allCases.map(\.rawValue).sorted(), "\(mode)")
        }
        let palettes = try #require(tokens["palette"] as? [String: Any]).keys.sorted()
        #expect(palettes == AppPalette.allCases.map(\.rawValue).sorted())
        #expect(tokens["defaultPalette"] as? String == AppPalette.cobalt.rawValue)
    }

    @Test("Roles resolve to the web app's values")
    func webAppValues() {
        // Cobalt's light accent and the light status colors were darkened for WCAG AA (2026-10-11).
        #expect(LwyTokens.rgba(.accent, palette: .cobalt, scheme: .light) == 0x046D_FFFF)
        #expect(LwyTokens.rgba(.crit, palette: .cobalt, scheme: .light) == 0xCB2D_2DFF)
        #expect(LwyTokens.rgba(.accent, palette: .aurora, scheme: .dark) == 0x56CC_CCFF)
        #expect(LwyTokens.rgba(.bg, palette: .nebula, scheme: .light) == 0xF7F8_FAFF)
        #expect(LwyTokens.rgba(.panel, palette: .classic, scheme: .dark) == 0x1217_20FF)
        #expect(LwyTokens.rgba(.crit, palette: .cobalt, scheme: .dark) == 0xF06A_6AFF)
        // References resolve through other roles: sidebar-active-bg → accent-soft → palette.
        #expect(LwyTokens.rgba(.sidebarActiveBg, palette: .nebula, scheme: .dark) == 0x2618_42FF)
        #expect(LwyTokens.rgba(.sidebar, palette: .aurora, scheme: .light) == 0xFFFF_FFFF)
        #expect(LwyTokens.Radius.md == 8 && LwyTokens.Radius.sm == 6)
        #expect(LwyTokens.Radius.lg == 16)
        #expect(LwyTokens.Space.step1 == 4 && LwyTokens.Space.step8 == 32)
    }

    @Test("AppPalette forwards to the shared roles")
    func paletteForwards() {
        for palette in AppPalette.allCases {
            #expect(palette.accent == LwyTokens.color(.accent, palette: palette, scheme: .light))
            for scheme in [ColorScheme.light, .dark] {
                #expect(palette.accent(colorScheme: scheme) == LwyTokens.color(.accent, palette: palette, scheme: scheme))
                #expect(palette.canvas(colorScheme: scheme) == LwyTokens.color(.bg, palette: palette, scheme: scheme))
                #expect(palette.surface(colorScheme: scheme) == LwyTokens.color(.panel, palette: palette, scheme: scheme))
            }
        }
    }
}
