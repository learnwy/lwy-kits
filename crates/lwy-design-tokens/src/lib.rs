//! lwy-design-tokens — the design tokens and icon vocabulary every lwy client renders, parsed
//! and validated from `design/tokens.json` and `design/icons.json` at the repository root
//! (embedded at compile time), and rendered into the files clients compile: CSS and TypeScript
//! for the browser, Swift for the Apple apps, Rust for hosts that exchange icon names.
//! `lwy-design-gen <output> <path>` writes one [`Output`] to a consumer path.
//!
//! lib.rs is a facade; logic lives in modules:
//! - `tokens`      — design token tiers, validation, and role resolution
//! - `css`         — tokens as standalone CSS custom properties
//! - `swift`       — tokens as Swift (`TokenRole`, `LwyTokens`)
//! - `icons`       — the semantic icon vocabulary and its glyph per renderer
//! - `icon_render` — the icon vocabulary as Rust, TypeScript, Lucide, and Swift tables
//! - `output`      — the named outputs and their rendering

#![deny(missing_docs)]

pub mod css;
pub mod icon_render;
pub mod icons;
pub mod output;
pub mod swift;
pub mod tokens;

pub use css::render_tokens_css;
pub use icon_render::{
    render_icons_lucide, render_icons_rust, render_icons_swift, render_icons_ts,
};
pub use icons::{IconDef, Icons, IconsError};
pub use output::{Output, UnknownOutput};
pub use swift::render_tokens_swift;
pub use tokens::{ColorRef, Mode, ShadowLayer, Tokens, TokensError};

/// The embedded, validated design tokens.
pub fn tokens() -> &'static Tokens {
    tokens::embedded()
}

/// The embedded, validated icon vocabulary.
pub fn icons() -> &'static Icons {
    icons::embedded()
}
