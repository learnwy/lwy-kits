//! Design tokens: the colors, radii, and spacing that the console and the Apple apps share.
//!
//! Three tiers, read from `design/tokens.json`:
//! - `primitive` — named hex colors, plus the radius and spacing scales;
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
//! Validation guarantees that every reference resolves, role references have no cycle, every
//! palette defines the same keys for every mode, and both modes define the same roles, so
//! [`Tokens::resolve`] always yields a hex for a known role.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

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
    /// The primitive tier: named colors, radii, and the spacing scale.
    pub primitive: Primitive,
    /// Palette name → key (`accent`, `accent-soft`) → mode → color value.
    pub palette: BTreeMap<String, BTreeMap<String, BTreeMap<Mode, String>>>,
    /// The semantic roles of each mode.
    pub semantic: BTreeMap<Mode, SemanticMode>,
}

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
    /// A role, palette, or key name is not kebab-case.
    #[error("tokens.json: `{0}` is not a kebab-case name")]
    InvalidName(String),
}

impl Tokens {
    /// Parse and validate a `tokens.json` document.
    pub fn parse(json: &str) -> Result<Tokens, TokensError> {
        let tokens: Tokens = serde_json::from_str(json)?;
        tokens.validate()?;
        Ok(tokens)
    }

    fn validate(&self) -> Result<(), TokensError> {
        for (name, value) in &self.primitive.color {
            check_name(name)?;
            if !valid_hex(value) {
                return Err(TokensError::InvalidColor {
                    at: format!("primitive.color.{name}"),
                    value: value.clone(),
                });
            }
        }
        for (name, value) in &self.primitive.radius {
            check_name(name)?;
            check_length(&format!("primitive.radius.{name}"), value)?;
        }
        for (step, value) in &self.primitive.space {
            check_length(&format!("primitive.space.{step}"), value)?;
        }
        for (step, value) in &self.primitive.font_size {
            check_length(&format!("primitive.font-size.{step}"), value)?;
        }

        if !self.palette.contains_key(&self.default_palette) {
            return Err(TokensError::UnknownDefaultPalette(
                self.default_palette.clone(),
            ));
        }
        let keys: BTreeSet<&String> = self.palette.values().flat_map(|p| p.keys()).collect();
        for (palette, values) in &self.palette {
            check_name(palette)?;
            for key in &keys {
                check_name(key)?;
                let Some(modes) = values.get(*key) else {
                    return Err(TokensError::MissingPaletteKey {
                        palette: palette.clone(),
                        key: (*key).clone(),
                    });
                };
                for mode in Mode::ALL {
                    let Some(value) = modes.get(&mode) else {
                        return Err(TokensError::MissingPaletteMode {
                            palette: palette.clone(),
                            key: (*key).clone(),
                            mode: mode.as_str(),
                        });
                    };
                    let at = format!("palette.{palette}.{key}.{}", mode.as_str());
                    self.check_literal(&at, value)?;
                }
            }
        }

        let modes: Vec<(Mode, &SemanticMode)> = Mode::ALL
            .iter()
            .map(|&mode| {
                self.semantic
                    .get(&mode)
                    .map(|s| (mode, s))
                    .ok_or(TokensError::MissingMode(mode.as_str()))
            })
            .collect::<Result<_, _>>()?;
        let roles: BTreeSet<&String> = modes.iter().flat_map(|(_, s)| s.colors.keys()).collect();
        for &(mode, semantic) in &modes {
            for role in &roles {
                check_name(role)?;
                if !semantic.colors.contains_key(*role) {
                    return Err(TokensError::MissingRole {
                        role: (*role).clone(),
                        mode: mode.as_str(),
                    });
                }
            }
            for (role, value) in &semantic.colors {
                let at = format!("semantic.{}.{role}", mode.as_str());
                match ColorRef::parse(value) {
                    None => {
                        return Err(TokensError::InvalidColor {
                            at,
                            value: value.clone(),
                        });
                    }
                    Some(ColorRef::Hex(_)) => {}
                    Some(ColorRef::Primitive(name)) => self.check_primitive(&at, name)?,
                    Some(ColorRef::Role(name)) => {
                        if !semantic.colors.contains_key(name) {
                            return Err(TokensError::UnknownRole {
                                at,
                                name: name.into(),
                            });
                        }
                    }
                    Some(ColorRef::Palette(key)) => {
                        if !keys.iter().any(|k| k.as_str() == key) {
                            return Err(TokensError::UnknownPaletteKey {
                                at,
                                key: key.into(),
                            });
                        }
                    }
                }
            }
            for role in semantic.colors.keys() {
                let mut seen = BTreeSet::new();
                let mut current = role.as_str();
                while let Some(ColorRef::Role(next)) = ColorRef::parse(&semantic.colors[current]) {
                    if !seen.insert(current) {
                        return Err(TokensError::Cycle {
                            mode: mode.as_str(),
                            role: role.clone(),
                        });
                    }
                    current = next;
                }
            }
            let shadows = std::iter::once(("shadow".to_string(), &semantic.shadow)).chain(
                semantic
                    .elevation
                    .iter()
                    .map(|(name, layers)| (format!("elevation.{name}"), layers)),
            );
            for (field, layers) in shadows {
                for (i, layer) in layers.iter().enumerate() {
                    let at = format!("semantic.{}.{field}[{i}]", mode.as_str());
                    self.check_literal(&at, &layer.color)?;
                    if !(0.0..=1.0).contains(&layer.opacity) {
                        return Err(TokensError::InvalidOpacity {
                            at,
                            value: layer.opacity,
                        });
                    }
                }
            }
        }
        // Every mode defines the same elevations, with kebab-case names.
        let names: BTreeSet<&String> = modes
            .iter()
            .flat_map(|(_, semantic)| semantic.elevation.keys())
            .collect();
        for &(mode, semantic) in &modes {
            for name in &names {
                check_name(name)?;
                if !semantic.elevation.contains_key(*name) {
                    return Err(TokensError::MissingRole {
                        role: format!("elevation.{name}"),
                        mode: mode.as_str(),
                    });
                }
            }
        }
        Ok(())
    }

