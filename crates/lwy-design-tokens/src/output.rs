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
    /// The icon vocabulary as a Rust `Icon` enum.
    IconsRust,
    /// The icon vocabulary as the browser's `Icons` map.
    IconsTs,
    /// The browser's icon → Lucide component table.
    IconsLucide,
    /// The icon vocabulary as the Apple apps' `AppIcon` enum.
    IconsSwift,
}

impl Output {
    /// Every output, in `lwy-design-gen --list` order.
    pub const ALL: [Output; 6] = [
        Output::Css,
        Output::Swift,
        Output::IconsRust,
        Output::IconsTs,
        Output::IconsLucide,
        Output::IconsSwift,
    ];

    /// The name used on the command line.
    pub fn name(self) -> &'static str {
        match self {
            Output::Css => "css",
            Output::Swift => "swift",
            Output::IconsRust => "icons-rust",
            Output::IconsTs => "icons-ts",
            Output::IconsLucide => "icons-lucide",
            Output::IconsSwift => "icons-swift",
        }
    }

    /// The output's full text. Deterministic: the same resources always yield the same bytes.
    pub fn render(self) -> String {
        match self {
            Output::Css => crate::css::render_tokens_css(crate::tokens()),
            Output::Swift => crate::swift::render_tokens_swift(crate::tokens()),
            Output::IconsRust => crate::icon_render::render_icons_rust(crate::icons()),
            Output::IconsTs => crate::icon_render::render_icons_ts(crate::icons()),
            Output::IconsLucide => crate::icon_render::render_icons_lucide(crate::icons()),
            Output::IconsSwift => crate::icon_render::render_icons_swift(crate::icons()),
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
mod tests {
    use super::*;

    #[test]
    fn names_round_trip_and_unknown_names_list_the_choices() {
        for output in Output::ALL {
            assert_eq!(output.name().parse::<Output>(), Ok(output));
        }
        let err = "scss".parse::<Output>().unwrap_err();
        assert_eq!(
            err.to_string(),
            "unknown output `scss`; expected one of: css, swift, icons-rust, icons-ts, \
             icons-lucide, icons-swift"
        );
    }

    #[test]
    fn every_output_renders_deterministically() {
        for output in Output::ALL {
            let text = output.render();
            assert!(!text.is_empty(), "{output}");
            assert_eq!(text, output.render(), "{output}");
            assert!(text.ends_with('\n'), "{output}");
        }
    }
}
