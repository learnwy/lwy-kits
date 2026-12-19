//! Design tokens: the colors, radii, and spacing that the web app and the Apple apps share.
//!
//! Three tiers, read from `design/tokens.json`:
//! - `primitive` — named hex colors, plus the radius, spacing, and font-size scales;
//! - `palette` — per selectable palette, the accent values for each [`Mode`];
//! - `semantic` — per [`Mode`], every role a client renders (`bg`, `fg`, `accent`, …) plus the
//!   panel shadow and the named elevations (`popover`, `dialog`).
//!
//! A color value is written as one of:
//! - `#rrggbb` or `#rrggbbaa` — a literal;
//! - `color.<name>` — a primitive color;
//! - `role.<name>` — another semantic role in the same mode;
//! - `palette.<key>` — the active palette's value for that key in the same mode.
//!
//! Validation (`validate`) guarantees that every reference resolves, role references have no
//! cycle, every palette defines the same keys for every mode, and both modes define the same
//! roles, so [`Tokens::resolve`] always yields a hex for a known role. `error` holds
//! [`TokensError`].

mod error;
#[cfg(test)]
mod tests;
mod validate;

pub use error::TokensError;

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::LazyLock;
use validate::valid_hex;

const EMBEDDED: &str = include_str!("../../../design/tokens.json");

/// Appearance a semantic value applies to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    /// The light appearance.
    Light,
    /// The dark appearance.
    Dark,
}

impl Mode {
    /// Both modes, light first.
    pub const ALL: [Mode; 2] = [Mode::Light, Mode::Dark];

    /// The resource spelling (`light`, `dark`).
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Light => "light",
            Mode::Dark => "dark",
        }
    }
}

/// A parsed color value, before resolution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorRef<'a> {
    /// `#rrggbb` or `#rrggbbaa`, as written.
    Hex(&'a str),
    /// `color.<name>`.
    Primitive(&'a str),
    /// `role.<name>`.
    Role(&'a str),
    /// `palette.<key>`.
    Palette(&'a str),
}

impl<'a> ColorRef<'a> {
    /// Classify a written value; `None` when it is neither a hex nor a known reference form.
    pub fn parse(value: &'a str) -> Option<ColorRef<'a>> {
        if value.starts_with('#') {
            return valid_hex(value).then_some(ColorRef::Hex(value));
        }
        let (kind, name) = value.split_once('.')?;
        if name.is_empty() {
            return None;
        }
        match kind {
            "color" => Some(ColorRef::Primitive(name)),
            "role" => Some(ColorRef::Role(name)),
            "palette" => Some(ColorRef::Palette(name)),
            _ => None,
        }
    }
}

/// The primitive tier: literal values that semantic roles and palettes refer to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Primitive {
    /// Named literal colors (`blue-600` → `#046dff`).
    pub color: BTreeMap<String, String>,
    /// Corner radii in CSS pixels (`md` → `8px`).
    pub radius: BTreeMap<String, String>,
    /// The spacing scale, step → CSS pixels (`1` → `4px`).
    pub space: BTreeMap<u32, String>,
    /// The compact font-size scale for dense UI text, step → CSS pixels (`1` → `10px`).
    #[serde(rename = "font-size")]
    pub font_size: BTreeMap<u32, String>,
    /// Headings and display numbers above the compact scale, name → CSS pixels (`title` →
    /// `17px`). Web only: the Apple clients take these sizes from the system text styles.
    #[serde(rename = "font-size-display")]
    pub font_size_display: BTreeMap<String, String>,
    /// Named font weights (`regular` → `400`, `semibold` → `600`).
    #[serde(rename = "font-weight", default)]
    pub font_weight: BTreeMap<String, u16>,
    /// Fixed illustration and brand artwork colors (`sky-top` → `#9bcdff`), independent of mode.
    #[serde(default)]
    pub illustration: BTreeMap<String, String>,
}

/// One layer of a box shadow. Offsets and blur are CSS pixels.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ShadowLayer {
    /// Horizontal offset.
    pub offset_x: u32,
    /// Vertical offset.
    pub offset_y: u32,
    /// Blur radius.
    pub blur: u32,
    /// A color value (`#rrggbb` or `color.<name>`).
    pub color: String,
    /// The color's opacity, 0..=1.
    pub opacity: f64,
}

/// The semantic roles of one mode.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SemanticMode {
    /// The `--shadow` layers of this mode.
    pub shadow: Vec<ShadowLayer>,
    /// Elevation name (`popover`, `dialog`) → the layers of `--shadow-<name>` in this mode.
    #[serde(default)]
    pub elevation: BTreeMap<String, Vec<ShadowLayer>>,
    /// Role name → color value.
    #[serde(flatten)]
    pub colors: BTreeMap<String, String>,
}

/// The whole `tokens.json` resource: primitives, palettes, and semantic roles per mode.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tokens {
    /// The resource format version.
    pub version: u32,
    /// The palette a client shows when none is selected.
    pub default_palette: String,
    /// The primitive tier: named colors, radii, spacing, and font-size scales.
    pub primitive: Primitive,
    /// Palette name → key (`accent`, `accent-soft`) → mode → color value.
    pub palette: BTreeMap<String, BTreeMap<String, BTreeMap<Mode, String>>>,
    /// The semantic roles of each mode.
    pub semantic: BTreeMap<Mode, SemanticMode>,
}

