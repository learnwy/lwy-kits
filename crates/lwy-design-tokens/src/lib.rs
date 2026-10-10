//! lwy-design-tokens — the design tokens every lwy client renders, parsed, validated, and
//! resolved from `design/tokens.json` at the repository root (embedded at compile time).
//!
//! lib.rs is a facade; logic lives in modules:
//! - `tokens` — design token tiers, validation, and role resolution

pub mod tokens;

pub use tokens::{ColorRef, Mode, ShadowLayer, Tokens, TokensError};

/// The embedded, validated design tokens.
pub fn tokens() -> &'static Tokens {
    tokens::embedded()
}
