use super::*;

#[test]
fn winui_xaml_renders_light_and_dark_theme_dictionaries() {
    let xaml = render_tokens_xaml(crate::tokens());
    assert!(xaml.contains("<ResourceDictionary x:Key=\"Light\">"));
    assert!(xaml.contains("<ResourceDictionary x:Key=\"Dark\">"));
    assert!(xaml.contains("LwyBgBrush"));
    assert!(xaml.contains("LwyAccentBrush"));
    assert!(xaml.contains("LwyRadiusMd"));
}

#[test]
fn csharp_tokens_renders_palettes_dimensions_and_svg_icons() {
    let cs = render_tokens_csharp(crate::tokens(), crate::icons());
    assert!(cs.contains("namespace LwyWindows.Core.Tokens;"));
    assert!(cs.contains("public const string DefaultPalette = \"cobalt\";"));
    assert!(cs.contains("public static IReadOnlyList<PaletteTokens> Palettes"));
    assert!(cs.contains("public static class LwyGeneratedIcons"));
}
