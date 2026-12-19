import LwyDesign
import SwiftUI
import Testing

@Suite("Token roles as shape styles")
struct TokenStyleTests {
    private func environment(_ scheme: ColorScheme) -> EnvironmentValues {
        var values = EnvironmentValues()
        values.colorScheme = scheme
        return values
    }

    @Test("A token style resolves its role against the drawing color scheme")
    func resolvesPerScheme() {
        for scheme in [ColorScheme.light, .dark] {
            for role in TokenRole.allCases {
                for palette in AppPalette.allCases {
                    let style = TokenStyle(role, palette: palette)
                    #expect(style.resolve(in: environment(scheme)) == LwyTokens.color(role, palette: palette, scheme: scheme))
                }
            }
        }
        // The status roles follow the mode: the light and dark crit values differ.
        let crit: TokenStyle = .token(.crit)
        #expect(crit.resolve(in: environment(.light)) != crit.resolve(in: environment(.dark)))
        #expect(crit.palette == .cobalt)
    }
}
