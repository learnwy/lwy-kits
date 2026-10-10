//! lwy-design-tokens — the design tokens every lwy client renders, parsed, validated, and
//! resolved from `design/tokens.json` at the repository root (embedded at compile time), and
//! rendered into the files clients compile: CSS for the browser and Swift for the Apple apps.
//! `lwy-design-gen <output> <path>` writes one [`Output`] to a consumer path.
//!
//! lib.rs is a facade; logic lives in modules:
//! - `tokens` — design token tiers, validation, and role resolution
//! - `css`    — tokens as standalone CSS custom properties
//! - `swift`  — tokens as Swift (`TokenRole`, `LwyTokens`)
//! - `output` — the named outputs and their rendering

pub mod css;
pub mod output;
pub mod swift;
pub mod tokens;

pub use css::render_tokens_css;
pub use output::{Output, UnknownOutput};
pub use swift::render_tokens_swift;
pub use tokens::{ColorRef, Mode, ShadowLayer, Tokens, TokensError};

/// The embedded, validated design tokens.
pub fn tokens() -> &'static Tokens {
    tokens::embedded()
}
