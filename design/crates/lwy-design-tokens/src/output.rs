//! The named outputs a consumer can generate from the embedded resources. `lwy-design-gen`
//! writes one to a path; a consumer's committed-equals-fresh test compares its committed copy
//! with [`Output::render`].

use std::fmt;
use std::str::FromStr;

/// One generated file, rendered from the embedded resources.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Output {
    /// Tokens as standalone CSS custom properties.
    Css,
    /// Tokens as Swift (`TokenRole`, `LwyTokens`).
    Swift,
    /// Tokens as Kotlin (`LwyGeneratedTokens`) for Android.
    Kotlin,
    /// Tokens as GTK4 / Libadwaita stylesheet (`@define-color` + palette classes) for Linux.
    GtkCss,
    /// Tokens as a pure-Rust palette and semantic color table for native Rust clients.
    RustTokens,
    /// Tokens as WinUI 3 `ResourceDictionary` XAML (`LwyTokens.xaml`) for Windows.
    WinuiXaml,
    /// Tokens and SVG icon paths as C# (`LwyGeneratedTokens`, `LwyGeneratedIcons`) for Windows.
    CsharpTokens,
    /// The icon vocabulary as a Rust `Icon` enum.
    IconsRust,
    /// The icon vocabulary as the browser's `Icons` map.
    IconsTs,
    /// The browser's icon → drawing (SVG path data) table.
    IconsGlyphs,
    /// The icon vocabulary as the Apple apps' `AppIcon` enum.
    IconsSwift,
    /// The icon vocabulary as the Android app's `LwyGeneratedIcons` Compose vectors.
    IconsKotlin,
    /// The country reference data as the browser's `countries` table.
    CountriesTs,
    /// The country reference data as the Apple apps' `Country.all`.
    CountriesSwift,
}

impl Output {
    /// Every output, in `lwy-design-gen --list` order.
    pub const ALL: [Output; 14] = [
        Output::Css,
        Output::Swift,
        Output::Kotlin,
        Output::GtkCss,
        Output::RustTokens,
        Output::WinuiXaml,
        Output::CsharpTokens,
        Output::IconsRust,
        Output::IconsTs,
        Output::IconsGlyphs,
        Output::IconsSwift,
        Output::IconsKotlin,
        Output::CountriesTs,
        Output::CountriesSwift,
    ];

    /// The name used on the command line.
    pub fn name(self) -> &'static str {
        match self {
            Output::Css => "css",
            Output::Swift => "swift",
            Output::Kotlin => "kotlin",
            Output::GtkCss => "gtk-css",
            Output::RustTokens => "rust-tokens",
            Output::WinuiXaml => "winui-xaml",
            Output::CsharpTokens => "csharp-tokens",
            Output::IconsRust => "icons-rust",
            Output::IconsTs => "icons-ts",
            Output::IconsGlyphs => "icons-glyphs",
            Output::IconsSwift => "icons-swift",
            Output::IconsKotlin => "icons-kotlin",
            Output::CountriesTs => "countries-ts",
            Output::CountriesSwift => "countries-swift",
        }
    }

    /// The output's full text. Deterministic: the same resources always yield the same bytes.
    pub fn render(self) -> String {
        match self {
            Output::Css => crate::css::render_tokens_css(crate::tokens()),
            Output::Swift => crate::swift::render_tokens_swift(crate::tokens()),
            Output::Kotlin => crate::kotlin::render_kotlin(crate::tokens()),
            Output::GtkCss => crate::desktop::gtk_css::render_tokens_gtk_css(crate::tokens()),
            Output::RustTokens => crate::desktop::gtk_css::render_tokens_rust(crate::tokens()),
            Output::WinuiXaml => crate::desktop::xaml::render_tokens_xaml(crate::tokens()),
            Output::CsharpTokens => {
                crate::desktop::xaml::render_tokens_csharp(crate::tokens(), crate::icons())
            }
            Output::IconsRust => crate::icon_render::render_icons_rust(crate::icons()),
            Output::IconsTs => crate::icon_render::render_icons_ts(crate::icons()),
            Output::IconsGlyphs => crate::icon_render::render_icons_glyphs(crate::icons()),
            Output::IconsSwift => crate::icon_render::render_icons_swift(crate::icons()),
            Output::IconsKotlin => crate::icon_render::render_icons_kotlin(crate::icons()),
            Output::CountriesTs => {
                crate::country::country_render::render_countries_ts(crate::countries())
            }
            Output::CountriesSwift => {
                crate::country::country_render::render_countries_swift(crate::countries())
            }
        }
    }
}

impl fmt::Display for Output {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// An output name that is not one of [`Output::ALL`].
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("unknown output `{0}`; expected one of: {names}", names = Output::ALL.map(Output::name).join(", "))]
pub struct UnknownOutput(pub String);

impl FromStr for Output {
    type Err = UnknownOutput;

    fn from_str(s: &str) -> Result<Output, UnknownOutput> {
        Output::ALL
            .into_iter()
            .find(|o| o.name() == s)
            .ok_or_else(|| UnknownOutput(s.into()))
    }
}

#[cfg(test)]
mod tests;
