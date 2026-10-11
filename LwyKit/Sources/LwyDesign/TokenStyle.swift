import SwiftUI

/// A semantic token color as a SwiftUI shape style: it resolves the role against the view's
/// color scheme when it is drawn, so `.foregroundStyle(.token(.crit))` follows light and dark
/// exactly like the console's `var(--crit)`.
///
/// The status roles (`ok`, `warn`, `crit`, `info` and their `-soft` variants) and the neutral
/// roles are the same for every palette. For a palette-dependent role (`accent`, `accentSoft`,
/// the sidebar roles), pass the palette the view shows.
public struct TokenStyle: ShapeStyle {
    public var role: TokenRole
    public var palette: AppPalette

    public init(_ role: TokenRole, palette: AppPalette = .cobalt) {
        self.role = role
        self.palette = palette
    }

    public func resolve(in environment: EnvironmentValues) -> Color {
        LwyTokens.color(role, palette: palette, scheme: environment.colorScheme)
    }
}

public extension ShapeStyle where Self == TokenStyle {
    /// The token role `role` as a shape style; see `TokenStyle`.
    static func token(_ role: TokenRole, palette: AppPalette = .cobalt) -> TokenStyle {
        TokenStyle(role, palette: palette)
    }
}