impl Tokens {
    /// Parse and validate a `tokens.json` document.
    pub fn parse(json: &str) -> Result<Tokens, TokensError> {
        let tokens: Tokens = serde_json::from_str(json)?;
        tokens.validate()?;
        Ok(tokens)
    }

    /// Semantic color role names, sorted.
    pub fn roles(&self) -> impl Iterator<Item = &str> {
        self.semantic[&Mode::Light]
            .colors
            .keys()
            .map(String::as_str)
    }

    /// Palette names, sorted.
    pub fn palettes(&self) -> impl Iterator<Item = &str> {
        self.palette.keys().map(String::as_str)
    }

    /// Palette keys (`accent`, `accent-soft`), sorted.
    pub fn palette_keys(&self) -> impl Iterator<Item = &str> {
        self.palette[&self.default_palette]
            .keys()
            .map(String::as_str)
    }

    /// The value written for `role` in `mode`, unresolved.
    pub fn value(&self, role: &str, mode: Mode) -> Option<&str> {
        self.semantic
            .get(&mode)?
            .colors
            .get(role)
            .map(String::as_str)
    }

    /// The value written for palette `key` in `mode`, unresolved (a hex or a primitive).
    pub fn palette_value(&self, palette: &str, key: &str, mode: Mode) -> Option<&str> {
        self.palette
            .get(palette)?
            .get(key)?
            .get(&mode)
            .map(String::as_str)
    }

    /// A hex or primitive reference as its hex.
    pub fn literal<'a>(&'a self, value: &'a str) -> Option<&'a str> {
        match ColorRef::parse(value)? {
            ColorRef::Hex(hex) => Some(hex),
            ColorRef::Primitive(name) => self.primitive.color.get(name).map(String::as_str),
            ColorRef::Role(_) | ColorRef::Palette(_) => None,
        }
    }

    /// The final hex of `role` in `mode` with `palette` selected; `None` for an unknown role or
    /// palette.
    pub fn resolve(&self, role: &str, mode: Mode, palette: &str) -> Option<&str> {
        if !self.palette.contains_key(palette) {
            return None;
        }
        let mut value = self.value(role, mode)?;
        // Validation rejects cycles, so this terminates; the bound keeps that a local fact.
        for _ in 0..=self.semantic[&mode].colors.len() {
            match ColorRef::parse(value)? {
                ColorRef::Role(next) => value = self.value(next, mode)?,
                ColorRef::Palette(key) => {
                    return self.literal(self.palette_value(palette, key, mode)?);
                }
                ColorRef::Hex(_) | ColorRef::Primitive(_) => return self.literal(value),
            }
        }
        None
    }
}

/// `(r, g, b, alpha)` of a validated hex literal.
pub(crate) fn hex_channels(hex: &str) -> (u8, u8, u8, u8) {
    let digits = hex.trim_start_matches('#');
    let channel = |i: usize| u8::from_str_radix(&digits[i..i + 2], 16).unwrap_or(0);
    let alpha = if digits.len() == 8 { channel(6) } else { 255 };
    (channel(0), channel(2), channel(4), alpha)
}

pub(crate) fn embedded() -> &'static Tokens {
    static TOKENS: LazyLock<Tokens> = LazyLock::new(|| {
        Tokens::parse(EMBEDDED).expect("design/tokens.json is validated by lwy-design-tokens tests")
    });
    &TOKENS
}