    /// A value that must not depend on a mode or palette: a hex or a primitive.
    fn check_literal(&self, at: &str, value: &str) -> Result<(), TokensError> {
        match ColorRef::parse(value) {
            Some(ColorRef::Hex(_)) => Ok(()),
            Some(ColorRef::Primitive(name)) => self.check_primitive(at, name),
            Some(ColorRef::Role(_) | ColorRef::Palette(_)) => {
                Err(TokensError::ReferenceNotAllowed {
                    at: at.into(),
                    value: value.into(),
                })
            }
            None => Err(TokensError::InvalidColor {
                at: at.into(),
                value: value.into(),
            }),
        }
    }

    fn check_primitive(&self, at: &str, name: &str) -> Result<(), TokensError> {
        if self.primitive.color.contains_key(name) {
            Ok(())
        } else {
            Err(TokensError::UnknownPrimitive {
                at: at.into(),
                name: name.into(),
            })
        }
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

/// `#rrggbb` or `#rrggbbaa`, lowercase or uppercase hex digits.
fn valid_hex(value: &str) -> bool {
    value.strip_prefix('#').is_some_and(|digits| {
        matches!(digits.len(), 6 | 8) && digits.chars().all(|c| c.is_ascii_hexdigit())
    })
}

/// `(r, g, b, alpha)` of a validated hex literal.
pub(crate) fn hex_channels(hex: &str) -> (u8, u8, u8, u8) {
    let digits = hex.trim_start_matches('#');
    let channel = |i: usize| u8::from_str_radix(&digits[i..i + 2], 16).unwrap_or(0);
    let alpha = if digits.len() == 8 { channel(6) } else { 255 };
    (channel(0), channel(2), channel(4), alpha)
}

fn check_name(name: &str) -> Result<(), TokensError> {
    let valid = !name.is_empty()
        && !name.starts_with('-')
        && !name.ends_with('-')
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if valid {
        Ok(())
    } else {
        Err(TokensError::InvalidName(name.into()))
    }
}

fn check_length(at: &str, value: &str) -> Result<(), TokensError> {
    let valid = value
        .strip_suffix("px")
        .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
    if valid {
        Ok(())
    } else {
        Err(TokensError::InvalidLength {
            at: at.into(),
            value: value.into(),
        })
    }
}

pub(crate) fn embedded() -> &'static Tokens {
    static TOKENS: LazyLock<Tokens> = LazyLock::new(|| {
        Tokens::parse(EMBEDDED).expect("design/tokens.json is validated by lwy-design-tokens tests")
    });
    &TOKENS
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn embedded_tokens_are_valid_and_keep_the_console_values() {
        let tokens = Tokens::parse(EMBEDDED).unwrap();
        assert_eq!(tokens.default_palette, "cobalt");
        assert_eq!(
            tokens.palettes().collect::<Vec<_>>(),
            ["cobalt", "plum", "slate", "tide"]
        );
        assert_eq!(tokens.resolve("bg", Mode::Light, "cobalt"), Some("#f5f6f8"));
        assert_eq!(
            tokens.resolve("panel", Mode::Light, "plum"),
            Some("#ffffff")
        );
        assert_eq!(
            tokens.resolve("accent", Mode::Light, "cobalt"),
            Some("#046dff")
        );
        assert_eq!(
            tokens.resolve("accent", Mode::Dark, "tide"),
            Some("#56cccc")
        );
        // Two references deep: sidebar-active-bg → accent-soft → the palette's soft accent.
        assert_eq!(
            tokens.resolve("sidebar-active-bg", Mode::Dark, "plum"),
            Some("#332541")
        );
        assert_eq!(
            tokens.resolve("sidebar", Mode::Dark, "slate"),
            Some("#151b24")
        );
        assert_eq!(tokens.resolve("nope", Mode::Light, "cobalt"), None);
        assert_eq!(tokens.resolve("bg", Mode::Light, "nope"), None);
        // The code-block roles follow the palette's soft accent and the body text.
        assert_eq!(
            tokens.resolve("code-bg", Mode::Dark, "plum"),
            tokens.resolve("accent-soft", Mode::Dark, "plum")
        );
        assert_eq!(
            tokens.resolve("code-fg", Mode::Light, "tide"),
            tokens.resolve("fg", Mode::Light, "tide")
        );
        assert_eq!(tokens.roles().count(), 28);
        for role in tokens.roles() {
            for mode in Mode::ALL {
                for palette in tokens.palettes() {
                    let hex = tokens.resolve(role, mode, palette).unwrap();
                    assert!(valid_hex(hex), "{role} {mode:?} {palette}: {hex}");
                }
            }
        }
    }

    fn with(mutate: impl FnOnce(&mut serde_json::Value)) -> Result<Tokens, TokensError> {
        let mut doc: serde_json::Value = serde_json::from_str(EMBEDDED).unwrap();
        mutate(&mut doc);
        Tokens::parse(&doc.to_string())
    }

    #[test]
    fn rejects_malformed_hex() {
        for bad in ["#fff", "#12345", "#gggggg", "#1234567"] {
            let err = with(|doc| doc["semantic"]["light"]["bg"] = bad.into()).unwrap_err();
            assert!(
                matches!(&err, TokensError::InvalidColor { at, .. } if at == "semantic.light.bg"),
                "{bad}: {err}"
            );
        }
        let err = with(|doc| doc["primitive"]["color"]["white"] = "white".into()).unwrap_err();
        assert!(matches!(err, TokensError::InvalidColor { .. }));
        assert!(with(|doc| doc["semantic"]["light"]["bg"] = "#F5F6F8cc".into()).is_ok());
    }

    #[test]
    fn rejects_unknown_reference_form() {
        let err = with(|doc| doc["semantic"]["light"]["bg"] = "theme.bg".into()).unwrap_err();
        assert!(matches!(err, TokensError::InvalidColor { .. }));
    }

    #[test]
    fn rejects_unresolved_references() {
        let err = with(|doc| doc["semantic"]["dark"]["bg"] = "color.nope".into()).unwrap_err();
        assert!(matches!(err, TokensError::UnknownPrimitive { name, .. } if name == "nope"));
        let err = with(|doc| doc["semantic"]["dark"]["bg"] = "role.nope".into()).unwrap_err();
        assert!(matches!(err, TokensError::UnknownRole { name, .. } if name == "nope"));
        let err = with(|doc| doc["semantic"]["dark"]["bg"] = "palette.nope".into()).unwrap_err();
        assert!(matches!(err, TokensError::UnknownPaletteKey { key, .. } if key == "nope"));
        let err = with(|doc| {
            doc["palette"]["tide"]["accent"]["light"] = "color.nope".into();
        })
        .unwrap_err();
        assert!(matches!(err, TokensError::UnknownPrimitive { .. }));
    }

    #[test]
    fn rejects_role_cycles() {
        // sidebar-fg → fg-muted → sidebar-fg.
        let err = with(|doc| {
            doc["semantic"]["light"]["fg-muted"] = "role.sidebar-fg".into();
        })
        .unwrap_err();
        assert!(matches!(err, TokensError::Cycle { mode: "light", .. }));
        let err = with(|doc| doc["semantic"]["dark"]["bg"] = "role.bg".into()).unwrap_err();
        assert!(matches!(err, TokensError::Cycle { mode: "dark", role } if role == "bg"));
    }

    #[test]
    fn rejects_palette_without_every_mode_or_key() {
        let err = with(|doc| {
            doc["palette"]["plum"]["accent"]
                .as_object_mut()
                .unwrap()
                .remove("dark");
        })
        .unwrap_err();
        assert!(matches!(
            err,
            TokensError::MissingPaletteMode { palette, key, mode: "dark" }
                if palette == "plum" && key == "accent"
        ));
        let err = with(|doc| {
            doc["palette"]["slate"]
                .as_object_mut()
                .unwrap()
                .remove("accent-soft");
        })
        .unwrap_err();
        assert!(matches!(
            err,
            TokensError::MissingPaletteKey { palette, key } if palette == "slate" && key == "accent-soft"
        ));
    }

    #[test]
    fn rejects_palette_values_that_depend_on_a_mode() {
        let err = with(|doc| {
            doc["palette"]["cobalt"]["accent"]["light"] = "role.bg".into();
        })
        .unwrap_err();
        assert!(matches!(err, TokensError::ReferenceNotAllowed { .. }));
        let err = with(|doc| {
            doc["semantic"]["light"]["shadow"][0]["color"] = "palette.accent".into();
        })
        .unwrap_err();
        assert!(matches!(err, TokensError::ReferenceNotAllowed { .. }));
    }

    #[test]
    fn rejects_an_elevation_defined_in_only_one_mode_or_with_a_bad_layer() {
        let err = with(|doc| {
            doc["semantic"]["dark"]["elevation"]
                .as_object_mut()
                .unwrap()
                .remove("dialog");
        })
        .unwrap_err();
        assert!(matches!(
            err,
            TokensError::MissingRole { role, mode: "dark" } if role == "elevation.dialog"
        ));
        let err =
            with(|doc| doc["semantic"]["light"]["elevation"]["popover"][0]["opacity"] = 2.into())
                .unwrap_err();
        assert!(matches!(
            err,
            TokensError::InvalidOpacity { at, .. } if at == "semantic.light.elevation.popover[0]"
        ));
    }

    #[test]
    fn rejects_role_defined_in_only_one_mode() {
        let err = with(|doc| {
            doc["semantic"]["dark"]
                .as_object_mut()
                .unwrap()
                .remove("info-soft");
        })
        .unwrap_err();
        assert!(matches!(
            err,
            TokensError::MissingRole { role, mode: "dark" } if role == "info-soft"
        ));
        let err = with(|doc| doc["semantic"]["light"]["extra"] = "#000000".into()).unwrap_err();
        assert!(matches!(
            err,
            TokensError::MissingRole { role, mode: "dark" } if role == "extra"
        ));
        let err = with(|doc| {
            doc["semantic"].as_object_mut().unwrap().remove("dark");
        })
        .unwrap_err();
        assert!(matches!(err, TokensError::MissingMode("dark")));
    }

    #[test]
    fn rejects_unknown_default_palette_bad_lengths_and_names() {
        let err = with(|doc| doc["defaultPalette"] = "ocean".into()).unwrap_err();
        assert!(matches!(err, TokensError::UnknownDefaultPalette(p) if p == "ocean"));
        let err = with(|doc| doc["primitive"]["space"]["3"] = "0.75rem".into()).unwrap_err();
        assert!(matches!(err, TokensError::InvalidLength { .. }));
        let err = with(|doc| doc["primitive"]["font-size"]["2"] = "0.7em".into()).unwrap_err();
        assert!(
            matches!(err, TokensError::InvalidLength { at, .. } if at == "primitive.font-size.2")
        );
        let err = with(|doc| doc["primitive"]["radius"]["Large"] = "12px".into()).unwrap_err();
        assert!(matches!(err, TokensError::InvalidName(n) if n == "Large"));
        let err = with(|doc| {
            doc["semantic"]["dark"]["shadow"][1] =
                json!({ "offsetX": 0, "offsetY": 1, "blur": 3, "color": "#000000", "opacity": 2.0 });
        })
        .unwrap_err();
        assert!(matches!(err, TokensError::InvalidOpacity { .. }));
    }
}
