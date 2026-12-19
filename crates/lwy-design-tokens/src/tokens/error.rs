//! Why `tokens.json` was rejected.

/// Why `tokens.json` was rejected. `at` is always the dotted path of the offending value
/// (`semantic.light.fg`).
#[derive(Debug, thiserror::Error)]
pub enum TokensError {
    /// The resource is not valid JSON.
    #[error("tokens.json is not valid JSON: {0}")]
    Json(#[from] serde_json::Error),
    /// A color value is neither a hex nor a reference.
    #[error("tokens.json: `{at}`: `{value}` is not `#rrggbb`, `#rrggbbaa`, or a reference")]
    InvalidColor {
        /// Where the value is.
        at: String,
        /// The value as written.
        value: String,
    },
    /// A reference appears where only a literal or a primitive is allowed.
    #[error("tokens.json: `{at}`: `{value}` may only be a hex or a `color.` reference here")]
    ReferenceNotAllowed {
        /// Where the value is.
        at: String,
        /// The value as written.
        value: String,
    },
    /// A `color.` reference names no primitive.
    #[error("tokens.json: `{at}`: primitive color `{name}` is not defined")]
    UnknownPrimitive {
        /// Where the reference is.
        at: String,
        /// The primitive it names.
        name: String,
    },
    /// A `role.` reference names no role.
    #[error("tokens.json: `{at}`: role `{name}` is not defined")]
    UnknownRole {
        /// Where the reference is.
        at: String,
        /// The role it names.
        name: String,
    },
    /// A `palette.` reference names no palette key.
    #[error("tokens.json: `{at}`: palette key `{key}` is not defined")]
    UnknownPaletteKey {
        /// Where the reference is.
        at: String,
        /// The palette key it names.
        key: String,
    },
    /// Role references loop back to themselves.
    #[error("tokens.json: role references form a cycle through `{mode}.{role}`")]
    Cycle {
        /// The mode of the cycle.
        mode: &'static str,
        /// A role on the cycle.
        role: String,
    },
    /// A palette key lacks a value for one mode.
    #[error("tokens.json: palette `{palette}` key `{key}` has no `{mode}` value")]
    MissingPaletteMode {
        /// The palette.
        palette: String,
        /// The key without the value.
        key: String,
        /// The missing mode.
        mode: &'static str,
    },
    /// A palette lacks a key that another palette defines.
    #[error("tokens.json: palette `{palette}` does not define `{key}`, which another palette does")]
    MissingPaletteKey {
        /// The palette.
        palette: String,
        /// The missing key.
        key: String,
    },
    /// A semantic mode (light or dark) is missing.
    #[error("tokens.json: semantic mode `{0}` is not defined")]
    MissingMode(&'static str),
    /// A role is defined in one mode only.
    #[error("tokens.json: role `{role}` is defined in one mode but not in `{mode}`")]
    MissingRole {
        /// The role.
        role: String,
        /// The mode without it.
        mode: &'static str,
    },
    /// The default palette is not one of the palettes.
    #[error("tokens.json: default palette `{0}` is not defined")]
    UnknownDefaultPalette(String),
    /// A radius or spacing value is not a pixel length.
    #[error("tokens.json: `{at}`: `{value}` is not a pixel length like `8px`")]
    InvalidLength {
        /// Where the value is.
        at: String,
        /// The value as written.
        value: String,
    },
    /// A shadow opacity is outside 0..=1.
    #[error("tokens.json: `{at}`: opacity {value} is not within 0..=1")]
    InvalidOpacity {
        /// Where the value is.
        at: String,
        /// The opacity as written.
        value: f64,
    },
    /// A font weight is not a standard 100..=900 step.
    #[error("tokens.json: `{at}`: font weight {value} is not a multiple of 100 in 100..=900")]
    InvalidFontWeight {
        /// Where the value is.
        at: String,
        /// The weight as written.
        value: u16,
    },
    /// A role, palette, or key name is not kebab-case.
    #[error("tokens.json: `{0}` is not a kebab-case name")]
    InvalidName(String),
}
