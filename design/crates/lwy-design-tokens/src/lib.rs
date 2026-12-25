//! lwy-design-tokens — the design tokens, icon vocabulary, and country reference data every lwy
//! client renders, parsed and validated from `design/tokens.json`, `design/icons.json`, and
//! `design/countries.json` at the repository root (embedded at compile time), and rendered into
//! the files clients compile: CSS and TypeScript for the browser, Swift for the Apple apps,
//! Kotlin for Android, and Rust for hosts that exchange icon names. `lwy-design-gen <output>`
//! renders one [`Output`] to stdout or to a file with `--out <path>`.
//!
//! lib.rs is a facade; logic lives in modules:
//! - `tokens`         — design token tiers, validation, and role resolution
//! - `css`            — tokens as standalone CSS custom properties
//! - `swift`          — tokens as Swift (`TokenRole`, `LwyTokens`)
//! - `kotlin`         — tokens as Kotlin (`LwyGeneratedTokens`)
//! - `icons`          — the semantic icon vocabulary and its glyph per renderer
//! - `icon_render`    — the icon vocabulary as Rust, TypeScript, glyph, and Swift tables
//! - `countries`      — the country reference data and its validation
//! - `country_render` — the country data as TypeScript and Swift tables
//! - `output`         — the named outputs and their rendering

#![deny(missing_docs)]

/// Country reference data and its renderers.
pub mod country {
    pub mod countries;
    pub mod country_render;
}
/// Native Linux (GTK4 CSS / Rust) and Windows (WinUI 3 XAML / C#) token renderers.
pub mod desktop {
    pub mod gtk_css;
    pub mod xaml;
}
pub mod css;
pub mod icon_render;
pub mod icons;
pub mod kotlin;
pub mod output;
pub mod swift;
pub mod tokens;

// Preserve the public module paths lwy_design_tokens::countries / ::country_render.
pub use country::{countries, country_render};

pub use country::countries::{Countries, CountriesError, Country, DateOrder, MobileNationalForm};
pub use country::country_render::{render_countries_swift, render_countries_ts};
pub use css::render_tokens_css;
pub use desktop::gtk_css::{render_tokens_gtk_css, render_tokens_rust};
pub use desktop::xaml::{render_tokens_csharp, render_tokens_xaml};
pub use icon_render::{
    render_icons_glyphs, render_icons_kotlin, render_icons_rust, render_icons_swift,
    render_icons_ts,
};
pub use icons::{IconDef, Icons, IconsError};
pub use kotlin::render_kotlin;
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

/// The embedded, validated country reference data.
pub fn countries() -> &'static Countries {
    countries::embedded()
}
